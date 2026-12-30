// La solapa Mercado. Usa lo de cuenta.js, que se carga antes.
'use strict';
let mercado = null;
let parte = 'comprar';
let boveda = null;
/** Lo que se está mirando: objetos o personajes. */
let cosas = 'objetos';
/** El personaje abierto, con todo lo que tiene. */
let mirando = null;
/** Los de la cuenta, para vender. */
let mios = null;
/** La cuenta que está mirando el staff. */
let mirada = null;
const filtros = { texto: '', tipo: '', clase: '', nivel: '', orden: 'nuevo' };
const gente = { texto: '', clase: '', raza: '', desde: '', hasta: '', orden: 'nuevo' };
const CLASES = ['Mago', 'Clerigo', 'Guerrero', 'Asesino', 'Bardo', 'Druida', 'Paladin', 'Cazador', 'Nigromante', 'Mercenario', 'Gladiador'];
const ACENTOS = { Clerigo: 'Clérigo', Paladin: 'Paladín', Ladron: 'Ladrón' };
const llano = (t) => t.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
const pesos = (n) => '$' + miles(n);
const cosa = (v) => (v.cantidad > 1 ? `${v.cantidad} x ${v.nombre}` : v.nombre);

async function cargarMercado(mensaje, error) {
  const r = await pedir('mercado');
  if (!r) return false;
  if (r.afuera) { afuera(r.error); return false; }
  if (!r.ok) { $('mercado').replaceChildren(el('p', {}, r.error)); return false; }
  mercado = r;
  if (mirada) {
    const c = await pedir('mercado_cuenta', { de: mirada.de.cuenta });
    mirada = c && c.ok ? c : null;
  }
  mostrarMercado();
  avisar(error, mensaje);
  return true;
}

function mostrarMercado() {
  const m = mercado;
  if (!m) return $('mercado').replaceChildren(el('p', {}, 'Cargando…'));
  const partes = [['comprar', 'Comprar'], ['vender', 'Vender'], ['mias', 'Mis ventas y compras', m.mias.filter(espera).length + m.reclamos.filter(faltaContar).length]];
  if (m.staff) partes.push(['revisar', 'Revisar', m.revisar.length + m.resolver.length]);
  if (!partes.some((p) => p[0] === parte)) parte = 'comprar';
  const dentro = { comprar, vender, mias, revisar }[parte]();
  $('mercado').replaceChildren(...[
    m.prueba && el('p', { class: 'aviso' }, 'El mercado está en prueba: todavía no transfieras plata de verdad. Los objetos y los personajes sí cambian de mano.'),
    el('div', { class: 'partes', role: 'group', 'aria-label': 'Mercado' }, partes.map(([id, t, n]) =>
      el('button', { type: 'button', 'aria-pressed': String(id === parte), al: () => { avisar(); parte = id; boveda = mirando = mirada = null; mostrarMercado(); } }, t, n > 0 && el('b', {}, String(n))))),
    m.no_puede && parte !== 'revisar' && el('p', { class: 'nota' }, m.no_puede),
    ...dentro].filter(Boolean));
}

/** ¿Esta venta espera que haga algo? */
function espera(v) {
  if (v.vendo) return v.estado === 'pagada' || v.estado === 'devolviendo';
  return v.estado === 'reservada' || v.estado === 'aprobada';
}
/** Un reclamo de la otra parte que todavía no contestó. */
const faltaContar = (r) => r.abierto && !r.mio && !r.pasos.some((p) => p.quien === 'Vos');

const icono = (n) => {
  const o = mercado.objetos[n] || (boveda && boveda.objetos[n]);
  return el('span', { class: 'icono' }, o && el('img', { src: `/icono/${o.grh}.png`, alt: '', loading: 'lazy' }));
};
/** El ícono del objeto, o el retrato mientras la venta no terminó. */
const dibujito = (v) => (!v.es_personaje ? icono(v.objeto) : v.personaje && el('span', { class: 'icono retratito' }, v.personaje.imagen && el('img', { src: v.personaje.imagen, alt: '' })));
/** Qué hace, desde qué nivel y quién no lo usa. */
function detalle(o) {
  if (!o) return null;
  const no = CLASES.filter((c) => (o.clases_prohibidas || []).includes(c));
  const si = CLASES.filter((c) => !no.includes(c));
  const nombres = (v) => v.map((c) => ACENTOS[c] || c).join(', ');
  const usan = !no.length ? '' : !si.length ? 'No lo usa ninguna clase de pelea' : si.length <= 5 ? `Lo usan: ${nombres(si)}` : `No lo usan: ${nombres(no)}`;
  const t = [o.efecto, o.nivel > 1 && `Nivel ${o.nivel}`, o.razas && `Para razas ${o.razas}`, o.sexo === 'Mujer' && 'Para mujeres', usan].filter(Boolean);
  return t.length > 0 && el('p', { class: 'nota' }, t.join(' · '));
}
const elegir = (t, nombre, opciones, valor) => el('label', {}, t + ' ', el('select', { name: nombre }, opciones.map(([v, x]) => el('option', { value: v, selected: v === valor }, x))));
const personajesMios = (t) => elegir(t, 'personaje', mercado.personajes.map((p) => [p, p]));
/** Para pasar de los objetos a los personajes. */
const cual = () => (mercado.se_venden_personajes || mercado.venta.some((v) => v.personaje)) && el('div', { class: 'partes', role: 'group', 'aria-label': 'Qué' }, [['objetos', 'Objetos'], ['personajes', 'Personajes']].map(([id, t]) =>
  el('button', { type: 'button', 'aria-pressed': String(id === cosas), al: () => { avisar(); cosas = id; boveda = mirando = null; mostrarMercado(); } }, t)));
const boton = (t, al, fuego) => el('button', { class: fuego ? 'boton fuego' : 'boton', type: 'button', al: () => { avisar(); al(); } }, t);

