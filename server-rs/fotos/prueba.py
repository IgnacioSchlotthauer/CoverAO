#!/usr/bin/env python3
"""Pruebas del servicio de las caras con foto, con un PixelLab de mentira (no gasta nada)."""
import contextlib
import io
import json
import os
import pathlib
import tempfile
import unittest
from unittest import mock

from PIL import Image

import dibujar
import retoque
import servicio

UNA_CARA = {'shows': 'a man', 'faces': 1, 'small_child': False, 'hair_color': 'brown', 'hair_length': 'short', 'hair_style': 'curly',
            'facial_hair': 'none', 'facial_hair_color': None, 'skin_color': 'tan', 'eye_color': 'green', 'glasses': 'none',
            'headwear': None, 'extra': ''}


def foto(raza=1, y=76, cb=85, cr=255):
    """La que manda el juego: toda roja (los valores de la prueba de `ao-protocol/src/foto.rs`)."""
    return b'FOTO1' + bytes([raza]) + bytes([y]) * 256 ** 2 + bytes([cb]) * 128 ** 2 + bytes([cr]) * 128 ** 2


def puntos(im):
    b = im.tobytes()
    return [tuple(b[i:i + 4]) for i in range(0, len(b), 4)]


class PixelLab:
    """Contesta como la API. `ve`: lo que dice de la foto."""

    def __init__(self, ve=None, falla=None, falta=2, incompletas=0):
        self.ve, self.falla, self.falta, self.pedidos, self.incompletas = ve or UNA_CARA, falla, falta, [], incompletas

    def __call__(self, ruta, cuerpo=None, clave=None, intentos=4):
        self.pedidos.append((ruta, cuerpo, clave))
        if self.falla:
            raise self.falla
        if ruta == '/image-to-text':
            return {'text': 'Claro:\n```json\n' + json.dumps(self.ve) + '\n```'}
        if ruta == '/edit-images-v2':
            return {'background_job_id': 'x1'}
        if ruta == '/background-jobs/x1':
            self.falta -= 1
            im = [dibujar.b64(Image.new('RGBA', (64, 64), (200, 40 * k, 30, 255 if self.incompletas <= 0 else 0))) for k in range(4)]
            self.incompletas -= self.falta <= 0
            return {'status': 'completed', 'last_response': {'images': im}} if self.falta <= 0 else {'status': 'processing'}
        if ruta == '/image-to-pixelart':
            return {'image': dibujar.b64(Image.new('RGBA', (96, 96), (10, 200, 30, 255)))}
        return {'subscription': {'generations': 500.5}}


