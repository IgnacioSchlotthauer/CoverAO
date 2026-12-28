// La solapa Mercado. Usa lo de cuenta.js, que se carga antes.
'use strict';
let mercado = null;
let parte = 'comprar';
let boveda = null;
const filtros = { texto: '', tipo: '', clase: '', nivel: '', orden: 'nuevo' };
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
  mostrarMercado();
  avisar(error, mensaje);
  return true;
}

function mostrarMercado() {
  const m = mercado;
  if (!m) return $('mercado').replaceChildren(el('p', {}, 'Cargando…'));
  const partes = [['comprar', 'Comprar'], ['vender', 'Vender'], ['mias', 'Mis ventas y compras', m.mias.filter(espera).length]];
  if (m.staff) partes.push(['revisar', 'Revisar', m.revisar.length]);
  if (!partes.some((p) => p[0] === parte)) parte = 'comprar';
  const dentro = { comprar, vender, mias, revisar }[parte]();
  $('mercado').replaceChildren(...[
    m.prueba && el('p', { class: 'aviso' }, 'El mercado está en prueba: todavía no transfieras plata de verdad. Los objetos sí se mueven.'),
    el('div', { class: 'partes', role: 'group', 'aria-label': 'Mercado' }, partes.map(([id, t, n]) =>
      el('button', { type: 'button', 'aria-pressed': String(id === parte), al: () => { avisar(); parte = id; boveda = null; mostrarMercado(); } }, t, n > 0 && el('b', {}, String(n))))),
    m.no_puede && parte !== 'revisar' && el('p', { class: 'nota' }, m.no_puede),
    ...dentro].filter(Boolean));
}

/** ¿Esta venta espera que haga algo? */
function espera(v) {
  if (v.vendo) return v.estado === 'pagada' || v.estado === 'devolviendo';
  return v.estado === 'reservada' || v.estado === 'aprobada';
}

const icono = (n) => {
  const o = mercado.objetos[n] || (boveda && boveda.objetos[n]);
  return el('span', { class: 'icono' }, o && el('img', { src: `/icono/${o.grh}.png`, alt: '', loading: 'lazy' }));
};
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
    'Hay que ser mayor de 18 años.',
  ].map((t) => el('li', {}, t))));
}
const acepto = () => el('label', { class: 'tilde' }, el('input', { type: 'checkbox', name: 'acepto', required: true }), el('span', {}, 'Soy mayor de 18 años y acepto las reglas.'));

// ------------------------------------------------------------------ comprar

