#!/usr/bin/env python3
"""whiskyVI, 22.12.2026. GPL-3.0-or-later. Comparação local de duas sessões."""
import argparse
import csv
from math import isfinite
from pathlib import Path
from statistics import median


def ler(nome, inicio, fim):
    ficheiro = Path(nome)
    if ficheiro.is_dir():
        ficheiro = ficheiro / "vram.csv"
    dados, placas = [], set()
    with ficheiro.open(encoding="utf-8-sig", newline="") as f:
        registos = csv.DictReader(f)
        for linha in registos:
            tempo = float(linha["tempo_s"])
            if not isfinite(tempo) or tempo < 0:
                raise ValueError("Tempo inválido em " + str(ficheiro))
            if tempo < inicio or tempo > fim:
                continue
            if linha["plataforma"] not in ("windows", "linux") or not linha["dispositivo"]:
                raise ValueError("Falta identificar a plataforma ou a placa.")
            if dados and tempo <= dados[-1][0]:
                raise ValueError("As amostras não estão em ordem cronológica.")
            usada, total = int(linha["vram_total_usada_mib"]), int(linha["capacidade_mib"])
            if total <= 0 or not 0 <= usada <= total:
                raise ValueError("Leitura de memória inválida.")
            placas.add((total, linha["driver"], linha["dispositivo"], linha["plataforma"]))
            dados.append((tempo, usada))
    if len(dados) < 3:
        raise ValueError("Faltam leituras. Usa pelo menos três amostras por sessão.")
    if len(placas) != 1:
        raise ValueError("A placa ou o controlador mudou durante a sessão.")
    perfil = ficheiro.with_name("perfil.toml")
    conteudo = perfil.read_bytes() if perfil.is_file() else None
    return dados, placas.pop(), conteudo


def principal():
    parser = argparse.ArgumentParser(description="Compara a VRAM total da placa em duas sessões whiskyVI.")
    parser.add_argument("primeira", help="primeira sessão ou vram.csv")
    parser.add_argument("segunda", help="segunda sessão ou vram.csv")
    parser.add_argument("--inicio", type=float, default=0, help="segundo inicial a incluir")
    parser.add_argument("--fim", type=float, default=float("inf"), help="segundo final a incluir")
    args = parser.parse_args()
    try:
        if not isfinite(args.inicio) or args.inicio < 0 or not args.fim > args.inicio:
            raise ValueError("Intervalo inválido.")
        a, gpu_a, perfil_a = ler(args.primeira, args.inicio, args.fim)
        b, gpu_b, perfil_b = ler(args.segunda, args.inicio, args.fim)
        if gpu_a != gpu_b:
            raise ValueError("A plataforma, a placa ou o controlador é diferente.")
        if perfil_a is None or perfil_b is None:
            print("Aviso — falta pelo menos um perfil.toml. Confirma se os gráficos são iguais.")
        elif perfil_a != perfil_b:
            print("Aviso — os perfis são diferentes. Verifica as opções antes de comparar.")
        print("VRAM total da placa em MiB, incluindo as outras aplicações")
        valores = []
        for nome, leituras in [("Sessão A", a), ("Sessão B", b)]:
            uso = [v for _, v in leituras]
            valores.append((median(uso), max(uso)))
            print(f"{nome:10}  {len(uso):4} amostras  {leituras[0][0]:.1f}–{leituras[-1][0]:.1f} s"
                  f"   mediana {median(uso):.1f}   pico {max(uso)}")
        print(f"Diferença da sessão B face à sessão A   mediana {valores[1][0]-valores[0][0]:+.1f} MiB"
              f"   pico {valores[1][1]-valores[0][1]:+} MiB")
        print("Um valor negativo representa uma leitura mais baixa. Compara a mesma cena e duração.")
    except (ValueError, OSError, TypeError, KeyError, csv.Error) as erro:
        parser.error(str(erro))


if __name__ == "__main__":
    principal()
