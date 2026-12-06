use crate::chamado::Chamado;

struct No {
    chave: u64,
    valor: Chamado,
    proximo: Option<Box<No>>,
}

/// Tabela hash própria com encadeamento separado. Guarda o registro completo.
pub struct TabelaHash {
    baldes: Vec<Option<Box<No>>>,
    tamanho: usize,
}

impl TabelaHash {
    pub fn nova() -> Self {
        Self { baldes: (0..16).map(|_| None).collect(), tamanho: 0 }
    }
    fn indice(&self, chave: u64) -> usize {
        let misturada = chave.wrapping_mul(0x9E3779B185EBCA87);
        (misturada as usize) % self.baldes.len()
    }
    pub fn tamanho(&self) -> usize { self.tamanho }
    pub fn vazia(&self) -> bool { self.tamanho == 0 }
    pub fn inserir(&mut self, chamado: Chamado) -> Result<(), Chamado> {
        if self.buscar(chamado.id).is_some() { return Err(chamado); }
        if (self.tamanho + 1) * 4 > self.baldes.len() * 3 { self.redimensionar(); }
        let chave = chamado.id;
        let i = self.indice(chave);
        let novo = Box::new(No { chave, valor: chamado, proximo: self.baldes[i].take() });
        self.baldes[i] = Some(novo);
        self.tamanho += 1;
        Ok(())
    }
    pub fn buscar(&self, chave: u64) -> Option<&Chamado> {
        let mut atual = self.baldes[self.indice(chave)].as_deref();
        while let Some(no) = atual {
            if no.chave == chave { return Some(&no.valor); }
            atual = no.proximo.as_deref();
        }
        None
    }
    pub fn buscar_mut(&mut self, chave: u64) -> Option<&mut Chamado> {
        let i = self.indice(chave);
        let mut atual = self.baldes[i].as_deref_mut();
        while let Some(no) = atual {
            if no.chave == chave { return Some(&mut no.valor); }
            atual = no.proximo.as_deref_mut();
        }
        None
    }
    pub fn existe(&self, chave: u64) -> bool { self.buscar(chave).is_some() }
    pub fn remover(&mut self, chave: u64) -> Option<Chamado> {
        fn remover_no(link: &mut Option<Box<No>>, chave: u64) -> Option<Chamado> {
            let corresponde = link.as_ref().map(|n| n.chave == chave).unwrap_or(false);
            if corresponde {
                let mut removido = link.take().expect("nó existente");
                *link = removido.proximo.take();
                return Some(removido.valor);
            }
            let proximo = &mut link.as_mut()?.proximo;
            remover_no(proximo, chave)
        }
        let i = self.indice(chave);
        let removido = remover_no(&mut self.baldes[i], chave);
        if removido.is_some() { self.tamanho -= 1; }
        removido
    }
    pub fn iter(&self) -> Iter<'_> { Iter { tabela: self, balde: 0, atual: None } }
    fn redimensionar(&mut self) {
        let nova_capacidade = self.baldes.len() * 2;
        let antigos = std::mem::replace(&mut self.baldes, (0..nova_capacidade).map(|_| None).collect());
        self.tamanho = 0;
        for balde in antigos {
            let mut atual = balde;
            while let Some(mut no) = atual {
                atual = no.proximo.take();
                let i = self.indice(no.chave);
                no.proximo = self.baldes[i].take();
                self.baldes[i] = Some(no);
                self.tamanho += 1;
            }
        }
    }
}

pub struct Iter<'a> { tabela: &'a TabelaHash, balde: usize, atual: Option<&'a No> }
impl<'a> Iterator for Iter<'a> {
    type Item = &'a Chamado;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(no) = self.atual {
                self.atual = no.proximo.as_deref();
                return Some(&no.valor);
            }
            if self.balde >= self.tabela.baldes.len() { return None; }
            self.atual = self.tabela.baldes[self.balde].as_deref();
            self.balde += 1;
        }
    }
}
