#!/usr/bin/env python3
"""D-627 (P-292): baja los sonidos de un plan que quedaron más fuertes que los hechizos y les corta la cola que no se oye.

`generar.py` empareja el volumen medio, pero uno agudo o con un golpe seco se siente más fuerte igual. Acá se mide como oye
una persona (ponderación A, los 100 ms más fuertes) y al que pasa de TOPE se lo baja. Nunca sube ninguno. Los hechizos de P-257
están entre -11 y -20; éstos son secundarios, así que el tope queda por debajo del medio (-14). Se puede volver a correr.

Uso: python3 nivelar.py PLAN [--revisar]
"""
import json
import sys
import wave
from pathlib import Path

import numpy as np

AQUI = Path(__file__).resolve().parent
WAV = AQUI.parents[2] / "cliente-editado" / "WAV"
HZ, TOPE, COLA = 22050, -16.0, -48.0


def leer(p):
    with wave.open(str(p)) as w:
        assert (w.getnchannels(), w.getsampwidth(), w.getframerate()) == (1, 2, HZ), p
        return np.frombuffer(w.readframes(w.getnframes()), "<i2") / 32768


def db(v):
    return 20 * np.log10(max(float(v), 1e-9))


def nivel(x):
    """Los 100 ms más fuertes, con ponderación A."""
    f2 = np.fft.rfftfreq(len(x), 1 / HZ) ** 2
    peso = 1.2589 * 12194**2 * f2**2 / ((f2 + 20.6**2) * np.sqrt((f2 + 107.7**2) * (f2 + 737.9**2)) * (f2 + 12194**2))
    a = np.fft.irfft(np.fft.rfft(x) * peso, len(x))
    v = HZ // 10
    return max(db(np.sqrt((a[i:i + v] ** 2).mean())) for i in range(0, max(1, len(a) - v), v // 5))


def sin_cola(x):
    """Hasta el último pedacito que se oye, con un fundido de 80 ms."""
    v = HZ // 50
    oye = [i for i in range(0, len(x), v) if db(np.sqrt((x[i:i + v] ** 2).mean())) > COLA]
    fin = oye[-1] + v + HZ * 6 // 100
    if fin >= len(x) - v:
        return x
    x = x[:fin].copy()
    f = min(len(x), HZ * 8 // 100)
    x[-f:] *= np.linspace(1, 0, f)
    return x


def main():
    plan = json.loads((AQUI / sys.argv[1]).read_text(encoding="utf-8"))
    mal = 0
    for n, _, _, nombre, *_ in plan:
        x = leer(WAV / f"{n}.wav")
        antes = nivel(x)
        if "--revisar" in sys.argv:
            mal += antes > TOPE + 0.3
        elif antes > TOPE + 0.3:
            x = sin_cola(x * 10 ** ((TOPE - antes) / 20))
            with wave.open(str(WAV / f"{n}.wav"), "wb") as w:
                w.setnchannels(1)
                w.setsampwidth(2)
                w.setframerate(HZ)
                w.writeframes(np.round(x * 32767).astype("<i2").tobytes())
        print(f"{n} {nombre}: {antes:.1f} -> {nivel(x):.1f} dB(A), {len(x) / HZ:.2f} s")
    sys.exit(1 if mal else 0)


if __name__ == "__main__":
    main()
