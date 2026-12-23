# Implementação em C

Implementação modular do sistema de gerenciamento de chamados.

## Estruturas

- Fila FIFO encadeada para triagem.
- Heap binário máximo para prioridade e ordem de chegada.
- Tabela hash com encadeamento para busca por ID.
- Lista encadeada para histórico.
- Pilha para desfazer alterações administrativas reversíveis.

## Compilar, executar e testar

Requer compilador C11 e GNU Make:

```sh
cd c
make
./build/chamados
make test
python3 ../tests/testes_interface.py C
make debug
```

O alvo `make debug` compila e executa os testes com AddressSanitizer e UndefinedBehaviorSanitizer. Em Windows, use GCC e Make por MSYS2/MinGW; a CI executa os testes C também em Windows.

## Benchmark

Na raiz do repositório, após os testes funcionais:

```sh
python -m pip install -r benchmarks/requirements.txt
python benchmarks/scripts/benchmark.py
```

O alvo `make bench` compila o executável de benchmark. Os resultados são comparáveis aos da versão Rust porque ambos leem o mesmo arquivo de dataset e cronometram as mesmas operações.

## Organização

- `include/`: interfaces e tipos.
- `src/`: estruturas e regras de negócio.
- `tests/`: testes unitários.
- `Makefile`: compilação, testes, sanitizadores e benchmark.
