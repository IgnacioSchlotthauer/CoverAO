#!/usr/bin/env python3
"""Arma el cliente de CoverAO listo para jugar: se descomprime y se abre, sin instalar nada.

Parte de `Cliente/` (que no se modifica) y genera una carpeta y un .zip con:
  - `Cover AO.exe`: el `Hunter AO.exe` compilado que trae el repo, con dos cambios en la copia:
      * la IP de los servidores de la lista (`127.0.0.1`) pasa a ser la del VPS;
      * la web de noticias de la pantalla de conexión (imperiumao.com.ar, hoy una web moderna que
        el Internet Explorer embebido no entiende y llena de "Error de script") pasa a about:blank;
  - `Recursos/Graficos.iao` reconstruido desde `Cliente/Graficos/*.bmp` (en el repo está vacío y
    sin él el juego se ve en blanco; ver iao.py);
  - los `.ini` de `Init/` con fin de línea CRLF (con LF el cliente se cierra con error 9);
  - `Cover AO.exe.manifest`: COM sin registro. Los OCX/DLL de la carpeta (Winsock, CSWSK32,
    DirectX 8 para VB, etc.) se usan sin regsvr32 ni permisos de administrador;
  - sin el código fuente VB6 ni las imágenes sueltas (ya van dentro de Graficos.iao).

Uso:
  armar-cliente.py --ip 153.76.114.208 [--salida dist/cliente] [--zip dist/CoverAO.zip]
"""
import argparse
import json
import os
import shutil
import struct
import sys
import zipfile

AQUI = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(AQUI, "..", ".."))
sys.path.insert(0, AQUI)
import iao  # noqa: E402

CLIENTE = os.path.join(REPO, "Cliente")
EXE_ORIGEN = os.path.join(CLIENTE, "Codigo", "CODIGO", "Forms", "Hunter AO.exe")
EXE_NOMBRE = "Cover AO.exe"
IP_ORIGINAL = "127.0.0.1"
NOTICIAS_ORIGINAL = "http://www.imperiumao.com.ar/noticias.php?i=es"
NOTICIAS_NUEVA = "about:blank"
EXCLUIR_DIRS = {"codigo", "graficos"}
EXCLUIR_EXT = {".vbp", ".vbw", ".scc"}
EXCLUIR_ARCH = {"thumbs.db"}

OLEMISC = [
    "recomposeonresize", "onlyiconic", "insertnotreplace", "static", "cantlinkinside",
    "canlinkbyole1", "islinkobject", "insideout", "activatewhenvisible",
    "renderingisdeviceindependent", "invisibleatruntime", "alwaysrun", "actslikebutton",
    "actslikelabel", "nouiactivate", "alignable", "simpleframe", "setclientsitefirst", "imemode",
    "ignoreactivatewhenvisible", "wantstomenumerge", "supportsmultilevelundo",
]


# ---------------------------------------------------------------- parche del ejecutable

class Pe:
    def __init__(self, data: bytearray):
        self.d = data
        pe = struct.unpack_from("<I", data, 0x3C)[0]
        if data[pe:pe + 4] != b"PE\0\0":
            raise SystemExit("El ejecutable no es PE")
        nsec = struct.unpack_from("<H", data, pe + 6)[0]
        opt = struct.unpack_from("<H", data, pe + 20)[0]
        self.base = struct.unpack_from("<I", data, pe + 24 + 28)[0]
        self.secs = []
        for i in range(nsec):
            o = pe + 24 + opt + 40 * i
            name = bytes(data[o:o + 8]).rstrip(b"\0").decode()
            vsize, va, rsize, raw = struct.unpack_from("<IIII", data, o + 8)
            self.secs.append({"hdr": o, "name": name, "vsize": vsize, "va": va,
                              "rsize": rsize, "raw": raw})

    def va_de(self, off):
        for s in self.secs:
            if s["raw"] <= off < s["raw"] + s["rsize"]:
                return self.base + s["va"] + off - s["raw"]
        raise ValueError(off)


def _bstr(texto: str) -> bytes:
    u = texto.encode("utf-16-le")
    return struct.pack("<I", len(u)) + u + b"\0\0"


def _buscar_literal(d: bytearray, texto: str) -> int:
    """Devuelve el offset del texto UTF-16 de un literal de VB6 (precedido por su largo)."""
    u = texto.encode("utf-16-le")
    hallados = []
    i = d.find(u)
    while i >= 0:
        if struct.unpack_from("<I", d, i - 4)[0] == len(u):
            hallados.append(i)
        i = d.find(u, i + 1)
    if len(hallados) != 1:
        raise SystemExit(f"Se esperaba un literal {texto!r} y hay {len(hallados)}")
    return hallados[0]


