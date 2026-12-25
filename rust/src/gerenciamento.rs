use crate::chamado::{Chamado, Status, Prioridade, Categoria};
use crate::fila::Fila;
use crate::hash::TabelaHash;
use crate::heap::HeapPrioridade;
use crate::pilha::{Pilha, Alteracao};

pub struct Sistema {
    fila_triagem: Fila,
    heap_prioridade: HeapPrioridade,
    registros: TabelaHash,
    pilha_alteracoes: Pilha,
    proximo_id: u64,
}

impl Sistema {
    pub fn novo() -> Self {
        Self {
            fila_triagem: Fila::nova(),
            heap_prioridade: HeapPrioridade::novo(),
            registros: TabelaHash::nova(),
            pilha_alteracoes: Pilha::nova(),
            proximo_id: 1,
        }
    }

    pub fn cadastrar(&mut self, solicitante: &str, titulo: &str, descricao: &str) -> Option<u64> {
        // Os limites em bytes correspondem aos buffers fixos da versão C,
        // evitando truncamento e mantendo as duas implementações equivalentes.
        if solicitante.trim_matches(|c: char| c.is_ascii_whitespace()).is_empty() || titulo.trim_matches(|c: char| c.is_ascii_whitespace()).is_empty() || descricao.trim_matches(|c: char| c.is_ascii_whitespace()).is_empty()
            || solicitante.len() >= 96 || titulo.len() >= 128 || descricao.len() >= 512 {
            return None;
        }
        let id = self.proximo_id;
        let proximo = id.checked_add(1)?;
        let mut chamado = Chamado::novo(id, id, solicitante, titulo, descricao);
        chamado.historico.adicionar("Chamado cadastrado.");
        self.registros.inserir(chamado).ok()?;
        self.fila_triagem.enfileirar(id);
        self.proximo_id = proximo;
        Some(id)
    }

    pub fn triar_proximo(&mut self, categoria: Categoria, prioridade: Prioridade) -> Option<u64> {
        // Primeiro valida a frente da fila. Não remova o ID antes de confirmar
        // que o registro existe, está no estado correto e entrou no heap.
        let id = self.fila_triagem.frente()?;
        let chamado = self.registros.buscar(id)?;
        if chamado.status != Status::AguardandoTriagem {
            return None;
        }

        {
            let chamado = self.registros.buscar_mut(id)?;
            chamado.status = Status::Pendente;
            chamado.categoria = categoria;
            chamado.prioridade = prioridade;
        }

        if !self.heap_prioridade.inserir(id, &self.registros) {
            let chamado = self.registros.buscar_mut(id)?;
            chamado.status = Status::AguardandoTriagem;
            chamado.categoria = Categoria::Outros;
            chamado.prioridade = Prioridade::Baixa;
            return None;
        }

        let chamado = self.registros.buscar_mut(id)?;
        chamado.historico.adicionar(format!(
            "Triagem concluída: categoria {}, prioridade {}.",
            chamado.categoria_nome(), chamado.prioridade_nome()
        ));
        let _ = self.fila_triagem.desenfileirar();
        Some(id)
    }

    pub fn iniciar_atendimento(&mut self) -> Option<u64> {
        // Valida o registro antes de retirar a entrada do heap.
        let id = self.heap_prioridade.maximo()?;
        if self.registros.buscar(id)?.status != Status::Pendente {
            return None;
        }
        self.heap_prioridade.extrair_maximo()?;
        let chamado = self.registros.buscar_mut(id)?;
        chamado.status = Status::EmAtendimento;
        chamado.historico.adicionar("Atendimento iniciado.");
        Some(id)
    }

    pub fn concluir(&mut self, id: u64) -> bool {
        let Some(chamado) = self.registros.buscar_mut(id) else { return false; };
        if chamado.status != Status::EmAtendimento { return false; }
        chamado.status = Status::Concluido;
        chamado.historico.adicionar("Chamado concluído.");
        true
    }

