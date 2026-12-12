'use strict';
// Editor de datos de CoverAO: página única, JS sin dependencias.

// ---------------------------------------------------------------------------------------
// Utilidades
// ---------------------------------------------------------------------------------------
const $ = (s, el = document) => el.querySelector(s);

function h(tag, attrs, ...hijos) {
  const el = document.createElement(tag);
  if (attrs) {
    for (const [k, v] of Object.entries(attrs)) {
      if (v === null || v === undefined || v === false) continue;
      if (k.startsWith('on')) el.addEventListener(k.slice(2), v);
      else if (k === 'class') el.className = v;
      else if (k === 'value') el.value = v;
      else if (k === 'checked') el.checked = v;
      else el.setAttribute(k, v === true ? '' : v);
    }
  }
  for (const c of hijos.flat(Infinity)) {
    if (c === null || c === undefined || c === false) continue;
    el.append(c instanceof Node ? c : document.createTextNode(String(c)));
  }
  return el;
}

async function api(url, cuerpo) {
  const opt = cuerpo === undefined ? {} : {
    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(cuerpo),
  };
  const r = await fetch(url, opt);
  let j;
  try { j = await r.json(); } catch (e) { throw new Error('Respuesta inválida del editor (¿se cerró el programa?)'); }
  if (!r.ok) throw new Error(j.error || ('Error ' + r.status));
  return j;
}

let toastTimer = null;
function toast(msg, error = false, ms = 5000) {
  const t = $('#toast');
  t.textContent = msg;
  t.className = 'toast' + (error ? ' error' : '');
  t.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { t.hidden = true; }, error ? Math.max(ms, 9000) : ms);
}

const sinTildes = s => (s || '').normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
const mayus = s => (s || '').toUpperCase();

function coincide(patron, clave) {
  const p = mayus(patron), k = mayus(clave);
  if (p.endsWith('#')) {
    const pre = p.slice(0, -1);
    return k.length > pre.length && k.startsWith(pre) && /^\d+$/.test(k.slice(pre.length));
  }
  return p === k;
}
const numDe = (patron, clave) => parseInt(clave.slice(patron.length - 1), 10);

// Val() de VB6 simplificado: número al principio del texto.
function val(s) {
  const m = String(s || '').replace(/[ \t]/g, '').match(/^[+-]?(\d+\.?\d*|\.\d+)/);
  return m ? parseFloat(m[0]) : 0;
}
function esNumero(v) {
  const t = String(v).trim();
  return t === '' || /^[+-]?(\d+\.?\d*|\.\d+)$/.test(t);
}

// ---------------------------------------------------------------------------------------
// Estado
// ---------------------------------------------------------------------------------------
const S = {
  estado: null,
  campos: null,
  listas: {},            // archivo -> {registros, cantidad, clave_cantidad}
  nombres: { objetos: new Map(), hechizos: new Map(), npcs: new Map() },
  pestana: 'npcs',
  sel: {},               // archivo -> seccion elegida
  busqueda: {},          // archivo -> texto del buscador
  form: null,            // formulario abierto
  sucio: false,
};

const TITULOS = { npcs: 'NPC', objetos: 'Objeto', hechizos: 'Hechizo' };
const ES_REGISTRO = p => p === 'npcs' || p === 'objetos' || p === 'hechizos';

// Claves numeradas que se editan como lista: patrón, clave contador, tipo de cada elemento.
const LISTAS = {
  npcs: [
    { patron: 'Obj#', contador: 'NROITEMS', tipo: 'objcant', titulo: 'Objetos (venta / drops)' },
    { patron: 'Sp#', contador: 'LanzaSpells', tipo: 'hechizo', titulo: 'Hechizos' },
    { patron: 'Exp#', contador: 'NROEXP', tipo: 'texto', titulo: 'Frases' },
  ],
  objetos: [
    { patron: 'CP#', contador: null, tipo: 'clase', titulo: 'Clases que NO lo pueden usar' },
  ],
  hechizos: [],
};

const CLASES = ['Clerigo', 'Mago', 'Guerrero', 'Asesino', 'Ladron', 'Bardo', 'Druida', 'Gladiador',
  'Paladin', 'Cazador', 'Pescador', 'Herrero', 'Leñador', 'Minero', 'Carpintero', 'Sastre',
  'Mercenario', 'Nigromante'];

function nombreRef(tipo, n) {
  const m = tipo === 'obj' || tipo === 'objcant' ? S.nombres.objetos
    : tipo === 'hechizo' ? S.nombres.hechizos : S.nombres.npcs;
  return m.get(Number(n));
}

// ---------------------------------------------------------------------------------------
// Validación (la misma idea que validar.rs; el servidor vuelve a validar al guardar)
// ---------------------------------------------------------------------------------------
const RANGOS = {
  byte: [0, 255, 'entre 0 y 255'], sino: [0, 255, 'entre 0 y 255'],
  entero: [-32768, 32767, 'entre -32768 y 32767'], obj: [-32768, 32767, 'entre -32768 y 32767'],
  hechizo: [-32768, 32767, 'entre -32768 y 32767'], npc: [-32768, 32767, 'entre -32768 y 32767'],
  largo: [-2147483648, 2147483647, 'entre -2147483648 y 2147483647'],
};

function validar(campo, v) {
  if (!campo) return null;
  const t = campo.tipo;
  if (t === 'texto') return v.length > 1023 ? { nivel: 'aviso', msg: 'el juego lee como máximo 1023 letras' } : null;
  if (t === 'clase') {
    if (v.trim() && !CLASES.some(c => mayus(c) === mayus(v.trim())))
      return { nivel: 'aviso', msg: 'el juego no conoce esa clase y la ignora' };
    return null;
  }
  if (t === 'objcant') {
    if (!v.includes('-')) return { nivel: 'error', msg: 'tiene que ser objeto-cantidad, p.ej. 31-100' };
    const [a, b] = v.split('-');
    if (!esNumero(a) || !esNumero(b)) return { nivel: 'error', msg: 'objeto y cantidad tienen que ser números' };
    if (val(a) > 32767 || val(b) > 32767 || val(a) < -32768 || val(b) < -32768) return { nivel: 'error', msg: 'número demasiado grande (máximo 32767)' };
    if (val(a) > 0 && !nombreRef('obj', val(a))) return { nivel: 'aviso', msg: `no existe el objeto ${val(a)}` };
    return null;
  }
  if (t === 'decimal') {
    if (v.includes(',')) return { nivel: 'error', msg: 'usá punto para los decimales (0.5), no coma' };
    if (!esNumero(v)) return { nivel: 'error', msg: `«${v}» no es un número` };
    const x = val(v);
    if (campo.min !== null && (x < campo.min || x > campo.max)) return { nivel: 'error', msg: `tiene que estar entre ${campo.min} y ${campo.max}` };
    return null;
  }
  const r = RANGOS[t];
  if (!r) return null;
  if (!esNumero(v)) return { nivel: 'error', msg: `«${v}» no es un número (sin puntos de miles)` };
  const x = val(v);
  if (Math.round(x) < r[0] || Math.round(x) > r[1]) return { nivel: 'error', msg: `no entra: tiene que ser ${r[2]}` };
  if (campo.min !== null && campo.min !== undefined && (x < campo.min || x > campo.max)) return { nivel: 'error', msg: `tiene que estar entre ${campo.min} y ${campo.max}` };
  if (x % 1 !== 0) return { nivel: 'aviso', msg: 'tiene decimales: el juego lo redondea' };
  if (t === 'sino' && v.trim() !== '' && x !== 0 && x !== 1) return { nivel: 'aviso', msg: 'normalmente es 0 (no) o 1 (sí)' };
  if ((t === 'obj' || t === 'hechizo' || t === 'npc') && x > 0 && !nombreRef(t, x))
    return { nivel: 'aviso', msg: `no existe ${t === 'obj' ? 'el objeto' : t === 'hechizo' ? 'el hechizo' : 'el NPC'} ${x}` };
  return null;
}

