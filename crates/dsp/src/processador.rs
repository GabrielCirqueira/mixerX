/// Contrato base para todo efeito na cadeia de áudio em tempo real.
pub trait Processador: Send {
    /// Chamado FORA da thread de áudio para pré-alocar buffers e calcular coeficientes.
    fn preparar(&mut self, taxa_amostragem: f32, tamanho_maximo_bloco: usize);

    /// Chamado NA thread de áudio. Proibido alocar memória, usar locks ou realizar I/O.
    fn processar(&mut self, bloco: &mut [f32]);

    /// Limpa o estado interno (buffers, envelopes e histórico de filtros).
    fn resetar(&mut self);

    /// Latência adicionada por este efeito, em amostras.
    fn latencia(&self) -> usize {
        0
    }
}
