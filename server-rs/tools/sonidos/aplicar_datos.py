#!/usr/bin/env python3
"""Apunta los datos a los sonidos de D-448 (sólo `WAV=` de Hechizos.dat y `SND1..3` de NPCs.dat).

Lee el archivo justo antes de escribirlo y cambia únicamente el valor de esas claves (respeta
mayúsculas de la clave, cp1252 y fines de línea). Idempotente.
Uso: python3 -I aplicar_datos.py
"""
import json, re
from pathlib import Path

AQUI = Path(__file__).resolve().parent
DAT = AQUI.parents[2] / "datos-editados" / "Dat"
PRIMERO = 400
# Cambios a mano (no generan sonido): el mismo hechizo en otro rango y un lobo con el sonido
# de herida de los zombies.
EXTRA_HECHIZOS = {97: 75}  # Bomba mágica (rango alto) = Bomba mágica (8)
EXTRA_NPCS = {(545, "SND2"): 9}  # Lobo: como los demás lobos


def fijar(ruta, prefijo, cambios):
    """cambios: {(seccion, CLAVE): valor}. Devuelve cuántas líneas cambió."""
    b = ruta.read_bytes()
    texto = b.decode("cp1252")
    lineas = texto.split("\n")
    sec = None
    hechos = set()
    n = 0
    for i, l in enumerate(lineas):
        m = re.match(r"\s*\[" + prefijo + r"(\d+)\]", l, re.I)
        if m:
            sec = int(m.group(1))
            continue
        if l.lstrip().startswith("["):
            sec = None
            continue
        if sec is None:
            continue
        m = re.match(r"(\s*)([A-Za-z0-9]+)(\s*=\s*)([^\r]*)(\r?)$", l)
        if not m:
            continue
        clave = (sec, m.group(2).upper())
        if clave in cambios and clave not in hechos:
            hechos.add(clave)
            nuevo = f"{m.group(1)}{m.group(2)}{m.group(3)}{cambios[clave]}{m.group(5)}"
            if nuevo != l:
                lineas[i] = nuevo
                n += 1
    faltan = set(cambios) - hechos
    # Clave que no estaba: se agrega al final de la sección (antes de las líneas en blanco).
    for (s, k) in sorted(faltan):
        ini = next(i for i, l in enumerate(lineas) if re.match(r"\s*\[" + prefijo + str(s) + r"\]", l, re.I))
        fin = ini + 1
        while fin < len(lineas) and not lineas[fin].lstrip().startswith("["):
            fin += 1
        while fin > ini + 1 and lineas[fin - 1].strip() == "":
            fin -= 1
        cr = "\r" if lineas[ini].endswith("\r") else ""
        lineas.insert(fin, f"{k}={cambios[(s, k)]}{cr}")
        n += 1
    nuevo = "\n".join(lineas).encode("cp1252")
    if nuevo != b:
        ruta.write_bytes(nuevo)
    return n


def main():
    plan = json.loads((AQUI / "plan_d448.json").read_text())
    hech, npcs = {}, {}
    for i, (tipo, que, _nombre, _resp, _seg, _p) in enumerate(plan):
        n = PRIMERO + i
        if tipo == "hechizo":
            for h in que:
                hech[(h, "WAV")] = n
        elif tipo == "npc":
            for (npc, k) in que:
                npcs[(npc, k)] = n
    for h, w in EXTRA_HECHIZOS.items():
        hech[(h, "WAV")] = w
    for k, w in EXTRA_NPCS.items():
        npcs[k] = w
    print("Hechizos.dat:", fijar(DAT / "Hechizos.dat", "HECHIZO", hech), "líneas")
    print("NPCs.dat:", fijar(DAT / "NPCs.dat", "NPC", npcs), "líneas")


if __name__ == "__main__":
    main()
