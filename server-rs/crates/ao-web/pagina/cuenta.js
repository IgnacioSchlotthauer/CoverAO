// La página de la cuenta. Todo lo decide el servidor: acá sólo se muestra y se pregunta.
'use strict';
const $ = (id) => document.getElementById(id);
const VISTAS = ['v-entrar', 'v-codigo', 'v-panel'];
const SOLAPAS = ['personajes', 'mercado', 'creditos', 'seguridad', 'actividad'];
let datos = null;
/** Lo que se estaba por hacer cuando pidieron el código, para seguir después. */
let pendiente = null;
/** Algo cambió desde el mercado: las otras solapas se piden de nuevo al abrirlas. */
let viejo = false;

/** Un elemento con sus atributos y lo que lleva adentro. El texto va siempre como texto. */
function el(tipo, at = {}, ...dentro) {
  const e = document.createElement(tipo);
  for (const [k, v] of Object.entries(at)) {
    if (k === 'al') e.addEventListener('click', v);
    else if (v === true) e.setAttribute(k, '');
    else if (v !== false && v != null) e.setAttribute(k, v);
  }
  e.append(...dentro.flat().filter((x) => x != null && x !== false));
  return e;
}
const miles = (n) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, '.');

function decir(id, texto) {
  $(id).textContent = texto || '';
  $(id).hidden = !texto;
}
function avisar(error, listo) {
  decir('aviso', error);
  decir('listo', listo);
  if (error || listo) (error ? $('aviso') : $('listo')).scrollIntoView({ block: 'nearest' });
}

let ocupado = false;
async function pedir(accion, d = {}) {
  if (ocupado) return null;
  ocupado = true;
  document.querySelectorAll('main button').forEach((b) => { b.disabled = true; });
  try {
    const r = await fetch('/api/' + accion, {
      method: 'POST', headers: { 'Content-Type': 'application/json', 'X-Legion': '1' }, body: JSON.stringify(d), credentials: 'same-origin',
    });
    return await r.json();
  } catch {
    return { ok: false, error: 'No se pudo hablar con el servidor. Revisá tu conexión y probá de nuevo.' };
  } finally {
    ocupado = false;
    document.querySelectorAll('main button').forEach((b) => { b.disabled = false; });
  }
}

function ver(vista) {
  VISTAS.forEach((v) => { $(v).hidden = v !== vista; });
  $('quien').hidden = !datos;
  if (vista !== 'v-panel') $(vista).querySelector('input').focus();
}

function afuera(m) {
  datos = mercado = boveda = mirando = mios = mirada = pendiente = null;
  SOLAPAS.forEach((s) => $(s).replaceChildren());
  $('f-codigo').reset();
  ver('v-entrar');
  avisar(m);
}

/** Pide algo y sigue según lo que contesten. */
async function hacer(accion, d) {
  const r = await pedir(accion, d);
  if (!r) return false;
  if (r.afuera) { afuera(accion === 'resumen' && !datos ? '' : r.error); return false; }
  const delMercado = accion.startsWith('mercado');
  if (r.codigo) { pendiente = delMercado ? [accion, d] : null; codigo(r.codigo); avisar(r.error); return true; }
  if (!r.ok && r.cambio) { await cargarMercado('', r.error); return false; }
  if (!r.ok) { avisar(r.error); return false; }
  if (delMercado) {
    boveda = mirando = mios = null;
    viejo = true;
    if (accion.startsWith('mercado_publicar') || accion === 'mercado_reservar') parte = 'mias';
    return cargarMercado(r.mensaje);
  }
  if (accion === 'codigo' && pendiente) {
    const p = pendiente;
    pendiente = datos.codigo = null;
    mostrar();
    return hacer(...p);
  }
  if (accion !== 'resumen') {
    // Cambiar la contraseña o el mail frena las ventas: el mercado se pide de nuevo al abrirlo.
    mercado = boveda = mirando = mios = mirada = null;
    return cargar(r.mensaje);
  }
  datos = r;
  viejo = false;
  mostrar();
  return true;
}

async function cargar(mensaje) {
  const bien = await hacer('resumen');
  if (bien) avisar('', mensaje);
  return bien;
}

// ------------------------------------------------------------------ el código

