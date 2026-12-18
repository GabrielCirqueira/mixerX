//! Operações do mixer dos fones sobre o estado do app: ligar, trocar perfil, ajustar e salvar.

use std::path::Path;
use std::time::Instant;

use presets::{EfeitosSaida, PresetId, PresetSaida, ResumoPreset};
use tracing::warn;

use crate::erro::ErroComando;
use crate::estado::{travar, EstadoApp};
use crate::saida::servico::{listar_aplicativos_para_tela, AplicativoSaida, StatusSaida};
use crate::saida::sessao::PresetSaidaAtual;

fn resumo(preset: PresetSaida) -> ResumoPreset {
    ResumoPreset {
        id: preset.id,
        nome: preset.nome,
        origem: presets::OrigemPreset::Usuario,
        alterado_em_ms: preset.alterado_em_ms,
    }
}

impl EstadoApp {
    /// Liga o mixer dos fones com as escolhas salvas e lembra que ficou ligado.
    ///
    /// # Erros
    ///
    /// Falha se os dispositivos não existirem ou não abrirem.
    pub fn iniciar_saida(&self) -> Result<StatusSaida, ErroComando> {
        let (fonte, fones, sem_eq) = {
            let configuracao = travar(&self.configuracao);
            (
                configuracao.saida_fones.dispositivo_fonte.clone(),
                configuracao.saida_fones.dispositivo_fones.clone(),
                configuracao.saida_fones.aplicativos_sem_equalizador.clone(),
            )
        };
        let sessao = travar(&self.sessao_saida);
        let mut saida = travar(&self.saida);
        saida.definir_escolhas(fonte.clone(), fones.clone());
        saida.iniciar(fonte.as_deref(), fones.as_deref(), sessao.preset(), sem_eq)?;
        let status = saida.status();
        drop(saida);
        drop(sessao);
        self.lembrar_saida_ativa(true);
        Ok(status)
    }

    /// Religa o mixer ao abrir o app, se ele estava ligado na última sessão.
    pub fn subir_saida(&self) {
        self.sincronizar_escolhas_saida();
        let ativo = travar(&self.configuracao).saida_fones.ativo;
        if !ativo {
            return;
        }
        if let Err(erro) = self.iniciar_saida() {
            warn!(mensagem = %erro.mensagem, "saida.inicio.falhou");
        }
    }

    fn sincronizar_escolhas_saida(&self) {
        let (fonte, fones) = {
            let configuracao = travar(&self.configuracao);
            (
                configuracao.saida_fones.dispositivo_fonte.clone(),
                configuracao.saida_fones.dispositivo_fones.clone(),
            )
        };
        travar(&self.saida).definir_escolhas(fonte, fones);
    }

    /// Desliga o mixer dos fones e lembra que ficou desligado.
    pub fn parar_saida(&self) -> StatusSaida {
        let mut saida = travar(&self.saida);
        saida.parar();
        let status = saida.status();
        drop(saida);
        self.lembrar_saida_ativa(false);
        status
    }

    /// Retrato atual do mixer dos fones.
    pub fn status_saida(&self) -> StatusSaida {
        travar(&self.saida).status()
    }

    /// Guarda a fonte do som do sistema e reabre o mixer se ele estava ligado.
    ///
    /// # Erros
    ///
    /// Falha se a configuração não puder ser salva ou o mixer não reabrir.
    pub fn escolher_fonte_som(&self, id: String) -> Result<StatusSaida, ErroComando> {
        self.alterar_configuracao(|c| c.saida_fones.dispositivo_fonte = Some(id))?;
        self.sincronizar_escolhas_saida();
        self.reabrir_saida_se_ligada()
    }

    /// Guarda os fones e reabre o mixer se ele estava ligado.
    ///
    /// # Erros
    ///
    /// Falha se a configuração não puder ser salva ou o mixer não reabrir.
    pub fn escolher_fones(&self, id: String) -> Result<StatusSaida, ErroComando> {
        self.alterar_configuracao(|c| c.saida_fones.dispositivo_fones = Some(id))?;
        self.sincronizar_escolhas_saida();
        self.reabrir_saida_se_ligada()
    }

    fn reabrir_saida_se_ligada(&self) -> Result<StatusSaida, ErroComando> {
        if travar(&self.configuracao).saida_fones.ativo {
            return self.iniciar_saida();
        }
        Ok(self.status_saida())
    }

    /// Substitui todos os efeitos do perfil vigente e já entrega ao áudio.
    pub fn ajustar_saida(&self, efeitos: EfeitosSaida) -> PresetSaidaAtual {
        let mut sessao = travar(&self.sessao_saida);
        let preset = sessao.ajustar(efeitos, Instant::now());
        travar(&self.saida).aplicar_preset(preset);
        sessao.atual()
    }

    /// Contorna ou reativa todos os efeitos dos fones.
    pub fn definir_bypass_saida(&self, bypass: bool) -> PresetSaidaAtual {
        let mut sessao = travar(&self.sessao_saida);
        let preset = sessao.definir_bypass(bypass, Instant::now());
        travar(&self.saida).aplicar_preset(preset);
        sessao.atual()
    }

    /// Troca o perfil vigente e lembra a escolha.
    ///
    /// # Erros
    ///
    /// Falha se o perfil não existir ou o anterior não puder ser salvo.
    pub fn trocar_preset_saida(&self, id: &PresetId) -> Result<PresetSaidaAtual, ErroComando> {
        let atual = {
            let mut sessao = travar(&self.sessao_saida);
            let preset = sessao.trocar(id)?;
            travar(&self.saida).aplicar_preset(preset);
            sessao.atual()
        };
        self.lembrar_preset_saida(&atual.preset.id);
        Ok(atual)
    }