    pub fn alterar_categoria(&mut self, id: u64, nova: Categoria) -> bool {
        let Some(chamado) = self.registros.buscar_mut(id) else { return false; };
        if chamado.status != Status::Pendente || chamado.categoria == nova { return false; }
        let anterior = chamado.categoria;
        chamado.categoria = nova;
        chamado.historico.adicionar(format!("Categoria alterada de {} para {}.", nome_categoria(anterior), nome_categoria(nova)));
        self.pilha_alteracoes.empilhar(Alteracao::Categoria { id, anterior, nova });
        true
    }

    pub fn alterar_prioridade(&mut self, id: u64, nova: Prioridade) -> bool {
        let Some(chamado) = self.registros.buscar_mut(id) else { return false; };
        if chamado.status != Status::Pendente || chamado.prioridade == nova { return false; }
        let anterior = chamado.prioridade;
        chamado.prioridade = nova;
        chamado.historico.adicionar(format!("Prioridade alterada de {} para {}.", nome_prioridade(anterior), nome_prioridade(nova)));
        self.pilha_alteracoes.empilhar(Alteracao::Prioridade { id, anterior, nova });
        self.heap_prioridade.reconstruir(&self.registros);
        true
    }

    pub fn desfazer(&mut self) -> bool {
        // Alterações de chamados que já saíram do estado Pendente deixam de
        // ser reversíveis. Descarte-as para que não bloqueiem ações anteriores.
        while let Some(acao) = self.pilha_alteracoes.topo().cloned() {
            let reversivel = match &acao {
                Alteracao::Categoria { id, nova, .. } =>
                    self.registros.buscar(*id).is_some_and(|c| c.status == Status::Pendente && c.categoria == *nova),
                Alteracao::Prioridade { id, nova, .. } =>
                    self.registros.buscar(*id).is_some_and(|c| c.status == Status::Pendente && c.prioridade == *nova),
            };

            let _ = self.pilha_alteracoes.desempilhar();
            if !reversivel {
                continue;
            }

            match acao {
                Alteracao::Categoria { id, anterior, .. } => {
                    let Some(c) = self.registros.buscar_mut(id) else { continue; };
                    c.categoria = anterior;
                    c.historico.adicionar(format!("Desfeito: categoria restaurada para {}.", nome_categoria(anterior)));
                }
                Alteracao::Prioridade { id, anterior, .. } => {
                    let Some(c) = self.registros.buscar_mut(id) else { continue; };
                    c.prioridade = anterior;
                    c.historico.adicionar(format!("Desfeito: prioridade restaurada para {}.", nome_prioridade(anterior)));
                    self.heap_prioridade.reconstruir(&self.registros);
                }
            }
            return true;
        }
        false
    }

    pub fn buscar(&self, id: u64) -> Option<&Chamado> { self.registros.buscar(id) }
    pub fn listar_todos(&self) -> Vec<&Chamado> {
        let mut chamados: Vec<&Chamado> = self.registros.iter().collect();
        chamados.sort_by_key(|c| c.id);
        chamados
    }
    pub fn listar_por_status(&self, status: Status) -> Vec<&Chamado> {
        self.listar_todos().into_iter().filter(|c| c.status == status).collect()
    }
    pub fn listar_pendentes_por_prioridade(&self) -> Vec<&Chamado> {
        let mut chamados = self.listar_por_status(Status::Pendente);
        chamados.sort_by(|a, b| b.prioridade.cmp(&a.prioridade).then_with(|| a.ordem_chegada.cmp(&b.ordem_chegada)));
        chamados
    }
}

fn nome_categoria(c: Categoria) -> &'static str {
    match c { Categoria::Hardware => "Hardware", Categoria::Software => "Software", Categoria::Rede => "Rede", Categoria::Acesso => "Acesso", Categoria::Outros => "Outros" }
}
fn nome_prioridade(p: Prioridade) -> &'static str {
    match p { Prioridade::Baixa => "Baixa", Prioridade::Media => "Média", Prioridade::Alta => "Alta", Prioridade::Critica => "Crítica" }
}
