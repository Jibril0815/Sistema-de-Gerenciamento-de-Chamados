use sistema_chamados_rust::chamado::{Categoria, Prioridade, Status, Chamado};
use sistema_chamados_rust::gerenciamento::Sistema;
use sistema_chamados_rust::fila::Fila;
use sistema_chamados_rust::hash::TabelaHash;

#[test]
fn fila_respeita_fifo_e_vazio() {
    let mut fila = Fila::nova();
    assert_eq!(fila.desenfileirar(), None);
    fila.enfileirar(10);
    fila.enfileirar(20);
    assert_eq!(fila.frente(), Some(10));
    assert_eq!(fila.desenfileirar(), Some(10));
    assert_eq!(fila.desenfileirar(), Some(20));
    assert!(fila.vazia());
}

#[test]
fn tabela_hash_insere_busca_colisao_e_remove() {
    let mut hash = TabelaHash::nova();
    for id in 1..=200 {
        assert!(hash.inserir(Chamado::novo(id, id, "A", "T", "D")).is_ok());
    }
    assert_eq!(hash.tamanho(), 200);
    assert!(hash.buscar(37).is_some());
    assert!(hash.inserir(Chamado::novo(37, 37, "B", "T", "D")).is_err());
    assert!(hash.remover(37).is_some());
    assert!(hash.buscar(37).is_none());
    assert_eq!(hash.tamanho(), 199);
}

#[test]
fn fluxo_completo_e_ordenacao_de_prioridade() {
    let mut s = Sistema::novo();
    let a = s.cadastrar("Ana", "A", "D").unwrap();
    let b = s.cadastrar("Bia", "B", "D").unwrap();
    assert_eq!(s.triar_proximo(Categoria::Rede, Prioridade::Baixa), Some(a));
    assert_eq!(s.triar_proximo(Categoria::Hardware, Prioridade::Critica), Some(b));
    assert_eq!(s.listar_pendentes_por_prioridade()[0].id, b);
    assert_eq!(s.iniciar_atendimento(), Some(b));
    assert_eq!(s.buscar(b).unwrap().status, Status::EmAtendimento);
    assert!(s.concluir(b));
    assert_eq!(s.buscar(b).unwrap().status, Status::Concluido);
    assert_eq!(s.buscar(a).unwrap().status, Status::Pendente);
}

#[test]
fn prioridade_alterada_reorganiza_heap_e_desfazer_restaura() {
    let mut s = Sistema::novo();
    let a = s.cadastrar("Ana", "A", "D").unwrap();
    let b = s.cadastrar("Bia", "B", "D").unwrap();
    assert_eq!(s.triar_proximo(Categoria::Rede, Prioridade::Baixa), Some(a));
    assert_eq!(s.triar_proximo(Categoria::Rede, Prioridade::Alta), Some(b));
    assert!(s.alterar_prioridade(a, Prioridade::Critica));
    assert_eq!(s.iniciar_atendimento(), Some(a));
    assert_eq!(s.buscar(b).unwrap().status, Status::Pendente);

    let mut s2 = Sistema::novo();
    let id = s2.cadastrar("Caio", "C", "D").unwrap();
    assert_eq!(s2.triar_proximo(Categoria::Rede, Prioridade::Baixa), Some(id));
    assert!(s2.alterar_prioridade(id, Prioridade::Critica));
    assert!(s2.desfazer());
    assert_eq!(s2.buscar(id).unwrap().prioridade, Prioridade::Baixa);
    assert!(s2.buscar(id).unwrap().historico.tamanho() >= 4);
}