    /// Salva agora o perfil vigente.
    ///
    /// # Erros
    ///
    /// Falha se a escrita em disco falhar.
    pub fn salvar_preset_saida(&self) -> Result<PresetSaidaAtual, ErroComando> {
        let atual = {
            let mut sessao = travar(&self.sessao_saida);
            sessao.salvar_pendente()?;
            sessao.atual()
        };
        self.lembrar_preset_saida(&atual.preset.id);
        Ok(atual)
    }

    /// Salva o perfil vigente com outro nome.
    ///
    /// # Erros
    ///
    /// Falha se o nome for inválido ou a escrita falhar.
    pub fn salvar_preset_saida_como(&self, nome: &str) -> Result<PresetSaidaAtual, ErroComando> {
        let atual = {
            let mut sessao = travar(&self.sessao_saida);
            sessao.salvar_como(nome)?;
            sessao.atual()
        };
        self.lembrar_preset_saida(&atual.preset.id);
        Ok(atual)
    }

    /// Renomeia um perfil do usuário.
    ///
    /// # Erros
    ///
    /// Falha se o perfil for de fábrica, não existir ou o nome for inválido.
    pub fn renomear_preset_saida(
        &self,
        id: &PresetId,
        nome: &str,
    ) -> Result<PresetSaidaAtual, ErroComando> {
        let mut sessao = travar(&self.sessao_saida);
        sessao.renomear(id, nome)?;
        Ok(sessao.atual())
    }

    /// Duplica um perfil, de fábrica ou do usuário.
    ///
    /// # Erros
    ///
    /// Falha se o perfil não existir ou a cópia não puder ser gravada.
    pub fn duplicar_preset_saida(&self, id: &PresetId) -> Result<ResumoPreset, ErroComando> {
        let copia = travar(&self.sessao_saida).duplicar(id)?;
        Ok(resumo(copia))
    }

    /// Apaga um perfil do usuário; se era o vigente, volta ao padrão.
    ///
    /// # Erros
    ///
    /// Falha se o perfil for de fábrica ou não puder ser removido.
    pub fn apagar_preset_saida(&self, id: &PresetId) -> Result<PresetSaidaAtual, ErroComando> {
        let atual = {
            let mut sessao = travar(&self.sessao_saida);
            if sessao.apagar(id)? {
                travar(&self.saida).aplicar_preset(sessao.preset());
            }
            sessao.atual()
        };
        self.lembrar_preset_saida(&atual.preset.id);
        Ok(atual)
    }

    /// Importa um perfil de um arquivo.
    ///
    /// # Erros
    ///
    /// Falha se o arquivo for ilegível ou inválido.
    pub fn importar_preset_saida(&self, caminho: &Path) -> Result<ResumoPreset, ErroComando> {
        Ok(resumo(travar(&self.sessao_saida).importar(caminho)?))
    }

    /// Guarda o perfil vigente na configuração do app.
    pub fn lembrar_preset_saida(&self, id: &PresetId) {
        let resultado =
            self.alterar_configuracao(|c| c.saida_fones.preset_ativo = Some(id.clone()));
        if let Err(erro) = resultado {
            warn!(mensagem = %erro.mensagem, "saida.preset_ativo.nao_salvo");
        }
    }

    fn lembrar_saida_ativa(&self, ativo: bool) {
        if let Err(erro) = self.alterar_configuracao(|c| c.saida_fones.ativo = ativo) {
            warn!(mensagem = %erro.mensagem, "saida.ativo.nao_salvo");
        }
    }

    /// Aplicativos tocando agora, com o interruptor do equalizador.
    #[must_use]
    pub fn listar_aplicativos_saida(&self) -> Vec<AplicativoSaida> {
        listar_aplicativos_para_tela(
            &travar(&self.configuracao)
                .saida_fones
                .aplicativos_sem_equalizador,
        )
    }

    /// Liga ou desliga o equalizador para um aplicativo e reaplica o roteamento.
    ///
    /// # Erros
    ///
    /// Falha se a configuração não puder ser salva.
    pub fn definir_equalizador_aplicativo(
        &self,
        chave: &str,
        equalizador: bool,
    ) -> Result<Vec<AplicativoSaida>, ErroComando> {
        let chave = chave.trim().to_lowercase();
        if chave.is_empty() {
            return Err(ErroComando::interno("Aplicativo inválido."));
        }
        self.alterar_configuracao(|c| {
            let lista = &mut c.saida_fones.aplicativos_sem_equalizador;
            if equalizador {
                lista.retain(|item| !item.eq_ignore_ascii_case(&chave));
            } else if !lista.iter().any(|item| item.eq_ignore_ascii_case(&chave)) {
                lista.push(chave.clone());
            }
        })?;
        let sem_eq = travar(&self.configuracao)
            .saida_fones
            .aplicativos_sem_equalizador
            .clone();
        travar(&self.saida).definir_aplicativos_sem_equalizador(sem_eq.clone());
        Ok(listar_aplicativos_para_tela(&sem_eq))
    }

    /// Recoloca os fluxos novos no destino certo enquanto o equalizador está ligado.
    pub fn reaplicar_roteamento_saida(&self) {
        let retrato = travar(&self.saida).retrato_roteamento();
        if let Some((id, nome, sem_eq)) = retrato {
            dispositivos::aplicar_roteamento_aplicativos(&id, &nome, &sem_eq);
        }
    }
}