function reglas() {
  return el('details', { class: 'reglas' }, el('summary', {}, 'Las reglas del mercado'), el('ul', {}, [
    'El servidor guarda el objeto desde que se publica hasta que se entrega. Nadie lo puede sacar en el medio.',
    `Publicar cuesta ${mercado.comision} créditos. Si no se vende en 30 días o lo retirás, vuelven el objeto y los créditos.`,
    'Quien compra tiene 2 horas para pagar y subir el comprobante. Tres reservas sin pagar en una semana, y no se puede reservar por unos días.',
    'La plata va directo de quien compra a quien vende, por Mercado Pago. El juego no la toca y no la puede devolver.',
    'Quien vende tiene 24 horas para decir si le llegó. Después el staff mira el comprobante y recién ahí se entrega.',
    'Pagá sólo al alias que figura en la venta. Si te piden pagar por otro lado, es una estafa: avisale al staff.',
    'Un comprobante falso, o negar un pago que llegó, cuenta como reclamo perdido. Con tres, la cuenta no usa más el mercado.',
    mercado.se_venden_personajes && `Poner en venta un personaje cuesta ${mercado.comision_personaje} créditos, que también vuelven si no se vende. Tiene que ser de nivel ${mercado.nivel_personaje} o más y no estar en un clan.`,
    mercado.se_venden_personajes && 'Mientras está en venta nadie puede jugar con él: lo que se ve es lo que se recibe. Pasa con su equipo, su bóveda, su oro, sus hechizos y su mascota.',
    mercado.se_venden_personajes && `No pasan los créditos, los aspectos ni la cara hecha con una foto. Se borran sus amigos, sus cartas y su casamiento. Quien lo compra no lo puede revender por ${mercado.reventa_dias} días.`,
    'Si después de vender te desconocen el pago, o si pagaste y te lo rechazaron, podés reclamar por 30 días. El staff lee a los dos y decide.',
    mercado.se_venden_personajes && 'Con un reclamo, el staff puede devolver un personaje a quien lo vendió. Un objeto no: quizás ya no exista.',
    mercado.freno_dias > 0 && `Después de cambiar la contraseña o el mail no se puede vender por ${mercado.freno_dias} días, y lo que estaba en venta queda en pausa. Es por si te robaron la cuenta.`,
    'Hay que ser mayor de 18 años.',
  ].filter(Boolean).map((t) => el('li', {}, t))));
}
const acepto = () => el('label', { class: 'tilde' }, el('input', { type: 'checkbox', name: 'acepto', required: true }), el('span', {}, 'Soy mayor de 18 años y acepto las reglas.'));

// ------------------------------------------------------------------ comprar

/** Muestra lo que pasa el filtro cada vez que cambia. */
function buscador(guardado, campos, todas, sirve, orden, dibujar, nada) {
  const lista = el('ul', { class: cosas === 'personajes' ? 'gente' : 'ofertas' });
  const cuantos = el('p', { class: 'nota', role: 'status' });
  const f = el('form', { class: 'filtros', role: 'search' }, campos);
  const ver = () => {
    const v = todas.filter(sirve(llano(guardado.texto.trim())));
    if (orden[guardado.orden]) v.sort(orden[guardado.orden]);
    cuantos.textContent = !todas.length ? nada[0] : v.length ? `${nada[1]}: ${v.length}.` : 'No hay nada así. Probá con otra búsqueda.';
    lista.replaceChildren(...v.map(dibujar));
  };
  f.addEventListener('submit', (e) => e.preventDefault());
  f.addEventListener('input', (e) => { guardado[e.target.name] = e.target.value; ver(); });
  ver();
  return [cual(), todas.length > 0 && f, cuantos, lista, reglas()];
}
const ORDENES = [['nuevo', 'Lo más nuevo'], ['barato', 'Precio: de menor a mayor'], ['caro', 'Precio: de mayor a menor']];
const PRECIO = { barato: (a, b) => a.precio - b.precio, caro: (a, b) => b.precio - a.precio };

function comprar() {
  if (mirando) return ficha();
  return cosas === 'personajes' ? comprarPersonajes() : comprarObjetos();
}

function comprarObjetos() {
  const todas = mercado.venta.filter((v) => !v.personaje);
  const tipos = [...new Set(todas.map((v) => mercado.objetos[v.objeto]?.tipo_nombre).filter(Boolean))].sort((a, b) => a.localeCompare(b, 'es'));
  return buscador(filtros, [
    el('label', {}, 'Buscar ', el('input', { type: 'search', name: 'texto', maxlength: 40, value: filtros.texto })),
    elegir('Tipo', 'tipo', [['', 'Todos'], ...tipos.map((t) => [t, t])], filtros.tipo),
    elegir('Lo usa', 'clase', [['', 'Cualquiera'], ...CLASES.map((c) => [c, ACENTOS[c] || c])], filtros.clase),
    el('label', {}, 'Hasta nivel ', el('input', { type: 'number', name: 'nivel', min: 1, max: 60, value: filtros.nivel })),
    elegir('Orden', 'orden', [...ORDENES, ['nombre', 'Nombre']], filtros.orden),
  ], todas, (t) => (x) => {
    const o = mercado.objetos[x.objeto] || {};
    return (!t || llano(x.nombre).includes(t)) && (!filtros.tipo || o.tipo_nombre === filtros.tipo)
      && (!filtros.clase || !(o.clases_prohibidas || []).includes(filtros.clase)) && (!filtros.nivel || (o.nivel || 0) <= Number(filtros.nivel));
  }, { ...PRECIO, nombre: (a, b) => a.nombre.localeCompare(b.nombre, 'es') }, enVenta, ['Todavía no hay objetos en venta.', 'Objetos en venta']);
}