// ---------------------------------------------------------------------------------------
// Arranque y pestañas
// ---------------------------------------------------------------------------------------
async function iniciar() {
  try {
    S.estado = await api('/api/estado');
    S.campos = await api('/api/campos');
    await Promise.all(['npcs', 'objetos', 'hechizos'].map(cargarLista));
  } catch (e) {
    $('#detalle').textContent = 'No se pudo cargar: ' + e.message;
    return;
  }
  pintarDestino();
  for (const b of document.querySelectorAll('[data-p]')) b.addEventListener('click', () => irA(b.dataset.p));
  $('#buscar').addEventListener('input', () => { S.busqueda[S.pestana] = $('#buscar').value; pintarLista(); });
  $('#verBorrados').addEventListener('change', pintarLista);
  $('#btnNuevoCopia').addEventListener('click', () => nuevo(true));
  $('#btnNuevoVacio').addEventListener('click', () => nuevo(false));
  window.addEventListener('beforeunload', e => { if (S.sucio) { e.preventDefault(); e.returnValue = ''; } });
  const inicial = (location.hash || '#npcs').slice(1);
  irA(['npcs', 'objetos', 'hechizos', 'balance', 'gms', 'faccion', 'otros', 'cambios', 'llevar'].includes(inicial) ? inicial : 'npcs');
}

function pintarDestino() {
  const e = S.estado;
  const d = $('#aviso-destino');
  const errores = e.archivos.filter(a => a.error).map(a => `${a.rel}: ${a.error}`);
  if (e.en_repo) {
    d.className = 'aviso-destino repo';
    d.textContent = `Guardando DIRECTO en el repo (${e.repo}). Se deja una copia .bak de cada archivo antes del primer cambio.`;
  } else {
    d.className = 'aviso-destino';
    d.textContent = `Los cambios se guardan en ${e.salida} (el repo no se toca). Datos del juego: ${e.repo}.`;
  }
  const deSalida = e.en_repo ? [] : e.archivos.filter(a => a.origen === a.destino).map(a => a.rel);
  if (deSalida.length) d.append(h('div', null, `Seguís desde una sesión anterior: ${deSalida.join(', ')} se leen de la carpeta de salida (no del repo). Si ya los llevaste al repo, cerrá el editor y borrá esa carpeta para empezar de cero.`));
  if (errores.length) d.append(h('div', { class: 'msg error' }, errores.join(' · ')));
  d.append(' ', h('button', { class: 'chico', onclick: releer, title: 'Vuelve a leer todos los archivos (si los cambiaste con otro programa)' }, 'Releer archivos del disco'));
}

async function releer() {
  if (!confirmarSalir()) return;
  try {
    for (const a of S.estado.archivos) await api('/api/recargar', { archivo: a.id });
    await Promise.all(['npcs', 'objetos', 'hechizos'].map(cargarLista));
    await actualizarEstado();
  } catch (e) { toast(e.message, true); return; }
  pintarDestino();
  const p = S.pestana;
  S.pestana = null;
  irA(p);
  toast('Archivos releídos del disco.');
}

async function actualizarEstado() {
  S.estado = await api('/api/estado');
  const n = S.estado.cambios;
  const g = $('#nCambios');
  g.hidden = !n;
  g.textContent = n;
}

function confirmarSalir() {
  if (!S.sucio) return true;
  if (confirm('Tenés cambios sin guardar en esta pantalla. ¿Descartarlos?')) { S.sucio = false; return true; }
  return false;
}

function irA(p) {
  if (p !== S.pestana && !confirmarSalir()) return;
  S.pestana = p;
  history.replaceState(null, '', '#' + p);
  for (const b of document.querySelectorAll('#pestanas button')) b.classList.toggle('activa', b.dataset.p === p);
  for (const id of ['p-registros', 'p-balance', 'p-gms', 'p-faccion', 'p-otros', 'p-cambios', 'p-llevar']) $('#' + id).hidden = true;
  if (ES_REGISTRO(p)) {
    $('#p-registros').hidden = false;
    $('#buscar').value = S.busqueda[p] || '';
    $('#buscar').placeholder = `Buscar ${p === 'npcs' ? 'NPC' : p === 'objetos' ? 'objeto' : 'hechizo'} por número o nombre…`;
    pintarLista();
    if (S.sel[p]) abrir(p, S.sel[p]); else $('#detalle').replaceChildren(h('div', { class: 'vacio' }, 'Elegí uno de la lista para editarlo.'));
  } else {
    const panel = $('#p-' + p);
    panel.hidden = false;
    ({ balance: pintarBalance, gms: pintarGms, faccion: pintarFaccion, otros: pintarOtros, cambios: pintarCambios, llevar: pintarLlevar })[p](panel);
  }
}

// ---------------------------------------------------------------------------------------
// Lista de registros
// ---------------------------------------------------------------------------------------
async function cargarLista(arch) {
  const l = await api('/api/lista?archivo=' + arch);
  S.listas[arch] = l;
  const m = new Map();
  for (const r of l.registros) if (r.cargado && !m.has(r.num)) m.set(r.num, r.nombre || '(sin nombre)');
  S.nombres[arch] = m;
}

function pintarLista() {
  const arch = S.pestana;
  if (!ES_REGISTRO(arch)) return;
  const l = S.listas[arch];
  const q = sinTildes($('#buscar').value.trim());
  const verB = $('#verBorrados').checked;
  const ul = $('#items');
  ul.replaceChildren();
  let n = 0;
  for (const r of l.registros) {
    if (!verB && r.borrado) continue;
    if (q && !(String(r.num) === q || String(r.num).startsWith(q) || sinTildes(r.nombre).includes(q))) continue;
    n++;
    const li = h('li', {
      class: [r.borrado ? 'borrado' : '', r.cargado ? '' : 'nocargado', S.sel[arch] === r.seccion ? 'sel' : ''].join(' '),
      title: r.nota || '', 'data-sec': r.seccion,
      onclick: () => { if (S.sel[arch] !== r.seccion && confirmarSalir()) abrir(arch, r.seccion); },
    }, h('span', { class: 'n' }, '#' + r.num), h('span', { class: 'nom' }, r.nombre || '(sin nombre)'), h('span', { class: 'r' }, r.resumen));
    ul.append(li);
  }
  const extra = l.clave_cantidad ? ` · el juego carga hasta el ${l.cantidad} (${l.clave_cantidad})` : '';
  $('#cuenta').textContent = `${n} de ${l.registros.length}${extra}`;
}

// ---------------------------------------------------------------------------------------
// Formulario de un registro
// ---------------------------------------------------------------------------------------
async function abrir(arch, seccion) {
  let d;
  try {
    d = await api(`/api/registro?archivo=${arch}&seccion=${encodeURIComponent(seccion)}`);
  } catch (e) { toast(e.message, true); return; }
  S.sel[arch] = d.seccion;
  S.sucio = false;
  for (const li of document.querySelectorAll('#items li')) li.classList.toggle('sel', li.dataset.sec === d.seccion);
  pintarFormulario(arch, d);
}

