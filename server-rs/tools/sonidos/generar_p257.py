#!/usr/bin/env python3
"""Los sonidos de un plan (`plan_p257.json`, `plan_p269.json`) = [número, tipo, a qué se aplica, nombre, respaldo, segundos, prompt].

Uso: python3 generar_p257.py CARPETA_PARA_LOS_CRUDOS [PLAN]   (sólo los que faltan en cliente-editado/WAV)
"""
import json
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import generar as g


def uno(p):
    n, _, _, nombre, _, seg, prompt = p
    destino = g.WAV / f'{n}.wav'
    if not destino.exists():
        mp3 = Path(sys.argv[1]) / f'{n}.mp3'
        mp3.write_bytes(g.generar(prompt + g.SUFIJO, seg))
        g.convertir(mp3, destino)
    return f'{n} {nombre}'


if __name__ == '__main__':
    nombre = sys.argv[2] if len(sys.argv) > 2 else 'plan_p257.json'
    plan = json.loads((g.AQUI / nombre).read_text(encoding='utf-8'))
    with ThreadPoolExecutor(4) as e:
        for r in e.map(uno, plan):
            print(r, flush=True)
