"""Música del cliente nuevo (P-100, C-214): genera las pistas con ElevenLabs y las deja listas.

    python3 musica.py generar <carpeta mp3> [pista...]   # pide las pistas (gasta créditos)
    python3 musica.py armar <carpeta mp3> [pista...]     # mp3 -> cliente-editado/Musica/*.ogg

`armar` recorta el silencio, suaviza el final, le baja los agudos, la deja en -26 LUFS (muy por
debajo de los efectos, pedido del dueño: "tiene que ser algo muy secundario") y agrega una pausa
antes de que se repita. La clave de la API la pone el proxy de la sesión; no va en el código.
"""
import json
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np

AQUI = os.path.dirname(os.path.abspath(__file__))
SALIDA = os.path.join(AQUI, '../../../cliente-editado/Musica')
LUFS = -26.0
HZ = 44100

FONDO = ' Background music for a classic 2D fantasy online role-playing game from the early 2000s; it must stay in the background: soft, sparse, unobtrusive, low intensity, narrow dynamic range. Instrumental, no vocals, no modern drums, no synth leads, no trailer hits, no crescendos. Starts immediately without a fade-in and ends on the same chord it starts with so it can loop.'
PELEA = ' Background combat music for a classic 2D fantasy online role-playing game from the early 2000s: rhythmic and driving but still discreet, played softly, narrow dynamic range, never epic or loud. Instrumental, no vocals, no modern drum kit, no synth leads, no trailer hits, no crescendos. Starts immediately without a fade-in and ends as it starts so it can loop.'

# pista: (pedido, estilo, segundos de pausa antes de repetir)
PISTAS = {
    'ullathorpe': ('Instrumental medieval fantasy town theme for a classic 2D online role-playing game from the early 2000s. Warm and welcoming, calm walking tempo around 90 BPM, D dorian. Lute and nylon guitar arpeggios carry the harmony, a wooden recorder plays a memorable, singable melody, answered by a solo fiddle; soft hand drum and light tambourine, gentle low strings underneath. Nostalgic, cozy market-square mood. No vocals, no modern drums, no big trailer hits. Even dynamics from start to end, starts immediately without a fade-in and ends on the same chord it starts with so it can loop.', '', 6),
    'nix': ('Calm seaside medieval city theme, 84 BPM, G mixolydian. Celtic harp arpeggios like small waves, a low whistle plays a simple memorable melody, soft viola answers, very light hand drum.', FONDO, 6),
    'banderbill': ('Noble imperial capital theme, 76 BPM, B flat major. Gentle harpsichord and lute figures, warm viol consort, a soft distant french horn carries a dignified, memorable melody.', FONDO, 6),
    'arghal': ('Quiet island harbour town theme with a northern celtic flavour, 92 BPM, E dorian. Small fiddle and wooden flute trade a lilting melody in 6/8 over cittern strums and a very soft bodhran.', FONDO, 6),
    'suramei': ('Republican river city theme, 88 BPM, A minor. Hammered dulcimer ostinato, plucked double bass, solo cello with a thoughtful, memorable melody, light shaker.', FONDO, 6),
    'illiandor': ('Elven woodland city theme, 80 BPM, D lydian. Delicate harp and celesta, airy wooden flute melody, soft sustained strings like mist between trees.', FONDO, 6),
    'lindos': ('Peaceful town beside an old abbey, 72 BPM, F major, modal. Psaltery and lute, soft portative organ, a tender viola da gamba melody, occasional distant small bell.', FONDO, 6),
    'rinkel': ('Desert oasis trading town theme, 90 BPM, D phrygian dominant. Oud carries a relaxed memorable melody, ney flute answers, soft frame drum and tiny finger cymbals.', FONDO, 6),
    'orac': ('Brooding city of outlaws and dark knights, 70 BPM, C minor. Low cello and bass viol drone, muted dulcimer pattern, a mournful duduk melody, slow soft low drum. Menacing but calm.', FONDO, 6),
    'nueva_esperanza': ('Small hopeful port village theme, 100 BPM, C major, 3/4 waltz. Concertina and nylon guitar, a light violin melody, soft tambourine. Humble and warm.', FONDO, 6),
    'tiama': ('Lonely frozen town theme, 72 BPM, B minor. Music box and bell-like celesta, soft bowed psaltery, a slow recorder melody, airy cold strings.', FONDO, 6),
    'fuerte': ('Military outpost at rest, 84 BPM, D minor. Very soft field drum pattern, low strings pizzicato, a restrained muted horn and fife melody. Watchful, not heroic.', FONDO, 6),
    'campo': ('Walking through a quiet forest and open fields, 84 BPM, G major. Fingerpicked lute, wooden recorder phrases with long rests between them, soft low strings. Curious and peaceful.', FONDO, 6),
    'llanura': ('Travelling far roads through wild lonely lands, 80 BPM, A dorian. Sparse nylon guitar, bass recorder melody with long pauses, soft hurdy-gurdy drone, faint hand drum.', FONDO, 6),
    'mar': ('Sailing on a calm open sea, 6/8 at slow tempo, D major. Rolling harp and guitar, a soft concertina and low whistle melody with long rests, gentle swells of strings.', FONDO, 6),
    'desierto': ('Crossing an empty desert, 74 BPM, E phrygian. Sparse oud notes, breathy ney flute phrases with long silences, soft frame drum heartbeat, warm low drone.', FONDO, 6),
    'nieve': ('Snowfields and frozen seas, 66 BPM, F sharp minor. Sparse harp harmonics and celesta, thin high strings, a slow lonely wooden flute.', FONDO, 6),
    'dungeon': ('Exploring and fighting in a dungeon, steady 104 BPM, D minor. Interlocking soft hand drums and tom ostinato, plucked low strings riff, dulcimer pattern, short bass recorder motifs.', PELEA, 1.5),
    'catacumbas': ('Fighting the undead in catacombs, steady 108 BPM, C minor. Muted frame drums and wooden percussion groove, col legno strings pulse, low bassoon riff, eerie psaltery motif.', PELEA, 1.5),
    'inframundo': ('Underworld full of demons, steady 112 BPM, C phrygian. Deep soft tribal drums ostinato, bowed low strings riff, muted metal percussion, dark duduk motif.', PELEA, 1.5),
    'profundo': ('Lair of powerful bosses in an ancient temple, steady 116 BPM, E minor. Tight soft taiko and frame drum groove, staccato cellos and violas ostinato, muted low brass short notes.', PELEA, 1.5),
    'arena': ('Duel in an arena, steady 120 BPM, A minor. Quick frame drums and tambourine groove, staccato fiddle and cello riff, plucked lute ostinato.', PELEA, 1.5),
    'inicio': ('Title screen theme of a legendary medieval realm, 72 BPM, D minor to D major. Solo lute opens, then warm viols and a wooden flute with a noble, nostalgic, memorable melody.', FONDO, 6),
}