function comprarPersonajes() {
  const todas = mercado.venta.filter((v) => v.personaje);
  const de = (k) => [...new Set(todas.map((v) => v.personaje[k]))].sort((a, b) => a.localeCompare(b, 'es')).map((x) => [x, x]);
  const nivel = (t, n) => el('label', {}, t + ' ', el('input', { type: 'number', name: n, min: 1, max: 60, value: gente[n] }));
  return buscador(gente, [
    el('label', {}, 'Buscar ', el('input', { type: 'search', name: 'texto', maxlength: 40, value: gente.texto })),
    elegir('Clase', 'clase', [['', 'Todas'], ...de('clase')], gente.clase),
    elegir('Raza', 'raza', [['', 'Todas'], ...de('raza')], gente.raza),
    nivel('Desde nivel', 'desde'), nivel('Hasta nivel', 'hasta'),
    elegir('Orden', 'orden', [...ORDENES, ['nivel', 'Nivel: de mayor a menor']], gente.orden),
  ], todas, (t) => ({ personaje: p }) => (!t || llano([p.nombre, ...p.equipo.map((e) => e.nombre)].join(' ')).includes(t)) && (!gente.clase || p.clase === gente.clase) && (!gente.raza || p.raza === gente.raza)
    && (!gente.desde || p.nivel >= Number(gente.desde)) && (!gente.hasta || p.nivel <= Number(gente.hasta)),
  { ...PRECIO, nivel: (a, b) => b.personaje.nivel - a.personaje.nivel },
  (v) => tarjeta(v.personaje, el('strong', { class: 'precio' }, pesos(v.precio)),
    el('dl', { class: 'ficha' }, vidaYmana(v.personaje), oros(v.personaje), puestas(v.personaje), fila('Vende', vendedor(v))),
    el('div', { class: 'botones' }, boton('Ver todo lo que tiene', () => mirar({ venta: v.id }, v)))),
  ['Todavía no hay personajes en venta.', 'Personajes en venta']);
}

const vendedor = (v) => (v.mia ? 'Es tuyo' : v.vendio > 0 ? `Alguien con ${v.vendio === 1 ? 'una venta' : `${v.vendio} ventas`}` : 'Alguien que vende por primera vez');

// ------------------------------------------------------------------ un personaje entero

/** Lo abre. `v`: su venta, si se está comprando. */
async function mirar(d, v) {
  const r = await pedir('mercado_personaje', d);
  if (!r) return;
  if (r.afuera) return afuera(r.error);
  if (!r.ok) return cargarMercado('', r.error);
  mirando = { ...r, v };
  mostrarMercado();
  $('mercado').querySelector('.volver').focus();
  $('mercado').scrollIntoView({ block: 'start' });
}

function ficha() {
  const { ficha: p, objetos, v } = mirando;
  const cosa = (c) => {
    const o = objetos[c.objeto];
    return el('li', {}, el('span', { class: 'icono' }, o && el('img', { src: `/icono/${o.grh}.png`, alt: '', loading: 'lazy' })), el('span', {}, c.cantidad > 1 && `${miles(c.cantidad)} x `, c.nombre, c.puesto && el('small', {}, 'Puesto')));
  };
  const grupo = (t, x, vacio) => [el('h2', {}, t), x.length ? el('ul', { class: 'cosas' }, x.map(cosa)) : el('p', {}, vacio)];
  const pares = (x) => el('dl', { class: 'pares' }, x.map(([k, n]) => el('div', {}, el('dt', {}, k), el('dd', {}, String(n)))));
  const volver = () => { mirando = null; mostrarMercado(); };
  const m = p.mascota;
  return [
    el('button', { class: 'boton chico volver', type: 'button', al: () => { avisar(); volver(); } }, 'Volver'),
    el('ul', { class: 'gente una' }, tarjeta(p, v ? el('strong', { class: 'precio' }, pesos(v.precio)) : parte === 'vender' && el('p', { class: 'nota' }, 'Así lo ve quien lo quiera comprar.'),
      el('dl', { class: 'ficha' }, p.muerto && fila('Estado', 'Está muerto'), vidaYmana(p), oros(p),
        m && fila('Mascota', `${m.nombre || m.criatura}, ${m.criatura.toLowerCase()} de nivel ${m.nivel}`),
        fila('Mató', `${miles(p.mato)} personajes y ${miles(p.criaturas)} criaturas`),
        p.penas > 0 && fila('Penas', p.penas === 1 ? 'Una' : String(p.penas)), v && fila('Vende', vendedor(v))))),
    v && !v.mia && !mercado.no_puede && (mercado.sin_lugar ? el('p', { class: 'aviso' }, mercado.sin_lugar) : formulario([
      el('p', {}, `Vas a tener 2 horas para pagarle ${pesos(v.precio)} a quien lo vende y subir el comprobante. Al reservar te mostramos su alias.`), acepto(),
    ], 'Reservar', (f) => hacer('mercado_reservar', { venta: v.id, acepto: f.acepto.checked }))),
    ...grupo('Encima', p.inventario, 'No lleva nada.'),
    ...grupo('En la bóveda', p.boveda, 'Está vacía.'),
    el('h2', {}, 'Hechizos'), el('p', {}, p.hechizos.length ? p.hechizos.join(', ') + '.' : 'Ninguno.'),
    el('h2', {}, 'Atributos'), pares(p.atributos),
    el('h2', {}, 'Habilidades'), pares(p.habilidades), p.puntos > 0 && el('p', { class: 'nota' }, `Tiene ${p.puntos} puntos sin repartir.`),
    reglas()];
}

function enVenta(v) {
  const pie = el('div', { class: 'pie' });
  const cerrado = () => pie.replaceChildren(v.mia ? el('span', { class: 'nota' }, 'Es tuya') : boton('Reservar', abrir));
  const abrir = () => {
    pie.replaceChildren(formulario([
      el('p', {}, `Vas a tener 2 horas para pagarle ${pesos(v.precio)} al vendedor y subir el comprobante. Al reservar te mostramos su alias.`),
      personajesMios('Lo recibe'), acepto(),
    ], 'Reservar', (f) => hacer('mercado_reservar', { venta: v.id, personaje: f.personaje.value, acepto: f.acepto.checked })));
    const f = pie.querySelector('form');
    f.append(el('div', { class: 'botones' }, f.lastChild, boton('Ahora no', () => { cerrado(); pie.querySelector('button').focus(); })));
    f.personaje.focus();
  };
  cerrado();
  if (mercado.no_puede && !v.mia) pie.replaceChildren();
  return el('li', {}, icono(v.objeto), el('div', {}, el('h3', {}, cosa(v)), detalle(mercado.objetos[v.objeto]),
    el('p', { class: 'nota' }, `Vende ${v.vende}`, v.vendio > 0 ? ` (${v.vendio === 1 ? 'una venta' : `${v.vendio} ventas`})` : ' (primera venta)')),
  el('strong', { class: 'precio' }, pesos(v.precio)), pie);
}

