#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include "gerenciamento.h"

typedef struct { char nome[96], titulo[128], descricao[512]; unsigned categoria, prioridade; } Dado;
static double agora_ns(void) { struct timespec t; if (timespec_get(&t,TIME_UTC)!=TIME_UTC) return 0; return (double)t.tv_sec*1e9+t.tv_nsec; }
static Dado *ler(const char *p,size_t *n) { FILE *f=fopen(p,"r"); if(!f)return NULL; Dado *v=NULL; size_t cap=0; char linha[1024]; *n=0; while(fgets(linha,sizeof linha,f)){ Dado d; if(sscanf(linha,"%95[^;];%127[^;];%511[^;];%u;%u",d.nome,d.titulo,d.descricao,&d.categoria,&d.prioridade)!=5){free(v);fclose(f);return NULL;} if(*n==cap){size_t nc=cap?cap*2:1024;Dado*t=realloc(v,nc*sizeof *v);if(!t){free(v);fclose(f);return NULL;}v=t;cap=nc;}v[(*n)++]=d;} fclose(f);return v; }
static int preparar(Sistema*s,Dado*d,size_t n,int triar){sistema_inicializar(s);for(size_t i=0;i<n;i++)if(!sistema_cadastrar(s,d[i].nome,d[i].titulo,d[i].descricao))return 0;if(triar)for(size_t i=0;i<n;i++)if(!sistema_triar_proximo(s,(Categoria)d[i].categoria,(Prioridade)d[i].prioridade))return 0;return 1;}
static void out(const char*op,double t,size_t n,size_t ops){printf("%s,%.0f,%zu,%zu\n",op,agora_ns()-t,n,ops);}

int main(int argc,char**argv){if(argc!=2)return 2;size_t n=0;Dado*d=ler(argv[1],&n);if(!d||!n){free(d);return 2;}puts("operacao,tempo_ns,quantidade,operacoes");Sistema s;sistema_inicializar(&s);double t=agora_ns();for(size_t i=0;i<n;i++)if(!sistema_cadastrar(&s,d[i].nome,d[i].titulo,d[i].descricao))return 3;out("cadastro",t,n,n);sistema_destruir(&s);
if(!preparar(&s,d,n,0))return 3;t=agora_ns();for(size_t i=0;i<n;i++)if(!sistema_triar_proximo(&s,(Categoria)d[i].categoria,(Prioridade)d[i].prioridade))return 3;out("triagem_heap",t,n,n);sistema_destruir(&s);
if(!preparar(&s,d,n,0))return 3;t=agora_ns();for(uint64_t id=1;id<=n;id++)if(!sistema_buscar(&s,id))return 3;out("busca_id",t,n,n);sistema_destruir(&s);
if(!preparar(&s,d,n,1))return 3;size_t amostra=n<100?n:100;t=agora_ns();for(size_t i=0;i<amostra;i++){Prioridade p=(Prioridade)((d[i].prioridade+1u)%4u);if(!sistema_alterar_prioridade(&s,i+1,p))return 3;}out("atualizacao_prioridade",t,n,amostra);sistema_destruir(&s);
if(!preparar(&s,d,n,1))return 3;uint64_t*ids=malloc(n*sizeof *ids);if(!ids)return 3;t=agora_ns();for(size_t i=0;i<n;i++){Chamado*c=sistema_iniciar_proximo(&s);if(!c)return 3;ids[i]=c->id;}out("inicio_atendimento",t,n,n);t=agora_ns();for(size_t i=0;i<n;i++)if(!sistema_concluir(&s,ids[i]))return 3;out("conclusao",t,n,n);free(ids);sistema_destruir(&s);free(d);return 0;}
