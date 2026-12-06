use sistema_chamados_rust::{gerenciamento::Sistema, interface::interface_executar};

fn main() {
    let mut sistema = Sistema::novo();
    interface_executar(&mut sistema);
}
