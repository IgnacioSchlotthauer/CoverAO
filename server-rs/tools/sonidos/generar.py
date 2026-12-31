#!/usr/bin/env python3
"""Genera los sonidos de D-448 con ElevenLabs (POST /v1/sound-generation).

Lee plan_d448.json (tipo, a qué se aplica, nombre, sonido de respaldo, segundos, prompt),
numera desde 400 en ese orden y deja cliente-editado/WAV/<n>.wav en el formato de los
sonidos nuevos (PCM 16 bits mono 22050 Hz, sin silencio, ~-15 dB medio, pico -1,4 dB, fundido
de 80 ms). Registra cada generación en registro_d448.jsonl (prompt, duración, créditos).
La clave la pone el proxy (cabecera xi-api-key): este script no la lee ni la manda.

Uso: python3 -I generar.py [desde] [hasta]   (índices del plan; vuelve a generar sólo los que
faltan en cliente-editado/WAV).
"""
import json, subprocess, sys, time, urllib.error, urllib.request
from pathlib import Path

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parents[2]
WAV = RAIZ / "cliente-editado" / "WAV"
CRUDO = Path(sys.argv[3]) if len(sys.argv) > 3 else AQUI / "crudo"
PRIMERO = 400
API = "https://api.elevenlabs.io/v1"
SUFIJO = ", short game sound effect, no music"


def creditos():
    with urllib.request.urlopen(API + "/user/subscription", timeout=60) as r:
        d = json.load(r)
    return d["character_count"], d["character_limit"]


def generar(prompt, seg):
    for intento in range(6):
        try:
            return _generar(prompt, seg)
        except urllib.error.HTTPError as e:
            if e.code != 429 or intento == 5:
                raise
            time.sleep(10 * (intento + 1))


def _generar(prompt, seg):
    cuerpo = json.dumps({"text": prompt, "duration_seconds": seg, "prompt_influence": 0.6}).encode()
    req = urllib.request.Request(API + "/sound-generation", data=cuerpo, method="POST",
                                 headers={"Content-Type": "application/json", "Accept": "audio/mpeg"})
    with urllib.request.urlopen(req, timeout=180) as r:
        return r.read()


def media_db(p):
    out = subprocess.run(["ffmpeg", "-hide_banner", "-i", str(p), "-af", "volumedetect", "-f", "null", "-"],
                         capture_output=True, text=True).stderr
    for l in out.splitlines():
        if "mean_volume" in l:
            return float(l.split(":")[1].split()[0])
    raise RuntimeError(out)


def convertir(mp3, destino):
    tmp = destino.with_suffix(".tmp.wav")
    # Mono 22050, sin silencio al principio ni al final.
    recorte = ("silenceremove=start_periods=1:start_threshold=-45dB,areverse,"
               "silenceremove=start_periods=1:start_threshold=-45dB,areverse")
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(mp3), "-ac", "1", "-ar", "22050",
                    "-af", recorte, "-c:a", "pcm_s16le", str(tmp)], check=True)
    ganancia = -15.0 - media_db(tmp)
    dur = float(subprocess.run(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of",
                                "csv=p=0", str(tmp)], capture_output=True, text=True).stdout)
    fade = max(0.0, dur - 0.08)
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(tmp), "-af",
                    f"volume={ganancia:.2f}dB,alimiter=limit=0.85:level=false,afade=t=out:st={fade:.3f}:d=0.08",
                    "-ac", "1", "-ar", "22050", "-c:a", "pcm_s16le", "-map_metadata", "-1", "-fflags", "+bitexact",
                    str(destino)], check=True)
    tmp.unlink()
    return round(dur, 2)


def main():
    plan = json.loads((AQUI / "plan_d448.json").read_text())
    desde = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    hasta = int(sys.argv[2]) if len(sys.argv) > 2 else len(plan)
    CRUDO.mkdir(parents=True, exist_ok=True)
    reg = open(AQUI / "registro_d448.jsonl", "a", encoding="utf-8")
    usado, limite = creditos()
    for i in range(desde, hasta):
        tipo, que, nombre, respaldo, seg, prompt = plan[i]
        n = PRIMERO + i
        destino = WAV / f"{n}.wav"
        if destino.exists():
            continue
        texto = prompt + SUFIJO
        mp3 = CRUDO / f"{n}.mp3"
        if not mp3.exists():
            mp3.write_bytes(generar(texto, seg))
            time.sleep(0.5)
        dur = convertir(mp3, destino)
        # La API cobra 20 créditos por segundo pedido; el contador de la suscripción se
        # actualiza con retraso, así que el total real se mide al final.
        fila = {"wav": n, "tipo": tipo, "que": que, "nombre": nombre, "respaldo": respaldo,
                "segundos_pedidos": seg, "segundos": dur, "creditos": round(seg * 20),
                "prompt": texto}
        reg.write(json.dumps(fila, ensure_ascii=False) + "\n")
        reg.flush()
        print(n, nombre, dur, "s", flush=True)
    time.sleep(20)
    fin, limite = creditos()
    print("créditos usados en esta corrida:", fin - usado, "quedan", limite - fin)


if __name__ == "__main__":
    main()
