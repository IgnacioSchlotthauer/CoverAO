# La cara del jugador con su foto

En la Tienda Legión, sección **Tu cara**, el jugador compra *Personaje con tu foto*, elige o arrastra una foto, la
encuadra y la manda. Un servicio aparte (`coverao-fotos`) la dibuja con PixelLab en uno o dos minutos y el jugador elige
si se la pone. También se llega con `/FOTO`.

Mientras el servicio no esté prendido se puede comprar igual, y la cara la hace el staff a mano
(ver "Personaje con tu foto" en `CREAR-ITEMS.md`).

## Prenderlo (una sola vez, en el VPS)

```bash
sudo bash /opt/coverao/data/instalar-fotos/instalar-fotos.sh
```

Pide la clave de PixelLab: la da <https://pixellab.ai> en *Account*, *API token*. Se guarda en
`/etc/coverao/pixellab.clave`, que sólo lee root. No la pongas en el repositorio, que es público, ni la mandes por chat.
Termina diciendo cuántas generaciones quedan. Si volvés a correr el mismo comando, cambiás la clave.

## Cuánto gasta

Cada dibujo usa unas 11 generaciones de tu plan de PixelLab, y cada compra trae tres dibujos: hasta 33 en total. Si una cabeza sale
incompleta se pide otra vez sola, y ese dibujo gasta 21. Las fotos rechazadas (sin cara, con más de una, de un chico) gastan
0,1. El que devuelve la compra porque no le gustó ninguno también las gastó, y por eso puede hacerlo una vez cada 30 días.
Con menos de 21,2 generaciones, que es lo que puede gastar un dibujo, el servicio se apaga solo, la
tienda avisa que la cara la hace el staff, y vuelve cuando el plan se renueva.

## Cuidados

- La foto viaja cifrada, sin los datos del archivo, y se borra apenas se dibuja o falla. Si el servicio se cae, el
  servidor borra a la hora las que quedaron. No entran en el backup; los dibujos comprados, sí.
- PixelLab recibe el recorte de la cara, sin el nombre ni la cuenta del jugador.
- El jugador tiene que marcar que es él y que es mayor de 18. El staff ve un aviso cada vez que alguien se pone una cara;
  si no corresponde: `/SACARCARA nombre motivo`.
- Hasta 12 fotos por día por cuenta, contando las rechazadas.

## Si algo no anda

```bash
journalctl -u coverao-fotos -n 30 --no-pager
```

- `NO se pueden dibujar fotos: PixelLab contestó 401`: la clave está mal o se cambió. Corré de nuevo el instalador.
- `quedan N generaciones` con N de 21 o menos: se terminó el plan del mes.

Para apagarlo y borrar la clave:

```bash
sudo bash /opt/coverao/data/instalar-fotos/instalar-fotos.sh --sacar
```
