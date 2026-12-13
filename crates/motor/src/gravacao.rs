//! Gravação A/B do "Testar meu mic": 10 s do sinal cru e do tratado, lado a lado.
//!
//! Os buffers são alocados pelo controle antes de começar ([`GravacaoAB::nova`]); o áudio
//! só escreve dentro deles. Ao terminar, a gravação volta ao controle pela fila de devolução.

use std::fs::File;
use std::io::{BufWriter, Result as IoResult, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Duração da gravação.
pub const SEGUNDOS_GRAVACAO: usize = 10;
/// Taxa interna (a do motor).
pub const TAXA_GRAVACAO_HZ: u32 = 48_000;
/// Amostras por versão.
pub const AMOSTRAS_GRAVACAO: usize = SEGUNDOS_GRAVACAO * TAXA_GRAVACAO_HZ as usize;
/// Janela usada para achar os trechos sem voz (50 ms).
const JANELA_RUIDO: usize = 2_400;

/// Qual versão tocar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VersaoAB {
    /// Microfone sem tratamento.
    Original,
    /// Saída do MixerX.
    Tratada,
}

/// As duas versões gravadas ao mesmo tempo.
#[derive(Debug, Clone)]
pub struct GravacaoAB {
    original: Vec<f32>,
    tratada: Vec<f32>,
    escritas: usize,
    lidas: usize,
}

/// Medidas de uma versão.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EstatisticasAudio {
    /// RMS de toda a gravação, em dBFS.
    pub nivel_medio_db: f32,
    /// Maior pico, em dBFS.
    pub pico_db: f32,
    /// Ruído de fundo estimado (RMS das janelas mais baixas, sem voz), em dBFS.
    pub ruido_fundo_db: f32,
}

impl GravacaoAB {
    /// Aloca os dois buffers de 10 s (no controle, nunca no áudio).
    #[must_use]
    pub fn nova() -> Box<Self> {
        Box::new(Self {
            original: vec![0.0; AMOSTRAS_GRAVACAO],
            tratada: vec![0.0; AMOSTRAS_GRAVACAO],
            escritas: 0,
            lidas: 0,
        })
    }

    /// Áudio: grava um bloco das duas versões. Devolve `true` quando completou os 10 s.
    pub fn gravar(&mut self, original: &[f32], tratada: &[f32]) -> bool {
        let inicio = self.escritas;
        let quantidade = original
            .len()
            .min(tratada.len())
            .min(AMOSTRAS_GRAVACAO.saturating_sub(inicio));
        let fim = inicio + quantidade;
        if let (Some(destino), Some(origem)) = (
            self.original.get_mut(inicio..fim),
            original.get(..quantidade),
        ) {
            destino.copy_from_slice(origem);
        }
        if let (Some(destino), Some(origem)) =
            (self.tratada.get_mut(inicio..fim), tratada.get(..quantidade))
        {
            destino.copy_from_slice(origem);
        }
        self.escritas = fim;
        self.completa()
    }

    /// Já tem os 10 s.
    #[must_use]
    pub fn completa(&self) -> bool {
        self.escritas >= AMOSTRAS_GRAVACAO
    }

    /// Fração gravada (0 a 1).
    #[must_use]
    #[allow(clippy::cast_precision_loss, reason = "no máximo 480 000 amostras")]
    pub fn progresso(&self) -> f32 {
        self.escritas as f32 / AMOSTRAS_GRAVACAO as f32
    }

    /// Volta a reprodução para o início.
    pub fn rebobinar(&mut self) {
        self.lidas = 0;
    }

    /// Áudio: copia o próximo pedaço da versão pedida para `destino`. Devolve `false` no fim.
    pub fn tocar(&mut self, versao: VersaoAB, destino: &mut [f32]) -> bool {
        let fonte = match versao {
            VersaoAB::Original => &self.original,
            VersaoAB::Tratada => &self.tratada,
        };
        let restante = fonte.get(self.lidas..).unwrap_or_default();
        let quantidade = restante.len().min(destino.len());
        if let (Some(d), Some(o)) = (destino.get_mut(..quantidade), restante.get(..quantidade)) {
            d.copy_from_slice(o);
        }
        if let Some(resto) = destino.get_mut(quantidade..) {
            resto.fill(0.0);
        }
        self.lidas += quantidade;
        self.lidas < fonte.len()
    }

    /// Amostras de uma versão.
    #[must_use]
    pub fn amostras(&self, versao: VersaoAB) -> &[f32] {
        match versao {
            VersaoAB::Original => &self.original,
            VersaoAB::Tratada => &self.tratada,
        }
    }