const PARA = {
  0: ['Escribí el código', 'Entrás desde un navegador nuevo. Te mandamos un código a ', 'Entrar'],
  1: ['Confirmá tu mail', 'Mandamos un código a ', 'Confirmar'],
  2: ['Cambiar el mail', 'Primero, el código que mandamos a tu mail de siempre: ', 'Seguir'],
  3: ['Apagar el código por mail', 'Mandamos un código a ', 'Apagarlo'],
  4: ['Cambiar la contraseña', 'Mandamos un código a ', 'Cambiarla'],
  5: ['Confirmá que sos vos', 'Para vender y comprar hace falta un código, una vez por visita. Lo mandamos a ', 'Seguir'],
};
function codigo({ para, correo }) {
  const [titulo, texto, boton] = PARA[para] || PARA[0];
  $('c-titulo').textContent = titulo;
  $('c-texto').replaceChildren(texto, el('strong', {}, correo), '.');
  $('f-codigo').querySelector('.fuego').textContent = boton;
  $('c-recordar').hidden = para !== 0;
  $('f-codigo').reset();
  ver('v-codigo');
}

$('f-entrar').addEventListener('submit', async (e) => {
  e.preventDefault();
  const f = e.target;
  avisar();
  const r = await hacer('entrar', { cuenta: f.cuenta.value, clave: f.clave.value });
  f.clave.value = '';
  if (!r && !$('v-entrar').hidden) f.clave.focus();
});
$('f-codigo').addEventListener('submit', async (e) => {
  e.preventDefault();
  const f = e.target;
  avisar();
  const r = await hacer('codigo', { codigo: f.codigo.value.trim(), recordar: f.recordar.checked && !$('c-recordar').hidden });
  if (!r && !$('v-codigo').hidden) f.codigo.select();
});
$('c-otro').addEventListener('click', async () => {
  avisar();
  const r = await pedir('reenviar');
  if (!r) return;
  if (r.afuera) return afuera(r.error);
  if (r.error) return avisar(r.error);
  $('f-codigo').codigo.value = '';
  avisar('', 'Listo. Si no te llegó, esperá un minuto antes de pedir otro.');
});
$('c-volver').addEventListener('click', async () => {
  avisar();
  if (datos) { await pedir('cancelar'); datos.codigo = pendiente = null; return mostrar(); }
  await pedir('salir');
  afuera();
});
$('salir').addEventListener('click', async () => { await pedir('salir'); afuera(); });

// ------------------------------------------------------------------ el panel

function mostrar() {
  $('nombre').textContent = datos.cuenta;
  if (datos.codigo) return codigo(datos.codigo);
  $('personajes').replaceChildren(...personajes());
  $('creditos').replaceChildren(...creditos());
  $('seguridad').replaceChildren(...seguridad());
  $('actividad').replaceChildren(...actividad());
  mostrarMercado();
  ver('v-panel');
  solapa(location.hash.slice(1));
}

function solapa(cual, foco) {
  if (!SOLAPAS.includes(cual)) cual = SOLAPAS[0];
  for (const s of SOLAPAS) {
    const t = $('t-' + s);
    t.setAttribute('aria-selected', s === cual);
    t.tabIndex = s === cual ? 0 : -1;
    $(s).hidden = s !== cual;
    if (s === cual && foco) t.focus();
  }
  if (cual === 'mercado' && !mercado) cargarMercado();
  if (cual !== 'mercado' && viejo) { viejo = false; cargar(); }
}
SOLAPAS.forEach((s, i) => {
  $('t-' + s).addEventListener('click', () => { avisar(); history.replaceState(null, '', '#' + s); solapa(s); });
  $('t-' + s).addEventListener('keydown', (e) => {
    const a = { ArrowRight: i + 1, ArrowLeft: i + SOLAPAS.length - 1, Home: 0, End: SOLAPAS.length - 1 }[e.key];
    if (a === undefined) return;
    e.preventDefault();
    const n = SOLAPAS[a % SOLAPAS.length];
    history.replaceState(null, '', '#' + n);
    solapa(n, true);
  });
});
addEventListener('hashchange', () => { if (datos) solapa(location.hash.slice(1)); });

const FACCION = { 2: 'imperio', 3: 'caos', 4: 'republica', 5: 'staff', 6: 'imperio' };
const fila = (t, ...v) => el('div', {}, el('dt', {}, t), el('dd', {}, ...v));

/** El retrato y el nombre, con lo que se le agregue. */
const tarjeta = (p, ...dentro) => el('li', { class: 'pj' },
  el('div', { class: 'retrato' }, p.imagen && el('span', {}, el('img', { src: p.imagen, alt: '' }))),
  el('div', { class: 'datos' }, el('h2', { class: FACCION[p.faccion] || 'neutral' }, p.nombre), el('p', {}, `${p.clase}, ${p.raza.toLowerCase()}, nivel ${p.nivel}`), dentro[0]),
  ...dentro.slice(1));
