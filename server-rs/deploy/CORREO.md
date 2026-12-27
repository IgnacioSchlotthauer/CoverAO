# El código por mail

Al entrar a la cuenta desde una computadora nueva, el juego pide un código de seis números que llega por mail (D-561).
Viene prendido para todos y cada jugador lo puede apagar en Opciones, Cuenta, por ejemplo para prestar la cuenta.

Los mails los manda un servicio aparte, `coverao-correo`. **Mientras no esté instalado, o si se cae, no se le pide el
código a nadie**: se entra sólo con la contraseña.

## Prenderlo (una sola vez, en el VPS)

1. Conseguí una casilla para mandar. Que sea una nueva, sólo para el juego.
   - **Gmail**, para empezar. Activale la verificación en dos pasos y creá una
     [contraseña de aplicación](https://myaccount.google.com/apppasswords): esa es la clave que pide el instalador.
     Gmail limita cuántos mails por día manda una casilla común.
   - **Un servicio de envíos** (Brevo, Mailgun, Amazon SES u otro) cuando haya más jugadores. Dan servidor, usuario y
     clave SMTP, y con un dominio propio los mails caen menos en correo no deseado.
2. Corré el instalador. Pide los datos ahí mismo y te manda una prueba:

```bash
sudo bash /opt/coverao/data/instalar-correo/instalar-correo.sh
```

La clave queda en `/etc/coverao/correo.conf`, que sólo lee root. No la pongas en el repositorio, que es público, ni la
mandes por chat. Para cambiar la casilla, corré el mismo comando.

## Cómo le aparece al jugador

- La primera vez que entra, el juego le muestra su mail tapado y le ofrece confirmarlo. Hasta que no lo confirma no se le
  pide código, para que un mail mal escrito no lo deje afuera.
- Desde ahí, en una computadora nueva escribe la contraseña y después el código. Con "Recordar esta computadora" no se lo
  vuelve a pedir por 60 días.
- Para apagarlo o cambiar el mail hace falta un código que llega al mail de siempre: a quien le prestaste la cuenta no le
  alcanza con la contraseña.
- Con el `.exe` viejo se entra escribiendo la contraseña, un espacio y el código.
- Al cambiar la contraseña se olvidan las computadoras recordadas.

## Si alguien perdió el mail

Asegurate de que la cuenta es suya y, desde el juego, con un personaje del staff:

```
/SINCODIGO cuenta
```

La cuenta deja de pedir código y, cuando entre, se le ofrece confirmar otro mail. Queda anotado en el registro del staff.

## Límites

Cada código vale 10 minutos y cinco intentos. Se mandan hasta 6 por hora por cuenta, 12 por conexión y 200 en total.
Los pedidos, cambios de mail y códigos equivocados quedan en `logs/Cuentas.log`, sin el código ni el mail.

## Si algo no anda

```bash
journalctl -u coverao-correo -n 30 --no-pager
```

- `NO se pueden mandar mails: SMTPAuthenticationError`: el usuario o la clave están mal. En Gmail tiene que ser la
  contraseña de aplicación, no la de la casilla.
- `NO se pueden mandar mails: TimeoutError`: el proveedor del VPS bloquea ese puerto. Probá con 465 o 2525, si tu
  servicio de envíos los tiene, o pedile al proveedor que lo abra.

Para apagarlo y borrar la clave:

```bash
sudo bash /opt/coverao/data/instalar-correo/instalar-correo.sh --sacar
```

Para apagarlo sin sacar el servicio: `codigo_por_mail = false` en `[compat]` de `/etc/coverao/server.toml` y reiniciar.
