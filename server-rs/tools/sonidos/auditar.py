#!/usr/bin/env python3
"""Auditoría de sonidos compartidos (D-448).

Lee los WAV= de Hechizos.dat, SND1..3 de NPCs.dat y SND1 de obj.dat (datos-editados) y
agrupa por *contenido* del archivo que oye el cliente nuevo (cliente-editado/WAV pisa a
Cliente/Recursos/WAV). Uso: python3 -I auditar.py [--json salida.json]
"""
import hashlib, json, re, sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[3]
DAT = RAIZ / "datos-editados" / "Dat"
ORIG = RAIZ / "Cliente" / "Recursos" / "WAV"
NUEVOS = RAIZ / "cliente-editado" / "WAV"


def secciones(p, prefijo):
    out, cur = {}, None
    for l in p.read_bytes().decode("cp1252").splitlines():
        s = l.strip()
        m = re.match(r"\[" + prefijo + r"(\d+)\]", s, re.I)
        if m:
            cur = int(m.group(1)); out[cur] = {}
            continue
        if s.startswith("["):
            cur = None; continue
        if cur is not None and "=" in s and not s.startswith("'"):
            k, v = s.split("=", 1)
            out[cur].setdefault(k.strip().upper(), v.strip())
    return out


def num(v):
    m = re.match(r"-?\d+", v or "")
    return int(m.group(0)) if m else 0


def huella(n):
    for d in (NUEVOS, ORIG):
        p = d / f"{n}.wav"
        if p.is_file():
            return hashlib.md5(p.read_bytes()).hexdigest()[:10]
    return None


def usos():
    u = []
    for i, s in secciones(DAT / "Hechizos.dat", "HECHIZO").items():
        w = num(s.get("WAV"))
        if w > 0:
            u.append(("hechizo", i, s.get("NOMBRE", "?"), "WAV", w))
    for i, s in secciones(DAT / "NPCs.dat", "NPC").items():
        for k in ("SND1", "SND2", "SND3"):
            w = num(s.get(k))
            if w > 0:
                u.append(("npc", i, s.get("NAME", "?"), k, w))
    for i, s in secciones(DAT / "obj.dat", "OBJ").items():
        w = num(s.get("SND1"))
        if w > 0:
            u.append(("obj", i, s.get("NAME", "?"), "SND1", w))
    for n, w in CODIGO:
        u.append(("codigo", n, n, "", w))
    return u


# Sonidos que elige el código del servidor (consts.rs, guilds.rs, oficios.rs, vinculos.rs...).
CODIGO = [
    ("golpe al aire", 2), ("teletransporte", 3), ("puerta", 5), ("subir de nivel", 6),
    ("comer", 7), ("impacto", 10), ("muerte hombre", 11), ("impacto 2", 12), ("talar", 13),
    ("pescar", 14), ("minar", 15), ("sacar arma", 25), ("escudo", 37), ("herrería", 41),
    ("carpintería", 42), ("aceptado en clan", 43), ("crear clan", 44),
    ("declarar guerra", 45), ("beber poción", 46), ("muerte mujer", 74),
    ("comer manzana", 82), ("trueno de /LLUVIA", 105), ("casamiento", 161), ("dm20", 243),
    # D-448: cada poción con su sonido (ao-game/src/sonidos.rs, `pocion`).
    ("poción amarilla", 472), ("poción verde", 473), ("poción roja", 474), ("poción azul", 475),
    ("poción de parálisis", 476), ("poción anti-estupidez", 477),
]


def main():
    u = usos()
    grupos = {}
    for t in u:
        grupos.setdefault(huella(t[4]), []).append(t)
    res = {h: g for h, g in grupos.items() if len({(x[0], x[1]) for x in g}) > 1}
    if "--json" in sys.argv:
        Path(sys.argv[sys.argv.index("--json") + 1]).write_text(json.dumps(
            {h: g for h, g in res.items()}, ensure_ascii=False, indent=1))
    for h, g in sorted(res.items(), key=lambda kv: -len(kv[1])):
        nums = sorted({x[4] for x in g})
        print(f"== {h} wav {nums}: {len(g)} usos")
        for x in g:
            print(f"   {x[0]} {x[1]} {x[2]} {x[3]}={x[4]}")


if __name__ == "__main__":
    main()
