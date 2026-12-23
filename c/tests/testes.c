#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <inttypes.h>
#include "hash.h"
#include "gerenciamento.h"

static void testar_fluxo_e_prioridade(void) {
    Sistema s;
    sistema_inicializar(&s);

    Chamado *a = sistema_cadastrar(&s, "Ana", "Rede", "Sem conexão");
    Chamado *b = sistema_cadastrar(&s, "Bia", "Hardware", "Computador não inicia");
    assert(a && b);
    assert(a->id == 1 && b->id == 2);
    assert(sistema_triar_proximo(&s, CAT_REDE, PRIORIDADE_ALTA));
    assert(sistema_triar_proximo(&s, CAT_HARDWARE, PRIORIDADE_CRITICA));
    assert(sistema_iniciar_proximo(&s) == b);
    assert(b->status == STATUS_ATENDIMENTO);
    assert(sistema_concluir(&s, b->id));
    assert(b->status == STATUS_CONCLUIDO);
    assert(!sistema_concluir(&s, b->id));
    assert(sistema_iniciar_proximo(&s) == a);

    sistema_destruir(&s);
}

static void testar_empate_fifo(void) {
    Sistema s;
    sistema_inicializar(&s);
    Chamado *a = sistema_cadastrar(&s, "A", "1", "D");
    Chamado *b = sistema_cadastrar(&s, "B", "2", "D");
    assert(a && b);
    assert(sistema_triar_proximo(&s, CAT_REDE, PRIORIDADE_ALTA));
    assert(sistema_triar_proximo(&s, CAT_REDE, PRIORIDADE_ALTA));
    assert(sistema_iniciar_proximo(&s) == a);
    assert(sistema_iniciar_proximo(&s) == b);
    sistema_destruir(&s);
}

static void testar_desfazer_ignora_acao_obsoleta(void) {
    Sistema s;
    sistema_inicializar(&s);
    Chamado *a = sistema_cadastrar(&s, "A", "1", "D");
    Chamado *b = sistema_cadastrar(&s, "B", "2", "D");
    assert(a && b);
    assert(sistema_triar_proximo(&s, CAT_REDE, PRIORIDADE_BAIXA));
    assert(sistema_triar_proximo(&s, CAT_SOFTWARE, PRIORIDADE_ALTA));
    assert(sistema_alterar_categoria(&s, a->id, CAT_HARDWARE));
    assert(sistema_alterar_categoria(&s, b->id, CAT_ACESSO));
    assert(sistema_iniciar_proximo(&s) == b);
    assert(sistema_desfazer(&s));
    assert(a->categoria == CAT_REDE);
    assert(b->categoria == CAT_ACESSO);
    assert(!sistema_desfazer(&s));
    sistema_destruir(&s);
}

static void testar_hash_colisao_e_remocao(void) {
    Hash h; hash_inicializar(&h);
    Chamado *a = calloc(1, sizeof *a), *b = calloc(1, sizeof *b);
    assert(a && b);
    a->id = 1; b->id = 1 + HASH_CAPACIDADE;
    assert(hash_inserir(&h, a) && hash_inserir(&h, b));
    assert(hash_buscar(&h, a->id) == a && hash_buscar(&h, b->id) == b);
    assert(hash_remover(&h, b->id) == b);
    assert(hash_buscar(&h, a->id) == a);
    assert(hash_remover(&h, a->id) == a);
    assert(hash_remover(&h, a->id) == NULL && h.tamanho == 0);
    free(a); free(b);
}
static void testar_undo_lifo_historico_e_espacos(void) {
    Sistema s; sistema_inicializar(&s);
    Chamado *c = sistema_cadastrar(&s, "  Ana  ", "Título", "Descrição");
    assert(c && strcmp(c->solicitante, "  Ana  ") == 0);
    assert(sistema_triar_proximo(&s, CAT_REDE, PRIORIDADE_BAIXA));
    assert(sistema_alterar_categoria(&s, c->id, CAT_HARDWARE));
    assert(sistema_alterar_prioridade(&s, c->id, PRIORIDADE_ALTA));
    assert(sistema_desfazer(&s) && c->prioridade == PRIORIDADE_BAIXA);
    assert(sistema_desfazer(&s) && c->categoria == CAT_REDE);
    assert(!sistema_desfazer(&s));
    assert(sistema_buscar(&s, UINT64_C(999999)) == NULL);
    size_t eventos = 0; for (Evento *e=c->historico_inicio; e; e=e->proximo) eventos++;
    assert(eventos >= 6); sistema_destruir(&s);
}
static void testar_dez_mil_registros(void) {
    Sistema s; sistema_inicializar(&s);
    for (uint64_t i=0; i<10000; i++) {
        char nome[32], titulo[32];
        snprintf(nome,sizeof nome,"Solicitante-%" PRIu64,i);
        snprintf(titulo,sizeof titulo,"Chamado-%" PRIu64,i);
        assert(sistema_cadastrar(&s,nome,titulo,"Teste de volume"));
    }
    assert(s.registros.tamanho == 10000);
    for (uint64_t id=1; id<=10000; id++) assert(sistema_buscar(&s,id));
    assert(sistema_buscar(&s,10001) == NULL);
    sistema_destruir(&s);
}
static void testar_validacoes(void) {
    assert(strcmp(status_nome((Status)-1), "Desconhecido") == 0);
    assert(strcmp(prioridade_nome((Prioridade)-1), "Desconhecida") == 0);
    assert(strcmp(categoria_nome((Categoria)-1), "Desconhecida") == 0);
    Sistema s;
    sistema_inicializar(&s);
    assert(!sistema_cadastrar(&s, " ", "Título", "Descrição"));
    char solicitante_longo[97];
    memset(solicitante_longo, 'X', sizeof solicitante_longo - 1);
    solicitante_longo[sizeof solicitante_longo - 1] = '\0';
    assert(!sistema_cadastrar(&s, solicitante_longo, "Título", "Descrição"));
    Chamado *c = sistema_cadastrar(&s, "Ana", "A", "D");
    assert(c);
    assert(!sistema_concluir(&s, c->id));
    assert(!sistema_alterar_categoria(&s, c->id, CAT_SOFTWARE));
    assert(!sistema_triar_proximo(&s, (Categoria) 99, PRIORIDADE_BAIXA));
    sistema_destruir(&s);
}

int main(void) {
    testar_fluxo_e_prioridade();
    testar_empate_fifo();
    testar_desfazer_ignora_acao_obsoleta();
    testar_validacoes();
    testar_hash_colisao_e_remocao();
    testar_undo_lifo_historico_e_espacos();
    testar_dez_mil_registros();
    puts("Todos os testes C passaram.");
    return 0;
}