function comprar() {
  const lista = el('ul', { class: 'ofertas' });
  const cuantos = el('p', { class: 'nota', role: 'status' });
  const tipos = [...new Set(mercado.venta.map((v) => mercado.objetos[v.objeto]?.tipo_nombre).filter(Boolean))].sort((a, b) => a.localeCompare(b, 'es'));
  const buscar = el('form', { class: 'filtros', role: 'search' },
    el('label', {}, 'Buscar ', el('input', { type: 'search', name: 'texto', maxlength: 40, value: filtros.texto })),
    elegir('Tipo', 'tipo', [['', 'Todos'], ...tipos.map((t) => [t, t])], filtros.tipo),
    elegir('Lo usa', 'clase', [['', 'Cualquiera'], ...CLASES.map((c) => [c, ACENTOS[c] || c])], filtros.clase),
    el('label', {}, 'Hasta nivel ', el('input', { type: 'number', name: 'nivel', min: 1, max: 60, value: filtros.nivel })),
    elegir('Orden', 'orden', [['nuevo', 'Lo más nuevo'], ['barato', 'Precio: de menor a mayor'], ['caro', 'Precio: de mayor a menor'], ['nombre', 'Nombre']], filtros.orden));
  const ver = () => {
    const t = llano(filtros.texto.trim());
    const v = mercado.venta.filter((x) => {
      const o = mercado.objetos[x.objeto] || {};
      return (!t || llano(x.nombre).includes(t)) && (!filtros.tipo || o.tipo_nombre === filtros.tipo)
        && (!filtros.clase || !(o.clases_prohibidas || []).includes(filtros.clase)) && (!filtros.nivel || (o.nivel || 0) <= Number(filtros.nivel));
    });
    const por = { barato: (a, b) => a.precio - b.precio, caro: (a, b) => b.precio - a.precio, nombre: (a, b) => a.nombre.localeCompare(b.nombre, 'es') }[filtros.orden];
    if (por) v.sort(por);
    cuantos.textContent = !mercado.venta.length ? 'Todavía no hay nada en venta.' : v.length === 1 ? 'Hay una cosa.' : v.length ? `Hay ${v.length} cosas.` : 'No hay nada así. Probá con otra búsqueda.';
    lista.replaceChildren(...v.map(enVenta));
  };
  buscar.addEventListener('submit', (e) => e.preventDefault());
  buscar.addEventListener('input', (e) => { filtros[e.target.name] = e.target.value; ver(); });
  ver();
  return [mercado.venta.length > 0 && buscar, cuantos, lista, reglas()];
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
  if (mercado.no_puede) return [reglas()];
  if (!mercado.personajes.length) return [el('p', {}, 'Todavía no tenés personajes.')];
  const abiertas = mercado.mias.filter((v) => v.vendo && v.abierta).length;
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
    el('p', {}, `Elegí algo de la bóveda. Usás ${abiertas} de tus ${mercado.tope} publicaciones.`),
    el('form', {}, quien), lugar, reglas()];
}

function publicar(c) {
  const antes = mercado.mias.find((v) => v.vendo && v.alias) || {};
  const pedido = [...crypto.getRandomValues(new Uint8Array(12))].map((b) => b.toString(16).padStart(2, '0')).join('');
  const puede = mercado.saldo >= mercado.comision;
  return [
    el('div', { class: 'elegida' }, icono(c.objeto), el('div', {}, el('h2', {}, c.nombre), detalle(boveda.objetos[c.objeto]))),
    puede ? formulario([
      c.cantidad > 1 && campo(`Cuántos vendés (tenés ${miles(c.cantidad)})`, { type: 'number', name: 'cantidad', min: 1, max: c.cantidad, value: 1, required: true }),
      campo(c.cantidad > 1 ? 'Precio por todo, en pesos' : 'Precio, en pesos', { type: 'number', name: 'precio', min: mercado.precio[0], max: mercado.precio[1], required: true }),
      campo('Tu alias de Mercado Pago', { name: 'alias', maxlength: 20, value: antes.alias, autocapitalize: 'none', spellcheck: 'false', autocomplete: 'off', required: true }),
      campo('Nombre y apellido del titular', { name: 'titular', maxlength: 60, value: antes.titular, autocomplete: 'name', required: true }),
      el('p', { class: 'nota' }, 'El alias y el nombre los ve solamente quien reserva, y el staff.'),
      acepto(),
    ].filter(Boolean), `Publicar por ${mercado.comision} créditos`, (f) => {
      hacer('mercado_publicar', {
        personaje: boveda.personaje, lugar: c.lugar, objeto: c.objeto, cantidad: f.cantidad ? Number(f.cantidad.value) : 1, precio: Number(f.precio.value),
        alias: f.alias.value, titular: f.titular.value, acepto: f.acepto.checked, pedido,
      });
    }) : el('p', {}, `Publicar cuesta ${mercado.comision} créditos y tenés ${miles(mercado.saldo)}.`),
  ];
}

// ------------------------------------------------------------------ las mías

function mias() {
  if (!mercado.mias.length) return [el('p', {}, 'Todavía no vendiste ni compraste nada.'), reglas()];
  // Primero lo que espera que hagas algo.
  const abiertas = mercado.mias.filter((v) => v.abierta).sort((a, b) => espera(b) - espera(a));
  const grupo = (t, v) => (v.length ? [el('h2', {}, t), el('ul', { class: 'tratos' }, v.map(trato))] : []);
  return [...grupo('En marcha', abiertas), ...grupo('Terminadas', mercado.mias.filter((v) => !v.abierta)), reglas()];
}