def _reemplazar_literal(pe: Pe, texto: str, nuevo: str):
    d = pe.d
    off = _buscar_literal(d, texto)
    viejo_len = len(texto.encode("utf-16-le"))
    nuevo_u = nuevo.encode("utf-16-le")
    if len(nuevo_u) <= viejo_len:
        # Cabe en el lugar: largo nuevo, texto y ceros.
        struct.pack_into("<I", d, off - 4, len(nuevo_u))
        d[off:off + viejo_len + 2] = nuevo_u + b"\0" * (viejo_len + 2 - len(nuevo_u))
        return
    # No cabe: se escribe al final de .text (relleno en cero dentro de la sección en el
    # archivo), se agranda el tamaño virtual de .text para que se cargue en memoria y se
    # apuntan a él las instrucciones "mov edx, offset literal" que usaban el viejo.
    va_viejo = pe.va_de(off)
    refs = []
    p = struct.pack("<I", va_viejo)
    i = d.find(p)
    while i >= 0:
        refs.append(i)
        i = d.find(p, i + 1)
    if not refs or any(d[r - 1] != 0xBA for r in refs):
        raise SystemExit(f"Referencias inesperadas al literal {texto!r}: {[hex(r) for r in refs]}")
    text = next(s for s in pe.secs if s["name"] == ".text")
    hueco = text["raw"] + ((text["vsize"] + 3) & ~3)
    bloque = _bstr(nuevo)
    fin = hueco + len(bloque)
    if fin > text["raw"] + text["rsize"] or any(d[hueco:fin]):
        raise SystemExit("No hay lugar libre en .text para el texto nuevo")
    d[hueco:fin] = bloque
    nuevo_vsize = fin - text["raw"]
    struct.pack_into("<I", d, text["hdr"] + 8, nuevo_vsize)
    text["vsize"] = nuevo_vsize
    va_nuevo = pe.base + text["va"] + (hueco + 4 - text["raw"])
    for r in refs:
        struct.pack_into("<I", d, r, va_nuevo)


def parchear_exe(origen: str, destino: str, ip: str):
    d = bytearray(open(origen, "rb").read())
    pe = Pe(d)
    _reemplazar_literal(pe, NOTICIAS_ORIGINAL, NOTICIAS_NUEVA)
    if ip != IP_ORIGINAL:
        _reemplazar_literal(pe, IP_ORIGINAL, ip)
    open(destino, "wb").write(d)


# ---------------------------------------------------------------- manifiesto COM sin registro

def _misc(valor):
    if not valor:
        return None
    n = int(valor)
    return ",".join(nombre for i, nombre in enumerate(OLEMISC) if n & (1 << i)) or None


def manifiesto(carpeta: str) -> str:
    com = json.load(open(os.path.join(AQUI, "cliente-com.json")))
    reales = {f.lower(): f for f in os.listdir(carpeta)}
    partes = [
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>',
        '<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">',
        '  <assemblyIdentity type="win32" name="CoverAO.Cliente" version="1.0.0.0"'
        ' processorArchitecture="X86"/>',
    ]
    for archivo in sorted(com):
        if archivo not in reales:
            continue
        info = com[archivo]
        partes.append(f'  <file name="{reales[archivo]}">')
        for tlb, t in sorted(info["typelibs"].items()):
            flags = "control,hasdiskimage" if archivo.endswith(".ocx") else "hasdiskimage"
            partes.append(f'    <typelib tlbid="{tlb}" version="{t["version"]}" helpdir=""'
                          f' flags="{flags}"/>')
        for c in info["classes"]:
            attrs = [f'clsid="{c["clsid"]}"', f'threadingModel="{c.get("threading", "Apartment")}"']
            if c.get("tlb"):
                attrs.append(f'tlbid="{c["tlb"]}"')
            if c.get("progid"):
                attrs.append(f'progid="{c["progid"]}"')
            ms = _misc(c.get("misc"))
            if ms:
                attrs.append(f'miscStatus="{ms}"')
            ms1 = _misc(c.get("misc1"))
            if ms1:
                attrs.append(f'miscStatusContent="{ms1}"')
            partes.append("    <comClass " + " ".join(attrs) + "/>")
        partes.append("  </file>")
    partes.append("</assembly>")
    return "\r\n".join(partes) + "\r\n"


# ---------------------------------------------------------------- armado