def generar(nombre, carpeta):
    pedido, estilo, _ = PISTAS[nombre]
    destino = os.path.join(carpeta, nombre + '.mp3')
    cuerpo = {'prompt': pedido + estilo, 'music_length_ms': 90000, 'model_id': 'music_v1',
              'force_instrumental': True}
    r = subprocess.run(
        ['curl', '-sS', '-m', '150', '-X', 'POST',
         'https://api.elevenlabs.io/v1/music?output_format=mp3_44100_192',
         '-H', 'Content-Type: application/json', '-d', json.dumps(cuerpo), '-o', destino,
         '-w', '%{http_code} %{content_type}'], capture_output=True, text=True)
    return nombre, r.stdout


def leer(ruta):
    b = subprocess.run(['ffmpeg', '-v', 'error', '-i', ruta, '-af', 'treble=g=-4:f=4500', '-ac', '2',
                        '-ar', str(HZ), '-f', 'f32le', '-'], capture_output=True, check=True).stdout
    return np.frombuffer(b, dtype=np.float32).reshape(-1, 2).copy()


def lufs(ruta):
    e = subprocess.run(['ffmpeg', '-hide_banner', '-nostats', '-i', ruta, '-af', 'ebur128', '-f',
                        'null', '-'], capture_output=True, text=True).stderr
    return float(re.findall(r'I:\s+(-?[\d.]+) LUFS', e)[-1])


def armar(nombre, carpeta):
    ruta = os.path.join(carpeta, nombre + '.mp3')
    x = leer(ruta) * 10 ** ((LUFS - lufs(ruta)) / 20)
    paso = HZ // 20
    db = 20 * np.log10(np.sqrt((x[:len(x) // paso * paso].reshape(-1, paso * 2) ** 2).mean(1)) + 1e-9)
    suena = np.nonzero(db > LUFS - 32)[0]
    x = x[suena[0] * paso:(suena[-1] + 1) * paso]
    corte_seco = db[suena[-1] - 20:suena[-1]].mean() > LUFS - 12
    entra, sale = int(HZ * 0.4), int(HZ * (5 if corte_seco else 1))
    x[:entra] *= np.linspace(0, 1, entra)[:, None] ** 2
    x[-sale:] *= np.linspace(1, 0, sale)[:, None] ** 2
    x = np.vstack([x, np.zeros((int(HZ * PISTAS[nombre][2]), 2), np.float32)])
    os.makedirs(SALIDA, exist_ok=True)
    ogg = os.path.join(SALIDA, nombre + '.ogg')
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(HZ), '-ac', '2', '-i', '-',
                    '-map_metadata', '-1', '-c:a', 'libvorbis', '-q:a', '1', ogg],
                   input=x.astype(np.float32).tobytes(), check=True)
    return nombre, f'{len(x) / HZ:.1f} s, {os.path.getsize(ogg) // 1024} KB, {lufs(ogg)} LUFS' + (
        ', cortaba en seco' if corte_seco else '')


if __name__ == '__main__':
    accion = {'generar': generar, 'armar': armar}[sys.argv[1]]
    with ThreadPoolExecutor(2) as ex:
        for r in ex.map(lambda n: accion(n, sys.argv[2]), sys.argv[3:] or PISTAS):
            print(*r, flush=True)
