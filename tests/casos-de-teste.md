# Casos de teste do sistema

Este documento define os cenários funcionais que devem ser executados nas implementações C e Rust. Os testes automatizados ficam em `c/tests/testes.c` e `rust/tests/testes.rs`; os casos abaixo também orientam a validação manual da interface.

## Regras para execução

- Executar os mesmos cenários e dados nas duas linguagens.
- Reinicializar o sistema entre cenários independentes.
- Registrar aprovação/reprovação, linguagem, compilador e versão, sistema operacional e commit testado.
- Não usar resultados de execução instrumentada por sanitizadores como resultados de benchmark.
- A execução de desempenho deve seguir `docs/metodologia.md`, com pelo menos dez repetições por cenário.

## Casos funcionais

| ID | Cenário | Procedimento | Resultado esperado |
|---|---|---|---|
| CT01 | Cadastro válido | Cadastrar chamado com solicitante, título e descrição preenchidos. | Chamado criado com ID único, status aguardando triagem e evento inicial no histórico. |
| CT02 | Cadastro inválido | Tentar cadastrar com um ou mais campos vazios ou contendo apenas espaços. | Cadastro recusado; nenhum registro parcial deve permanecer. |
| CT03 | Ordem da triagem | Cadastrar três chamados e realizar triagem sequencial. | Os chamados são triados na ordem de chegada. |
| CT04 | Prioridade | Triar chamados com prioridades diferentes. | A prioridade crítica é atendida antes de alta, média e baixa. |
| CT05 | Desempate | Triar dois chamados com a mesma prioridade. | O chamado que chegou primeiro é atendido primeiro. |
| CT06 | Transições de status | Tentar concluir antes do atendimento; depois iniciar e concluir. | Transição inválida recusada; fluxo válido termina em concluído. |
| CT07 | Consulta | Consultar ID existente e inexistente. | Registro correto retornado; ID inexistente informado sem alterar o sistema. |
| CT08 | Histórico | Consultar histórico após cadastro, triagem, início e conclusão. | Eventos aparecem na ordem em que ocorreram. |
| CT09 | Alteração administrativa | Alterar categoria e prioridade de chamado pendente. | Valores atualizados e eventos adicionados ao histórico. |
| CT10 | Restrição de alteração | Alterar chamado aguardando triagem, em atendimento ou concluído. | Operação recusada. |
| CT11 | Desfazer | Alterar categoria/prioridade e desfazer. | Última alteração reversível restaurada e registrada no histórico. |
| CT12 | Ação obsoleta no desfazer | Alterar dois chamados; iniciar atendimento do chamado associado à ação mais recente; desfazer. | A ação obsoleta é descartada e não impede desfazer a alteração anterior ainda válida. |
| CT13 | Entrada inválida | Informar texto em opção numérica ou número fora do intervalo. | Mensagem de erro, sem corrupção ou alteração de dados. |
| CT14 | Fim da entrada | Encerrar a entrada padrão (EOF) no menu e em um submenu. | Programa termina de forma controlada, sem loop infinito. |
| CT15 | Grande volume | Cadastrar e consultar até 10.000 chamados, usando dados equivalentes. | Integridade preservada; operações dentro dos limites definidos nos requisitos não funcionais. |
| CT16 | Liberação de memória | Executar fluxos com cadastro, triagem, atendimento e encerramento. | Recursos liberados sem erros reportados por AddressSanitizer/UndefinedBehaviorSanitizer ou ferramentas equivalentes. |

## Registro dos resultados

Para cada execução, registrar:

- Código do caso e linguagem;
- Resultado (aprovado/reprovado);
- Quantidade de chamados;
- Dados e sequência de operações;
- Sistema operacional, compilador e versão;
- Hash do commit testado;
- Observações e mensagem de erro, quando houver.

Os testes funcionais devem ser aprovados antes da coleta de benchmarks. Os resultados medidos devem ser armazenados em `benchmarks/resultados/`, sem preencher arquivos com valores estimados ou não medidos.