class Pruebas(unittest.TestCase):
    def hacer(self, api, contenido=None):
        """Lo que queda en la carpeta después de atender una foto."""
        with tempfile.TemporaryDirectory() as d, mock.patch.object(dibujar, 'pedir', api), mock.patch('time.sleep'), \
                contextlib.redirect_stdout(io.StringIO()):
            with open(os.path.join(d, '7-1.foto'), 'wb') as f:
                f.write(contenido or foto())
            s = servicio.Servicio(d, 'k')
            s.revisar_en = 99.0
            self.assertEqual(s.pendientes(), ['7-1'])
            s.hacer('7-1')
            self.revisar_en = s.revisar_en
            return {p.name: p.read_bytes() for p in pathlib.Path(d).iterdir()}

    def test_lee_la_foto_del_juego(self):
        raza, im = servicio.leer(foto(raza=6))
        self.assertEqual((raza, im.size), ('orco', (256, 256)))
        r, g, b = im.getpixel((128, 128))
        self.assertTrue(r > 250 and g < 6 and b < 6, (r, g, b))
        for mal in (b'', foto()[:-1], foto(raza=0), foto(raza=7), b'X' + foto()[1:]):
            with self.assertRaises(ValueError):
                servicio.leer(mal)

    def test_dibuja_y_borra_la_foto(self):
        api = PixelLab()
        q = self.hacer(api)
        self.assertEqual(list(q), ['7-1.cara'])
        c = q['7-1.cara']
        # La cabeza (64×16, unos pocos colores) y el retrato (1 color, 96×96).
        self.assertEqual((c[:5], len(c)), (b'CARA1', 5 + 1 + 3 * c[5] + 1024 + 1 + 3 + 9216))
        self.assertLess(c[5], 40)
        self.assertTrue(all(k == 'k' for _, _, k in api.pedidos))
        pedido = next(c for r, c, _ in api.pedidos if r == '/edit-images-v2')
        self.assertIn('short brown hair (curly), no beard, no moustache, tan skin, green eyes', pedido['description'])
        self.assertNotIn('None', pedido['description'])

    def test_los_anteojos_los_pone_el_retoque(self):
        for raza, dice in ((1, False), (6, True)):
            api = PixelLab({**UNA_CARA, 'glasses': 'thin frame', 'glasses_color': '#101010'})
            self.hacer(api, foto(raza=raza))
            pedido = next(c for r, c, _ in api.pedidos if r == '/edit-images-v2')
            self.assertEqual('glasses' in pedido['description'], dice)

    def test_una_cabeza_incompleta_se_pide_de_nuevo(self):
        for malas, pedidos in ((0, 1), (1, 2), (5, 2)):
            api = PixelLab(incompletas=malas)
            self.assertEqual(list(self.hacer(api)), ['7-1.cara'])
            self.assertEqual(sum(r == '/edit-images-v2' for r, _, _ in api.pedidos), pedidos)

    def test_retoque(self):
        """Sobre las cabezas de las que parte: el pelo toma el color, la barba aparece y no se sale de la cabeza."""
        for raza, forma in dibujar.BASES:
            hoja = Image.new('RGBA', (64, 16))
            for k, c in enumerate(dibujar.bases(raza, forma)):
                hoja.paste(c, (k * 16, 0))
            r = {k: str(v) if v else 'none' for k, v in UNA_CARA.items()}
            r.update(hair_length={'corto': 'short', 'largo': 'long', 'pelado': 'bald'}[forma], hair_hex='#3050c0', facial_hair_hex='none', skin_color='pale')
            sin = retoque.retocar(hoja, r, raza, forma)
            self.assertTrue(all(b[3] > 127 for a, b in zip(puntos(hoja), puntos(sin)) if a[3] > 127))
            nuca = [p for p in puntos(sin.crop((0, 2, 16, 10))) if p[3] > 127]
            azules = sum(p[2] > p[0] * 1.5 for p in nuca)
            self.assertEqual(azules * 2 > len(nuca), forma != 'pelado', (raza, forma, azules, len(nuca)))
            con = {b: retoque.retocar(hoja, {**r, 'facial_hair': b}, raza, forma) for b in retoque.BARBAS}
            cambia = {b: sum(x != y for x, y in zip(puntos(sin), puntos(i))) for b, i in con.items()}
            if raza in ('drow', 'orco'):
                self.assertEqual(set(cambia.values()), {0}, (raza, forma))
            else:
                self.assertTrue(0 < cambia['moustache'] < cambia['short beard'] <= cambia['full beard'], (raza, forma, cambia))
            # Con anteojos no queda negro puro, que en el juego es transparente.
            lentes = retoque.retocar(hoja, {**r, 'glasses': 'thick frame', 'glasses_color': '#000000'}, raza, forma)
            self.assertTrue(all(max(p[:3]) >= 8 for p in puntos(lentes) if p[3] > 127) or raza in ('drow', 'orco'))

    def test_fotos_que_no_sirven(self):
        for ve, dice in (({'faces': 0}, 'ninguna cara'), ({'faces': 3}, 'más de una'), ({'small_child': True}, 'adulta')):
            api = PixelLab({**UNA_CARA, **ve})
            q = self.hacer(api)
            self.assertEqual(list(q), ['7-1.error'])
            self.assertIn(dice, q['7-1.error'].decode())
            self.assertIn('No perdiste el intento', q['7-1.error'].decode())
            # No se gasta en dibujarla.
            self.assertEqual([p[0] for p in api.pedidos], ['/image-to-text'])

    def test_si_falla_avisa(self):
        for api, contenido in ((PixelLab(falla=dibujar.NoSePudo('x', True)), None), (PixelLab(falta=999), None), (PixelLab({}), b'rota'),
                               (PixelLab({'faces': 'muchas'}), None)):
            q = self.hacer(api, contenido)
            self.assertEqual({k: v.decode() for k, v in q.items()}, {'7-1.error': servicio.SE_PUDO_NO})
            # Sin saldo o con la clave mal, se revisa enseguida.
            self.assertEqual(self.revisar_en, 0.0 if api.falla else 99.0)

    def test_sin_saldo_no_avisa_que_esta(self):
        with contextlib.redirect_stdout(io.StringIO()) as o:
            s = servicio.Servicio('.', None)
            for n, anda in ((500.0, True), (11.9, False), (30.0, True)):
                with mock.patch.object(dibujar, 'saldo', lambda _, n=n: n):
                    s.revisar()
                self.assertEqual(s.anda, anda)
        self.assertEqual([x.split(':')[0] for x in o.getvalue().splitlines()],
                         ['Dibujando fotos', 'NO se pueden dibujar fotos', 'Dibujando fotos'])

    def test_todas_las_cabezas(self):
        for raza, forma in dibujar.BASES:
            for c in dibujar.bases(raza, forma):
                self.assertEqual(c.size, (16, 16))
                self.assertGreater(sum(c.getchannel('A').histogram()[1:]), 40, (raza, forma))
        self.assertEqual({r for r, _ in dibujar.BASES}, set(dibujar.RAZAS))


if __name__ == '__main__':
    unittest.main()