// ------------------------------------------------------------------ vender

function vender() {
  if (mirando) return ficha();
  if (mercado.no_puede || mercado.freno) return [!mercado.no_puede && el('p', {}, mercado.freno), reglas()];
  if (cosas === 'personajes') return venderPersonajes();
  if (!mercado.personajes.length) return [cual(), el('p', {}, 'No tenés ningún personaje libre.')];
  const quien = elegir('De la bóveda de', 'personaje', mercado.personajes.map((p) => [p, p]), boveda?.personaje);
  const lugar = el('div', {});
  const traer = async (p) => {
    const r = await pedir('mercado_boveda', { personaje: p });
    if (!r) return;
    if (r.afuera) return afuera(r.error);
    if (!r.ok) return avisar(r.error);
    boveda = r;
    pintar();
  };
  const pintar = () => {
    const f = el('div', {});
    const casillas = boveda.cosas.map((c) => el('button', {
      type: 'button', class: c.no ? 'casilla no' : 'casilla', 'aria-pressed': 'false', title: c.nombre, 'aria-label': `${miles(c.cantidad)} x ${c.nombre}${c.no ? '. No se puede vender' : ''}`,
      al: (e) => {
        avisar();
        lugar.querySelectorAll('.casilla').forEach((b) => b.setAttribute('aria-pressed', String(b === e.currentTarget)));
        f.replaceChildren(...(c.no ? [el('p', { class: 'nota' }, `${c.nombre}. ${c.no}`)] : publicar(c)));
      },
    }, icono(c.objeto), c.cantidad > 1 && el('i', {}, miles(c.cantidad))));
    lugar.replaceChildren(boveda.cosas.length ? el('div', { class: 'casillas' }, casillas) : el('p', {}, 'Su bóveda está vacía. Para vender algo, guardalo antes en el banco.'), f);
  };
  quien.querySelector('select').addEventListener('change', (e) => { avisar(); traer(e.target.value); });
  if (boveda) pintar(); else setTimeout(() => traer(mercado.personajes[0]));
  return [
    cual(), el('p', {}, `Elegí algo de la bóveda. ${usadas()}`),
    el('form', {}, quien), lugar, reglas()];
}

const usadas = () => `Usás ${mercado.mias.filter((v) => v.vendo && v.abierta).length} de tus ${mercado.tope} publicaciones.`;
const nuevoPedido = () => [...crypto.getRandomValues(new Uint8Array(12))].map((b) => b.toString(16).padStart(2, '0')).join('');
/** El precio y a dónde se paga. */
function cobro(t) {
  const antes = mercado.mias.find((v) => v.vendo && v.alias) || {};
  return [
    campo(t, { type: 'number', name: 'precio', min: mercado.precio[0], max: mercado.precio[1], required: true }),
    campo('Tu alias de Mercado Pago', { name: 'alias', maxlength: 20, value: antes.alias, autocapitalize: 'none', spellcheck: 'false', autocomplete: 'off', required: true }),
    campo('Nombre y apellido del titular', { name: 'titular', maxlength: 60, value: antes.titular, autocomplete: 'name', required: true }),
    el('p', { class: 'nota' }, 'El alias y el nombre los ve solamente quien reserva, y el staff.'),
    acepto()];
}
const sinCreditos = (n) => el('p', {}, `Publicar cuesta ${n} créditos y tenés ${miles(mercado.saldo)}.`);

function venderPersonajes() {
  const lugar = el('ul', { class: 'gente' });
  const uno = (p) => {
    const pie = el('div', { class: 'pie' });
    const cerrado = () => pie.replaceChildren(el('div', { class: 'botones' }, !p.no && boton('Vender', abrir), boton('Ver cómo se muestra', () => mirar({ personaje: p.nombre }))));
    const abrir = () => {
      const pedido = nuevoPedido();
      const f = formulario([
        el('p', {}, `Mientras esté en venta no vas a poder jugar con ${p.nombre}. Se va con todo lo que tiene encima y en la bóveda, su oro y su mascota.`),
        ...cobro('Precio, en pesos'),
      ], `Poner en venta por ${mercado.comision_personaje} créditos`, (x) => hacer('mercado_publicar_personaje', {
        personaje: p.nombre, precio: Number(x.precio.value), alias: x.alias.value, titular: x.titular.value, acepto: x.acepto.checked, pedido,
      }));
      f.append(el('div', { class: 'botones' }, f.lastChild, boton('Ahora no', () => { cerrado(); pie.querySelector('button').focus(); })));
      if (mercado.saldo < mercado.comision_personaje) return pie.replaceChildren(sinCreditos(mercado.comision_personaje));
      pie.replaceChildren(f);
      f.precio.focus();
    };
    cerrado();
    return tarjeta(p, p.no && el('p', { class: 'nota' }, p.no), el('dl', { class: 'ficha' }, vidaYmana(p), oros(p), puestas(p)), pie);
  };
  const pintar = () => lugar.replaceChildren(...mios.map(uno));
  if (mios) pintar();
  else setTimeout(async () => {
    const r = await pedir('mercado_mios');
    if (!r) return;
    if (r.afuera) return afuera(r.error);
    if (!r.ok) return avisar(r.error);
    mios = r.mios;
    if (mios.length) pintar(); else lugar.replaceWith(el('p', {}, 'Todavía no tenés personajes.'));
  });
  return [cual(), el('p', {}, `Elegí a quién vender. ${usadas()}`), lugar, reglas()];
}

