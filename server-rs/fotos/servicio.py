#!/usr/bin/env python3
"""D-554: dibuja con PixelLab las caras de los jugadores que mandaron su foto desde el juego.

    servicio.py [CARPETA]        (por defecto /var/lib/coverao/Fotos)

El servidor (`ao-game/src/fotos.rs`) deja `<compra>-<n>.foto`; acá se hace `<compra>-<n>.cara`, o
`<compra>-<n>.error` con lo que hay que decirle al jugador, y se borra la foto. Mientras pueda dibujar toca
`CARPETA/servicio` cada 20 segundos: sin eso, la tienda dice que la cara la hace el staff.

La clave de PixelLab se lee de la credencial `pixellab` de systemd (`/etc/coverao/pixellab.clave`, ver
deploy/FOTOS.md). No se escribe en ningún lado, y las fotos tampoco.
"""
import os
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

from PIL import Image

import dibujar

LADO = 256
LARGO = LADO * LADO * 3 // 2
A_LA_VEZ = 2
# Con menos que esto no se empieza otra (una cara cuesta 11, o 21 si hay que repetir la cabeza).
MINIMO = 21.2
SE_PUDO_NO = 'No se pudo dibujar tu foto. No perdiste el intento: probá de nuevo en un rato.'


def leer(b):
    """La foto de `ao-protocol/src/foto.rs`: la raza y la imagen."""
    if b[:5] != b'FOTO1' or len(b) != 6 + LARGO or not 1 <= b[5] <= len(dibujar.RAZAS):
        raise ValueError('foto inválida')
    y, c = b[6:6 + LADO * LADO], b[6 + LADO * LADO:]
    m = LADO // 2
    planos = [Image.frombytes('L', (LADO, LADO), y)]
    planos += [Image.frombytes('L', (m, m), c[k * m * m:(k + 1) * m * m]).resize((LADO, LADO), Image.Resampling.BILINEAR) for k in (0, 1)]
    return dibujar.RAZAS[b[5] - 1], Image.merge('YCbCr', planos).convert('RGB')


def dejar(p, b):
    with open(p + '.nuevo', 'wb') as f:
        f.write(b)
    os.replace(p + '.nuevo', p)


class Servicio:
    def __init__(self, carpeta, clave):
        self.carpeta, self.clave = carpeta, clave
        self.revisar_en = 0.0
        self.anda = False

    def hacer(self, base):
        p = os.path.join(self.carpeta, base)
        t = time.time()
        try:
            if os.path.exists(p + '.cara'):  # se cortó justo antes de borrar la foto
                return
            os.utime(p + '.foto')  # el servidor espera 15 minutos desde ahora, no desde que llegó
            with open(p + '.foto', 'rb') as f:
                raza, foto = leer(f.read())
            r = dibujar.rasgos(foto, self.clave)
            with ThreadPoolExecutor(1) as x:
                ret = x.submit(dibujar.retrato, foto, self.clave)
                hoja = dibujar.cabeza(r, raza, self.clave)
                dejar(p + '.cara', dibujar.cara(hoja, ret.result()))
            print(f'{base}: lista en {time.time() - t:.0f} s', flush=True)
        except dibujar.Rechazada as e:
            print(f'{base}: rechazada', flush=True)
            dejar(p + '.error', str(e).encode())
        except Exception as e:  # noqa: BLE001 (cualquier falla se le avisa al jugador)
            print(f'{base}: ERROR {e}', flush=True)
            if getattr(e, 'sin_saldo', False):
                self.revisar_en = 0.0
            dejar(p + '.error', SE_PUDO_NO.encode())
        finally:
            if os.path.exists(p + '.foto'):
                os.remove(p + '.foto')

    def revisar(self):
        """¿Se puede dibujar? Cada 10 minutos, o cada 1 si no."""
        try:
            quedan = dibujar.saldo(self.clave)
            anda, m = quedan >= MINIMO, f'quedan {quedan:.0f} generaciones de PixelLab'
        except dibujar.NoSePudo as e:
            anda, m = False, str(e)
        if anda != self.anda or not anda:
            print(('Dibujando fotos: ' if anda else 'NO se pueden dibujar fotos: ') + m, flush=True)
        self.anda = anda
        self.revisar_en = time.monotonic() + (600 if anda else 60)

    def latido(self):
        while True:
            if time.monotonic() >= self.revisar_en:
                self.revisar()
            p = os.path.join(self.carpeta, 'servicio')
            if self.anda:
                with open(p, 'wb'):
                    pass
                os.utime(p)
            elif os.path.exists(p):
                os.remove(p)
            time.sleep(20)

    def pendientes(self):
        v = {n[:-5]: os.path.getmtime(os.path.join(self.carpeta, n)) for n in os.listdir(self.carpeta) if n.endswith('.foto')}
        return sorted(v, key=v.get)

    def correr(self):
        threading.Thread(target=self.latido, daemon=True).start()
        en_curso = set()
        with ThreadPoolExecutor(A_LA_VEZ) as x:
            while True:
                try:
                    nuevas = [b for b in self.pendientes() if b not in en_curso]
                except FileNotFoundError:  # se borró justo una
                    nuevas = []
                for b in nuevas:
                    en_curso.add(b)
                    x.submit(self.hacer, b).add_done_callback(lambda _, b=b: en_curso.discard(b))
                time.sleep(1)


def main():
    carpeta = sys.argv[1] if len(sys.argv) > 1 else '/var/lib/coverao/Fotos'
    os.makedirs(carpeta, exist_ok=True)
    cred = os.path.join(os.environ.get('CREDENTIALS_DIRECTORY', ''), 'pixellab')
    clave = open(cred, encoding='ascii').read().strip() if os.path.isfile(cred) else None
    if sys.argv[2:] == ['--probar']:
        return print(f'Quedan {dibujar.saldo(clave):.0f} generaciones.')
    Servicio(carpeta, clave).correr()


if __name__ == '__main__':
    main()
