#!/usr/bin/env python3
"""D-561: manda los mails del juego (el código para entrar a la cuenta).

    servicio.py [CARPETA]        (por defecto /var/lib/coverao/Correos)

El servidor (`ao-game/src/codigos.rs`) deja `<hora>-<n>.mail`: la dirección, el asunto y el texto, uno por renglón. Acá se
manda y se borra. Mientras pueda mandar toca `CARPETA/servicio` cada 20 segundos: sin eso, el juego no le pide código a nadie.

La casilla se lee de la credencial `correo` de systemd (`/etc/coverao/correo.conf`, ver deploy/CORREO.md):

    servidor=smtp.gmail.com
    puerto=587
    usuario=la-casilla@gmail.com
    clave=...
    de=la-casilla@gmail.com
"""
import email.utils
import os
import re
import smtplib
import ssl
import sys
import time
from email.message import EmailMessage

DIRECCION = re.compile(r'[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+')
# Un código vale 10 minutos: después no sirve mandarlo.
VENCE = 10 * 60
INTENTOS = 3
REVISAR = 5 * 60


def leer_config(p):
    c = {'puerto': '587'}
    with open(p, encoding='utf-8') as f:
        for r in f:
            k, igual, v = r.strip().partition('=')
            if igual and not k.startswith('#'):
                c[k.strip()] = v.strip()
    c.setdefault('de', c.get('usuario', ''))
    falta = [k for k in ('servidor', 'usuario', 'clave', 'de') if not c.get(k)]
    if falta:
        raise ValueError('falta ' + ', '.join(falta))
    return c


def conectar(c):
    """Siempre cifrado: por el 465 desde el principio; por los demás, con STARTTLS."""
    seguro = ssl.create_default_context()
    puerto = int(c['puerto'])
    if puerto == 465:
        s = smtplib.SMTP_SSL(c['servidor'], puerto, timeout=20, context=seguro)
    else:
        s = smtplib.SMTP(c['servidor'], puerto, timeout=20)
        s.starttls(context=seguro)
    try:
        s.login(c['usuario'], c['clave'])
    except Exception:
        s.close()
        raise
    return s


def leer(p):
    with open(p, encoding='utf-8') as f:
        para, asunto, texto = f.read(8000).split('\n', 2)
    if not DIRECCION.fullmatch(para):
        raise ValueError('dirección inválida')
    return para, asunto, texto


def armar(de, para, asunto, texto):
    m = EmailMessage()
    m['From'] = email.utils.formataddr(('LegionAO', de))
    m['To'] = para
    m['Subject'] = asunto
    m['Date'] = email.utils.formatdate()
    m['Message-ID'] = email.utils.make_msgid(domain=de.rpartition('@')[2])
    m['Auto-Submitted'] = 'auto-generated'
    m.set_content(texto)
    return m


class Servicio:
    def __init__(self, carpeta, config):
        self.carpeta, self.c = carpeta, config
        self.anda = None
        self.revisar_en = self.latido_en = 0.0
        self.fallos = {}

    def estado(self, anda, que):
        """Anota sólo cuando cambia. Sin poder mandar, el juego deja de pedir el código."""
        if anda != self.anda:
            print(que, flush=True)
        self.anda = anda
        if not anda:
            self.latido_en = 0.0
            try:
                os.remove(os.path.join(self.carpeta, 'servicio'))
            except FileNotFoundError:
                pass

    def latir(self):
        if self.anda and time.time() >= self.latido_en:
            with open(os.path.join(self.carpeta, 'servicio'), 'w', encoding='ascii') as f:
                f.write('1')
            self.latido_en = time.time() + 20

    def pendientes(self):
        return sorted(f for f in os.listdir(self.carpeta) if f.endswith('.mail'))

    def sacar(self, f):
        self.fallos.pop(f, None)
        os.remove(os.path.join(self.carpeta, f))

    def vuelta(self):
        """Manda lo que haya. Sin mails, cada tanto se fija que la casilla siga andando."""
        ahora = time.time()
        for f in self.pendientes():
            if ahora - os.path.getmtime(os.path.join(self.carpeta, f)) > VENCE:
                print(f'{f}: venció sin mandarse', flush=True)
                self.sacar(f)
        cola = self.pendientes()
        if not cola and ahora < self.revisar_en:
            return
        # Si no anda, no insiste a cada segundo.
        self.revisar_en = ahora + (REVISAR if self.anda else 30)
        if self.anda is False and ahora < getattr(self, 'esperar', 0):
            return
        try:
            s = conectar(self.c)
        except Exception as e:  # noqa: BLE001
            self.esperar = ahora + 30
            self.estado(False, f'NO se pueden mandar mails: {type(e).__name__} {str(e)[:200]}')
            return
        self.estado(True, 'Mandando mails con ' + self.c['servidor'])
        self.revisar_en = ahora + REVISAR
        try:
            for f in cola:
                self.mandar(s, f)
                self.latir()
        finally:
            try:
                s.quit()
            except (smtplib.SMTPException, OSError):
                pass

    def mandar(self, s, f):
        try:
            para, asunto, texto = leer(os.path.join(self.carpeta, f))
            s.send_message(armar(self.c['de'], para, asunto, texto))
            print(f'{f}: mandado', flush=True)
            self.sacar(f)
        except (ValueError, UnicodeError, smtplib.SMTPRecipientsRefused) as e:
            # Ni la dirección ni el código van al registro.
            print(f'{f}: no se puede mandar ({type(e).__name__})', flush=True)
            self.sacar(f)
        except (smtplib.SMTPException, OSError) as e:
            self.fallos[f] = self.fallos.get(f, 0) + 1
            print(f'{f}: falló {self.fallos[f]} de {INTENTOS} ({type(e).__name__} {getattr(e, "smtp_code", "")})', flush=True)
            if self.fallos[f] >= INTENTOS:
                self.sacar(f)

    def siempre(self):
        while True:
            try:
                self.vuelta()
                self.latir()
            except OSError as e:
                print(f'ERROR {e}', flush=True)
            time.sleep(1)


def main():
    carpeta = sys.argv[1] if len(sys.argv) > 1 else '/var/lib/coverao/Correos'
    os.umask(0o077)
    os.makedirs(carpeta, exist_ok=True)
    try:
        c = leer_config(os.path.join(os.environ['CREDENTIALS_DIRECTORY'], 'correo'))
    except (KeyError, OSError, ValueError) as e:
        print(f'NO se pueden mandar mails: configuración: {e}', flush=True)
        return 1
    Servicio(carpeta, c).siempre()


if __name__ == '__main__':
    sys.exit(main())
