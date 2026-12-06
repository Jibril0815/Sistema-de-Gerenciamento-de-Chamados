use crate::chamado::{Categoria, Prioridade};

#[derive(Debug, Clone)]
pub enum Alteracao {
    Categoria { id: u64, anterior: Categoria, nova: Categoria },
    Prioridade { id: u64, anterior: Prioridade, nova: Prioridade },
}

/// Pilha LIFO manual de alterações administrativas reversíveis.
#[derive(Default)]
pub struct Pilha { dados: Vec<Alteracao> }
impl Pilha {
    pub fn nova() -> Self { Self::default() }
    pub fn empilhar(&mut self, acao: Alteracao) { self.dados.push(acao); }
    pub fn desempilhar(&mut self) -> Option<Alteracao> { self.dados.pop() }
    pub fn topo(&self) -> Option<&Alteracao> { self.dados.last() }
    pub fn vazia(&self) -> bool { self.dados.is_empty() }
    pub fn tamanho(&self) -> usize { self.dados.len() }
}
