#!/usr/bin/env python3
"""Gera datasets equivalentes e mede operações C/Rust com ao menos 10 repetições."""
import argparse, csv, random, statistics, subprocess, os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SIZES = (1000, 5000, 10000, 50000)
OPS = {"cadastro", "triagem_heap", "busca_id", "atualizacao_prioridade", "inicio_atendimento", "conclusao"}

def gerar(n, path):
    rng = random.Random(20261223 + n)
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter=";", lineterminator="\n")
        for i in range(1, n + 1):
            w.writerow((f"Solicitante-{i:05d}", f"Chamado-{i:05d}",
                        "Descricao de teste equivalente", rng.randrange(5), rng.randrange(4)))

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--repeticoes", type=int, default=10)
    ap.add_argument("--tamanhos", type=int, nargs="+", default=list(SIZES))
    ap.add_argument("--pular-build", action="store_true")
    a = ap.parse_args()
    if a.repeticoes < 10: ap.error("A metodologia exige no mínimo 10 repetições.")
    if any(n <= 0 for n in a.tamanhos): ap.error("Tamanhos devem ser positivos.")
    if not a.pular_build:
        subprocess.run(["make", "bench"], cwd=ROOT / "c", check=True)
        subprocess.run(["cargo", "build", "--release", "--bin", "benchmark"], cwd=ROOT / "rust", check=True)
    ext = ".exe" if os.name == "nt" else ""
    bins = {"C": ROOT / "c" / "build" / f"benchmark{ext}",
            "Rust": ROOT / "rust" / "target" / "release" / f"benchmark{ext}"}
    for lang, exe in bins.items():
        if not exe.is_file(): raise FileNotFoundError(f"Executável {lang} ausente: {exe}")
    outdir = ROOT / "benchmarks" / "resultados"
    outdir.mkdir(parents=True, exist_ok=True)
    rows = []
    for n in a.tamanhos:
        dataset = ROOT / "benchmarks" / "datasets" / f"chamados_{n}.csv"
        gerar(n, dataset)
        for lang, exe in bins.items():
            for rep in range(1, a.repeticoes + 1):
                proc = subprocess.run([str(exe), str(dataset)], text=True, capture_output=True, check=True)
                parsed = list(csv.DictReader(proc.stdout.splitlines()))
                if {r["operacao"] for r in parsed} != OPS:
                    raise RuntimeError(f"Saída incompleta: {lang}, N={n}: {proc.stdout}")
                for r in parsed:
                    rows.append({"linguagem":lang,"quantidade":n,"operacao":r["operacao"],
                                 "repeticao":rep,"tempo_ns":int(r["tempo_ns"]),
                                 "operacoes":int(r["operacoes"])})
                print(f"{lang}: N={n}, execução {rep}/{a.repeticoes}")
    raw = outdir / "benchmark_raw.csv"
    fields = ("linguagem","quantidade","operacao","repeticao","tempo_ns","operacoes")
    with raw.open("w",newline="",encoding="utf-8") as f:
        w=csv.DictWriter(f,fieldnames=fields);w.writeheader();w.writerows(rows)
    groups={}
    for r in rows: groups.setdefault((r["linguagem"],r["quantidade"],r["operacao"]),[]).append(r["tempo_ns"] / r["operacoes"])
    summary=outdir/"benchmark_resumo.csv"
    sf=("linguagem","quantidade","operacao","execucoes","operacoes_por_execucao","media_ns_por_operacao","mediana_ns_por_operacao","minimo_ns_por_operacao","maximo_ns_por_operacao")
    with summary.open("w",newline="",encoding="utf-8") as f:
        w=csv.DictWriter(f,fieldnames=sf);w.writeheader()
        for (lang,n,op),v in sorted(groups.items()):
            w.writerow({"linguagem":lang,"quantidade":n,"operacao":op,"execucoes":len(v),
                        "operacoes_por_execucao":next(x["operacoes"] for x in rows if x["linguagem"]==lang and x["quantidade"]==n and x["operacao"]==op),
                        "media_ns_por_operacao":f"{statistics.mean(v):.2f}","mediana_ns_por_operacao":f"{statistics.median(v):.2f}",
                        "minimo_ns_por_operacao":f"{min(v):.2f}","maximo_ns_por_operacao":f"{max(v):.2f}"})
    print(f"Resultados medidos gravados em {raw} e {summary}.")
    return 0

if __name__ == "__main__": raise SystemExit(main())