def copiar_cliente(destino: str):
    for raiz, dirs, archivos in os.walk(CLIENTE):
        rel = os.path.relpath(raiz, CLIENTE)
        if rel == ".":
            dirs[:] = [x for x in dirs if x.lower() not in EXCLUIR_DIRS]
        os.makedirs(os.path.join(destino, rel), exist_ok=True)
        for a in archivos:
            if a.lower() in EXCLUIR_ARCH or os.path.splitext(a)[1].lower() in EXCLUIR_EXT:
                continue
            shutil.copy2(os.path.join(raiz, a), os.path.join(destino, rel, a))


def a_crlf(carpeta: str):
    n = 0
    for a in os.listdir(carpeta):
        if a.lower().endswith(".ini"):
            p = os.path.join(carpeta, a)
            t = open(p, "rb").read()
            nuevo = t.replace(b"\r\n", b"\n").replace(b"\n", b"\r\n")
            if nuevo != t:
                open(p, "wb").write(nuevo)
                n += 1
    return n


# MIDI válido de una pista vacía (sólo "fin de pista"): suena en silencio.
MIDI_SILENCIO = (b"MThd" + (6).to_bytes(4, "big") + (0).to_bytes(2, "big") + (1).to_bytes(2, "big")
                 + (96).to_bytes(2, "big") + b"MTrk" + (4).to_bytes(4, "big") + b"\x00\xff\x2f\x00")


def musica_silenciosa(destino: str, hasta: int = 100) -> int:
    """El repo no trae la música (`Midi\\`, `Mp3\\`), pero el exe la busca ahí: se crean MIDIs
    mudos 1..hasta para que activar la música no falle por archivos inexistentes."""
    midi = os.path.join(destino, "Midi")
    os.makedirs(midi, exist_ok=True)
    os.makedirs(os.path.join(destino, "Mp3"), exist_ok=True)
    n = 0
    for i in range(1, hasta + 1):
        p = os.path.join(midi, f"{i}.mid")
        if not os.path.exists(p):
            open(p, "wb").write(MIDI_SILENCIO)
            n += 1
    return n


LEEME = """CoverAO - cliente listo para jugar
==================================

1. Descomprimí esta carpeta donde quieras (por ejemplo en el Escritorio).
2. Abrí "Cover AO.exe".
3. Elegí un servidor de la lista (cualquiera), creá tu cuenta con "¿No tenés una cuenta?"
   (la respuesta secreta tiene que tener 11 letras o más), entrá y creá tu personaje.

No hace falta instalar nada ni ser administrador.

Si Windows muestra "Windows protegió su PC", tocá "Más información" y "Ejecutar de todas formas"
(el juego no está firmado).

Servidor: {ip}:7666
"""


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--ip", required=True, help="IP o nombre del servidor")
    ap.add_argument("--salida", default=os.path.join(REPO, "dist", "CoverAO"))
    ap.add_argument("--zip", help="además, comprimir en este .zip")
    a = ap.parse_args()

    if os.path.exists(a.salida):
        shutil.rmtree(a.salida)
    print("==> Copiando Cliente/")
    copiar_cliente(a.salida)
    print("==> Recursos/Graficos.iao")
    n = iao.armar(os.path.join(CLIENTE, "Graficos"), ".bmp",
                  os.path.join(a.salida, "Recursos", "Graficos.iao"))
    print(f"    {n} imágenes")
    print(f"==> Init/*.ini a CRLF: {a_crlf(os.path.join(a.salida, 'Init'))} archivos")
    print(f"==> Midi/ con música muda: {musica_silenciosa(a.salida)} archivos")
    print(f"==> {EXE_NOMBRE} (servidor {a.ip}, noticias en blanco)")
    parchear_exe(EXE_ORIGEN, os.path.join(a.salida, EXE_NOMBRE), a.ip)
    print(f"==> {EXE_NOMBRE}.manifest (COM sin registro)")
    with open(os.path.join(a.salida, EXE_NOMBRE + ".manifest"), "w", newline="") as f:
        f.write(manifiesto(a.salida))
    with open(os.path.join(a.salida, "LEEME.txt"), "w", encoding="utf-8-sig", newline="\r\n") as f:
        f.write(LEEME.format(ip=a.ip))

    if a.zip:
        print(f"==> {a.zip}")
        os.makedirs(os.path.dirname(os.path.abspath(a.zip)), exist_ok=True)
        base = os.path.basename(a.salida.rstrip("/"))
        with zipfile.ZipFile(a.zip, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            for raiz, _, archivos in os.walk(a.salida):
                for f in sorted(archivos):
                    p = os.path.join(raiz, f)
                    z.write(p, os.path.join(base, os.path.relpath(p, a.salida)))
        print(f"    {os.path.getsize(a.zip) // (1024 * 1024)} MB")
    print("Listo.")


if __name__ == "__main__":
    main()