function pintarFormulario(arch, d) {
  const tabla = S.campos[arch];
  const listas = LISTAS[arch];
  const f = { arch, d, escalares: [], listas: [], quitar: new Set() };
  S.form = f;

  const campoDe = clave => tabla.find(c => coincide(c.clave, clave));
  const enLista = clave => listas.find(l => coincide(l.patron, clave));

  // Agrupar.
  const grupos = new Map();
  for (const c of tabla) if (!grupos.has(c.grupo)) grupos.set(c.grupo, []);
  grupos.set('Otras claves', []);
  const vistos = new Set();
  for (const e of d.entradas) {
    const k = mayus(e.clave);
    if (enLista(e.clave)) continue;
    if (vistos.has(k)) continue; // repetida: se edita una vez (el editor cambia todas)
    vistos.add(k);
    const c = campoDe(e.clave);
    grupos.get(c ? c.grupo : 'Otras claves').push({ e, c });
  }

  const reg = d.registro || {};
  const nombre = reg.nombre || '(sin nombre)';
  const cab = h('div', { class: 'cabecera' },
    h('h2', null, `${TITULOS[arch]} ${reg.num ?? ''} — ${nombre}`),
    d.borrado ? h('span', { class: 'etiqueta-borrado' }, 'MARCADO COMO BORRADO') : null,
    reg.nota ? h('span', { class: 'etiqueta-nota' }, reg.nota) : null,
    h('span', { class: 'chico gris' }, `[${d.seccion}] línea ${d.linea}`),
    h('div', { class: 'acciones' },
      h('button', { class: 'primario', id: 'btnGuardar', disabled: true, onclick: guardarFormulario }, 'Guardar cambios'),
      h('button', { id: 'btnDescartar', disabled: true, onclick: () => { S.sucio = false; abrir(arch, d.seccion); } }, 'Descartar'),
      h('button', { class: d.borrado ? '' : 'peligro', onclick: () => marcarBorrado(arch, d.seccion, !d.borrado) },
        d.borrado ? 'Quitar marca de borrado' : 'Marcar como borrado'),
    ));

  const cuerpo = h('div');
  const probs = h('ul', { class: 'problemas', id: 'problemas' });
  pintarProblemas(probs, d.problemas);
  cuerpo.append(probs);
  if (d.usos && d.usos.length) {
    cuerpo.append(h('details', { class: 'usos' }, h('summary', null, `Se usa en ${d.usos.length} lugar${d.usos.length === 1 ? '' : 'es'} (por eso no se borra)`),
      h('ul', null, d.usos.map(u => h('li', null, u)))));
  } else if (d.usos) {
    cuerpo.append(h('div', { class: 'usos gris' }, 'No encontré otros datos que lo usen (igual puede estar puesto en algún mapa).'));
  }

  for (const [g, items] of grupos) {
    const ls = listas.filter(l => (campoDe(l.patron.replace('#', '1')) || {}).grupo === g);
    if (!items.length && !ls.length) continue;
    const fs = h('fieldset', null, h('legend', null, g));
    if (g === 'Claves que el servidor no usa') fs.append(h('div', { class: 'chico gris' }, 'Estas claves están en el archivo pero el servidor actual no las lee: cambiarlas no hace nada en el juego.'));
    for (const { e, c } of items) fs.append(filaEscalar(f, e.clave, e.valor, c, e.comentario));
    for (const l of ls) fs.append(widgetLista(f, l, d.entradas.filter(e => coincide(l.patron, e.clave)), campoDe(l.patron.replace('#', '1'))));
    cuerpo.append(fs);
  }

  // Agregar un campo que el registro no tiene.
  const sel = h('select', { id: 'selAgregar' }, h('option', { value: '' }, '— elegí un campo —'));
  for (const c of tabla) {
    if (c.clave.includes('#') || !c.usado) continue;
    if (d.entradas.some(e => coincide(c.clave, e.clave))) continue;
    sel.append(h('option', { value: c.clave }, `${c.etiqueta} (${c.clave})`));
  }
  sel.append(h('option', { value: '*' }, 'Otra clave (escribir el nombre)…'));
  const agregar = h('div', { class: 'agregar-campo' },
    h('span', { class: 'chico' }, 'Agregar un campo que este registro no tiene (si falta, el juego lo toma como 0 o vacío):'),
    sel, h('button', {
      onclick: () => {
        let k = sel.value;
        if (!k) return;
        if (k === '*') { k = (prompt('Nombre de la clave (como aparece en el .dat):') || '').trim(); if (!k) return; }
        if (f.escalares.some(x => mayus(x.clave) === mayus(k))) { toast('Ese campo ya está en el formulario'); return; }
        const c = campoDe(k);
        const fila = filaEscalar(f, k, null, c, null);
        agregar.before(h('fieldset', null, h('legend', null, 'Campos nuevos'), fila));
        fila.querySelector('input,select').focus();
        sel.querySelector(`option[value="${CSS.escape(k)}"]`)?.remove();
      },
    }, 'Agregar'));
  cuerpo.append(agregar);

  // Comentarios del bloque, como referencia.
  if (d.comentarios.length) {
    const det = h('details', { class: 'chico gris' }, h('summary', null, `Comentarios dentro del bloque (${d.comentarios.length})`));
    for (const c of d.comentarios) det.append(h('div', { class: 'mono' }, `línea ${c.linea}: ${c.texto}`));
    cuerpo.append(det);
  }

  $('#detalle').replaceChildren(cab, cuerpo);
}

function pintarProblemas(ul, ps) {
  ul.replaceChildren();
  for (const p of ps || []) ul.append(h('li', { class: p.nivel }, (p.nivel === 'error' ? 'Error' : 'Ojo') + (p.clave ? ` en ${p.clave}` : '') + ': ' + p.msg));
}

function marcarSucio() {
  const f = S.form;
  let hay = f.quitar.size > 0;
  for (const x of f.escalares) if (x.valor() !== x.original) hay = true;
  for (const l of f.listas) if (l.cambio()) hay = true;
  S.sucio = hay;
  $('#btnGuardar').disabled = !hay;
  $('#btnDescartar').disabled = !hay;
}

function ayudaRef(c, v, clave) {
  if (!c) return null;
  const k = mayus(clave || '');
  if ((k === 'GIVEEXP' || k === 'GIVEGLD') && esNumero(v) && !v.includes(',')) {
    const total = Math.round(val(v) * (k === 'GIVEEXP' ? 200 : 40));
    return h('span', { class: 'ref' }, `= ${total.toLocaleString('es-AR')} ${k === 'GIVEEXP' ? 'de experiencia' : 'monedas'} en el juego`);
  }
  if (['obj', 'hechizo', 'npc'].includes(c.tipo) && val(v) > 0) {
    const n = nombreRef(c.tipo, val(v));
    return n ? h('span', { class: 'ref' }, '→ ' + n) : null;
  }
  return null;
}

function control(c, valor, alCambiar) {
  let el;
  const opciones = c ? (c.tipo === 'sino' && !c.opciones.length ? [['0', 'No'], ['1', 'Sí']] : c.opciones) : [];
  if (opciones.length) {
    el = h('select');
    const v = (valor ?? '').trim();
    if (valor === null || v === '') el.append(h('option', { value: '' }, '(vacío = 0)'));
    let esta = false;
    for (const [k, t] of opciones) {
      el.append(h('option', { value: k }, `${k} — ${t}`));
      if (k === v) esta = true;
    }
    if (v !== '' && !esta) el.append(h('option', { value: v }, `${v} — (valor no conocido)`));
    el.value = v;
    el.addEventListener('change', alCambiar);
  } else {
    el = h('input', { type: 'text', value: valor ?? '', spellcheck: c && c.tipo === 'texto' ? 'true' : 'false' });
    el.addEventListener('input', alCambiar);
  }
  return el;
}