const historia = (v) => el('details', {}, el('summary', {}, 'Todo lo que pasó'), tabla(['Fecha', 'Quién', 'Qué'], v.pasos.map((p) => [p.fecha, p.quien, p.que])));

function trato(v) {
  const id = { venta: v.id };
  const quedan = v.falta ? ` Quedan ${v.falta}.` : '';
  const recibir = () => formulario([personajesMios('Que lo reciba')], 'Recibir', (f) => hacer('mercado_recibir', { ...id, personaje: f.personaje.value }));
  const pago = `${pesos(v.precio)} de ${v.pagador}, operación ${v.operacion}`;
  const decir = () => formulario([el('label', {}, 'Contale al staff ', el('textarea', { name: 'texto', maxlength: 300, rows: 2, required: true }))], 'Mandar', (f) => hacer('mercado_decir', { ...id, texto: f.texto.value }));
  const otroComprobante = () => el('details', {}, el('summary', {}, 'Subir otro comprobante'), pagar(v));
  const [estado, texto, ...cosas] = (v.vendo ? {
    publicando: () => ['Publicando', 'Se está guardando.'],
    venta: () => ['En venta', `Nadie lo reservó todavía.${quedan}`, el('div', { class: 'botones' }, boton('Retirar de la venta', () => hacer('mercado_retirar', id)))],
    reservada: () => ['Reservado', `Esperando que ${v.recibe} pague.${quedan}`],
    pagada: () => ['Te pagaron', `Dicen que te transfirieron ${pago}. Entrá a tu cuenta de Mercado Pago y fijate si llegó: no te guíes por capturas.${quedan}`,
      el('div', { class: 'botones' }, boton('Sí, me llegó', () => hacer('mercado_cobre', { ...id, si: true }), true), boton('No me llegó', () => hacer('mercado_cobre', { ...id, si: false })))],
    confirmada: () => ['Lo revisa el staff', 'Dijiste que te llegó la plata. Cuando el staff lo apruebe, se entrega.', decir()],
    reclamo: () => ['En reclamo', `Lo está viendo el staff. Dicen que te transfirieron ${pago}.`, el('div', { class: 'botones' }, boton('Ya me llegó', () => hacer('mercado_cobre', { ...id, si: true }))), decir()],
    aprobada: () => ['Aprobado', 'Se está entregando.'],
    vendida: () => ['Vendido', `Lo recibió ${v.recibe}.`],
    devolviendo: () => ['Vuelve a tu bóveda', `No entra en la bóveda de ${v.recibe}. Hacé lugar y llega solo, o elegí otro personaje.`, recibir()],
    retirada: () => ['No se vendió', `Volvió a la bóveda de ${v.recibe}, y los créditos también.`],
  } : {
    reservada: () => ['Falta que pagues', `Es tuyo hasta que se venza la reserva.${quedan}`, comoPagar(v), pagar(v), el('div', { class: 'botones' }, boton('Cancelar la reserva', () => hacer('mercado_cancelar', id)))],
    pagada: () => ['Esperando al vendedor', `Tiene que decir si le llegó la plata. Si no contesta, lo decide el staff.${quedan}`, otroComprobante()],
    confirmada: () => ['Lo revisa el staff', 'El vendedor dijo que le llegó. Cuando el staff lo apruebe, se entrega.', otroComprobante(), decir()],
    reclamo: () => ['En reclamo', 'Lo está viendo el staff. El objeto sigue guardado.', otroComprobante(), decir()],
    aprobada: () => ['Aprobado', `No entra en la bóveda de ${v.recibe}. Hacé lugar y llega solo, o elegí otro personaje.`, recibir()],
    vendida: () => ['Comprado', `Está en la bóveda de ${v.recibe}.`],
  })[v.estado]();
  return el('li', { class: espera(v) ? 'trato falta' : 'trato' },
    el('div', { class: 'elegida' }, icono(v.objeto), el('div', {}, el('h3', {}, cosa(v)), el('p', { class: 'nota' }, `${v.vendo ? `Lo vende ${v.vende}` : `Se lo comprás a ${v.vende}`} · ${pesos(v.precio)} · venta ${v.id}`)), el('span', { class: 'estado' }, estado)),
    el('p', {}, texto),
    v.nota && el('p', { class: 'aviso' }, 'El staff te pide: ', v.nota),
    ...cosas, historia(v));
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
    let imagen;
    try { imagen = await achicar(f.foto.files[0]); } catch { return avisar('No se pudo leer esa imagen. Probá con una captura de pantalla.'); }
    hacer('mercado_pagar', { venta: v.id, imagen, operacion: f.operacion.value, pagador: f.pagador.value });
  });
}

