use crate::gerenciamento::Sistema;
use crate::chamado::{Status, Prioridade, Categoria, Chamado};
use std::io::{self, Write};

fn normalizar_linha(mut entrada: String) -> String {
    if entrada.ends_with('\n') { entrada.pop(); }
    if entrada.ends_with('\r') { entrada.pop(); }
    entrada
}
fn ler_linha(prompt: &str) -> Option<String> {
    print!("{prompt}");
    io::stdout().flush().ok()?;
    let mut entrada = String::new();
    if io::stdin().read_line(&mut entrada).ok()? == 0 { return None; }
    Some(normalizar_linha(entrada))
}
fn ler_u64(prompt: &str) -> Option<u64> { ler_linha(prompt)?.trim().parse().ok() }
fn ler_escolha(prompt: &str, max: u32) -> Option<u32> {
    let valor: u32 = ler_linha(prompt)?.trim().parse().ok()?;
    (valor <= max).then_some(valor)
}
fn ler_categoria() -> Option<Categoria> {
    Some(match ler_escolha("Categoria (0 Hardware, 1 Software, 2 Rede, 3 Acesso, 4 Outros): ", 4)? {
        0 => Categoria::Hardware, 1 => Categoria::Software, 2 => Categoria::Rede,
        3 => Categoria::Acesso, _ => Categoria::Outros,
    })
}
fn ler_prioridade() -> Option<Prioridade> {
    Some(match ler_escolha("Prioridade (0 Baixa, 1 Média, 2 Alta, 3 Crítica): ", 3)? {
        0 => Prioridade::Baixa, 1 => Prioridade::Media, 2 => Prioridade::Alta, _ => Prioridade::Critica,
    })
}
fn exibir(chamado: &Chamado) {
    println!("#{} | {} | {} | {} | {} | Solicitante: {}",
        chamado.id, chamado.status_nome(), chamado.categoria_nome(),
        chamado.prioridade_nome(), chamado.titulo, chamado.solicitante);
}
fn exibir_lista(chamados: Vec<&Chamado>, titulo: &str) {
    println!("\n--- {titulo} ---");
    if chamados.is_empty() { println!("Nenhum chamado encontrado."); }
    for chamado in chamados { exibir(chamado); }
    println!("------------------------------");
}

pub fn interface_executar(sistema: &mut Sistema) {
    loop {
        println!("\n=== GERENCIAMENTO DE CHAMADOS ===
1 Cadastrar
2 Listar aguardando triagem
3 Triar próximo
4 Listar pendentes (prioridade)
5 Iniciar próximo atendimento
6 Listar em atendimento
7 Concluir chamado
8 Consultar por ID
9 Histórico
10 Alterar categoria
11 Alterar prioridade
12 Desfazer alteração
13 Listar todos
0 Sair");
        // Separa fim de entrada de uma opção digitada incorretamente.
        let Some(texto) = ler_linha("Opção: ") else {
            println!("Entrada encerrada. Finalizando sistema...");
            break;
        };
        let Ok(opcao) = texto.trim().parse::<u32>() else {
            println!("Entrada inválida.");
            continue;
        };
        if opcao > 13 {
            println!("Opção inválida.");
            continue;
        }
        match opcao {
            0 => { println!("Encerrando sistema..."); break; }
            1 => {
                let Some(nome) = ler_linha("Solicitante: ") else { println!("Entrada encerrada. Finalizando sistema..."); break; };
                let Some(titulo) = ler_linha("Título: ") else { println!("Entrada encerrada. Finalizando sistema..."); break; };
                let Some(descricao) = ler_linha("Descrição: ") else { println!("Entrada encerrada. Finalizando sistema..."); break; };
                match sistema.cadastrar(&nome, &titulo, &descricao) {
                    Some(id) => println!("Chamado cadastrado. ID: {id}"),
                    None => println!("Dados inválidos ou limite de identificadores atingido."),
                }
            }
            2 => exibir_lista(sistema.listar_por_status(Status::AguardandoTriagem), "Aguardando triagem"),
            3 => match (ler_categoria(), ler_prioridade()) {
                (Some(cat), Some(pri)) => match sistema.triar_proximo(cat, pri) {
                    Some(id) => println!("Chamado {id} triado com sucesso."),
                    None => println!("Não há chamados aguardando triagem."),
                },
                _ => println!("Categoria ou prioridade inválida."),
            },
            4 => exibir_lista(sistema.listar_pendentes_por_prioridade(), "Chamados pendentes por prioridade"),
            5 => match sistema.iniciar_atendimento() {
                Some(id) => println!("Atendimento iniciado para o chamado {id}."),
                None => println!("Não há chamados pendentes."),
            },
            6 => exibir_lista(sistema.listar_por_status(Status::EmAtendimento), "Em atendimento"),
            7 => match ler_u64("ID: ") {
                Some(id) if sistema.concluir(id) => println!("Chamado {id} concluído."),
                Some(_) => println!("Não foi possível concluir: confira o ID e o status."),
                None => println!("ID inválido."),
            },
            8 => match ler_u64("ID: ") {
                Some(id) => match sistema.buscar(id) {
                    Some(c) => { println!("\nID: {}\nStatus: {}\nCategoria: {}\nPrioridade: {}\nSolicitante: {}\nTítulo: {}\nDescrição: {}",
                        c.id, c.status_nome(), c.categoria_nome(), c.prioridade_nome(), c.solicitante, c.titulo, c.descricao); }
                    None => println!("Chamado não encontrado."),
                },
                None => println!("ID inválido."),
            },
            9 => match ler_u64("ID: ") {
                Some(id) => match sistema.buscar(id) {
                    Some(c) => {
                        println!("--- Histórico do chamado {id} ---");
                        if c.historico.vazio() { println!("Sem histórico."); }
                        for (i, evento) in c.historico.iter().enumerate() { println!("{}. {}", i + 1, evento); }
                    }
                    None => println!("Chamado não encontrado."),
                },
                None => println!("ID inválido."),
            },
            10 => match (ler_u64("ID: "), ler_categoria()) {
                (Some(id), Some(cat)) if sistema.alterar_categoria(id, cat) => println!("Categoria atualizada."),
                (Some(_), Some(_)) => println!("Alteração não realizada. Somente chamados pendentes podem ser alterados."),
                _ => println!("ID ou categoria inválida."),
            },
            11 => match (ler_u64("ID: "), ler_prioridade()) {
                (Some(id), Some(pri)) if sistema.alterar_prioridade(id, pri) => println!("Prioridade atualizada."),
                (Some(_), Some(_)) => println!("Alteração não realizada. Somente chamados pendentes podem ser alterados."),
                _ => println!("ID ou prioridade inválida."),
            },
            12 => if sistema.desfazer() { println!("Última alteração administrativa desfeita."); } else { println!("Não há alteração reversível."); },
            13 => exibir_lista(sistema.listar_todos(), "Todos os chamados"),
            _ => unreachable!(),
        }
    }
}


#[cfg(test)]
mod testes_interface {
    use super::normalizar_linha;
    #[test]
    fn preserva_espacos_e_remove_terminador() {
        assert_eq!(normalizar_linha("  Ana  \n".to_owned()), "  Ana  ");
        assert_eq!(normalizar_linha("  Ana  \r\n".to_owned()), "  Ana  ");
    }
}