function filaEscalar(f, clave, valor, c, comentario) {
  const fila = h('div', { class: 'campo' + (c && !c.usado ? ' sinuso' : '') });
  const msg = h('div', { class: 'msg' });
  const ayuda = h('div', { class: 'ayuda' });
  const original = valor;
  const pintarAyuda = v => {
    ayuda.replaceChildren(...[
      c && c.ayuda ? c.ayuda + ' ' : (c ? '' : 'Clave sin descripción: se guarda como texto. '),
      ayudaRef(c, v, clave),
      comentario ? h('span', { class: 'com' }, ` (comentario en el archivo: ${comentario})`) : null].filter(x => x));
    const p = validar(c, v);
    msg.className = 'msg' + (p ? ' ' + p.nivel : '');
    msg.textContent = p ? p.msg : '';
  };
  const el = control(c, valor, () => {
    const v = el.value;
    fila.classList.toggle('cambiado', v !== (original ?? ''));
    pintarAyuda(v);
    marcarSucio();
  });
  const borrar = h('button', {
    class: 'chico', title: 'Quitar esta línea del archivo',
    onclick: () => {
      if (original === null) { fila.remove(); f.escalares = f.escalares.filter(x => x.clave !== clave); marcarSucio(); return; }
      if (f.quitar.has(clave)) { f.quitar.delete(clave); fila.style.opacity = ''; borrar.textContent = '✕'; }
      else { f.quitar.add(clave); fila.style.opacity = '.45'; borrar.textContent = 'deshacer'; }
      marcarSucio();
    },
  }, '✕');
  pintarAyuda(valor ?? '');
  fila.append(
    h('label', { class: 'et' }, c ? c.etiqueta : clave, h('small', null, clave)),
    h('div', { style: 'display:flex;gap:4px' }, el, borrar),
    ayuda, msg);
  f.escalares.push({ clave, original: original ?? '', nuevo: original === null, valor: () => el.value, campo: c, input: el });
  if (original === null) fila.classList.add('cambiado');
  return fila;
}

// Lista de claves numeradas (Obj1..ObjN, Sp1..SpN, CP1..CPN, Exp1..ExpN).
function widgetLista(f, def, entradas, c) {
  const orig = entradas
    .map(e => ({ n: numDe(def.patron, e.clave), clave: e.clave, valor: e.valor }))
    .sort((a, b) => a.n - b.n);
  // Valor que importa: la primera aparición de cada número.
  const porNum = new Map();
  for (const o of orig) if (!porNum.has(o.n)) porNum.set(o.n, o);
  const originales = [...porNum.values()];
  let items = originales.map(o => o.valor);
  const cont = h('div', { class: 'filas-lista' });
  const caja = h('div', { class: 'campo' },
    h('label', { class: 'et' }, def.titulo, h('small', null, def.patron.replace('#', 'N') + (def.contador ? ` · cantidad en ${def.contador}` : ''))),
    h('div', { style: 'grid-column: 2 / 4' }, c ? h('div', { class: 'ayuda' }, c.ayuda) : null, cont,
      h('button', { class: 'chico', onclick: () => { items.push(def.tipo === 'objcant' ? '-1' : def.tipo === 'clase' ? 'GUERRERO' : ''); pintar(); cambio(); cont.lastChild?.querySelector('input,select')?.focus(); } }, '+ Agregar')));

  const huecos = originales.length && originales[originales.length - 1].n !== originales.length;
  if (huecos) cont.before(h('div', { class: 'msg aviso' }, 'Ojo: la numeración tiene huecos; al guardar esta lista se renumera desde 1.'));

  // Al tocar la lista, la cantidad (NROITEMS, LanzaSpells...) se ajusta sola.
  function cambio() {
    widget.tocada = true;
    const ce = contadorEscalar();
    if (ce && ce.input.value !== String(items.length)) {
      ce.input.value = String(items.length);
      ce.input.dispatchEvent(new Event(ce.input.tagName === 'SELECT' ? 'change' : 'input'));
    }
    marcarSucio();
  }
  const contadorEscalar = () => def.contador && f.escalares.find(x => mayus(x.clave) === mayus(def.contador) && !f.quitar.has(x.clave));

  function pintar() {
    cont.replaceChildren();
    items.forEach((v, i) => {
      const fila = h('div', { class: 'fila-lista' });
      const k = h('span', { class: 'k' }, def.patron.replace('#', i + 1));
      const ref = h('span', { class: 'ref' });
      const msg = h('span', { class: 'msg' });
      const refrescar = () => {
        const p = validar({ tipo: def.tipo, min: null, max: null }, items[i]);
        msg.className = 'msg' + (p ? ' ' + p.nivel : '');
        msg.textContent = p ? p.msg : '';
        const o = originales[i];
        fila.classList.toggle('cambiado', !o || o.valor !== items[i] || o.n !== i + 1);
        if (def.tipo === 'objcant' || def.tipo === 'hechizo') {
          const n = def.tipo === 'objcant' ? val(items[i].split('-')[0]) : val(items[i]);
          const nom = nombreRef(def.tipo === 'objcant' ? 'obj' : 'hechizo', n);
          ref.textContent = n > 0 ? (nom ? '→ ' + nom : '') : '';
        }
      };
      const set = v2 => { items[i] = v2; refrescar(); cambio(); };
      fila.append(k);
      if (def.tipo === 'objcant') {
        const [a, b] = v.split('-');
        const ia = h('input', { type: 'text', class: 'num', value: a ?? '', title: 'Número de objeto' });
        const ib = h('input', { type: 'text', class: 'cant', value: b ?? '', title: 'Cantidad' });
        const resto = v.includes('-') ? v.split('-').slice(2) : [];
        const upd = () => set([ia.value.trim(), ib.value.trim(), ...resto].join('-'));
        ia.addEventListener('input', upd); ib.addEventListener('input', upd);
        fila.append(h('span', { class: 'chico gris' }, 'objeto'), ia, h('span', { class: 'chico gris' }, 'cantidad'), ib);
      } else if (def.tipo === 'clase') {
        const s = h('select');
        for (const cl of CLASES) s.append(h('option', { value: mayus(cl) }, cl));
        const conocida = CLASES.some(cl => mayus(cl) === mayus(v));
        if (!conocida) s.append(h('option', { value: v }, `${v} (el juego no la conoce)`));
        s.value = conocida ? mayus(v) : v; // el texto original se respeta mientras no se toque
        s.addEventListener('change', () => set(s.value));
        fila.append(s);
      } else {
        const inp = h('input', { type: 'text', value: v, class: def.tipo === 'hechizo' ? 'num' : '' });
        if (def.tipo === 'texto') inp.style.width = '420px';
        inp.addEventListener('input', () => set(inp.value));
        fila.append(inp);
      }
      fila.append(ref,
        h('button', { class: 'chico', title: 'Subir', onclick: () => { if (i > 0) { [items[i - 1], items[i]] = [items[i], items[i - 1]]; pintar(); cambio(); } } }, '↑'),
        h('button', { class: 'chico', title: 'Quitar', onclick: () => { items.splice(i, 1); pintar(); cambio(); } }, '✕'),
        msg);
      cont.append(fila);
      refrescar();
    });
    if (!items.length) cont.append(h('div', { class: 'chico gris' }, 'No tiene ninguno.'));
  }

  const widget = {
    def, tocada: false,
    cambio: () => widget.tocada && (items.length !== originales.length || items.some((v, i) => originales[i].valor !== v || originales[i].n !== i + 1)),
    // Cambios a mandar: claves 1..N con el valor nuevo y quitar las que sobran.
    salida: () => {
      const cambios = [], quitar = [];
      items.forEach((v, i) => {
        const o = porNum.get(i + 1);
        if (!o || o.valor !== v) cambios.push([o ? o.clave : def.patron.replace('#', i + 1), v]);
      });
      for (const o of orig) if (o.n > items.length) quitar.push(o.clave);
      if (def.contador && !contadorEscalar()) cambios.push([def.contador, String(items.length)]);
      return { cambios, quitar };
    },
    validos: () => items.every(v => { const p = validar({ tipo: def.tipo, min: null, max: null }, v); return !p || p.nivel !== 'error'; }),
  };
  f.listas.push(widget);
  pintar();
  return caja;
}

