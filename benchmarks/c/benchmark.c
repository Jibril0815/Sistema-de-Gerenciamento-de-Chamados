#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include "gerenciamento.h"

typedef struct {
    char nome[96];
    char titulo[128];
    char descricao[512];
    unsigned categoria;
    unsigned prioridade;
} Dado;

static double agora_ns(void) {
    struct timespec t;
    if (timespec_get(&t, TIME_UTC) != TIME_UTC) return 0.0;
    return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}

static Dado *ler(const char *caminho, size_t *quantidade) {
    FILE *arquivo = fopen(caminho, "r");
    if (!arquivo) return NULL;

    Dado *dados = NULL;
    size_t tamanho = 0, capacidade = 0;
    char linha[1024];

    while (fgets(linha, sizeof linha, arquivo)) {
        Dado dado;
        if (sscanf(linha, "%95[^;];%127[^;];%511[^;];%u;%u",
                   dado.nome, dado.titulo, dado.descricao,
                   &dado.categoria, &dado.prioridade) != 5) {
            free(dados);
            fclose(arquivo);
            return NULL;
        }

        if (tamanho == capacidade) {
            size_t nova_capacidade = capacidade ? capacidade * 2 : 1024;
            Dado *novo = realloc(dados, nova_capacidade * sizeof *dados);
            if (!novo) {
                free(dados);
                fclose(arquivo);
                return NULL;
            }
            dados = novo;
            capacidade = nova_capacidade;
        }
        dados[tamanho++] = dado;
    }

    fclose(arquivo);
    *quantidade = tamanho;
    return dados;
}

static int preparar(Sistema *s, const Dado *dados, size_t n, bool triar) {
    sistema_inicializar(s);
    for (size_t i = 0; i < n; i++) {
        if (!sistema_cadastrar(s, dados[i].nome, dados[i].titulo, dados[i].descricao))
            return 0;
    }
    if (triar) {
        for (size_t i = 0; i < n; i++) {
            if (!sistema_triar_proximo(s, (Categoria)dados[i].categoria,
                                       (Prioridade)dados[i].prioridade))
                return 0;
        }
    }
    return 1;
}

static void registrar(const char *operacao, double inicio, size_t n, size_t operacoes) {
    printf("%s,%.0f,%zu,%zu\n", operacao, agora_ns() - inicio, n, operacoes);
}

int main(int argc, char **argv) {
    if (argc != 2) {
        fprintf(stderr, "Uso: benchmark <dataset.csv>\n");
        return 2;
    }

    size_t n = 0;
    Dado *dados = ler(argv[1], &n);
    if (!dados || !n) {
        fprintf(stderr, "Dataset inválido ou vazio.\n");
        free(dados);
        return 2;
    }

    puts("operacao,tempo_ns,quantidade,operacoes");
    Sistema sistema;
    sistema_inicializar(&sistema);

    double inicio = agora_ns();
    for (size_t i = 0; i < n; i++) {
        if (!sistema_cadastrar(&sistema, dados[i].nome, dados[i].titulo, dados[i].descricao))
            return 3;
    }
    registrar("cadastro", inicio, n, n);
    sistema_destruir(&sistema);

    if (!preparar(&sistema, dados, n, false)) return 3;
    inicio = agora_ns();
    for (size_t i = 0; i < n; i++) {
        if (!sistema_triar_proximo(&sistema, (Categoria)dados[i].categoria,
                                   (Prioridade)dados[i].prioridade))
            return 3;
    }
    registrar("triagem_heap", inicio, n, n);
    sistema_destruir(&sistema);

    if (!preparar(&sistema, dados, n, false)) return 3;
    inicio = agora_ns();
    for (uint64_t id = 1; id <= n; id++) {
        if (!sistema_buscar(&sistema, id)) return 3;
    }
    registrar("busca_id", inicio, n, n);
    sistema_destruir(&sistema);

    if (!preparar(&sistema, dados, n, true)) return 3;
    size_t amostra = n < 100 ? n : 100;
    inicio = agora_ns();
    for (size_t i = 0; i < amostra; i++) {
        Prioridade nova = (Prioridade)((dados[i].prioridade + 1u) % 4u);
        if (!sistema_alterar_prioridade(&sistema, (uint64_t)i + 1, nova)) return 3;
    }
    registrar("atualizacao_prioridade", inicio, n, amostra);
    sistema_destruir(&sistema);

    if (!preparar(&sistema, dados, n, true)) return 3;
    uint64_t *ids = malloc(n * sizeof *ids);
    if (!ids) return 3;

    inicio = agora_ns();
    for (size_t i = 0; i < n; i++) {
        Chamado *chamado = sistema_iniciar_proximo(&sistema);
        if (!chamado) return 3;
        ids[i] = chamado->id;
    }
    registrar("inicio_atendimento", inicio, n, n);

    inicio = agora_ns();
    for (size_t i = 0; i < n; i++) {
        if (!sistema_concluir(&sistema, ids[i])) return 3;
    }
    registrar("conclusao", inicio, n, n);

    free(ids);
    sistema_destruir(&sistema);
    free(dados);
    return 0;
}