#[test]
fn desfazer_descarta_acao_obsoleta_sem_bloquear_anteriores() {
    let mut s = Sistema::novo();
    let id_a = s.cadastrar("Ana", "A", "D").unwrap();
    let id_b = s.cadastrar("Bia", "B", "D").unwrap();
    assert_eq!(s.triar_proximo(Categoria::Rede, Prioridade::Baixa), Some(id_a));
    assert_eq!(s.triar_proximo(Categoria::Software, Prioridade::Media), Some(id_b));

    assert!(s.alterar_categoria(id_a, Categoria::Hardware));
    assert!(s.alterar_categoria(id_b, Categoria::Acesso));
    // A ação mais recente fica obsoleta quando B começa o atendimento.
    assert_eq!(s.iniciar_atendimento(), Some(id_b));
    // O primeiro desfazer descarta a ação obsoleta de B e reverte a de A.
    assert!(s.desfazer());
    assert_eq!(s.buscar(id_a).unwrap().categoria, Categoria::Rede);
    assert_eq!(s.buscar(id_b).unwrap().categoria, Categoria::Acesso);
    assert!(!s.desfazer());
}

#[test]
fn empate_de_prioridade_respeita_ordem_de_chegada() {
    let mut s = Sistema::novo();
    let primeiro = s.cadastrar("A", "1", "D").unwrap();
    let segundo = s.cadastrar("B", "2", "D").unwrap();
    assert_eq!(s.triar_proximo(Categoria::Rede, Prioridade::Alta), Some(primeiro));
    assert_eq!(s.triar_proximo(Categoria::Rede, Prioridade::Alta), Some(segundo));
    assert_eq!(s.iniciar_atendimento(), Some(primeiro));
    assert_eq!(s.iniciar_atendimento(), Some(segundo));
}

#[test]
fn nao_permite_transicoes_invalidas_ou_dados_vazios() {
    let mut s = Sistema::novo();
    assert!(s.cadastrar(" ", "Título", "Descrição").is_none());
    assert!(s.cadastrar(&"X".repeat(96), "Título", "Descrição").is_none());
    let id = s.cadastrar("Ana", "A", "D").unwrap();
    assert!(!s.concluir(id));
    assert!(!s.alterar_categoria(id, Categoria::Software));
    assert_eq!(s.iniciar_atendimento(), None);
}


#[test]
fn colisao_hash_deterministica_e_remocao_preserva_vizinho() {
    let mut hash = TabelaHash::nova();
    assert!(hash.inserir(Chamado::novo(1, 1, "A", "A", "D")).is_ok());
    assert!(hash.inserir(Chamado::novo(17, 17, "B", "B", "D")).is_ok());
    assert!(hash.remover(17).is_some());
    assert!(hash.buscar(1).is_some());
    assert!(hash.buscar(17).is_none());
    assert_eq!(hash.tamanho(), 1);
}

#[test]
fn desfazer_varias_alteracoes_respeita_lifo_e_historico() {
    let mut s = Sistema::novo();
    let id = s.cadastrar("  Ana  ", "Título", "Descrição").unwrap();
    assert_eq!(s.buscar(id).unwrap().solicitante, "  Ana  ");
    assert_eq!(s.triar_proximo(Categoria::Rede, Prioridade::Baixa), Some(id));
    assert!(s.alterar_categoria(id, Categoria::Hardware));
    assert!(s.alterar_prioridade(id, Prioridade::Alta));
    assert!(s.desfazer());
    assert_eq!(s.buscar(id).unwrap().prioridade, Prioridade::Baixa);
    assert!(s.desfazer());
    assert_eq!(s.buscar(id).unwrap().categoria, Categoria::Rede);
    assert!(!s.desfazer());
    assert!(s.buscar(999_999).is_none());
    assert!(s.buscar(id).unwrap().historico.tamanho() >= 6);
}

#[test]
fn cadastro_e_consulta_de_dez_mil_registros() {
    let mut s = Sistema::novo();
    for i in 0..10_000 {
        let nome = format!("Solicitante-{i}");
        let titulo = format!("Chamado-{i}");
        assert!(s.cadastrar(&nome, &titulo, "Teste de volume").is_some());
    }
    assert_eq!(s.listar_todos().len(), 10_000);
    for id in 1..=10_000 { assert!(s.buscar(id).is_some()); }
    assert!(s.buscar(10_001).is_none());
}
