# Casos de teste do sistema

Este documento define os cenários funcionais para as duas implementações. Os testes de lógica ficam em `c/tests/testes.c` e `rust/tests/testes.rs`; os testes da CLI ficam em `tests/testes_interface.py`.

## Regras de execução

- Repetir os mesmos dados e cenários em C e Rust.
- Reinicializar o sistema entre cenários independentes.
- Registrar sistema operacional, compilador, versão e commit testado.
- Não usar execuções instrumentadas por sanitizadores como medições de desempenho.
- Executar todos os testes funcionais antes dos benchmarks.
- Os benchmarks devem ter no mínimo dez repetições por operação e tamanho.

## Casos funcionais

| ID | Cenário | Resultado esperado | Cobertura automatizada |
|---|---|---|---|
| CT01 | Cadastro válido | ID único, status inicial e evento inicial. | C e Rust |
| CT02 | Cadastro inválido/vazio | Recusa sem registro parcial. | C e Rust |
| CT03 | Ordem da triagem | FIFO na fila de triagem. | C e Rust |
| CT04 | Prioridade | Crítica antes de alta, média e baixa. | C e Rust |
| CT05 | Desempate | FIFO entre prioridades iguais. | C e Rust |
| CT06 | Transições | Recusa transições inválidas e permite fluxo válido. | C e Rust |
| CT07 | Consulta | IDs existentes e inexistentes. | C e Rust |
| CT08 | Histórico | Eventos na ordem das transições. | C e Rust |
| CT09 | Alteração administrativa | Categoria/prioridade alteradas e registradas. | C e Rust |
| CT10 | Restrição de alteração | Só chamados pendentes podem ser alterados. | C e Rust |
| CT11 | Desfazer | Restaura a última alteração administrativa. | C e Rust |
| CT12 | Ação obsoleta | Descarta ação irreversível sem bloquear a pilha. | C e Rust |
| CT13 | Entrada inválida | Rejeita número negativo com espaços, texto em campo numérico e linha excessiva. | Integração CLI C/Rust; validação de domínio unitária |
| CT14 | EOF no submenu | Encerra sem loop infinito. | Integração CLI C/Rust |
| CT15 | Grande volume | Cadastro e busca de 10.000 registros. | C e Rust |
| CT16 | Liberação de memória | Sem erros nos fluxos sob ASan/UBSan. | C; Rust usa propriedade/Drop |
| CT17 | Colisão e remoção hash | Remove chave em colisão sem afetar vizinha. | C e Rust |
| CT18 | Desfazer LIFO | Reverte prioridade e categoria na ordem inversa. | C e Rust |
| CT19 | Limite de campo | Rejeita texto maior que o limite sem truncar silenciosamente. | C e Rust (domínio); CLI C também rejeita linha longa |

## Execução

- C: `cd c && make test`
- Integração C: `python ../tests/testes_interface.py C` (a partir de `c/`)
- Rust: `cd rust && cargo test --all-targets`
- Integração Rust: `python ../tests/testes_interface.py Rust` (a partir de `rust/`)
- Sanitizadores C: `cd c && make debug`

## Benchmarks

Instale a dependência com `python -m pip install -r benchmarks/requirements.txt` e execute `python benchmarks/scripts/benchmark.py` na raiz após os testes funcionais. O script gera os quatro conjuntos de dados determinísticos, compartilha cada arquivo entre C e Rust e mede cadastro, triagem/heap, busca, atualização de prioridade, início e conclusão. Os CSVs bruto e resumo incluem cada repetição, média, mediana, mínimo e máximo. As medições são de tempo de CPU/relógio por região de operação, com preparação fora da região cronometrada.

O script também amostra o RSS do processo com `psutil` e registra o pico amostrado por linguagem e tamanho em `benchmark_memoria.csv`; picos muito breves podem não ser capturados. Arquivos de resultados devem conter somente medições efetivamente coletadas.