const vidaYmana = (p) => fila('Vida', miles(p.vida), p.mana > 0 && ` · Maná ${miles(p.mana)}`);
const oros = (p) => fila('Oro', `${miles(p.oro)} encima · ${miles(p.banco)} en el banco`);
const puestas = (p) => p.equipo.length > 0 && fila('Equipo', p.equipo.map((e) => e.nombre).join(', '));

function personajes() {
  const v = datos.personajes.map((p) => {
    const avance = el('div', { class: 'barrita', role: 'img', 'aria-label': `Experiencia: ${p.avance} % del nivel`, title: `${p.avance} % del nivel` }, el('i'));
    avance.firstChild.style.setProperty('--va', p.avance);
    const estado = p.en_venta ? el('span', { class: 'vendiendo' }, 'En venta: no se puede jugar') : p.conectado ? el('span', { class: 'jugando' }, 'Jugando ahora') : p.muerto ? 'Está muerto' : null;
    return tarjeta(p, avance,
      el('dl', { class: 'ficha' },
        estado && fila('Estado', estado),
        p.lugar && fila('Lugar', p.lugar),
        p.clan && fila('Clan', p.clan),
        vidaYmana(p), oros(p), puestas(p)));
  });
  const n = datos.personajes.length;
  const cuantos = datos.lugares ? `Usás ${n} de tus ${datos.lugares} lugares.` : '';
  return [
    el('p', {}, n ? cuantos : 'Todavía no tenés personajes. Creá el primero desde el juego.'),
    n > 0 && el('ul', { class: 'gente' }, v),
  ].filter(Boolean);
}

function tabla(cabeza, filas) {
  return el('div', { class: 'tabla' }, el('table', {},
    el('thead', {}, el('tr', {}, cabeza.map((c) => el('th', { scope: 'col', class: c.n && 'n' }, c.t || c)))),
    el('tbody', {}, filas.map((f) => el('tr', {}, f.map((c, i) => el('td', { class: cabeza[i].n && 'n' }, c)))))));
}

function creditos() {
  const c = datos.creditos;
  if (!c) return [el('p', {}, 'La Tienda Legión está cerrada por ahora.')];
  const v = [
    el('p', { class: 'saldo' }, `${miles(c.comprados + c.regalo)} créditos`),
    c.regalo > 0 && el('p', { class: 'nota' }, c.comprados > 0 ? `${miles(c.regalo)} son de regalo y se gastan primero.` : 'Son de regalo.'),
    el('p', {}, 'Se usan en la Tienda Legión, dentro del juego.'),
  ];
  if (c.compras.length) {
    v.push(el('h2', {}, 'Lo que compraste'), tabla(['Fecha', 'Qué', { t: 'Precio', n: 1 }],
      c.compras.map((x) => [x.fecha, [x.nombre, x.personaje && el('small', {}, `Para ${x.personaje}`)], x.devuelta ? 'Devuelta' : miles(x.precio)])));
  }
  if (c.movimientos.length) {
    v.push(el('h2', {}, 'Movimientos'), tabla(['Fecha', 'Detalle', { t: 'Créditos', n: 1 }],
      c.movimientos.map((x) => [x.fecha, x.detalle, el('span', { class: x.creditos < 0 ? 'menos' : 'mas' }, (x.creditos > 0 ? '+' : '−') + miles(Math.abs(x.creditos)))])));
  }
  return v.filter(Boolean);
}

function formulario(campos, boton, alMandar) {
  const f = el('form', {}, campos, el('button', { class: 'boton' }, boton));
  f.addEventListener('submit', (e) => { e.preventDefault(); avisar(); alMandar(f); });
  return f;
}
const campo = (t, at) => el('label', {}, t + ' ', el('input', at));

