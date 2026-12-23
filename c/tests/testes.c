#include <assert.h>
#include <stdio.h>
#include <string.h>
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

static void testar_validacoes(void) {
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
    puts("Todos os testes C passaram.");
    return 0;
}
