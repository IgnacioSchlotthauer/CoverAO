#!/usr/bin/env python3
"""Arma y lee el paquete de gráficos Graficos.iao del cliente de CoverAO.

El repo trae `Cliente/Recursos/Graficos.iao` vacío (0 bytes, desde el primer commit) y el
ejecutable carga todas las texturas desde ahí, así que el juego se ve en blanco. Este script lo
reconstruye a partir de las imágenes sueltas de `Cliente/Graficos/*.bmp`.

Formato: el que lee el cliente, `Cliente/Codigo/Modules/modCompression.bas` (las mismas claves
están como constantes en `Hunter AO.exe`; las posiciones se confirmaron con strace):

  offset 0          1 byte sin uso (File_Find lo salta)
  offset 1..6       FILEHEADER: lngFileSize Xor 2435437 (Long), intNumFiles Xor 4725 (Integer)
  offset 7..8       2 bytes sin uso
  offset 9 + 44*i   INFOHEADER i (ordenados por nombre, búsqueda binaria en File_Find):
      lngFileStart Xor 87540      los datos están en el offset lngFileStart + 8
      lngFileSize  Xor 689947     tamaño comprimido
      strFileName  (32 bytes)     minúsculas con relleno de espacios; caracter 1-based impar
                                  Xor 47, par Xor 161 (Encrypt_Info_Header)
      lngFileSizeUncompressed Xor 445275
  datos: zlib compress con el primer byte Xor 189 (Compress_Data / Decompress_Data).

(`Cliente/Recursos/Mapas.iao` usa otro formato y otras claves; el cliente no lo lee.)

Uso:
  iao.py armar   CARPETA EXTENSION SALIDA.iao   p. ej.: armar Cliente/Graficos .bmp Graficos.iao
  iao.py listar  ARCHIVO.iao
  iao.py extraer ARCHIVO.iao NOMBRE SALIDA
"""
import os
import struct
import sys
import zlib

K_FILE_SIZE = 2435437
K_NUM_FILES = 4725
K_START = 87540
K_SIZE = 689947
K_UNCOMPRESSED = 445275
K_DATA0 = 189
NAME_KEYS = (47, 161)  # caracter 1-based impar / par
NAME_LEN = 32
INFO_OFFSET = 9
INFO_LEN = 44
DATA_DELTA = 8  # offset de los datos = lngFileStart + 8 (Get ..., lngFileStart + 9)


def _xor_name(raw: bytes) -> bytes:
    return bytes(c ^ NAME_KEYS[i % 2] for i, c in enumerate(raw))


def leer_indice(blob: bytes):
    size, n = struct.unpack_from("<ih", blob, 1)
    size ^= K_FILE_SIZE
    n ^= K_NUM_FILES
    entradas = []
    for i in range(n):
        o = INFO_OFFSET + INFO_LEN * i
        start, comp = struct.unpack_from("<ii", blob, o)
        name = _xor_name(blob[o + 8:o + 8 + NAME_LEN]).decode("latin-1").rstrip(" ")
        unc = struct.unpack_from("<i", blob, o + 40)[0] ^ K_UNCOMPRESSED
        entradas.append((name, start ^ K_START, comp ^ K_SIZE, unc))
    return size, entradas


def extraer(blob: bytes, start: int, comp: int, unc: int) -> bytes:
    data = bytearray(blob[start + DATA_DELTA:start + DATA_DELTA + comp])
    data[0] ^= K_DATA0
    out = zlib.decompress(bytes(data))
    if len(out) != unc:
        raise ValueError(f"tamaño descomprimido {len(out)} != {unc}")
    return out


def _clave_orden(nombre: str) -> bytes:
    # File_Find del cliente hace búsqueda binaria comparando los nombres rellenos con espacios
    # (comparación binaria de VB6): se ordena igual.
    return nombre.ljust(NAME_LEN).encode("latin-1")


def armar(carpeta: str, extension: str, salida: str) -> int:
    ext = extension.lower()
    nombres = sorted(
        (f.lower() for f in os.listdir(carpeta)
         if f.lower().endswith(ext) and os.path.isfile(os.path.join(carpeta, f))),
        key=_clave_orden,
    )
    if not nombres:
        raise SystemExit(f"No hay archivos {extension} en {carpeta}")
    if len(nombres) > 32767:
        raise SystemExit("Demasiados archivos para un Integer de VB6")
    reales = {f.lower(): f for f in os.listdir(carpeta)}
    bloques = []
    for nombre in nombres:
        if len(nombre) > NAME_LEN:
            raise SystemExit(f"Nombre de más de {NAME_LEN} caracteres: {nombre}")
        crudo = open(os.path.join(carpeta, reales[nombre]), "rb").read()
        comp = bytearray(zlib.compress(crudo, 9))
        comp[0] ^= K_DATA0
        bloques.append((nombre, bytes(comp), len(crudo)))

    n = len(bloques)
    datos_desde = INFO_OFFSET + INFO_LEN * n
    total = datos_desde + sum(len(c) for _, c, _ in bloques)
    with open(salida, "wb") as f:
        f.write(b"\0")
        f.write(struct.pack("<ih", total ^ K_FILE_SIZE, n ^ K_NUM_FILES))
        f.write(b"\0\0")
        pos = datos_desde
        for nombre, comp, unc in bloques:
            f.write(struct.pack("<ii", (pos - DATA_DELTA) ^ K_START, len(comp) ^ K_SIZE))
            f.write(_xor_name(nombre.ljust(NAME_LEN).encode("latin-1")))
            f.write(struct.pack("<i", unc ^ K_UNCOMPRESSED))
            pos += len(comp)
        for _, comp, _ in bloques:
            f.write(comp)
    return n


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    cmd = argv[1]
    if cmd == "listar" and len(argv) == 3:
        blob = open(argv[2], "rb").read()
        size, ents = leer_indice(blob)
        print(f"{len(ents)} archivos, tamaño declarado {size}, real {len(blob)}")
        for name, start, comp, unc in ents:
            print(f"{name:32} inicio={start} comp={comp} orig={unc}")
        return 0
    if cmd == "extraer" and len(argv) == 5:
        blob = open(argv[2], "rb").read()
        for name, start, comp, unc in leer_indice(blob)[1]:
            if name == argv[3].lower():
                open(argv[4], "wb").write(extraer(blob, start, comp, unc))
                return 0
        print("No está", file=sys.stderr)
        return 1
    if cmd == "armar" and len(argv) == 5:
        n = armar(argv[2], argv[3], argv[4])
        print(f"{argv[4]}: {n} archivos, {os.path.getsize(argv[4])} bytes")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
