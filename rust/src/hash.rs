use crate::chamado::Chamado;

const CAPACIDADE: usize = 1021;

struct No {
    chave: u64,
    valor: Chamado,
    proximo: Option<Box<No>>,
}

/// Tabela hash com encadeamento separado, equivalente à implementação C:
/// mesma capacidade fixa e mesma função de dispersão por módulo.
pub struct TabelaHash {
    baldes: Vec<Option<Box<No>>>,
    tamanho: usize,
}

impl TabelaHash {
    pub fn nova() -> Self {
        Self { baldes: (0..CAPACIDADE).map(|_| None).collect(), tamanho: 0 }
    }

    fn indice(&self, chave: u64) -> usize {
        (chave % CAPACIDADE as u64) as usize
    }

    pub fn tamanho(&self) -> usize { self.tamanho }
    pub fn vazia(&self) -> bool { self.tamanho == 0 }

    pub fn inserir(&mut self, chamado: Chamado) -> Result<(), Chamado> {
        if self.buscar(chamado.id).is_some() { return Err(chamado); }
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
            if link.as_ref().map(|no| no.chave == chave).unwrap_or(false) {
                let mut removido = link.take().expect("nó existente");
                *link = removido.proximo.take();
                return Some(removido.valor);
            }
            remover_no(&mut link.as_mut()?.proximo, chave)
        }

        let i = self.indice(chave);
        let removido = remover_no(&mut self.baldes[i], chave);
        if removido.is_some() { self.tamanho -= 1; }
        removido
    }

    pub fn iter(&self) -> Iter<'_> { Iter { tabela: self, balde: 0, atual: None } }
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