function seguridad() {
  const c = datos.correo;
  const v = [];
  const mail = el('section', { class: 'tarea' }, el('h2', {}, 'Mail'));
  if (c.confirmado) {
    mail.append(el('p', {}, 'Tu mail confirmado es ', el('strong', {}, c.mail), '. Para cambiarlo, primero te mandamos un código ahí y después otro al nuevo.'));
  } else {
    mail.append(el('p', { class: 'aviso' }, 'Tu mail no está confirmado. Confirmalo para proteger la cuenta y para poder cambiar la contraseña desde acá.'));
    if (c.mail) mail.append(el('p', {}, 'El que figura es ', el('strong', {}, c.mail), '.'));
    if (c.mail && c.disponible) mail.append(el('div', { class: 'botones' }, el('button', { class: 'boton', type: 'button', al: () => { avisar(); hacer('mail', {}); } }, 'Confirmar ese mail')));
  }
  if (c.disponible) {
    mail.append(formulario(campo(c.confirmado ? 'Mail nuevo' : 'Usar otro mail', { type: 'email', name: 'mail', autocomplete: 'email', maxlength: 100, required: true }),
      c.confirmado ? 'Cambiar el mail' : 'Confirmar este mail', (f) => hacer('mail', { mail: f.mail.value })));
  } else {
    mail.append(el('p', { class: 'nota' }, 'Ahora no se pueden mandar mails. Probá más tarde.'));
  }
  v.push(mail);

  if (c.confirmado && c.disponible) {
    v.push(el('section', { class: 'tarea' }, el('h2', {}, 'Código por mail'),
      el('p', {}, c.activo
        ? 'Está prendido: al entrar desde una computadora nueva hace falta un código que llega a tu mail. Si prestás la cuenta, lo podés apagar.'
        : 'Está apagado: con la contraseña alcanza para entrar desde cualquier lado.'),
      el('div', { class: 'botones' }, el('button', { class: 'boton', type: 'button', al: () => { avisar(); hacer('codigomail', { activo: !c.activo }); } }, c.activo ? 'Apagar el código' : 'Prender el código'))));
    v.push(el('section', { class: 'tarea' }, el('h2', {}, 'Contraseña'),
      el('p', {}, 'Es la misma del juego. Para cambiarla te mandamos un código al mail.', datos.freno_dias > 0 && ` Después no vas a poder vender en el mercado por ${datos.freno_dias} días.`),
      formulario([
        el('input', { type: 'text', name: 'cuenta', value: datos.cuenta, autocomplete: 'username', hidden: true, readonly: true }),
        campo('La actual', { type: 'password', name: 'actual', autocomplete: 'current-password', maxlength: 30, required: true }),
        campo('La nueva (de 5 a 30 letras o números)', { type: 'password', name: 'nueva', autocomplete: 'new-password', minlength: 5, maxlength: 30, required: true }),
        campo('Repetí la nueva', { type: 'password', name: 'otra', autocomplete: 'new-password', maxlength: 30, required: true }),
      ], 'Cambiar la contraseña', (f) => {
        if (f.nueva.value !== f.otra.value) { avisar('Las dos contraseñas nuevas no son iguales.'); return f.otra.focus(); }
        hacer('clave', { actual: f.actual.value, nueva: f.nueva.value });
      })));
  }

  if (datos.equipos.length) {
    v.push(el('section', { class: 'tarea' }, el('h2', {}, 'Computadoras recordadas'),
      el('p', {}, 'Entran sin escribir el código, desde el juego o desde la web.'),
      el('ul', { class: 'lista' }, datos.equipos.map((e, i) => el('li', {}, `Computadora ${i + 1}, hasta el ${e.hasta.split(' ')[0]}`,
        el('button', { class: 'boton chico', type: 'button', 'aria-label': `Olvidar la computadora ${i + 1}`, al: () => { avisar(); hacer('olvidar', { cual: e.cual }); } }, 'Olvidar'))))));
  }

  const seguro = el('div', { class: 'botones' }, el('button', { class: 'boton', type: 'button', al: () => {
    seguro.replaceChildren(
      el('button', { class: 'boton fuego', type: 'button', al: () => { avisar(); hacer('cerrar_todo'); } }, 'Sí, cerrar todo'),
      el('button', { class: 'boton', type: 'button', al: () => { mostrar(); } }, 'No'));
    seguro.firstChild.focus();
  } }, 'Cerrar en todos lados'));
  v.push(el('section', { class: 'tarea' }, el('h2', {}, '¿Entró alguien que no eras vos?'),
    el('p', {}, 'Esto saca a todos, del juego y de la web, y olvida las computadoras. Después cambiá la contraseña.'), seguro));
  return v;
}

function actividad() {
  const v = datos.actividad;
  if (!v.length) return [el('p', {}, 'Todavía no hay entradas anotadas.')];
  return [
    el('p', {}, 'Las últimas veces que alguien entró a tu cuenta. Si ves algo que no fuiste vos, cerrá todo desde Seguridad.'),
    tabla(['Fecha', 'Dónde', 'Conexión'], v.map((x) => [x.fecha, x.web ? 'La web' : 'El juego', [x.ip, x.esta && ' (la que estás usando)'].filter(Boolean)])),
  ];
}

// ------------------------------------------------------------------ al abrir

const sitio = document.body.dataset.sitio;
if (sitio) {
  $('menu').append(...[['Jugar', '/#jugar'], ['Guías', '/wiki/guias/index.html'], ['Wiki', '/wiki/index.html'], ['Novedades', '/novedades.html']]
    .map(([t, r]) => el('a', { href: sitio + r }, t)));
  $('menu').hidden = false;
  document.querySelector('.marca').href = sitio + '/';
}
addEventListener('DOMContentLoaded', () => hacer('resumen'));
