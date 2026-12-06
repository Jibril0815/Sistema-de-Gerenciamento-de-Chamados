#[derive(Debug, Clone)]
struct NoEvento {
    descricao: String,
    proximo: Option<usize>,
}

/// Lista simplesmente encadeada implementada por índices de arena.
/// Mantém início e fim, permitindo acrescentar eventos em O(1), sem ponteiros inseguros.
#[derive(Debug, Clone, Default)]
pub struct Historico {
    nos: Vec<NoEvento>,
    inicio: Option<usize>,
    fim: Option<usize>,
}

impl Historico {
    pub fn novo() -> Self { Self::default() }

    pub fn adicionar(&mut self, descricao: impl Into<String>) {
        let indice = self.nos.len();
        self.nos.push(NoEvento { descricao: descricao.into(), proximo: None });
        match self.fim {
            Some(ultimo) => self.nos[ultimo].proximo = Some(indice),
            None => self.inicio = Some(indice),
        }
        self.fim = Some(indice);
    }

    pub fn tamanho(&self) -> usize { self.nos.len() }
    pub fn vazio(&self) -> bool { self.nos.is_empty() }
    pub fn iter(&self) -> Iter<'_> { Iter { historico: self, proximo: self.inicio } }
}

pub struct Iter<'a> { historico: &'a Historico, proximo: Option<usize> }
impl<'a> Iterator for Iter<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<Self::Item> {
        let indice = self.proximo?;
        let no = &self.historico.nos[indice];
        self.proximo = no.proximo;
        Some(&no.descricao)
    }
}