function publicar(c) {
  const pedido = nuevoPedido();
  const puede = mercado.saldo >= mercado.comision;
  return [
    el('div', { class: 'elegida' }, icono(c.objeto), el('div', {}, el('h2', {}, c.nombre), detalle(boveda.objetos[c.objeto]))),
    puede ? formulario([
      c.cantidad > 1 && campo(`Cuántos vendés (tenés ${miles(c.cantidad)})`, { type: 'number', name: 'cantidad', min: 1, max: c.cantidad, value: 1, required: true }),
      ...cobro(c.cantidad > 1 ? 'Precio por todo, en pesos' : 'Precio, en pesos'),
    ].filter(Boolean), `Publicar por ${mercado.comision} créditos`, (f) => {
      hacer('mercado_publicar', {
        personaje: boveda.personaje, lugar: c.lugar, objeto: c.objeto, cantidad: f.cantidad ? Number(f.cantidad.value) : 1, precio: Number(f.precio.value),
        alias: f.alias.value, titular: f.titular.value, acepto: f.acepto.checked, pedido,
      });
    }) : sinCreditos(mercado.comision),
  ];
}

// ------------------------------------------------------------------ las mías

function mias() {
  if (mirando) return ficha();
  if (![mercado.mias, mercado.reclamos, mercado.rechazos, mercado.marcas].some((v) => v.length)) return [el('p', {}, 'Todavía no vendiste ni compraste nada.'), reglas()];
  // Primero lo que espera que hagas algo.
  const abiertas = mercado.mias.filter((v) => v.abierta).sort((a, b) => espera(b) - espera(a));
  const grupo = (t, v, como) => (v.length ? [el('h2', {}, t), el('ul', { class: 'tratos' }, v.map(como))] : []);
  return [...grupo('Reclamos', mercado.reclamos.filter((r) => r.abierto), reclamado), ...grupo('En marcha', abiertas, trato), ...grupo('Pagos que te rechazaron', mercado.rechazos, rechazado),
    ...grupo('Terminadas', mercado.mias.filter((v) => !v.abierta), trato), ...grupo('Reclamos resueltos', mercado.reclamos.filter((r) => !r.abierto), reclamado),
    mercado.marcas.length > 0 && el('h2', {}, 'Tus marcas'), mercado.marcas.length > 0 && el('p', {}, 'Con tres reservas sin pagar no se puede usar el mercado por unos días, y con tres reclamos perdidos, por un año. Si una no corresponde, escribile al staff.'),
    mercado.marcas.length > 0 && tabla(['Fecha', 'Qué', 'Cuenta por'], mercado.marcas.map((m) => [m.fecha, `${m.que}, venta ${m.venta}`, m.cuenta_por])), reglas()].filter(Boolean);
}

/** Un botón que se cambia por la imagen. */
function imagen(t, accion, d, alt, chico) {
  const lugar = el('div', {}, el('button', { class: chico ? 'boton chico' : 'boton', type: 'button', al: async () => {
    avisar();
    const r = await pedir(accion, d);
    if (!r) return;
    if (r.afuera) return afuera(r.error);
    if (!r.ok) return avisar(r.error);
    lugar.replaceChildren(el('img', { class: 'comprobante', src: r.imagen, alt }));
  } }, t));
  return lugar;
}

/** `d`: de qué venta o de qué reclamo. */
const historia = (pasos, d, t = 'Todo lo que pasó', abierta) => el('details', { open: abierta }, el('summary', {}, t), tabla(['Fecha', 'Quién', 'Qué'], pasos.map((p) => [p.fecha, p.quien, [p.que,
  p.captura && imagen('Ver la captura', 'mercado_captura', { ...d, captura: p.captura }, `Captura que mandó ${p.quien}`, true),
  p.comprobante && imagen('Ver el comprobante', 'mercado_comprobante', { ...d, comprobante: p.comprobante }, 'Comprobante', true)]])));

/** Para contarle algo al staff, con una captura si hace falta. */
const contar = (t, listo, mandar, debe) => formulario([
  el('label', {}, t + ' ', el('textarea', { name: 'texto', maxlength: 300, rows: 2, required: debe })),
  campo('Una captura, si ayuda (la ven sólo vos y el staff)', { type: 'file', name: 'foto', accept: 'image/*' }),
], listo, async (f) => {
  const d = { texto: f.texto.value, imagen: '' };
  if (f.foto.files[0] && !(d.imagen = await leer(f.foto))) return;
  mandar(d);
});

/** Un reclamo por una venta terminada, para uno de los dos. */
function reclamado(r) {
  const gane = r.razon === r.mio;
  const que = r.mio ? (r.del_vendedor ? 'Dijiste que te desconocieron el pago.' : 'Dijiste que lo pagaste y te lo rechazaron.')
    : r.del_vendedor ? 'Quien te lo vendió dice que le desconocieron el pago.' : 'Quien te lo quiso comprar dice que lo pagó.';
  return el('li', { class: faltaContar(r) ? 'trato falta' : 'trato' },
    el('div', { class: 'elegida' }, dibujito(r), el('div', {}, el('h3', {}, cosa(r)), el('p', { class: 'nota' }, `${pesos(r.precio)} · venta ${r.venta} · reclamo del ${r.fecha}`)),
      el('span', { class: 'estado' }, r.abierto ? 'Lo está viendo el staff' : gane ? 'Te dieron la razón' : 'No te dieron la razón')),
    el('p', {}, que), !r.abierto && r.nota && el('p', { class: 'aviso' }, 'El staff: ', r.nota),
    r.abierto && contar('Contale al staff', 'Mandar', (d) => hacer('mercado_reclamo_decir', { reclamo: r.id, ...d })),
    historia(r.pasos, { reclamo: r.id }));
}

