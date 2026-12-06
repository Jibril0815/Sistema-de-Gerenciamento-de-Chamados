use crate::historico::Historico;
use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status { AguardandoTriagem, Pendente, EmAtendimento, Concluido }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Prioridade { Baixa, Media, Alta, Critica }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Categoria { Hardware, Software, Rede, Acesso, Outros }

#[derive(Debug, Clone)]
pub struct Chamado {
    pub id: u64,
    pub ordem_chegada: u64,
    pub solicitante: String,
    pub titulo: String,
    pub descricao: String,
    pub status: Status,
    pub prioridade: Prioridade,
    pub categoria: Categoria,
    pub historico: Historico,
}

impl Chamado {
    pub fn novo(id: u64, ordem_chegada: u64, solicitante: &str, titulo: &str, descricao: &str) -> Self {
        Self {
            id, ordem_chegada,
            solicitante: solicitante.trim().to_owned(),
            titulo: titulo.trim().to_owned(),
            descricao: descricao.trim().to_owned(),
            status: Status::AguardandoTriagem,
            prioridade: Prioridade::Baixa,
            categoria: Categoria::Outros,
            historico: Historico::novo(),
        }
    }

    pub fn status_nome(&self) -> &'static str {
        match self.status {
            Status::AguardandoTriagem => "Aguardando triagem",
            Status::Pendente => "Pendente",
            Status::EmAtendimento => "Em atendimento",
            Status::Concluido => "Concluído",
        }
    }
    pub fn prioridade_nome(&self) -> &'static str {
        match self.prioridade {
            Prioridade::Baixa => "Baixa", Prioridade::Media => "Média",
            Prioridade::Alta => "Alta", Prioridade::Critica => "Crítica",
        }
    }
    pub fn categoria_nome(&self) -> &'static str {
        match self.categoria {
            Categoria::Hardware => "Hardware", Categoria::Software => "Software",
            Categoria::Rede => "Rede", Categoria::Acesso => "Acesso",
            Categoria::Outros => "Outros",
        }
    }
}

pub(crate) fn comparar_atendimento(a: (&Prioridade, u64), b: (&Prioridade, u64)) -> Ordering {
    a.0.cmp(b.0).then_with(|| b.1.cmp(&a.1))
}
