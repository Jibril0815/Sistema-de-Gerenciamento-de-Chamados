#define _POSIX_C_SOURCE 200809L
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#ifdef _WIN32
#include <windows.h>
#endif
#include "gerenciamento.h"
#include "hash.h"

typedef struct {
    char nome[96];
    char titulo[128];
    char descricao[512];
    unsigned categoria;
    unsigned prioridade;
} Dado;

static uint64_t agora_ns(void) {
#ifdef _WIN32
    LARGE_INTEGER contador, frequencia;
    if (!QueryPerformanceFrequency(&frequencia) || !QueryPerformanceCounter(&contador)) return 0;
    return (uint64_t)((long double)contador.QuadPart * 1000000000.0L / frequencia.QuadPart);
#else
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t) != 0) return 0;
    return (uint64_t)t.tv_sec * UINT64_C(1000000000) + (uint64_t)t.tv_nsec;
#endif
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

static void registrar(const char *operacao, uint64_t inicio, size_t n, size_t operacoes) {
    printf("%s,%" PRIu64 ",%zu,%zu\n", operacao, agora_ns() - inicio, n, operacoes);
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

    uint64_t inicio = agora_ns();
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

    /* Benchmark isolado da tabela hash: alocação fora da região cronometrada. */
    Hash hash;
    hash_inicializar(&hash);
    Chamado **itens = calloc(n, sizeof *itens);
    if (!itens) { free(dados); return 3; }
    for (size_t i = 0; i < n; i++) {
        itens[i] = calloc(1, sizeof *itens[i]);
        if (!itens[i]) { for (size_t j = 0; j < i; j++) free(itens[j]); free(itens); free(dados); return 3; }
        itens[i]->id = (uint64_t)i + 1;
    }
    inicio = agora_ns();
    for (size_t i = 0; i < n; i++) if (!hash_inserir(&hash, itens[i])) return 3;
    registrar("insercao_hash", inicio, n, n);
    inicio = agora_ns();
    for (size_t i = 0; i < n; i++) {
        Chamado *removido = hash_remover(&hash, (uint64_t)i + 1);
        if (!removido) return 3;
        free(removido);
    }
    registrar("remocao_hash", inicio, n, n);
    free(itens);
    hash_destruir(&hash);
    free(dados);
    return 0;
}