function rechazado(v) {
  return el('li', { class: 'trato' },
    el('div', { class: 'elegida' }, dibujito(v), el('div', {}, el('h3', {}, cosa(v)), el('p', { class: 'nota' }, `${pesos(v.precio)} · venta ${v.id} · ${v.fecha}`)), el('span', { class: 'estado' }, 'Rechazado')),
    el('p', {}, 'El staff: ', v.motivo),
    el('details', {}, el('summary', {}, 'Pagué de verdad: reclamar'), contar('Qué pasó', 'Reclamar', (d) => hacer('mercado_reclamar', { venta: v.id, ...d }), true)));
}

function trato(v) {
  const id = { venta: v.id };
  const quedan = v.falta ? ` Quedan ${v.falta}.` : '';
  const pj = v.es_personaje;
  const recibir = () => pj ? el('div', { class: 'botones' }, boton('Ya hice lugar', () => hacer('mercado_recibir', id))) : formulario([personajesMios('Que lo reciba')], 'Recibir', (f) => hacer('mercado_recibir', { ...id, personaje: f.personaje.value }));
  const pago = `${pesos(v.precio)} de ${v.pagador}, operación ${v.operacion}`;
  const decir = () => contar('Contale al staff', 'Mandar', (d) => hacer('mercado_decir', { ...id, ...d }));
  const desconocido = () => v.reclamable && el('details', {}, el('summary', {}, '¿Te desconocieron el pago?'),
    el('p', {}, `Contale al staff qué pasó y mandá la captura donde se ve que te sacaron la plata.${pj ? ' Si te dan la razón, el personaje puede volver a tu cuenta.' : ''}`),
    contar('Qué pasó', 'Reclamar', (d) => hacer('mercado_reclamar', { ...id, ...d }), true));
  const otroComprobante = () => el('details', {}, el('summary', {}, 'Subir otro comprobante'), pagar(v));
  const [estado, texto, ...mas] = (v.vendo ? {
    publicando: () => ['Publicando', 'Se está guardando.'],
    venta: () => [v.pausa ? 'En pausa' : 'En venta', `${pj ? 'Está congelado hasta que se venda o lo retires. ' : ''}${v.pausa ? `Por ahora nadie lo ve. ${v.pausa}` : 'Nadie lo reservó todavía.'}${quedan}`, el('div', { class: 'botones' }, boton('Retirar de la venta', () => hacer('mercado_retirar', id)))],
    reservada: () => ['Reservado', `Esperando que ${pj ? 'quien lo reservó' : v.recibe} pague.${quedan}`],
    pagada: () => ['Te pagaron', `Dicen que te transfirieron ${pago}. Entrá a tu cuenta de Mercado Pago y fijate si llegó: no te guíes por capturas.${quedan}`,
      el('div', { class: 'botones' }, boton('Sí, me llegó', () => hacer('mercado_cobre', { ...id, si: true }), true), boton('No me llegó', () => hacer('mercado_cobre', { ...id, si: false })))],
    confirmada: () => ['Lo revisa el staff', 'Dijiste que te llegó la plata. Cuando el staff lo apruebe, se entrega.', decir()],
    reclamo: () => ['En reclamo', `Lo está viendo el staff. Dicen que te transfirieron ${pago}.`, el('div', { class: 'botones' }, boton('Ya me llegó', () => hacer('mercado_cobre', { ...id, si: true }))), decir()],
    aprobada: () => ['Aprobado', 'Se está entregando.'],
    vendida: () => ['Vendido', pj ? 'Ya está en la cuenta de quien lo compró.' : `Lo recibió ${v.recibe}.`, desconocido()],
    devolviendo: () => pj ? ['Vuelve a tu cuenta', 'Se está descongelando.'] : ['Vuelve a tu bóveda', `Todavía no llegó a ${v.recibe}: no entra en su bóveda, o ya no está en tu cuenta. Hacé lugar y llega solo, o elegí otro personaje.`, recibir()],
    retirada: () => ['No se vendió', pj ? 'Podés volver a jugar con él, y los créditos volvieron.' : `Volvió a la bóveda de ${v.recibe}, y los créditos también.`],
    deshaciendo: () => ['Vuelve a tu cuenta', mercado.sin_lugar || 'El staff te dio la razón. Se está pasando a tu cuenta.', recibir()],
    deshecha: () => ['Se deshizo', 'El staff te dio la razón: volvió a tu cuenta, y los créditos también.'],
  } : {
    reservada: () => ['Falta que pagues', `Es tuyo hasta que se venza la reserva.${quedan}`, comoPagar(v), pagar(v), el('div', { class: 'botones' }, boton('Cancelar la reserva', () => hacer('mercado_cancelar', id)))],
    pagada: () => ['Esperando al vendedor', `Tiene que decir si le llegó la plata. Si no contesta, lo decide el staff.${quedan}`, otroComprobante()],
    confirmada: () => ['Lo revisa el staff', 'El vendedor dijo que le llegó. Cuando el staff lo apruebe, se entrega.', otroComprobante(), decir()],
    reclamo: () => ['En reclamo', `Lo está viendo el staff. ${pj ? 'El personaje sigue congelado.' : 'El objeto sigue guardado.'}`, otroComprobante(), decir()],
    aprobada: () => ['Aprobado', pj ? mercado.sin_lugar || 'Se está pasando a tu cuenta.' : `Todavía no llegó a ${v.recibe}: no entra en su bóveda, o ya no está en tu cuenta. Hacé lugar y llega solo, o elegí otro personaje.`, recibir()],
    deshaciendo: () => ['Se deshizo', 'El staff le dio la razón a quien lo vendió, y el personaje vuelve a su cuenta.'],
    deshecha: () => ['Se deshizo', 'El staff le dio la razón a quien lo vendió, y el personaje volvió a su cuenta.'],
    vendida: () => ['Comprado', pj ? 'Ya está en tu cuenta. Entrá al juego y elegilo.' : `Está en la bóveda de ${v.recibe}.`],
  })[v.estado]();
  return el('li', { class: espera(v) ? 'trato falta' : 'trato' },
    el('div', { class: 'elegida' }, dibujito(v), el('div', {}, el('h3', {}, cosa(v)), el('p', { class: 'nota' }, `${pj ? (v.vendo ? 'Lo vendés' : 'Lo comprás') : v.vendo ? `Lo vende ${v.vende}` : `Se lo comprás a ${v.vende}`} · ${pesos(v.precio)} · venta ${v.id}`)), el('span', { class: 'estado' }, estado)),
    el('p', {}, texto),
    v.nota && el('p', { class: 'aviso' }, 'El staff te pide: ', v.nota),
    ...mas, pj && v.abierta && el('div', { class: 'botones' }, boton('Ver el personaje', () => mirar(id))), historia(v.pasos, id));
}

