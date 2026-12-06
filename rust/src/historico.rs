#[derive(Debug, Clone)]
struct NoEvento {
    descricao: String,
    proximo: Option<Box<NoEvento>>,
}

#[derive(Debug, Clone, Default)]
pub struct Historico {
    inicio: Option<Box<NoEvento>>,
    tamanho: usize,
}

impl Historico {
    pub fn novo() -> Self { Self::default() }

    // Lista simplesmente encadeada própria. A inserção percorre até o último nó.
    pub fn adicionar(&mut self, descricao: impl Into<String>) {
        let novo = Box::new(NoEvento { descricao: descricao.into(), proximo: None });
        let mut atual = &mut self.inicio;
        while let Some(no) = atual { atual = &mut no.proximo; }
        *atual = Some(novo);
        self.tamanho += 1;
    }

    pub fn tamanho(&self) -> usize { self.tamanho }
    pub fn vazio(&self) -> bool { self.tamanho == 0 }

    pub fn iter(&self) -> Iter<'_> { Iter { atual: self.inicio.as_deref() } }
}

pub struct Iter<'a> { atual: Option<&'a NoEvento> }
impl<'a> Iterator for Iter<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<Self::Item> {
        let no = self.atual?;
        self.atual = no.proximo.as_deref();
        Some(&no.descricao)
    }
}