async function guardarFormulario() {
  const f = S.form;
  const cambios = [];
  const quitar = [...f.quitar];
  let errores = 0;
  for (const x of f.escalares) {
    if (f.quitar.has(x.clave)) continue;
    const v = x.valor();
    if (v === x.original && !x.nuevo) continue;
    if (x.nuevo && v === '') continue;
    const p = validar(x.campo, v);
    if (p && p.nivel === 'error') errores++;
    cambios.push([x.clave, v]);
  }
  for (const l of f.listas) {
    if (!l.cambio()) continue;
    if (!l.validos()) errores++;
    const s = l.salida();
    cambios.push(...s.cambios);
    quitar.push(...s.quitar);
  }
  if (errores) { toast('Hay valores con error (en rojo). Corregilos antes de guardar.', true); return; }
  if (!cambios.length && !quitar.length) return;
  let r;
  try {
    r = await api('/api/guardar', { archivo: f.arch, seccion: f.d.seccion, cambios, quitar });
  } catch (e) { toast('No se guardó: ' + e.message, true); return; }
  if (!r.ok) {
    pintarProblemas($('#problemas'), r.problemas);
    toast('No se guardó: hay errores (arriba del formulario).', true);
    return;
  }
  S.sucio = false;
  await cargarLista(f.arch);
  pintarLista();
  await abrir(f.arch, f.d.seccion);
  await actualizarEstado();
  const extra = (r.carga || []).join('\n');
  toast(`Guardado (${r.lineas_cambiadas} línea${r.lineas_cambiadas === 1 ? '' : 's'}) en\n${r.escrito_en}` + (extra ? '\n\n' + extra : ''), !!extra, 7000);
}

async function marcarBorrado(arch, seccion, marcar) {
  if (!confirmarSalir()) return;
  if (marcar && !confirm('Se agrega una marca de "borrado" en el archivo para que sepas que no hay que usarlo.\n\nNo se borra de verdad (así no se rompen mapas ni otros datos que lo usen): en el juego sigue existiendo igual.\n\n¿Marcarlo?')) return;
  try { await api('/api/borrado', { archivo: arch, seccion, marcar }); } catch (e) { toast(e.message, true); return; }
  await cargarLista(arch);
  pintarLista();
  await abrir(arch, seccion);
  await actualizarEstado();
  toast(marcar ? 'Marcado como borrado.' : 'Se quitó la marca.');
}

async function nuevo(copiar) {
  const arch = S.pestana;
  if (!ES_REGISTRO(arch) || !confirmarSalir()) return;
  const l = S.listas[arch];
  const cuerpo = { archivo: arch };
  if (copiar) {
    const sec = S.sel[arch];
    if (!sec) { toast('Primero elegí en la lista el que querés copiar.'); return; }
    cuerpo.copiar_de = l.registros.find(r => r.seccion === sec).num;
  }
  if (arch === 'npcs') {
    const sug = Math.max(0, ...l.registros.map(r => r.num)) + 1;
    const n = prompt('Número del NPC nuevo (tiene que estar libre):', sug);
    if (n === null) return;
    cuerpo.num = parseInt(n, 10);
    if (!(cuerpo.num > 0)) { toast('Número inválido', true); return; }
  } else {
    const n = (l.cantidad || 0) + 1;
    if (!confirm(`Se crea el ${TITULOS[arch].toLowerCase()} número ${n} y se sube ${l.clave_cantidad} a ${n} para que el juego lo cargue.\n\n¿Seguir?`)) return;
  }
  let r;
  try { r = await api('/api/nuevo', cuerpo); } catch (e) { toast(e.message, true); return; }
  await cargarLista(arch);
  $('#buscar').value = '';
  S.busqueda[arch] = '';
  pintarLista();
  await abrir(arch, r.seccion);
  await actualizarEstado();
  toast(`Creado [${r.seccion}]. Editalo y guardá.`);
}

// ---------------------------------------------------------------------------------------
// Balance
// ---------------------------------------------------------------------------------------
async function pintarBalance(panel) {
  let b;
  try { b = await api('/api/balance'); } catch (e) { panel.replaceChildren(h('div', { class: 'tarjeta' }, e.message)); return; }
  const celdas = []; // {sec, clave, orig, input, td}
  const celda = (sec, clave, v) => {
    const inp = h('input', { type: 'text', value: v ?? '', placeholder: v === null ? 'falta' : '', title: `[${sec}] ${clave}` });
    const td = h('td', null, inp);
    const c = { sec, clave, orig: v ?? '', input: inp, td };
    inp.addEventListener('input', () => {
      td.classList.toggle('cambiado', inp.value !== c.orig);
      const mal = inp.value.includes(',') || !esNumero(inp.value);
      td.classList.toggle('mal', mal);
      inp.title = mal ? 'Tiene que ser un número con punto decimal (0.5)' : `[${sec}] ${clave}`;
      S.sucio = celdas.some(x => x.input.value !== x.orig);
      btn.disabled = !S.sucio;
      sumas();
    });
    celdas.push(c);
    return td;
  };
  const btn = h('button', { class: 'primario', disabled: true, onclick: guardar }, 'Guardar cambios de balance');

  // Modificadores por clase.
  const thead = h('tr', null, h('th', null, 'Clase'), b.mods.map(m => h('th', null, h('abbr', { title: m.ayuda }, m.titulo))));
  const filas = b.clases.map(cl => h('tr', null, h('th', null, cl), b.mods.map(m => celda(m.seccion, cl, m.valores[cl]))));
  const extras = b.mods.flatMap(m => m.extras.map(x => `${m.titulo}: ${x.clave}=${x.valor}`));

  // Razas.
  const tr = h('tr', null, h('th', null, 'Raza'), b.atributos.map(a => h('th', null, a)));
  const filasR = b.razas.map(r => h('tr', null, h('th', null, r), b.atributos.map(a => celda('MODRAZA', r + a, b.modraza[r][a]))));

  // Otros.
  const otros = b.otros.map(o => h('div', { class: 'tarjeta' }, h('h3', null, o.titulo), h('p', { class: 'chico gris' }, o.ayuda),
    h('table', { class: 'tabla' }, h('tr', null, Object.keys(o.valores).map(k => h('th', null, k))),
      h('tr', null, Object.entries(o.valores).map(([k, v]) => celda(o.seccion, k, v)))),
    o.seccion === 'DISTRIBUCION' ? h('div', { id: 'sumas', class: 'chico' }) : null));
  function sumas() {
    const el = $('#sumas');
    if (!el) return;
    const s = p => celdas.filter(c => c.sec === 'DISTRIBUCION' && c.clave.startsWith(p)).reduce((a, c) => a + val(c.input.value), 0);
    const e = s('E'), sv = s('S');
    el.className = 'chico ' + (e === 100 && sv === 100 ? 'gris' : 'msg error');
    el.textContent = `Suma de E: ${e} · suma de S: ${sv} (las dos tienen que dar 100)`;
  }

  // Experiencia.
  const exp = b.exp;
  const mitad = Math.ceil(exp.length / 2);
  const tablaExp = h('table', { class: 'tabla' }, h('tr', null, h('th', null, 'Nivel'), h('th', null, 'Exp. para subir'), h('th', null, 'Nivel'), h('th', null, 'Exp. para subir')),
    exp.slice(0, mitad).map((x, i) => h('tr', null, h('td', null, x.nivel), h('td', null, x.exp.toLocaleString('es-AR')),
      h('td', null, exp[i + mitad]?.nivel ?? ''), h('td', null, exp[i + mitad]?.exp.toLocaleString('es-AR') ?? ''))));

  async function guardar() {
    const malas = celdas.filter(c => c.input.value !== c.orig && (c.input.value.includes(',') || !esNumero(c.input.value)));
    if (malas.length) { toast('Hay celdas en rojo: usá números con punto decimal (0.5).', true); return; }
    const porSec = new Map();
    for (const c of celdas) {
      if (c.input.value === c.orig) continue;
      if (!porSec.has(c.sec)) porSec.set(c.sec, []);
      porSec.get(c.sec).push([c.clave, c.input.value.trim()]);
    }
    const avisos = [];
    let donde = '';
    try {
      for (const [sec, cambios] of porSec) {
        const r = await api('/api/guardar', { archivo: 'balance', seccion: sec, cambios, quitar: [] });
        if (!r.ok) { toast(`No se guardó [${sec}]: ` + r.problemas.map(p => `${p.clave}: ${p.msg}`).join('; '), true); return; }
        avisos.push(...(r.carga || []));
        donde = r.escrito_en;
      }
    } catch (e) { toast('No se guardó: ' + e.message, true); return; }
    S.sucio = false;
    await actualizarEstado();
    toast('Balance guardado en\n' + donde + (avisos.length ? '\n\n' + avisos.join('\n') : ''), avisos.length > 0);
    pintarBalance(panel);
  }

  panel.replaceChildren(
    h('div', { class: 'tarjeta' },
      h('h2', null, 'Balance de clases y razas (Balance.dat)'),
      h('p', null, 'Multiplicadores por clase: 1 = normal, 1.2 = 20% más, 0.8 = 20% menos. Pasá el mouse por el título de cada columna para ver qué hace. Usá punto para los decimales.'),
      h('p', { class: 'chico gris' }, 'Ojo: Balance.dat no se recarga con un comando; el juego lo lee al arrancar (el despliegue reinicia el servidor).'),
      h('div', { class: 'fila-botones' }, btn),
      h('div', { class: 'scroll-x' }, h('table', { class: 'tabla' }, thead, filas)),
      extras.length ? h('p', { class: 'chico gris' }, 'Estas líneas están en el archivo pero el juego no las lee (esas clases no existen en el juego): ' + extras.join(' · ')) : null,
    ),
    h('div', { class: 'columnas' },
      h('div', { class: 'tarjeta' }, h('h3', null, 'Modificadores de atributos por raza'),
        h('p', { class: 'chico gris' }, 'Se suman a los atributos al crear el personaje (+2, -1...).'),
        h('table', { class: 'tabla' }, tr, filasR)),
      h('div', null, otros)),
    h('div', { class: 'tarjeta' }, h('h3', null, 'Experiencia por nivel'),
      h('p', { class: 'chico gris' }, 'Esta tabla está fija en el código del servidor (server-rs/crates/ao-game/src/niveles.rs), no en un archivo: se muestra sólo como referencia para balancear la experiencia que dan los bichos (GiveEXP × 200). En nivel 50 no se sube más.'),
      tablaExp));
  sumas();
}