function comoPagar(v) {
  const copiar = el('button', { class: 'boton chico', type: 'button', al: async () => { try { await navigator.clipboard.writeText(v.alias); copiar.textContent = 'Copiado'; } catch { copiar.textContent = 'No se pudo copiar'; } } }, 'Copiar');
  return el('dl', { class: 'ficha pagar' }, fila('Cuánto', el('strong', {}, pesos(v.precio))), fila('Alias', el('strong', {}, v.alias), ' ', copiar), fila('Titular', v.titular));
}

function pagar(v) {
  return formulario([
    campo('Comprobante (captura o foto)', { type: 'file', name: 'foto', accept: 'image/*', required: true }),
    campo('Número de operación', { name: 'operacion', maxlength: 40, autocomplete: 'off', value: v.operacion, required: true }),
    campo('Nombre y apellido del titular de la cuenta con la que pagaste', { name: 'pagador', maxlength: 60, autocomplete: 'name', value: v.pagador, required: true }),
  ], 'Ya pagué', async (f) => {
    const imagen = await leer(f.foto);
    if (imagen) hacer('mercado_pagar', { venta: v.id, imagen, operacion: f.operacion.value, pagador: f.pagador.value });
  });
}

async function leer(campo) {
  try { return await achicar(campo.files[0]); } catch { avisar('No se pudo leer esa imagen. Probá con una captura de pantalla.'); }
}

/** Una imagen en JPEG, de hasta 1600 puntos y 650 KB, en base64. De paso se pierde dónde se sacó la foto. */
async function achicar(archivo) {
  const b = await createImageBitmap(archivo);
  for (let lado = 1600, calidad = 0.85; lado >= 700; lado *= 0.8, calidad -= 0.08) {
    const k = Math.min(1, lado / Math.max(b.width, b.height));
    const c = el('canvas', { width: Math.max(1, Math.round(b.width * k)), height: Math.max(1, Math.round(b.height * k)) });
    const x = c.getContext('2d');
    x.fillStyle = '#fff';
    x.fillRect(0, 0, c.width, c.height);
    x.drawImage(b, 0, 0, c.width, c.height);
    const t = c.toDataURL('image/jpeg', calidad).split(',')[1];
    if (t.length <= 870000) return t;
  }
  throw new Error('muy grande');
}

// ------------------------------------------------------------------ el staff

function revisar() {
  if (mirando) return ficha();
  if (mirada) return laCuenta();
  const buscar = formulario([campo('Buscar una cuenta o un personaje', { type: 'search', name: 'de', maxlength: 30, autocapitalize: 'none', spellcheck: 'false', autocomplete: 'off', required: true })], 'Ver', (f) => verCuenta(f.de.value));
  return [
    ...(mercado.resolver.length ? [el('h2', {}, 'Reclamos de ventas terminadas'), el('ul', { class: 'tratos' }, mercado.resolver.map(paraResolver))] : []),
    ...(mercado.revisar.length ? [el('h2', {}, 'Ventas pagadas'), el('ul', { class: 'tratos' }, mercado.revisar.map(paraRevisar))] : []),
    !mercado.resolver.length && !mercado.revisar.length && el('p', {}, 'No hay nada para revisar.'), buscar];
}

async function verCuenta(de) {
  const r = await pedir('mercado_cuenta', { de });
  if (!r) return;
  if (r.afuera) return afuera(r.error);
  if (!r.ok) return avisar(r.error);
  mirada = r;
  mostrarMercado();
  $('mercado').querySelector('.volver').focus();
  $('mercado').scrollIntoView({ block: 'start' });
}

const cuantos = (n, uno, varios) => `${n || 'ningún'} ${n > 1 ? varios : uno}`;
const antecedentes = (x) => `Vendió ${x.vendio}, compró ${x.compro}. ${x.sin_pagar === 1 ? 'Una reserva' : `${x.sin_pagar || 'Ninguna'} ${x.sin_pagar ? 'reservas' : 'reserva'}`} sin pagar esta semana, ${cuantos(x.reclamos, 'reclamo perdido', 'reclamos perdidos')} este año`;
const parteDe = (t, x) => fila(t, x.personaje ? `${x.personaje}, cuenta ${x.cuenta} ` : `Cuenta ${x.cuenta} `, el('button', { class: 'boton chico', type: 'button', 'aria-label': `Ver la cuenta ${x.cuenta}`, al: () => { avisar(); verCuenta(x.cuenta); } }, 'Ver'), el('small', {}, antecedentes(x)));
const nota = (t, nombre = 'nota') => campo(t, { name: nombre, maxlength: 200, autocomplete: 'off', required: true });
const tilde = (nombre, t) => el('label', { class: 'tilde' }, el('input', { type: 'checkbox', name: nombre }), el('span', {}, t));

