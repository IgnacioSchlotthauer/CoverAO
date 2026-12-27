#!/usr/bin/env python3
"""Pruebas del servicio de mails, con un servidor de mentira (no manda nada)."""
import contextlib
import io
import os
import smtplib
import tempfile
import unittest
from unittest import mock

import servicio

CONFIG = {'servidor': 's', 'puerto': '587', 'usuario': 'u@x.com', 'clave': 'k', 'de': 'juego@x.com'}
MAIL = 'ana@example.com\n123456 es tu código\nTu código es 123456\n\nSaludos ñandú\n'


class Smtp:
    def __init__(self, falla=None):
        self.falla, self.mandados = falla, []

    def send_message(self, m):
        if self.falla:
            raise self.falla
        self.mandados.append(m)

    def quit(self):
        pass


class Pruebas(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.addCleanup(self.d.cleanup)
        self.s = servicio.Servicio(self.d.name, CONFIG)
        self.salida = io.StringIO()

    def dejar(self, nombre='1-1.mail', texto=MAIL, hace=0):
        p = os.path.join(self.d.name, nombre)
        with open(p, 'w', encoding='utf-8') as f:
            f.write(texto)
        if hace:
            os.utime(p, (os.path.getmtime(p) - hace,) * 2)

    def vuelta(self, smtp):
        c = mock.Mock(side_effect=smtp) if isinstance(smtp, Exception) else mock.Mock(return_value=smtp)
        with mock.patch.object(servicio, 'conectar', c), contextlib.redirect_stdout(self.salida):
            self.s.vuelta()
            self.s.latir()
        return c.call_count

    def archivos(self):
        return sorted(os.listdir(self.d.name))

    def test_manda_y_borra(self):
        self.dejar()
        smtp = Smtp()
        self.vuelta(smtp)
        m = smtp.mandados[0]
        self.assertEqual((m['To'], m['Subject'], m['From']), ('ana@example.com', '123456 es tu código', 'LegionAO <juego@x.com>'))
        self.assertIn('Saludos ñandú', m.get_content())
        self.assertEqual(self.archivos(), ['servicio'])
        # Ni la dirección ni el código quedan en el registro.
        self.assertNotIn('ana', self.salida.getvalue())
        self.assertNotIn('123456', self.salida.getvalue())
        # Sin nada para mandar no se conecta a cada rato.
        self.assertEqual(self.vuelta(smtp), 0)

    def test_sin_casilla_no_late(self):
        self.vuelta(Smtp())
        self.assertEqual(self.archivos(), ['servicio'])
        self.dejar()
        self.vuelta(smtplib.SMTPAuthenticationError(535, b'mal'))
        self.assertEqual(self.archivos(), ['1-1.mail'])
        self.assertIn('NO se pueden mandar', self.salida.getvalue())
        self.assertEqual(self.vuelta(Smtp()), 0)  # espera antes de insistir

    def test_direccion_mala_o_rechazada(self):
        self.dejar('1-1.mail', 'ana@example.com, otro@x.com\na\nb')
        self.dejar('1-2.mail', 'nada')
        self.dejar('1-3.mail')
        smtp = Smtp(smtplib.SMTPRecipientsRefused({'ana@example.com': (550, b'no')}))
        self.vuelta(smtp)
        self.assertEqual((self.archivos(), smtp.mandados), (['servicio'], []))

    def test_reintenta_y_se_cansa(self):
        self.dejar()
        for quedan in (['1-1.mail', 'servicio'], ['1-1.mail', 'servicio'], ['servicio']):
            self.vuelta(Smtp(smtplib.SMTPServerDisconnected('x')))
            self.assertEqual(self.archivos(), quedan)

    def test_vencido(self):
        self.dejar(hace=700)
        smtp = Smtp()
        self.vuelta(smtp)
        self.assertEqual((self.archivos(), smtp.mandados), (['servicio'], []))

    def test_config(self):
        p = os.path.join(self.d.name, 'c')
        with open(p, 'w', encoding='utf-8') as f:
            f.write('# casilla\nservidor=s\nusuario = u@x.com\nclave=a=b c\n')
        c = servicio.leer_config(p)
        self.assertEqual((c['clave'], c['de'], c['puerto']), ('a=b c', 'u@x.com', '587'))
        with open(p, 'w', encoding='utf-8') as f:
            f.write('servidor=s\n')
        with self.assertRaises(ValueError):
            servicio.leer_config(p)


if __name__ == '__main__':
    unittest.main()