// ---------------------------------------------------------------------------------------
// GMs
// ---------------------------------------------------------------------------------------
async function pintarGms(panel) {
  let g;
  try { g = await api('/api/gms'); } catch (e) { panel.replaceChildren(h('div', { class: 'tarjeta' }, e.message)); return; }
  const tarjetas = g.listas.map(l => {
    let nombres = [...l.nombres];
    const cont = h('div', { class: 'gm-lista' });
    const btn = h('button', { class: 'primario', disabled: true }, 'Guardar ' + l.lista);
    const tocar = () => { btn.disabled = false; S.sucio = true; };
    const pintar = () => {
      cont.replaceChildren();
      nombres.forEach((n, i) => {
        const inp = h('input', { type: 'text', value: n, placeholder: 'Nombre del personaje' });
        inp.addEventListener('input', () => { nombres[i] = inp.value; tocar(); });
        cont.append(h('div', { class: 'fila-lista' }, inp, h('button', { class: 'chico', onclick: () => { nombres.splice(i, 1); pintar(); tocar(); } }, '✕')));
      });
      if (!nombres.length) cont.append(h('div', { class: 'chico gris' }, 'Nadie.'));
    };
    btn.addEventListener('click', async () => {
      const lista = nombres.map(x => x.trim()).filter(Boolean);
      if (lista.some(x => /[=\[\];']/.test(x))) { toast('Los nombres no pueden tener = [ ] ; \'', true); return; }
      try { await api('/api/gms', { lista: l.lista, nombres: lista }); } catch (e) { toast(e.message, true); return; }
      S.sucio = false;
      await actualizarEstado();
      toast(`Lista de ${l.lista} guardada.`);
      pintarGms(panel);
    });
    pintar();
    return h('div', { class: 'tarjeta' }, h('h3', null, l.lista), h('p', { class: 'chico gris' }, l.ayuda + (l.existe ? '' : ' (todavía no hay sección en Server.ini: se crea al guardar)')),
      cont, h('div', { class: 'fila-botones' }, h('button', { onclick: () => { nombres.push(''); pintar(); tocar(); cont.querySelector('.fila-lista:last-child input')?.focus(); } }, '+ Agregar nombre'), btn));
  });
  panel.replaceChildren(
    h('div', { class: 'tarjeta' }, h('h2', null, 'Game Masters (Server.ini)'),
      h('p', null, 'Escribí el nombre del personaje tal cual (mayúsculas no importan). Al guardar se actualiza la lista y la cantidad en [INIT].'),
      h('p', { class: 'chico gris' }, 'El servidor revisa esta lista cada vez que alguien entra al juego: el GM nuevo tiene que salir y volver a entrar. No hace falta /RELOADSINI.')),
    h('div', { class: 'columnas' }, tarjetas));
}

// ---------------------------------------------------------------------------------------
// Ciudades por facción (Dat/CiudadesFaccion.dat)
// ---------------------------------------------------------------------------------------
async function pintarFaccion(panel) {
  let d;
  try { d = await api('/api/faccion'); } catch (e) { panel.replaceChildren(h('div', { class: 'tarjeta' }, e.message)); return; }
  const lista = h('datalist', { id: 'ciudades-hogar' }, d.ciudades.map(c => h('option', { value: c })));
  const selFaccion = (valor) => {
    const s = h('select', null, d.facciones.map(([f, ayuda]) => h('option', { value: f, title: ayuda }, f)));
    const v = d.facciones.find(([f]) => f.toLowerCase() === String(valor || '').trim().toLowerCase());
    if (v) s.value = v[0]; else { s.prepend(h('option', { value: valor }, `${valor || '(vacío)'} (no válida)`)); s.value = valor; }
    return s;
  };
  const enviar = async (cuerpo, ok) => {
    let r;
    try { r = await api('/api/faccion', cuerpo); } catch (e) { toast(e.message, true); return false; }
    S.sucio = false;
    await actualizarEstado();
    toast(r.cambio ? ok + '\nGuardado en ' + r.escrito_en : 'No había nada que cambiar.');
    pintarFaccion(panel);
    return true;
  };
  const filas = d.mapas.map(e => {
    const f = selFaccion(e.faccion);
    const ciudad = h('input', { type: 'text', value: e.ciudad, list: 'ciudades-hogar', placeholder: 'Nombre de la ciudad', style: 'width: 180px' });
    const segura = h('input', { type: 'checkbox' });
    segura.checked = e.segura;
    const guardar = h('button', { class: 'primario chico', disabled: true }, 'Guardar');
    const tr = h('tr', null,
      h('td', { class: 'mono' }, String(e.mapa)), h('td', null, f), h('td', null, ciudad),
      h('td', { style: 'text-align: center' }, segura),
      h('td', null, guardar, ' ', h('button', { class: 'chico', onclick: () => {
        if (confirm(`¿Quitar el mapa ${e.mapa} (${e.ciudad || e.faccion})? Queda como un mapa común.`)) enviar({ mapa: e.mapa, borrar: true }, `Mapa ${e.mapa} quitado.`);
      } }, 'Quitar')),
      h('td', { class: 'chico' }, e.problemas.map(p => h('div', { class: 'msg error' }, p))));
    const tocar = () => {
      const cambiado = f.value !== e.faccion || ciudad.value.trim() !== e.ciudad || segura.checked !== e.segura;
      guardar.disabled = !cambiado;
      tr.classList.toggle('cambiado', cambiado);
      S.sucio = cambiado;
    };
    for (const x of [f, ciudad, segura]) { x.addEventListener('input', tocar); x.addEventListener('change', tocar); }
    guardar.addEventListener('click', () => enviar({ mapa: e.mapa, faccion: f.value, ciudad: ciudad.value, segura: segura.checked }, `Mapa ${e.mapa} guardado.`));
    return tr;
  });
  // Agregar un mapa.
  const nMapa = h('input', { type: 'number', min: 1, max: 32767, placeholder: 'Mapa', style: 'width: 90px' });
  const nFaccion = selFaccion('Real');
  const nCiudad = h('input', { type: 'text', list: 'ciudades-hogar', placeholder: 'Nombre de la ciudad', style: 'width: 180px' });
  const nSegura = h('input', { type: 'checkbox' });
  nSegura.checked = true;
  const agregar = h('button', { class: 'primario' }, '+ Agregar');
  agregar.addEventListener('click', () => {
    const mapa = parseInt(nMapa.value, 10);
    if (!(mapa >= 1 && mapa <= 32767)) { toast('Escribí el número de mapa (1 a 32767).', true); return; }
    if (d.mapas.some(e => e.mapa === mapa) && !confirm(`El mapa ${mapa} ya está en la lista. ¿Reemplazarlo?`)) return;
    enviar({ mapa, faccion: nFaccion.value, ciudad: nCiudad.value, segura: nSegura.checked }, `Mapa ${mapa} agregado.`);
  });
  const cuenta = {};
  for (const e of d.mapas) cuenta[e.faccion] = (cuenta[e.faccion] || 0) + 1;
  panel.replaceChildren(
    h('div', { class: 'tarjeta' }, h('h2', null, 'Ciudades por facción (Dat/CiudadesFaccion.dat)'),
      h('p', null, 'Qué facción tiene cada mapa de ciudad. En un mapa ', h('b', null, 'seguro'), ' los de esa facción (o todos, si es Neutral) no pueden ser atacados por otros jugadores. Los guardias de un mapa Real, Milicia o Caos atacan a los jugadores de las otras dos facciones.'),
      h('ul', { class: 'chico' }, d.facciones.map(([f, ayuda]) => h('li', null, h('b', null, f), ': ' + ayuda))),
      h('p', { class: 'chico gris' }, 'Ciudad: si el nombre coincide con una ciudad de Ciudades.Dat (', d.ciudades.join(', ') || 'ninguna', '), los sacerdotes del mapa dan esa ciudad como hogar (/HOGAR). Sin tildar "Segura", el mapa sólo cuenta para los guardias (por ejemplo, las afueras de una ciudad).'),
      d.existe ? null : h('p', { class: 'msg' }, 'El archivo todavía no existe: se crea en la carpeta de salida al guardar el primer mapa.'),
      h('p', { class: 'chico gris' }, 'Lo lee el servidor al arrancar (no tiene comando de recarga) y también el mapa del mundo del cliente, que se arma en cada despliegue.')),
    h('div', { class: 'tarjeta' }, h('h3', null, `Mapas (${d.mapas.length}) — ` + Object.entries(cuenta).map(([f, n]) => `${f}: ${n}`).join(' · ')),
      lista,
      h('div', { class: 'scroll-x' }, h('table', { class: 'tabla' },
        h('tr', null, h('th', null, 'Mapa'), h('th', null, 'Facción'), h('th', null, 'Ciudad'), h('th', null, 'Segura'), h('th', null, ''), h('th', null, '')),
        filas,
        h('tr', null, h('td', null, nMapa), h('td', null, nFaccion), h('td', null, nCiudad), h('td', { style: 'text-align: center' }, nSegura), h('td', null, agregar), h('td', null, ''))))));
}

// ---------------------------------------------------------------------------------------
// Otros archivos (edición genérica por secciones)
// ---------------------------------------------------------------------------------------
const AYUDA_SERVER = {
  StartPort: 'Puerto del juego. No lo cambies salvo que sepas lo que hacés (los clientes se conectan a este).',
  MaxUsers: 'Máximo de jugadores conectados a la vez (sólo se lee al arrancar).',
  IdleLimit: 'Minutos sin hacer nada antes de desconectar a un jugador.',
  PuedeCrearPersonajes: '1 = se pueden crear personajes nuevos.',
  ServerSoloGMs: '1 = sólo pueden entrar GMs (mantenimiento).',
  AllowMultiLogins: '1 = permite varios personajes desde la misma PC.',
  Testing: '1 = modo de prueba.',
  StartPos: 'Mapa-X-Y donde aparecen los personajes nuevos.',
  MapaPretoriano: 'Mapa de los pretorianos.',
  Record: 'Récord de usuarios conectados (lo actualiza el servidor solo).',
  Version: 'Versión del cliente que se acepta.',
  IntervaloWS: 'Cada cuántos MINUTOS se guarda el mundo.',
  IntervaloCerrarConexion: 'Segundos.',
  IntervaloAutoReiniciar: '-1 para deshabilitar.',
};

function ayudaGenerica(arch, sec, clave, valor) {
  const k = clave;
  const n = val(valor);
  if (arch === 'server') {
    if (AYUDA_SERVER[k]) return AYUDA_SERVER[k];
    if (/^Intervalo/i.test(k)) return 'Milisegundos (1000 = 1 segundo), salvo que el comentario diga otra cosa.';
    if (mayus(sec) === 'INIT' && /armadura|tunica|vestimenta|sacerdote/i.test(k)) {
      const nom = S.nombres.objetos.get(n);
      return 'Objeto de facción' + (nom ? ' → ' + nom : n ? ' (no existe ese objeto)' : '');
    }
  }
  if (/^Index$/i.test(k) && ['armasherrero', 'armadurasherrero', 'carpintero'].includes(arch)) {
    const nom = S.nombres.objetos.get(n);
    return 'Número de objeto' + (nom ? ' → ' + nom : ' (no existe ese objeto)');
  }
  if (arch === 'invokar' && /^NI\d+$/i.test(k)) {
    const nom = S.nombres.npcs.get(n);
    return 'Número de NPC' + (nom ? ' → ' + nom : ' (no existe ese NPC)');
  }
  if (arch === 'ciudades') return { MAPA: 'Número de mapa', X: 'Columna (1 a 100)', Y: 'Fila (1 a 100)' }[mayus(k)] || '';
  return '';
}

async function pintarOtros(panel) {
  const archivos = S.estado.archivos.filter(a => !['npcs', 'objetos', 'hechizos', 'ciudadesfaccion'].includes(a.id));
  const elegido = S.otro || 'server';
  const sel = h('select', null, archivos.map(a => h('option', { value: a.id }, `${a.titulo} — ${a.rel}`)));
  sel.value = elegido;
  sel.addEventListener('change', () => { if (confirmarSalir()) { S.otro = sel.value; pintarOtros(panel); } else sel.value = elegido; });
  const filtro = h('input', { type: 'search', placeholder: 'Filtrar claves…' });
  const cont = h('div', { class: 'secciones-otros' });
  panel.replaceChildren(h('div', { class: 'tarjeta' }, h('h2', null, 'Otros archivos'),
    h('p', { class: 'chico gris' }, 'Edición directa de cualquier clave. Para GMs y balance hay pantallas más cómodas arriba.'),
    h('div', { class: 'fila-botones' }, sel, filtro)), cont);
  let d;
  try { d = await api('/api/archivo?archivo=' + elegido); } catch (e) { cont.replaceChildren(h('div', { class: 'tarjeta' }, e.message)); return; }
  const pintar = () => {
    const q = sinTildes(filtro.value.trim());
    cont.replaceChildren();
    for (const s of d.secciones) {
      const ents = s.entradas.filter(e => !q || sinTildes(e.clave).includes(q) || sinTildes(s.nombre).includes(q) || sinTildes(e.valor).includes(q));
      if (q && !ents.length) continue;
      const filas = [];
      const btn = h('button', { class: 'primario', disabled: true }, 'Guardar [' + s.nombre + ']');
      const fs = h('fieldset', null, h('legend', null, `[${s.nombre}]`));
      for (const n of s.notas) fs.append(h('div', { class: 'chico gris' }, n));
      const vistos = new Set();
      for (const e of ents) {
        if (vistos.has(mayus(e.clave))) continue;
        vistos.add(mayus(e.clave));
        const inp = h('input', { type: 'text', value: e.valor });
        const msg = h('div', { class: 'msg' });
        const ayuda = h('div', { class: 'ayuda' });
        const fila = h('div', { class: 'campo' }, h('label', { class: 'et' }, e.clave, h('small', null, `línea ${e.linea}`)), inp, ayuda, msg);
        const refr = () => {
          const a = ayudaGenerica(elegido, s.nombre, e.clave, inp.value);
          ayuda.textContent = [a, e.comentario ? `(comentario: ${e.comentario})` : ''].filter(Boolean).join(' ');
          const eraNum = /^[+-]?[\d.\-]+$/.test(e.valor.trim()) && /\d/.test(e.valor);
          const mal = eraNum && inp.value.trim() !== '' && (inp.value.includes(',') || !/^[+-]?[\d.\-]+$/.test(inp.value.trim()));
          msg.className = 'msg' + (mal ? ' error' : '');
          msg.textContent = mal ? 'tiene que ser un número (con punto decimal)' : '';
        };
        inp.addEventListener('input', () => {
          fila.classList.toggle('cambiado', inp.value !== e.valor);
          refr();
          const hay = filas.some(f => f.inp.value !== f.e.valor);
          btn.disabled = !hay;
          S.sucio = hay;
        });
        refr();
        filas.push({ e, inp });
        fs.append(fila);
      }
      btn.addEventListener('click', async () => {
        const cambios = filas.filter(f => f.inp.value !== f.e.valor).map(f => [f.e.clave, f.inp.value]);
        let r;
        try { r = await api('/api/guardar', { archivo: elegido, seccion: s.nombre, cambios, quitar: [] }); } catch (err) { toast(err.message, true); return; }
        if (!r.ok) { toast('No se guardó: ' + r.problemas.map(p => `${p.clave}: ${p.msg}`).join('; '), true); return; }
        S.sucio = false;
        await actualizarEstado();
        toast('Guardado en\n' + r.escrito_en + ((r.carga || []).length ? '\n\n' + r.carga.join('\n') : ''), (r.carga || []).length > 0);
        d = await api('/api/archivo?archivo=' + elegido);
        pintar();
      });
      fs.append(h('div', { class: 'fila-botones' }, btn));
      cont.append(fs);
    }
  };
  filtro.addEventListener('input', pintar);
  pintar();
}

// ---------------------------------------------------------------------------------------
// Cambios de la sesión
// ---------------------------------------------------------------------------------------
async function pintarCambios(panel) {
  const cs = await api('/api/cambios');
  panel.replaceChildren(h('div', { class: 'tarjeta' }, h('h2', null, 'Cambios hechos desde que abriste el editor'),
    cs.length ? h('div', { class: 'scroll-x' }, h('table', { class: 'tabla' },
      h('tr', null, h('th', null, 'Archivo'), h('th', null, 'Bloque'), h('th', null, 'Clave'), h('th', null, 'Antes'), h('th', null, 'Ahora')),
      cs.map(c => h('tr', null, h('td', null, c.archivo), h('td', null, c.seccion), h('td', null, c.clave), h('td', null, c.antes ?? '—'), h('td', null, c.despues ?? '(quitada)')))))
      : h('p', { class: 'gris' }, 'Todavía no guardaste nada.'),
    h('p', null, h('button', { onclick: () => irA('llevar') }, '¿Y ahora cómo los llevo al juego?'))));
}

// ---------------------------------------------------------------------------------------
// Cómo llevar los cambios al juego
// ---------------------------------------------------------------------------------------
async function pintarLlevar(panel) {
  await actualizarEstado();
  const e = S.estado;
  const tocados = e.archivos.filter(a => a.guardado);
  const lista = tocados.length
    ? h('table', { class: 'tabla' }, h('tr', null, h('th', null, 'Archivo editado'), h('th', null, 'Copialo a (en el repo)'), h('th', null, 'Para probarlo sin reiniciar')),
      tocados.map(a => h('tr', null, h('td', { class: 'mono' }, a.destino), h('td', { class: 'mono' }, 'Servidor/' + a.rel), h('td', null, a.recarga ? h('code', null, a.recarga) : 'hay que reiniciar (lo hace el despliegue)'))))
    : h('p', { class: 'gris' }, 'Todavía no guardaste ningún archivo en esta sesión.');
  panel.replaceChildren(h('div', { class: 'tarjeta' },
    h('h2', null, 'Cómo llevar los cambios al juego'),
    e.en_repo
      ? h('p', null, 'Estás guardando directo en la carpeta Servidor/ del repo, así que el paso 1 ya está hecho.')
      : h('p', null, 'El editor guarda en ', h('code', null, e.salida), '. El juego no ve esa carpeta: hay que llevar los archivos al repo.'),
    lista,
    h('ol', { class: 'pasos' },
      e.en_repo ? null : h('li', null, 'Copiá cada archivo editado (tabla de arriba) encima del que está en ', h('code', null, 'Servidor/'), ' del repo. No uses la web de GitHub para editarlos: los guarda en otra codificación y se rompen las tildes. Alternativa: cerrá el editor y abrilo con ', h('code', null, '--escribir-en-repo'), ' para que guarde directo ahí.'),
      h('li', null, 'Hacé commit y push (con GitHub Desktop o ', h('code', null, 'git add Servidor && git commit -m "Balance" && git push'), '). Revisá en el diff que sólo cambiaron las líneas que tocaste.'),
      h('li', null, 'El pipeline prueba, sube los datos al servidor y lo reinicia solo (1-2 minutos). Los jugadores conectados se desconectan unos segundos. Con eso ya está todo aplicado.'),
      h('li', null, 'Opcional, para probar al toque sin esperar: con un personaje GM podés usar ',
        h('code', null, '/RELOADNPCS'), ', ', h('code', null, '/RELOADOBJ'), ', ', h('code', null, '/RELOADHECHIZOS'), ' y ', h('code', null, '/RELOADSINI'),
        '. Recargan los archivos que hay EN EL SERVIDOR (no los de tu PC), así que sólo sirven después de que el pipeline subió los datos, o si los copiaste a mano al servidor (el próximo despliegue los pisa con los del repo).')),
    h('h3', null, 'Qué toma cada recarga'),
    h('ul', null,
      h('li', null, h('code', null, '/RELOADNPCS'), ': NPCs.dat. Los bichos que ya están en el mapa siguen como estaban; los cambios se ven en los que aparecen (o reaparecen) después.'),
      h('li', null, h('code', null, '/RELOADOBJ'), ': obj.dat.'),
      h('li', null, h('code', null, '/RELOADHECHIZOS'), ': Hechizos.dat.'),
      h('li', null, h('code', null, '/RELOADSINI'), ': Server.ini (intervalos y opciones; MaxUsers no cambia hasta reiniciar). La lista de GMs no necesita recarga: se lee cada vez que alguien entra.'),
      h('li', null, 'Balance.dat, Invokar.dat, Ciudades, herrería y carpintería: no tienen comando, se leen al arrancar (el despliegue reinicia el servidor).')),
    h('p', { class: 'chico gris' }, 'Los cambios de estos archivos son sólo del servidor: no hay que mandarles nada nuevo a los jugadores.')));
}

iniciar();
