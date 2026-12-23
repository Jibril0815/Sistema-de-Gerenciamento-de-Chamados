use sistema_chamados_rust::chamado::{Categoria, Prioridade, Chamado};
use sistema_chamados_rust::hash::TabelaHash;
use sistema_chamados_rust::gerenciamento::Sistema;
use std::{env, fs};
use std::time::Instant;
struct Dado { nome:String, titulo:String, descricao:String, categoria:Categoria, prioridade:Prioridade }
fn categoria(v:u32)->Categoria{match v{0=>Categoria::Hardware,1=>Categoria::Software,2=>Categoria::Rede,3=>Categoria::Acesso,_=>Categoria::Outros}}
fn prioridade(v:u32)->Prioridade{match v{0=>Prioridade::Baixa,1=>Prioridade::Media,2=>Prioridade::Alta,_=>Prioridade::Critica}}
fn ler(path:&str)->Result<Vec<Dado>,String>{fs::read_to_string(path).map_err(|e|e.to_string())?.lines().map(|l|{let p:Vec<_>=l.split(';').collect();if p.len()!=5{return Err(format!("Linha inválida: {l}"));}let c=p[3].parse::<u32>().map_err(|e|e.to_string())?;let r=p[4].parse::<u32>().map_err(|e|e.to_string())?;if c>4||r>3{return Err("Categoria/prioridade inválida".into());}Ok(Dado{nome:p[0].into(),titulo:p[1].into(),descricao:p[2].into(),categoria:categoria(c),prioridade:prioridade(r)})}).collect()}
fn preparar(d:&[Dado],triagem:bool)->Result<Sistema,String>{let mut s=Sistema::novo();for x in d{s.cadastrar(&x.nome,&x.titulo,&x.descricao).ok_or("Falha no cadastro")?;}if triagem{for x in d{s.triar_proximo(x.categoria,x.prioridade).ok_or("Falha na triagem")?;}}Ok(s)}
fn out(op:&str,inicio:Instant,n:usize,ops:usize){println!("{op},{},{},{}",inicio.elapsed().as_nanos(),n,ops);}
fn run()->Result<(),String>{let p=env::args().nth(1).ok_or("Uso: benchmark <dataset.csv>")?;let d=ler(&p)?;if d.is_empty(){return Err("Dataset vazio".into());}println!("operacao,tempo_ns,quantidade,operacoes");let mut s=Sistema::novo();let t=Instant::now();for x in &d{s.cadastrar(&x.nome,&x.titulo,&x.descricao).ok_or("Falha no cadastro")?;}out("cadastro",t,d.len(),d.len());
let mut s=preparar(&d,false)?;let t=Instant::now();for x in &d{s.triar_proximo(x.categoria,x.prioridade).ok_or("Falha na triagem")?;}out("triagem_heap",t,d.len(),d.len());
let s=preparar(&d,false)?;let t=Instant::now();for id in 1..=d.len() as u64{s.buscar(id).ok_or("Falha na busca")?;}out("busca_id",t,d.len(),d.len());
let mut s=preparar(&d,true)?;let amostra=d.len().min(100);let t=Instant::now();for(i,x)in d.iter().take(amostra).enumerate(){let p=match x.prioridade{Prioridade::Baixa=>Prioridade::Media,Prioridade::Media=>Prioridade::Alta,Prioridade::Alta=>Prioridade::Critica,Prioridade::Critica=>Prioridade::Baixa};if !s.alterar_prioridade(i as u64+1,p){return Err("Falha na atualização".into());}}out("atualizacao_prioridade",t,d.len(),amostra);
let mut s=preparar(&d,true)?;let t=Instant::now();let mut ids=Vec::with_capacity(d.len());for _ in &d{ids.push(s.iniciar_atendimento().ok_or("Falha ao iniciar")?);}out("inicio_atendimento",t,d.len(),d.len());let t=Instant::now();for id in ids{if !s.concluir(id){return Err("Falha na conclusão".into());}}out("conclusao",t,d.len(),d.len());benchmark_hash(d.len())?;Ok(())}
fn benchmark_hash(n:usize)->Result<(),String>{
let registros:Vec<Chamado>=(1..=n as u64).map(|id|Chamado::novo(id,id,"Solicitante","Chamado","Benchmark")).collect();
let mut tabela=TabelaHash::nova();
let t=Instant::now();
for chamado in registros{tabela.inserir(chamado).map_err(|_|"Falha na inserção hash")?;}
out("insercao_hash",t,n,n);
let t=Instant::now();
for id in 1..=n as u64{tabela.remover(id).ok_or("Falha na remoção hash")?;}
out("remocao_hash",t,n,n);
Ok(())}
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(1);}}
