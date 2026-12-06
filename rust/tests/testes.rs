use sistema_chamados_rust::chamado::{Categoria, Prioridade, Status};
use sistema_chamados_rust::gerenciamento::Sistema;
use sistema_chamados_rust::fila::Fila;
use sistema_chamados_rust::hash::TabelaHash;
use sistema_chamados_rust::chamado::Chamado;

#[test]
fn fila_respeita_fifo_e_vazio() {
    let mut fila = Fila::nova();
    assert_eq!(fila.desenfileirar(), None);
    fila.enfileirar(10); fila.enfileirar(20);
    assert_eq!(fila.frente(), Some(10));
    assert_eq!(fila.desenfileirar(), Some(10));
    assert_eq!(fila.desenfileirar(), Some(20));
    assert!(fila.vazia());
}

#[test]
fn tabela_hash_insere_busca_colisao_e_remove() {
    let mut hash = TabelaHash::nova();
    for id in 1..80 {
        assert!(hash.inserir(Chamado::novo(id, id, "A", "T", "D")).is_ok());
    }
    assert_eq!(hash.tamanho(), 79);
    assert!(hash.buscar(37).is_some());
    assert!(hash.inserir(Chamado::novo(37, 37, "B", "T", "D")).is_err());
    assert!(hash.remover(37).is_some());
    assert!(hash.buscar(37).is_none());
}

#[test]
fn fluxo_completo_e_ordenacao_de_prioridade() {
    let mut s = Sistema::novo();
    let a = s.cadastrar("Ana", "A", "D").unwrap();
    let b = s.cadastrar("Bia", "B", "D").unwrap();
    s.triar_proximo(Categoria::Rede, Prioridade::Baixa);
    s.triar_proximo(Categoria::Hardware, Prioridade::Critica);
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
    s.triar_proximo(Categoria::Rede, Prioridade::Baixa);
    s.triar_proximo(Categoria::Rede, Prioridade::Alta);
    assert!(s.alterar_prioridade(a, Prioridade::Critica));
    assert_eq!(s.iniciar_atendimento(), Some(a));
    // A alteração foi aplicada antes do atendimento; o desfazer administrativo
    // é testado isoladamente abaixo, em outro sistema.
    assert_eq!(s.buscar(b).unwrap().status, Status::Pendente);

    let mut s2 = Sistema::novo();
    let id = s2.cadastrar("Caio", "C", "D").unwrap();
    s2.triar_proximo(Categoria::Rede, Prioridade::Baixa);
    assert!(s2.alterar_prioridade(id, Prioridade::Critica));
    assert!(s2.desfazer());
    assert_eq!(s2.buscar(id).unwrap().prioridade, Prioridade::Baixa);
    assert!(s2.buscar(id).unwrap().historico.tamanho() >= 4);
}

#[test]
fn nao_permite_transicoes_invalidas_ou_dados_vazios() {
    let mut s = Sistema::novo();
    assert!(s.cadastrar(" ", "Título", "Descrição").is_none());
    let id = s.cadastrar("Ana", "A", "D").unwrap();
    assert!(!s.concluir(id));
    assert!(!s.alterar_categoria(id, Categoria::Software));
    assert_eq!(s.iniciar_atendimento(), None);
}
