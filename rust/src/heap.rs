use crate::chamado::{comparar_atendimento, Prioridade};
use crate::hash::TabelaHash;

#[derive(Clone, Copy)]
struct Entrada { id: u64, prioridade: Prioridade, ordem: u64 }

/// Max-heap binário manual. Cada entrada contém ID e chave de ordenação, nunca um Chamado duplicado.
pub struct HeapPrioridade { dados: Vec<Entrada> }

impl HeapPrioridade {
    pub fn novo() -> Self { Self { dados: Vec::new() } }
    pub fn tamanho(&self) -> usize { self.dados.len() }
    pub fn vazio(&self) -> bool { self.dados.is_empty() }
    fn maior(a: Entrada, b: Entrada) -> bool {
        comparar_atendimento((&a.prioridade, a.ordem), (&b.prioridade, b.ordem)).is_gt()
    }
    pub fn inserir(&mut self, id: u64, tabela: &TabelaHash) -> bool {
        let Some(c) = tabela.buscar(id) else { return false; };
        self.dados.push(Entrada { id, prioridade: c.prioridade, ordem: c.ordem_chegada });
        self.subir(self.dados.len() - 1);
        true
    }
    pub fn maximo(&self) -> Option<u64> { self.dados.first().map(|e| e.id) }
    pub fn extrair_maximo(&mut self) -> Option<u64> {
        let ultimo = self.dados.pop()?;
        if self.dados.is_empty() { return Some(ultimo.id); }
        let raiz = std::mem::replace(&mut self.dados[0], ultimo);
        self.descer(0);
        Some(raiz.id)
    }
    pub fn reconstruir(&mut self, tabela: &TabelaHash) {
        self.dados.retain_mut(|e| {
            if let Some(c) = tabela.buscar(e.id) {
                e.prioridade = c.prioridade; e.ordem = c.ordem_chegada; true
            } else { false }
        });
        if self.dados.len() > 1 {
            for i in (0..self.dados.len() / 2).rev() { self.descer(i); }
        }
    }
    fn subir(&mut self, mut i: usize) {
        while i > 0 {
            let pai = (i - 1) / 2;
            if !Self::maior(self.dados[i], self.dados[pai]) { break; }
            self.dados.swap(i, pai); i = pai;
        }
    }
    fn descer(&mut self, mut i: usize) {
        loop {
            let esq = i * 2 + 1; let dir = esq + 1;
            let mut maior = i;
            if esq < self.dados.len() && Self::maior(self.dados[esq], self.dados[maior]) { maior = esq; }
            if dir < self.dados.len() && Self::maior(self.dados[dir], self.dados[maior]) { maior = dir; }
            if maior == i { break; }
            self.dados.swap(i, maior); i = maior;
        }
    }
}
