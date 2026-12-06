/// Fila FIFO manual que armazena somente IDs; os registros ficam na tabela hash.
#[derive(Debug, Default)]
pub struct Fila {
    dados: Vec<u64>,
    inicio: usize,
}

impl Fila {
    pub fn nova() -> Self { Self::default() }
    pub fn enfileirar(&mut self, id: u64) { self.dados.push(id); }
    pub fn desenfileirar(&mut self) -> Option<u64> {
        if self.inicio >= self.dados.len() { return None; }
        let id = self.dados[self.inicio];
        self.inicio += 1;
        // Compactação ocasional evita remover do início a cada operação.
        if self.inicio >= 64 && self.inicio * 2 >= self.dados.len() {
            self.dados.drain(0..self.inicio);
            self.inicio = 0;
        }
        Some(id)
    }
    pub fn frente(&self) -> Option<u64> { self.dados.get(self.inicio).copied() }
    pub fn tamanho(&self) -> usize { self.dados.len().saturating_sub(self.inicio) }
    pub fn vazia(&self) -> bool { self.tamanho() == 0 }
    pub fn ids(&self) -> impl Iterator<Item = u64> + '_ { self.dados[self.inicio..].iter().copied() }
}