/** El comprobante en JPEG, de hasta 1600 puntos y 650 KB, en base64. De paso se pierde dónde se sacó la foto. */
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
  if (!mercado.revisar.length) return [el('p', {}, 'No hay nada para revisar.')];
  return [el('ul', { class: 'tratos' }, mercado.revisar.map(paraRevisar))];
}

function paraRevisar(v) {
  const id = { venta: v.id };
  const reclamo = v.estado === 'reclamo';
  const quien = (t, x) => fila(t, `${x.personaje}, cuenta ${x.cuenta}`, el('small', {}, `Vendió ${x.vendio}, compró ${x.compro}, ${x.sin_pagar} reservas sin pagar, ${x.reclamos} reclamos perdidos`));
  const foto = el('div', {}, boton('Ver el comprobante', async () => {
    const r = await pedir('mercado_comprobante', id);
    if (!r) return;
    if (r.afuera) return afuera(r.error);
    if (!r.ok) return avisar(r.error);
    foto.replaceChildren(el('img', { class: 'comprobante', src: r.imagen, alt: `Comprobante de la operación ${v.operacion}` }));
  }));
  const resolver = (que) => (f) => hacer('mercado_resolver', { ...id, que, nota: f.nota ? f.nota.value : '', falta: !!f.falta?.checked });
  const nota = (t) => campo(t, { name: 'nota', maxlength: 200, autocomplete: 'off', required: true });
  const falta = (t) => el('label', { class: 'tilde' }, el('input', { type: 'checkbox', name: 'falta' }), el('span', {}, t));
  return el('li', { class: 'trato falta' },
    el('div', { class: 'elegida' }, icono(v.objeto), el('div', {}, el('h3', {}, cosa(v)), el('p', { class: 'nota' }, `${pesos(v.precio)} · venta ${v.id} · ${v.fecha}`)), el('span', { class: 'estado' }, reclamo ? 'Reclamo' : 'El vendedor cobró')),
    el('dl', { class: 'ficha' }, quien('Vende', v.vendedor), quien('Compra', v.comprador),
      fila('Alias', v.alias, el('small', {}, `Titular: ${v.titular}`)), fila('Pagó', v.pagador, el('small', {}, `Operación ${v.operacion}`)), v.nota && fila('Le pediste', v.nota)),
    foto, historia(v),
    v.participo ? el('p', { class: 'nota' }, 'Participás de esta venta: la tiene que resolver otra persona del staff.') : el('div', { class: 'resolver' },
      formulario(reclamo ? [falta('El vendedor negó un pago que sí llegó')] : [], 'Aprobar y entregar', resolver('aprobar')),
      formulario([nota('Motivo del rechazo'), falta('El comprobante es falso')], 'Rechazar', resolver('rechazar')),
      formulario([nota('Qué les pedís a los dos')], 'Pedir algo más', resolver('datos'))));
}