    /// Nível médio, pico e ruído de fundo de uma versão.
    #[must_use]
    pub fn estatisticas(&self, versao: VersaoAB) -> EstatisticasAudio {
        estatisticas(self.amostras(versao))
    }

    /// Grava uma versão como WAV mono 32 bits float, 48 kHz.
    ///
    /// # Errors
    ///
    /// Falha de escrita.
    pub fn exportar_wav(&self, versao: VersaoAB, destino: &Path) -> IoResult<()> {
        escrever_wav(self.amostras(versao), destino)
    }
}

fn db(amplitude: f32) -> f32 {
    20.0 * amplitude.max(1e-6).log10()
}

#[allow(clippy::cast_precision_loss, reason = "contagens pequenas")]
fn rms(amostras: &[f32]) -> f32 {
    if amostras.is_empty() {
        return 0.0;
    }
    (amostras.iter().map(|a| a * a).sum::<f32>() / amostras.len() as f32).sqrt()
}

/// Nível médio, pico e ruído de fundo (média das 10 % janelas de 50 ms mais baixas).
#[must_use]
pub fn estatisticas(amostras: &[f32]) -> EstatisticasAudio {
    let pico = amostras.iter().fold(0.0_f32, |p, a| p.max(a.abs()));
    let mut janelas: Vec<f32> = amostras.chunks(JANELA_RUIDO).map(rms).collect();
    janelas.sort_by(f32::total_cmp);
    let quantas = (janelas.len() / 10).max(1);
    let baixas = janelas.get(..quantas).unwrap_or_default();
    #[allow(clippy::cast_precision_loss, reason = "poucas centenas de janelas")]
    let ruido = baixas.iter().sum::<f32>() / baixas.len().max(1) as f32;
    EstatisticasAudio {
        nivel_medio_db: db(rms(amostras)),
        pico_db: db(pico),
        ruido_fundo_db: db(ruido),
    }
}

/// WAV mono IEEE float de 32 bits a 48 kHz.
fn escrever_wav(amostras: &[f32], destino: &Path) -> IoResult<()> {
    let mut arquivo = BufWriter::new(File::create(destino)?);
    let bytes_dados = u32::try_from(amostras.len() * 4).unwrap_or(u32::MAX);
    arquivo.write_all(b"RIFF")?;
    arquivo.write_all(&(36 + bytes_dados).to_le_bytes())?;
    arquivo.write_all(b"WAVEfmt ")?;
    arquivo.write_all(&16_u32.to_le_bytes())?;
    arquivo.write_all(&3_u16.to_le_bytes())?; // IEEE float
    arquivo.write_all(&1_u16.to_le_bytes())?; // mono
    arquivo.write_all(&TAXA_GRAVACAO_HZ.to_le_bytes())?;
    arquivo.write_all(&(TAXA_GRAVACAO_HZ * 4).to_le_bytes())?;
    arquivo.write_all(&4_u16.to_le_bytes())?;
    arquivo.write_all(&32_u16.to_le_bytes())?;
    arquivo.write_all(b"data")?;
    arquivo.write_all(&bytes_dados.to_le_bytes())?;
    for amostra in amostras {
        arquivo.write_all(&amostra.to_le_bytes())?;
    }
    arquivo.flush()
}

#[cfg(test)]
mod testes {
    use std::env::temp_dir;
    use std::fs::{create_dir_all, metadata};

    use super::*;

    #[test]
    fn grava_10_s_e_exporta_wav_com_tamanho_exato() {
        let mut gravacao = GravacaoAB::nova();
        let bloco = vec![0.25_f32; 480];
        let mut blocos = 0;
        while !gravacao.gravar(&bloco, &bloco) {
            blocos += 1;
        }
        assert_eq!(blocos + 1, 1_000);
        let pasta = temp_dir().join("mixerx-teste-wav");
        create_dir_all(&pasta).unwrap();
        let arquivo = pasta.join("original.wav");
        gravacao.exportar_wav(VersaoAB::Original, &arquivo).unwrap();
        let tamanho = metadata(&arquivo).unwrap().len();
        assert_eq!(tamanho, 44 + AMOSTRAS_GRAVACAO as u64 * 4);
        let medidas = gravacao.estatisticas(VersaoAB::Tratada);
        assert!((medidas.pico_db + 12.04).abs() < 0.1);
    }

    #[test]
    fn reproducao_entrega_tudo_e_termina() {
        let mut gravacao = GravacaoAB::nova();
        let mut destino = vec![0.0; 480];
        let mut blocos = 0;
        while gravacao.tocar(VersaoAB::Original, &mut destino) {
            blocos += 1;
        }
        assert_eq!(blocos + 1, 1_000);
    }
}
