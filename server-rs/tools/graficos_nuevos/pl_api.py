"""Cliente mínimo de PixelLab (D-447). La clave la pone el proxy de la sesión: no se manda
ninguna cabecera de autorización. Cada llamada queda en `pixellab/rediseno/costos_pixellab.log`
(hora, tipo, endpoint, nombre, http, usage, saldo antes->después y el pedido sin imágenes)."""
import base64, io, json, os, time, threading, urllib.request
from PIL import Image

API = 'https://api.pixellab.ai/v1'
AQUI = os.path.dirname(os.path.abspath(__file__))
LOG = os.path.join(AQUI, 'pixellab', 'rediseno', 'costos_pixellab.log')
_lock = threading.Lock()
_saldo = [None]


def _req(path, body=None, timeout=180):
    data = None if body is None else json.dumps(body).encode()
    r = urllib.request.Request(API + path, data=data, method='GET' if body is None else 'POST',
                               headers={'Content-Type': 'application/json'})
    with urllib.request.urlopen(r, timeout=timeout) as resp:
        return resp.status, json.loads(resp.read())


def saldo():
    _, d = _req('/balance')
    return d['subscription']['generations']


def b64(im):
    buf = io.BytesIO(); im.save(buf, 'PNG')
    return {'type': 'base64', 'base64': base64.b64encode(buf.getvalue()).decode()}


def generar(endpoint, nombre, tipo, body, salida, reintentos=4):
    """Llama a `endpoint` y guarda la imagen en `salida` (PNG). No repite si ya existe."""
    if os.path.exists(salida):
        return Image.open(salida)
    sin_img = {k: v for k, v in body.items() if not isinstance(v, dict) or 'base64' not in v}
    intento = 0
    esperas = 0
    while intento < reintentos:
        t0 = time.time()
        try:
            st, d = _req(endpoint, body)
        except Exception as e:  # noqa
            st, d = getattr(e, 'code', 'err'), {'error': str(e)[:200]}
        dt = time.time() - t0
        if st == 429 and esperas < 60:  # demasiados pedidos a la vez: no cuesta, se espera
            esperas += 1; time.sleep(8); continue
        intento += 1
        usage = d.get('usage')
        with _lock:
            antes = _saldo[0]
            if usage:
                _saldo[0] = (antes - usage.get('generations', 0)) if antes is not None else None
            with open(LOG, 'a', encoding='utf-8') as f:
                f.write(f"{time.strftime('%H:%M:%S')} {tipo} {endpoint} {nombre} http={st} {dt:.0f}s usage={usage} "
                        f"balance {antes}->{_saldo[0]} {json.dumps(sin_img, ensure_ascii=False)}\n")
        if 'image' in d:
            raw = base64.b64decode(d['image']['base64'])
            im = Image.open(io.BytesIO(raw)); os.makedirs(os.path.dirname(salida), exist_ok=True)
            im.save(salida)
            return im
        time.sleep(5 + 10 * intento)
    return None


def iniciar_saldo():
    _saldo[0] = saldo()
    return _saldo[0]