/** Todo lo de una cuenta, para el staff. */
function laCuenta() {
  const c = mirada;
  const de = c.de.cuenta;
  const sacar = (m) => {
    const lugar = el('div', {}, el('button', { class: 'boton chico', type: 'button', al: () => {
      lugar.replaceChildren(formulario([nota('Por qué se la sacás', 'motivo')], 'Sacar la marca', (f) => hacer('mercado_marca', { marca: m.id, motivo: f.motivo.value })));
      lugar.querySelector('input').focus();
    } }, 'Sacar'));
    return lugar;
  };
  return [
    el('button', { class: 'boton chico volver', type: 'button', al: () => { avisar(); mirada = null; mostrarMercado(); } }, 'Volver'),
    el('h2', {}, `Cuenta ${de}`),
    ...c.ojo.map((t) => el('p', { class: 'aviso' }, t)),
    el('dl', { class: 'ficha pagar' }, fila('Personajes', c.nombres.join(', ') || 'Ninguno'), fila('En el mercado', antecedentes(c.de)), c.bloqueo && fila('Bloqueada', `Desde el ${c.bloqueo.fecha}: ${c.bloqueo.motivo}`)),
    el('h2', {}, 'Marcas'),
    c.marcas.length ? tabla(['Fecha', 'Qué', 'Cuenta por', ''], c.marcas.map((m) => [m.fecha, `${m.que}, venta ${m.venta}`, m.quitada ? `Sacada: ${m.quitada}` : m.cuenta_por || 'Ya no cuenta', !m.quitada && m.cuenta_por && !c.es_mia && sacar(m)])) : el('p', {}, 'No tiene.'),
    el('h2', {}, 'Ventas y compras'),
    c.ventas.length ? tabla(['Fecha', 'Qué', 'Estado', { t: 'Precio', n: 1 }], c.ventas.map((v) => [v.fecha, [v.que, el('small', {}, `${v.vende ? 'Vende' : 'Compra'}, venta ${v.id}`)], v.estado, pesos(v.precio)])) : el('p', {}, 'Ninguna.'),
    !c.es_mia && el('h2', {}, c.bloqueo ? 'Dejarla entrar de nuevo' : 'Dejarla afuera del mercado'),
    !c.es_mia && el('p', {}, c.bloqueo ? 'Va a poder vender y comprar, y lo que tenía en venta vuelve a verse.' : 'No va a poder vender ni comprar, y lo que tiene en venta queda en pausa. Lo que ya está pagado se termina igual.'),
    !c.es_mia && formulario([nota('Motivo (lo va a leer)', 'motivo')], c.bloqueo ? 'Volver a habilitarla' : 'Dejarla afuera', (f) => hacer('mercado_bloquear', { de, bloquea: !c.bloqueo, motivo: f.motivo.value })),
  ];
}

function paraResolver(r) {
  const resolver = (que) => (f) => hacer('mercado_reclamo_resolver', { reclamo: r.id, que, nota: f.nota.value, falta: !!f.falta?.checked, devolver: !!f.devolver?.checked });
  return el('li', { class: 'trato falta' },
    el('div', { class: 'elegida' }, dibujito(r), el('div', {}, el('h3', {}, cosa(r)), el('p', { class: 'nota' }, `${pesos(r.precio)} · venta ${r.venta} · reclamo del ${r.fecha}`)), el('span', { class: 'estado' }, r.del_vendedor ? 'Reclama quien vendió' : 'Reclama quien compraba')),
    el('p', {}, r.del_vendedor ? 'Dice que le desconocieron el pago después de entregar.' : 'Dice que pagó de verdad y se lo rechazaron.'),
    el('dl', { class: 'ficha' }, parteDe('Vende', r.vendedor), parteDe('Compra', r.comprador), fila('Alias', r.alias, el('small', {}, `Titular: ${r.titular}`))),
    historia(r.pasos, { reclamo: r.id }, 'El reclamo', true), historia(r.de_la_venta, { venta: r.venta }, 'Cómo fue la venta'),
    r.participo ? el('p', { class: 'nota' }, 'Participás de este reclamo: lo tiene que resolver otra persona del staff.') : el('div', { class: 'resolver' },
      formulario([nota('Motivo (lo leen los dos)'), r.se_devuelve && tilde('devolver', 'Devolverle el personaje a quien lo vendió'), tilde('falta', `Marcar a quien ${r.del_vendedor ? 'compró' : 'vende'}`)].filter(Boolean), 'Tiene razón', resolver('razon')),
      formulario([nota('Motivo (lo leen los dos)'), tilde('falta', 'Marcar a quien reclamó: mintió')], 'No tiene razón', resolver('sin_razon')),
      formulario([nota('Qué les pedís a los dos')], 'Pedir algo más', resolver('datos'))));
}

function paraRevisar(v) {
  const id = { venta: v.id };
  const reclamo = v.estado === 'reclamo';
  const resolver = (que) => (f) => hacer('mercado_resolver', { ...id, que, nota: f.nota ? f.nota.value : '', falta: !!f.falta?.checked });
  return el('li', { class: 'trato falta' },
    el('div', { class: 'elegida' }, dibujito(v), el('div', {}, el('h3', {}, cosa(v)), el('p', { class: 'nota' }, `${pesos(v.precio)} · venta ${v.id} · ${v.fecha}`)), el('span', { class: 'estado' }, reclamo ? 'Reclamo' : 'El vendedor cobró')),
    ...v.ojo.map((t) => el('p', { class: 'aviso' }, t)),
    el('dl', { class: 'ficha' }, parteDe('Vende', v.vendedor), parteDe('Compra', v.comprador),
      fila('Alias', v.alias, el('small', {}, `Titular: ${v.titular}`)), fila('Pagó', v.pagador, el('small', {}, `Operación ${v.operacion}`)), v.nota && fila('Le pediste', v.nota)),
    imagen('Ver el comprobante', 'mercado_comprobante', id, `Comprobante de la operación ${v.operacion}`), v.es_personaje && el('div', { class: 'botones' }, boton('Ver el personaje', () => mirar(id))), historia(v.pasos, id),
    v.participo ? el('p', { class: 'nota' }, 'Participás de esta venta: la tiene que resolver otra persona del staff.') : el('div', { class: 'resolver' },
      formulario(reclamo ? [tilde('falta', 'El vendedor negó un pago que sí llegó')] : [], 'Aprobar y entregar', resolver('aprobar')),
      formulario([nota('Motivo del rechazo'), tilde('falta', 'El comprobante es falso')], 'Rechazar', resolver('rechazar')),
      formulario([nota('Qué les pedís a los dos')], 'Pedir algo más', resolver('datos'))));
}
