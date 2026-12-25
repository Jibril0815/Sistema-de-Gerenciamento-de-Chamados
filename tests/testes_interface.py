#!/usr/bin/env python3
"""Testes de integração de entrada/EOF para as duas interfaces CLI."""
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SUFIXO = ".exe" if os.name == "nt" else ""
ALVOS = {
    "C": ROOT / "c" / "build" / f"chamados{SUFIXO}",
    "Rust": ROOT / "rust" / "target" / "debug" / f"sistema-chamados-rust{SUFIXO}",
}


def executar(exe: Path, entrada: str) -> str:
    resultado = subprocess.run(
        [str(exe)],
        input=entrada,
        text=True,
        encoding="utf-8",
        errors="replace",
        capture_output=True,
        timeout=15,
    )
    if resultado.returncode != 0:
        raise AssertionError(
            f"{exe} terminou com {resultado.returncode}: {resultado.stderr}"
        )
    return resultado.stdout


def confirmar_id_invalido(saida: str) -> None:
    assert "ID inválido" in saida or "ID invalido" in saida, saida


def main() -> None:
    if len(sys.argv) != 2 or sys.argv[1] not in ALVOS:
        raise SystemExit("Uso: testes_interface.py C|Rust")

    exe = ALVOS[sys.argv[1]]
    if not exe.is_file():
        raise FileNotFoundError(exe)

    # Sinal negativo precedido por espaços e texto não numérico devem ser rejeitados.
    confirmar_id_invalido(executar(exe, "8\n -1\n0\n"))
    confirmar_id_invalido(executar(exe, "8\nabc\n0\n"))

    # EOF durante o cadastro deve encerrar o programa, sem loop infinito.
    saida = executar(exe, "1\nSolicitante parcial\n")
    assert "Entrada encerrada" in saida or "Finalizando" in saida, saida

    # O maior campo válido (95 bytes) deve ser aceito nas duas implementações.
    saida = executar(exe, "1\n" + "X" * 95 + "\nTitulo\nDescricao\n0\n")
    assert "Chamado cadastrado" in saida, saida

    # Uma linha maior que o buffer/limite deve ser recusada, nunca truncada e aceita.
    saida = executar(exe, "1\n" + "X" * 110 + "\n0\n")
    assert "Chamado cadastrado" not in saida, saida

    print(f"Testes de interface {sys.argv[1]} aprovados.")


if __name__ == "__main__":
    main()
