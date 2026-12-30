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
    const pr = v.split('-')[2];
    if (pr !== undefined && pr.trim() !== '' && (!esNumero(pr) || val(pr) < 0 || val(pr) > 100)) return { nivel: 'error', msg: 'la probabilidad va en % (0 a 100)' };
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
  irA(['npcs', 'objetos', 'hechizos', 'balance', 'gms', 'faccion', 'otros', 'cambios', 'llevar', 'personajes', 'publicar'].includes(inicial) ? inicial : 'npcs');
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
    d.textContent = `Los cambios se guardan en ${e.salida} (los originales de ${e.repo} no se tocan).`;
  }
  const deSalida = e.en_repo ? [] : e.archivos.filter(a => a.origen === a.destino).map(a => a.rel);
  if (deSalida.length) d.append(h('div', null, `Ya editados antes (se leen de datos-editados/): ${deSalida.join(', ')}.`));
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
  for (const id of ['p-registros', 'p-balance', 'p-gms', 'p-faccion', 'p-otros', 'p-cambios', 'p-llevar', 'p-personajes', 'p-publicar']) $('#' + id).hidden = true;
  if (ES_REGISTRO(p)) {
    $('#p-registros').hidden = false;
    $('#buscar').value = S.busqueda[p] || '';
    $('#buscar').placeholder = `Buscar ${p === 'npcs' ? 'NPC' : p === 'objetos' ? 'objeto' : 'hechizo'} por número o nombre…`;
    // En objetos, "nuevo" abre la elección del tipo (D-130).
    $('#btnNuevoVacio').textContent = p === 'objetos' ? '+ Nuevo objeto (elegir tipo)' : '+ Nuevo vacío';
    pintarLista();
    if (S.sel[p]) abrir(p, S.sel[p]); else $('#detalle').replaceChildren(h('div', { class: 'vacio' }, 'Elegí uno de la lista para editarlo.'));
  } else {
    const panel = $('#p-' + p);
    panel.hidden = false;
    ({ balance: pintarBalance, gms: pintarGms, faccion: pintarFaccion, otros: pintarOtros, cambios: pintarCambios, llevar: pintarLlevar, personajes: pintarPersonajes, publicar: pintarPublicar })[p](panel);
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

// pend: valores sin guardar que se conservan al rearmar el formulario (al cambiar el tipo de
// objeto); quitarPend: claves marcadas para quitar.
function pintarFormulario(arch, d, pend = null, quitarPend = null) {
  const tabla = S.campos[arch];
  const listas = LISTAS[arch];
  const f = { arch, d, escalares: [], listas: [], quitar: new Set(quitarPend || []), ficha: null };
  S.form = f;

  const campoDe = clave => tabla.find(c => coincide(c.clave, clave));
  const enLista = clave => listas.find(l => coincide(l.patron, clave));
  const valorDe = clave => {
    const k = mayus(clave);
    if (pend && pend.has(k)) return pend.get(k);
    const e = d.entradas.find(x => mayus(x.clave) === k);
    return e ? e.valor : '';
  };

  // Agrupar.
  const grupos = new Map();
  const vistos = new Set();
  let grupoDe = (e, c) => (c ? c.grupo : 'Otras claves');
  let ficha = null;
  if (arch === 'objetos') ficha = fichaDe(val(valorDe('ObjType')), val(valorDe('SubTipo')));
  f.ficha = ficha;
  if (ficha) {
    // D-130: primero lo que usa este tipo de objeto, con lo obligatorio aunque falte.
    const gFicha = `${ficha.nombre}: lo que usa este tipo`;
    grupos.set('Básico', []);
    grupos.set(gFicha, []);
    grupos.set('Claves que este tipo no usa', []);
    grupos.set('Claves que el servidor no usa', []);
    grupos.set('Otras claves', []);
    const req = clave => S.campos.comunes.find(x => coincide(x.clave, clave)) ? ['Básico', S.campos.comunes.find(x => coincide(x.clave, clave))]
      : ficha.claves.find(x => coincide(x.clave, clave)) ? [gFicha, ficha.claves.find(x => coincide(x.clave, clave))] : null;
    grupoDe = (e, c) => {
      const r = req(e.clave);
      if (r) return r[0];
      if (!c) return 'Otras claves';
      return c.usado ? 'Claves que este tipo no usa' : 'Claves que el servidor no usa';
    };
    f.req = req;
    f.grupoLista = patron => (req(patron) ? req(patron)[0] : 'Claves que este tipo no usa');
  } else {
    for (const c of tabla) if (!grupos.has(c.grupo)) grupos.set(c.grupo, []);
    grupos.set('Otras claves', []);
  }
  for (const e of d.entradas) {
    const k = mayus(e.clave);
    if (enLista(e.clave)) continue;
    if (vistos.has(k)) continue; // repetida: se edita una vez (el editor cambia todas)
    vistos.add(k);
    const c = campoDe(e.clave);
    grupos.get(grupoDe(e, c)).push({ e, c });
  }
  if (ficha) {
    // Lo obligatorio y lo recomendado que falta aparece vacío para completarlo.
    for (const r of [...S.campos.comunes, ...ficha.claves]) {
      if (r.req === 'opcional' || r.clave.includes('#') || vistos.has(mayus(r.clave))) continue;
      vistos.add(mayus(r.clave));
      const e = { clave: r.clave, valor: null };
      grupos.get(grupoDe(e, campoDe(r.clave))).push({ e, c: campoDe(r.clave) });
    }
  }
  // Valores pendientes de campos que el archivo no tiene (agregados antes de rearmar).
  if (pend) {
    for (const [k, v] of pend) {
      if (vistos.has(k) || enLista(k)) continue;
      vistos.add(k);
      const e = { clave: k, valor: null };
      grupos.get(grupoDe(e, campoDe(k))).push({ e, c: campoDe(k), inicial: v });
    }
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

  if (ficha || arch === 'objetos') cuerpo.append(cajaFicha(f, ficha, reg));

  for (const [g, items] of grupos) {
    const ls = listas.filter(l => (ficha ? f.grupoLista(l.patron) : (campoDe(l.patron.replace('#', '1')) || {}).grupo) === g);
    if (!items.length && !ls.length) continue;
    const fs = h('fieldset', null, h('legend', null, g));
    if (g === 'Claves que el servidor no usa') fs.append(h('div', { class: 'chico gris' }, 'Estas claves están en el archivo pero el servidor actual no las lee: cambiarlas no hace nada en el juego.'));
    if (g === 'Claves que este tipo no usa') fs.append(h('div', { class: 'chico gris' }, `Estas claves están en el objeto pero el servidor no las usa para el tipo «${ficha.nombre}» (sobran de una copia o de otro tipo). Cambiarlas no hace nada; podés quitarlas con ✕.`));
    for (const { e, c, inicial } of items) {
      const r = f.req ? f.req(e.clave) : null;
      const c2 = c && r ? { ...c, ayuda: r[1].nota || c.ayuda, req: r[1].req } : c;
      const ini = inicial !== undefined ? inicial : (pend && pend.has(mayus(e.clave)) ? pend.get(mayus(e.clave)) : undefined);
      fs.append(filaEscalar(f, e.clave, e.valor, c2, e.comentario, ini));
    }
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
  if (pend || quitarPend) marcarSucio();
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

function filaEscalar(f, clave, valor, c, comentario, inicial) {
  const fila = h('div', { class: 'campo' + (c && !c.usado ? ' sinuso' : '') });
  const msg = h('div', { class: 'msg' });
  const ayuda = h('div', { class: 'ayuda' });
  const extra = h('div', { class: 'extra-campo' });
  const original = valor;
  const pintarAyuda = v => {
    ayuda.replaceChildren(...[
      c && c.ayuda ? c.ayuda + ' ' : (c ? '' : 'Clave sin descripción: se guarda como texto. '),
      ayudaRef(c, v, clave),
      comentario ? h('span', { class: 'com' }, ` (comentario en el archivo: ${comentario})`) : null].filter(x => x));
    let p = validar(c, v);
    if (!p && c && c.req === 'obligatorio' && (v.trim() === '' || (esNumero(v) && val(v) === 0)) && !(f.ficha && f.ficha.tipo === 11 && /MODIFICADOR|DURACION/i.test(clave)))
      p = { nivel: 'error', msg: 'obligatorio para este tipo de objeto' };
    msg.className = 'msg' + (p ? ' ' + p.nivel : '');
    msg.textContent = p ? p.msg : '';
    if (vista) vista.refrescar(v);
  };
  const vista = f.arch === 'objetos' ? vistaGrafico(f, clave, () => el) : null;
  if (vista) extra.append(vista.el);
  const el = control(c, inicial !== undefined ? inicial : valor, () => {
    const v = el.value;
    fila.classList.toggle('cambiado', v !== (original ?? ''));
    pintarAyuda(v);
    marcarSucio();
    if (f.arch === 'objetos' && ['OBJTYPE', 'SUBTIPO'].includes(mayus(clave))) rearmarFormulario();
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
  pintarAyuda(el.value ?? '');
  fila.append(
    h('label', { class: 'et' }, c ? c.etiqueta : clave,
      c && c.req === 'obligatorio' ? h('span', { class: 'req', title: 'Sin esto el objeto no funciona' }, ' *') : null,
      h('small', null, clave)),
    h('div', { style: 'display:flex;gap:4px' }, el, borrar),
    h('div', null, extra, ayuda), msg);
  f.escalares.push({ clave, original: original ?? '', nuevo: original === null, valor: () => el.value, campo: c, input: el });
  if (original === null && el.value !== '') fila.classList.add('cambiado');
  if (original !== null && inicial !== undefined && inicial !== original) fila.classList.add('cambiado');
  return fila;
}

// Rearma el formulario de un objeto con los valores sin guardar (al cambiar el tipo).
function rearmarFormulario() {
  const f = S.form;
  if (f.listas.some(l => l.cambio()) && !confirm('Cambiaste el tipo: el formulario se rearma con los campos del tipo nuevo. Los cambios en las listas (clases prohibidas) se pierden. ¿Seguir?')) return;
  const pend = new Map();
  for (const x of f.escalares) {
    const v = x.valor();
    if (v !== x.original || (x.nuevo && v !== '')) pend.set(mayus(x.clave), v);
  }
  pintarFormulario(f.arch, f.d, pend, f.quitar);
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
        const resto = v.includes('-') ? v.split('-').slice(3) : [];
        const ic = h('input', { type: 'text', class: 'cant', value: v.split('-')[2] ?? '', placeholder: '9', title: 'Probabilidad de que lo tire al morir, en % (1 a 100). Vacío = 9%. En comerciantes no se usa.' });
        const upd = () => {
          const p = ic.value.trim();
          set([ia.value.trim(), ib.value.trim(), ...(p !== '' || resto.length ? [p] : []), ...resto].join('-'));
        };
        ia.addEventListener('input', upd); ib.addEventListener('input', upd); ic.addEventListener('input', upd);
        fila.append(h('span', { class: 'chico gris' }, 'objeto'), ia, h('span', { class: 'chico gris' }, 'cantidad'), ib,
          h('span', { class: 'chico gris', title: 'Sólo criaturas: probabilidad de que lo tire al morir' }, 'prob. %'), ic);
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
  if (arch === 'objetos') { abrirNuevoObjeto(cuerpo.copiar_de); return; }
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
// Objetos: ficha por tipo, gráficos, objeto nuevo, venta y drops (D-130..D-135)
// ---------------------------------------------------------------------------------------
function fichaDe(tipo, subtipo) {
  tipo = Math.round(tipo);
  if (tipo === 3) {
    const sub = subtipo >= 0 && subtipo <= 2 ? Math.round(subtipo) : 0;
    return S.campos.fichas.find(x => x.tipo === 3 && x.subtipo === sub);
  }
  return S.campos.fichas.find(x => x.tipo === tipo) || null;
}

const SOPORTE = {
  completo: ['ok', 'Un objeto nuevo de este tipo funciona solo'],
  parcial: ['aviso', 'Funciona con límites (leé la explicación)'],
  ninguno: ['error', 'El juego no hace nada con este tipo'],
  mapa: ['aviso', 'Objeto del mapa'],
};

function hayGraficos() { return S.estado && S.estado.graficos && S.estado.graficos.ok; }
const urlGrh = n => `/api/grh?n=${n}`;
const urlEquipado = (tipo, n) => `/api/equipado?tipo=${tipo}&n=${n}`;

function imagen(url, titulo) {
  const img = h('img', { class: 'miniatura', src: url, alt: '', title: titulo || '' });
  img.addEventListener('error', () => { img.classList.add('sin'); img.removeAttribute('src'); });
  return img;
}

// Caja arriba del formulario de un objeto: tipo, qué hace, vista previa, venta y drops.
function cajaFicha(f, ficha, reg) {
  const caja = h('div', { class: 'ficha' });
  if (!ficha) {
    const tipo = Math.round(val((f.d.entradas.find(e => mayus(e.clave) === 'OBJTYPE') || {}).valor));
    const sinUso = S.campos.tipos_sin_uso.find(x => x[0] === tipo);
    caja.append(h('div', null, h('b', null, 'Este tipo de objeto no tiene ficha: '),
      sinUso ? sinUso[1] : 'es un objeto del mapa (árbol, puerta, yacimiento, cartel...) o un tipo que el juego maneja por número fijo. Se edita clave por clave.'));
    return caja;
  }
  const [cl, txt] = SOPORTE[ficha.soporte] || ['', ''];
  caja.append(
    h('div', { class: 'ficha-tit' }, h('b', null, `Tipo: ${ficha.nombre}`), ' ', h('span', { class: 'insignia ' + cl, title: txt }, txt)),
    h('p', { class: 'chico' }, ficha.explicacion),
    h('p', { class: 'chico gris' }, 'Los campos con ', h('span', { class: 'req' }, '*'), ' son obligatorios para este tipo. Ejemplo en el juego: ',
      h('a', { href: '#', onclick: ev => { ev.preventDefault(); if (confirmarSalir()) abrir('objetos', 'OBJ' + ficha.ejemplo); } }, `#${ficha.ejemplo} ${nombreRef('obj', ficha.ejemplo) || ''}`), '.'));
  if (reg && reg.num && reg.cargado) caja.append(panelVenta(reg));
  return caja;
}

// Vista previa (y botones para elegir) de GrhIndex, Anim y NumRopaje.
function vistaGrafico(f, clave, input) {
  const k = mayus(clave);
  const eq = f.ficha ? f.ficha.equipado : 'nada';
  let tipo = null;
  if (k === 'GRHINDEX') tipo = 'icono';
  else if (k === 'ANIM' && ['arma', 'casco', 'escudo'].includes(eq)) tipo = eq;
  else if (k === 'NUMROPAJE' && (eq === 'ropaje' || (f.ficha && f.ficha.tipo === 3))) tipo = 'ropaje';
  if (!tipo) return null;
  const caja = h('span', { class: 'vista-grafico' });
  if (!hayGraficos()) {
    caja.append(h('span', { class: 'chico gris', title: (S.estado.graficos || {}).error || '' }, '(sin vista previa: no encontré Cliente/)'));
    return { el: caja, refrescar: () => {} };
  }
  const img = imagen('', '');
  const fijar = n => { const i = input(); i.value = String(n); i.dispatchEvent(new Event('input')); };
  caja.append(img, h('button', { class: 'chico', type: 'button', onclick: () => abrirGaleria(tipo, f.ficha, fijar) }, 'Elegir…'));
  if (tipo === 'icono') caja.append(h('button', { class: 'chico', type: 'button', onclick: () => abrirSubida(fijar, (f.escalares.find(x => mayus(x.clave) === 'NAME') || { valor: () => '' }).valor()) }, 'Subir PNG nuevo…'));
  return {
    el: caja,
    refrescar: v => {
      const n = Math.round(val(v));
      img.classList.remove('sin');
      if (n > 0) img.src = tipo === 'icono' ? urlGrh(n) : urlEquipado(tipo, n);
      else { img.removeAttribute('src'); img.classList.add('sin'); }
      img.title = n > 0 ? `${tipo === 'icono' ? 'Gráfico' : 'Animación'} ${n}` : '';
    },
  };
}

// Ventana flotante simple.
function modal(titulo, ...contenido) {
  const fondo = h('div', { class: 'modal-fondo' });
  const cerrar = () => fondo.remove();
  const caja = h('div', { class: 'modal' },
    h('div', { class: 'modal-tit' }, h('b', null, titulo), h('button', { class: 'chico', onclick: cerrar }, '✕ Cerrar')),
    ...contenido);
  fondo.append(caja);
  fondo.addEventListener('click', e => { if (e.target === fondo) cerrar(); });
  document.body.append(fondo);
  return { caja, cerrar };
}

// Buscador de gráficos: como el de otro objeto, por número o los subidos.
function abrirGaleria(tipo, ficha, elegir) {
  const clave = tipo === 'icono' ? 'GrhIndex' : tipo === 'ropaje' ? 'NumRopaje' : 'Anim';
  const titulo = { icono: 'Elegir ícono', arma: 'Elegir el arma que se ve en la mano', casco: 'Elegir el casco que se ve', escudo: 'Elegir el escudo que se ve', ropaje: 'Elegir el cuerpo (ropaje)' }[tipo];
  const grilla = h('div', { class: 'galeria' });
  const buscar = h('input', { type: 'search', placeholder: 'Buscar por nombre de objeto o número…' });
  const modos = h('select', null,
    h('option', { value: 'objetos' }, tipo === 'icono' ? 'Íconos de los objetos del juego' : `Los que usan los objetos de tipo ${ficha ? ficha.nombre : ''}`),
    h('option', { value: 'numero' }, 'Todos, por número'),
    tipo === 'icono' ? h('option', { value: 'nuevos' }, 'Subidos con el editor') : null);
  let desde = 1;
  const mas = h('button', { onclick: () => { desde += 120; pintar(false); } }, 'Ver más');
  const m = modal(titulo, h('div', { class: 'fila-botones' }, modos, buscar), grilla, h('div', { class: 'fila-botones' }, mas));
  const celda = (n, nombres) => {
    const url = tipo === 'icono' ? urlGrh(n) : urlEquipado(tipo, n);
    const c = h('button', { class: 'celda', title: nombres.join('\n'), onclick: () => { elegir(n); m.cerrar(); } },
      imagen(url), h('span', { class: 'n' }, String(n)), h('span', { class: 'nom' }, nombres[0] || ''));
    return c;
  };
  async function pintar(limpiar = true) {
    if (limpiar) { grilla.replaceChildren(); desde = 1; }
    const q = buscar.value.trim();
    mas.hidden = true;
    try {
      if (modos.value === 'objetos') {
        const fichaQ = tipo === 'icono' || !ficha ? '' : `&ficha=${ficha.id}`;
        const r = await api(`/api/galeria?clave=${clave}${fichaQ}&q=${encodeURIComponent(q)}`);
        for (const it of r.items) grilla.append(celda(it.valor, it.objetos));
        if (!r.items.length) grilla.append(h('div', { class: 'gris' }, 'No encontré ninguno.'));
      } else if (modos.value === 'nuevos' || tipo === 'icono') {
        const ini = /^\d+$/.test(q) && limpiar ? parseInt(q, 10) : desde;
        if (limpiar) desde = ini;
        const r = await api(`/api/graficos?desde=${desde}&cant=120&iconos=1${modos.value === 'nuevos' ? '&nuevos=1' : ''}`);
        for (const g of r.graficos) grilla.append(celda(g.n, [g.nombre || `${g.ancho}×${g.alto}`]));
        if (r.graficos.length) desde = r.graficos[r.graficos.length - 1].n + 1 - 120;
        mas.hidden = r.graficos.length < 120;
        if (!r.graficos.length && limpiar) grilla.append(h('div', { class: 'gris' }, modos.value === 'nuevos' ? 'Todavía no subiste ninguno.' : 'No hay más.'));
      } else {
        const max = S.estado.graficos[{ arma: 'armas', casco: 'cascos', escudo: 'escudos', ropaje: 'cuerpos' }[tipo]] || 0;
        const ini = /^\d+$/.test(q) && limpiar ? parseInt(q, 10) : desde;
        if (limpiar) desde = ini;
        for (let n = desde; n < desde + 120 && n <= max; n++) grilla.append(celda(n, []));
        mas.hidden = desde + 120 > max;
      }
    } catch (e) { grilla.append(h('div', { class: 'msg error' }, e.message)); }
  }
  let t = null;
  buscar.addEventListener('input', () => { clearTimeout(t); t = setTimeout(() => pintar(), 250); });
  modos.addEventListener('change', () => pintar());
  pintar();
  buscar.focus();
}

// Subir un PNG como ícono nuevo.
function abrirSubida(elegir, nombreSugerido) {
  const archivo = h('input', { type: 'file', accept: 'image/png,image/bmp,image/jpeg' });
  const nombre = h('input', { type: 'text', value: nombreSugerido || '', placeholder: 'Nombre (para encontrarlo después)' });
  const vista = h('div', { class: 'vista-subida' });
  const btn = h('button', { class: 'primario', disabled: true }, 'Agregar este ícono');
  let datos = null;
  archivo.addEventListener('change', () => {
    const fi = archivo.files[0];
    if (!fi) return;
    const lector = new FileReader();
    lector.onload = () => {
      datos = lector.result;
      const img = h('img', { src: datos, class: 'miniatura grande' });
      img.onload = () => {
        const ok = img.naturalWidth <= 256 && img.naturalHeight <= 256;
        vista.replaceChildren(img, h('div', { class: 'chico ' + (ok ? 'gris' : 'msg error') },
          `${img.naturalWidth}×${img.naturalHeight} píxeles` + (ok ? (img.naturalWidth === 32 && img.naturalHeight === 32 ? ' (tamaño justo de ícono)' : ' (los íconos del inventario son de 32×32; se va a ver de este tamaño)') : ' — demasiado grande: máximo 256×256')));
        btn.disabled = !ok;
      };
    };
    lector.readAsDataURL(fi);
  });
  const m = modal('Subir un ícono nuevo',
    h('p', { class: 'chico' }, 'Una imagen PNG de 32×32 con fondo transparente (lo transparente queda transparente en el juego; el negro puro también se ve transparente, así que el editor lo cambia por casi negro). Se guarda en ',
      h('code', null, S.estado.graficos.salida), ' y llega a los jugadores con el próximo parche del cliente (al hacer push). Cliente/ no se toca.'),
    h('div', { class: 'fila-botones' }, archivo), vista, h('div', { class: 'fila-botones' }, nombre, btn));
  btn.addEventListener('click', async () => {
    btn.disabled = true;
    let r;
    try { r = await api('/api/grafico-nuevo', { nombre: nombre.value, imagen: datos }); } catch (e) { toast(e.message, true); btn.disabled = false; return; }
    m.cerrar();
    await actualizarEstado();
    elegir(r.grh);
    toast(`Ícono agregado como gráfico ${r.grh} (Graficos/${r.archivo}.bmp). Guardá el objeto para que lo use.`);
  });
}

// Objeto nuevo eligiendo el tipo.
function abrirNuevoObjeto(copiarDe) {
  const nombre = h('input', { type: 'text', placeholder: 'Nombre del objeto nuevo', value: copiarDe ? `${nombreRef('obj', copiarDe) || ''} (copia)` : '' });
  const l = S.listas.objetos;
  const num = (l.cantidad || 0) + 1;
  const crear = async plantilla => {
    if (!nombre.value.trim()) { nombre.focus(); toast('Poné un nombre primero.', true); return; }
    const cuerpo = { archivo: 'objetos', nombre: nombre.value.trim() };
    if (plantilla) cuerpo.plantilla = plantilla; else cuerpo.copiar_de = copiarDe;
    let r;
    try { r = await api('/api/nuevo', cuerpo); } catch (e) { toast(e.message, true); return; }
    m.cerrar();
    await cargarLista('objetos');
    $('#buscar').value = '';
    S.busqueda.objetos = '';
    pintarLista();
    await abrir('objetos', r.seccion);
    await actualizarEstado();
    toast(`Creado el objeto ${r.num} (${l.clave_cantidad} subió a ${r.num}). Elegí el ícono, ajustá los valores y guardá.`);
  };
  const tarjetas = h('div', { class: 'tipos' }, S.campos.fichas.map(fi => {
    const [cl, txt] = SOPORTE[fi.soporte] || ['', ''];
    return h('button', { class: 'tipo', onclick: () => crear(fi.id), title: fi.explicacion },
      hayGraficos() ? imagen(urlGrh((fi.plantilla.find(p => p[0] === 'GrhIndex') || [0, 0])[1])) : null,
      h('b', null, fi.nombre), h('span', { class: 'insignia ' + cl }, txt), h('span', { class: 'chico gris' }, fi.explicacion.slice(0, 110) + (fi.explicacion.length > 110 ? '…' : '')));
  }));
  const m = modal(copiarDe ? 'Objeto nuevo copiando otro' : 'Objeto nuevo',
    h('p', { class: 'chico' }, `Va a ser el objeto número ${num}: el editor sube ${l.clave_cantidad} en [INIT] para que el juego lo cargue.`),
    h('div', { class: 'fila-botones' }, nombre),
    copiarDe ? h('div', { class: 'fila-botones' }, h('button', { class: 'primario', onclick: () => crear(null) }, `Crear copiando el #${copiarDe}`))
      : [h('p', { class: 'chico' }, 'Elegí qué tipo de objeto es. Arranca con valores de ejemplo (y el ícono de un objeto parecido) que después cambiás:'), tarjetas]);
  nombre.focus();
}

// Ponerlo a la venta en un comerciante o como drop de una criatura.
function panelVenta(reg) {
  const npc = h('input', { type: 'text', list: 'lista-npcs', placeholder: 'Número o nombre del NPC', style: 'width:260px' });
  const dl = h('datalist', { id: 'lista-npcs' });
  for (const [n, nom] of S.nombres.npcs) dl.append(h('option', { value: `${n} - ${nom}` }));
  const cant = h('input', { type: 'text', value: '1', class: 'cant', title: 'Cantidad que vende o que tira' });
  const prob = h('input', { type: 'text', value: '', class: 'cant', placeholder: '9', title: 'Sólo criaturas: probabilidad en % de que lo tire al morir (vacío = 9%)' });
  const info = h('span', { class: 'chico gris' });
  npc.addEventListener('input', () => {
    const n = parseInt(npc.value, 10);
    const nom = S.nombres.npcs.get(n);
    info.textContent = n > 0 ? (nom ? '→ ' + nom : 'no existe ese NPC') : '';
  });
  const btn = h('button', {
    onclick: async () => {
      const n = parseInt(npc.value, 10);
      if (!(n > 0)) { toast('Elegí un NPC de la lista.', true); return; }
      const cuerpo = { npc: n, obj: reg.num, cantidad: parseInt(cant.value, 10) || 1 };
      if (prob.value.trim()) cuerpo.prob = parseInt(prob.value, 10);
      let r;
      try { r = await api('/api/agregar-a-npc', cuerpo); } catch (e) { toast(e.message, true); return; }
      await cargarLista('npcs');
      await actualizarEstado();
      toast(`Agregado al NPC ${n}: ${r.clave}=${r.valor}` + (r.comerciante ? ' (lo vende).' : ' (lo puede tirar al morir).') + (r.avisos.length ? '\n' + r.avisos.join('\n') : ''), r.avisos.length > 0, 7000);
    },
  }, 'Agregar');
  return h('details', { class: 'venta' },
    h('summary', null, 'Ponerlo a la venta en un comerciante o como drop de una criatura'),
    h('p', { class: 'chico gris' }, 'Agrega una línea ObjN al NPC y sube NROITEMS (máximo 25 objetos por NPC). Si el NPC es comerciante lo vende; si es una criatura lo puede tirar al morir con la probabilidad que pongas. Para cambiarlo después, abrí el NPC en la pestaña NPCs.'),
    h('div', { class: 'fila-botones' }, npc, dl, info, h('span', { class: 'chico' }, 'cantidad'), cant, h('span', { class: 'chico' }, 'prob. %'), prob, btn));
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
  // D-254: problemas de clases y razas (clave = SECCION/clave), como en los registros.
  const probs = h('ul', { class: 'problemas' });
  pintarProblemas(probs, b.problemas);
  function marcarProblemas() {
    for (const p of b.problemas || []) {
      const [sec, clave] = p.clave.split('/');
      const c = celdas.find(x => mayus(x.sec) === mayus(sec) && mayus(x.clave) === mayus(clave));
      if (!c) continue;
      if (p.nivel === 'error') c.td.classList.add('mal');
      c.input.title = (p.nivel === 'error' ? 'Error: ' : 'Ojo: ') + p.msg;
    }
  }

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
      probs,
      h('div', { class: 'scroll-x' }, h('table', { class: 'tabla' }, thead, filas)),
      extras.length ? h('p', { class: 'chico gris' }, 'Estas líneas están en el archivo pero el juego no las lee (esas clases no existen en el juego): ' + extras.join(' · ')) : null,
    ),
    h('div', { class: 'columnas' },
      h('div', { class: 'tarjeta' }, h('h3', null, 'Modificadores de atributos por raza'),
        h('p', { class: 'chico gris' }, 'Se suman a los atributos al crear el personaje (+2, -1...).'),
        h('table', { class: 'tabla' }, tr, filasR)),
      h('div', null, otros)),
    h('div', { class: 'tarjeta' }, h('h3', null, 'Experiencia por nivel'),
      h('p', { class: 'chico gris' }, 'Cuánto pide cada nivel para pasar al siguiente. Se cambia en "Experiencia por nivel (Niveles.dat)"; lo que da cada bicho es GiveEXP por MultiplicadorExperiencia de Server.ini. Al cambiarla, cada personaje conserva el porcentaje que llevaba de su nivel.'),
      tablaExp));
  sumas();
  marcarProblemas();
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
  if (/^Index$/i.test(k) && ['armasherrero', 'armadurasherrero', 'carpintero', 'druida', 'sastre'].includes(arch)) {
    const nom = S.nombres.objetos.get(n);
    return 'Número de objeto' + (nom ? ' → ' + nom : ' (no existe ese objeto)');
  }
  if (arch === 'invokar' && /^NI\d+$/i.test(k)) {
    const nom = S.nombres.npcs.get(n);
    return 'Número de NPC' + (nom ? ' → ' + nom : ' (no existe ese NPC)');
  }
  if (arch === 'quests' && /^QUEST\d+$/i.test(sec)) return ayudaQuest(k, valor, n);
  if (arch === 'ciudades') return { MAPA: 'Número de mapa', X: 'Columna (1 a 100)', Y: 'Fila (1 a 100)' }[mayus(k)] || '';
  return '';
}

// Misiones (D-190): qué significa cada clave de Dat/Quests.dat.
function ayudaQuest(k, valor, n) {
  const npc = x => { const nom = S.nombres.npcs.get(x); return nom ? ' → ' + nom : x ? ' (no existe ese NPC)' : ''; };
  const obj = x => { const nom = S.nombres.objetos.get(x); return nom ? ' → ' + nom : x ? ' (no existe ese objeto)' : ''; };
  const par = () => { const [a, b] = String(valor).split('-').map(t => val(t)); return [a || 0, b || 0]; };
  const K = mayus(k);
  if (K === 'NOMBRE') return 'Nombre de la misión que ve el jugador.';
  if (K === 'DESC') return 'Texto que cuenta el NPC al ofrecerla (una línea).';
  if (K === 'FIN') return 'Lo que dice el NPC al entregarla (opcional).';
  if (K === 'NPC') return 'NPC que da la misión (tipo 13 en NPCs.dat)' + npc(n);
  if (K === 'MAPA') return 'Mapas donde ese NPC la ofrece, separados por guiones (1-34). Vacío = en cualquier mapa.';
  if (K === 'NIVELMIN') return 'Nivel mínimo para aceptarla (0 = sin mínimo).';
  if (K === 'NIVELMAX') return 'Nivel máximo para aceptarla (0 = sin máximo).';
  if (K === 'FACCION') return ['0 = cualquiera', '1 = Imperio (ciudadanos y Armada Real)', '2 = República (republicanos y Milicia)', '3 = Caos (renegados y Legión Oscura)'][n] || '0 a 3';
  if (K === 'REQUIERE') return n ? 'Hay que haber terminado antes la misión ' + n : '0 = no requiere otra misión.';
  if (K === 'REPETIBLE') return n ? '1 = se puede hacer de nuevo después de entregarla.' : '0 = una sola vez por personaje.';
  if (/^MATAR\d$/.test(K)) { const [a, b] = par(); return `NPC-cantidad: matar ${b || '?'} de` + npc(a); }
  if (/^TRAER\d$/.test(K)) { const [a, b] = par(); return `Objeto-cantidad: llevar ${b || '?'} de` + obj(a) + ' (se los quita al entregar)'; }
  if (K === 'HABLAR') return 'Hay que hacer doble clic sobre este NPC' + npc(n);
  if (K === 'ENTREGAR') return 'NPC al que se entrega (vacío o 0 = el mismo que la dio)' + npc(n);
  if (K === 'ORO') return 'Oro de premio (lo que no entra en la billetera va al banco).';
  if (K === 'EXP') return 'Experiencia de premio.';
  if (/^OBJ\d$/.test(K)) { const [a, b] = par(); return `Objeto-cantidad de premio: ${b || 1} de` + obj(a); }
  return '';
}

function botonNuevaQuest(panel) {
  const b = h('button', null, 'Nueva misión (copia de la última)');
  b.addEventListener('click', async () => {
    let d;
    try { d = await api('/api/archivo?archivo=quests'); } catch (e) { toast(e.message, true); return; }
    const nums = d.secciones.map(s => /^QUEST(\d+)$/i.exec(s.nombre)).filter(Boolean).map(m => +m[1]);
    const cuerpo = { archivo: 'quests' };
    if (nums.length) cuerpo.copiar_de = Math.max(...nums);
    let r;
    try { r = await api('/api/nuevo', cuerpo); } catch (e) { toast(e.message, true); return; }
    await actualizarEstado();
    toast('Creada la misión ' + (r.num ?? '') + '. Cambiale el nombre y los objetivos abajo.');
    pintarOtros(panel);
  });
  return b;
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
    h('div', { class: 'fila-botones' }, sel, filtro, elegido === 'quests' ? botonNuevaQuest(panel) : null)), cont);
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
  const g = e.graficos || {};
  const lista = tocados.length
    ? h('table', { class: 'tabla' }, h('tr', null, h('th', null, 'Archivo editado'), h('th', null, 'Reemplaza en el juego a'), h('th', null, 'Para probarlo sin reiniciar')),
      tocados.map(a => h('tr', null, h('td', { class: 'mono' }, a.destino), h('td', { class: 'mono' }, 'Servidor/' + a.rel), h('td', null, a.recarga ? h('code', null, a.recarga) : 'hay que reiniciar (lo hace el despliegue)'))))
    : h('p', { class: 'gris' }, 'Todavía no guardaste ningún archivo en esta sesión.');
  panel.replaceChildren(h('div', { class: 'tarjeta' },
    h('h2', null, 'Cómo llevar los cambios al juego'),
    e.en_repo
      ? h('p', null, 'Estás guardando directo en la carpeta Servidor/ del repo, así que el paso 1 ya está hecho.')
      : h('p', null, 'El editor guarda en ', h('code', null, e.salida), ' (datos-editados/ del repo). El despliegue copia esa carpeta encima de los datos originales de Servidor/, que no se tocan.'),
    lista,
    g.ok && g.nuevos ? h('p', null, `Gráficos nuevos subidos: ${g.nuevos}, en `, h('code', null, g.salida), '. Llegan a los jugadores con el parche del cliente.') : null,
    h('ol', { class: 'pasos' },
      h('li', null, 'Lo más fácil: pestaña ', h('button', { class: 'chico', onclick: () => irA('publicar') }, 'Publicar'),
        ' (revisa, hace el commit y el push por vos). A mano: hacé commit y push de ', h('code', null, 'datos-editados/'), g.ok ? [' y ', h('code', null, 'cliente-editado/')] : null,
        ' (con GitHub Desktop o ', h('code', null, 'git add datos-editados cliente-editado server-rs/web/novedades.md && git commit -m "Objetos nuevos" && git push'), '), con una línea en ', h('code', null, 'server-rs/web/novedades.md'), ' que cuente el cambio (o ', h('code', null, '[sin novedades]'), ' en el mensaje si no se nota jugando: si no, el pipeline no despliega. No edites estos archivos desde la web de GitHub: se rompen las tildes. Revisá en el diff que sólo cambiaron las líneas que tocaste. Ojo: cada push a la rama del servidor se despliega a producción.'),
      h('li', null, 'El pipeline prueba, sube los datos al servidor y lo reinicia solo (tarda de 20 a 50 minutos). Los jugadores conectados se desconectan unos segundos.'),
      h('li', null, 'El mismo push arma el parche del cliente nuevo: los nombres y descripciones de los objetos (para el mouse) y los íconos nuevos les llegan a los jugadores la próxima vez que abren el juego.'),
      h('li', null, 'Opcional, para probar al toque sin esperar el reinicio: con un personaje GM podés usar ',
        h('code', null, '/RELOADNPCS'), ', ', h('code', null, '/RELOADOBJ'), ', ', h('code', null, '/RELOADHECHIZOS'), ' y ', h('code', null, '/RELOADSINI'),
        '. Recargan los archivos que hay EN EL SERVIDOR, así que sirven después de que el pipeline subió los datos.')),
    h('p', null, 'Guía paso a paso para crear objetos: ', h('code', null, 'server-rs/deploy/CREAR-ITEMS.md'), '.')));
}


// ---------------------------------------------------------------------------------------
// Publicar (D-449): commit + push de datos-editados/ y cliente-editado/ con el git local
// ---------------------------------------------------------------------------------------
async function pintarPublicar(panel) {
  panel.replaceChildren(h('div', { class: 'tarjeta' }, h('h2', null, 'Publicar los cambios'),
    h('p', { class: 'gris' }, 'Revisando el repo y consultando GitHub…')));
  let r;
  try { r = await api('/api/publicar'); } catch (e) {
    panel.replaceChildren(h('div', { class: 'tarjeta' }, h('h2', null, 'Publicar los cambios'), h('div', { class: 'msg error' }, e.message),
      h('p', null, h('button', { onclick: () => pintarPublicar(panel) }, 'Volver a revisar'))));
    return;
  }
  const v = r.revision;
  const tabla = v.archivos.length ? h('div', { class: 'scroll-x' }, h('table', { class: 'tabla' },
    h('tr', null, h('th', null, 'Archivo'), h('th', null, 'Cambio'), h('th', null, 'Líneas')),
    v.archivos.map(a => h('tr', null, h('td', { class: 'mono' }, a.ruta), h('td', null, a.estado),
      h('td', null, a.mas == null ? 'binario' : `+${a.mas} −${a.menos ?? 0}`)))))
    : h('p', { class: 'gris' }, v.adelante ? `No hay archivos sin guardar en git, pero hay ${v.adelante} commit(s) de datos sin subir.` : 'No hay archivos cambiados en ' + r.carpetas.join(' ni ') + '.');
  const mensaje = h('input', { type: 'text', placeholder: 'Qué cambiaste, en pocas palabras (ej.: "Más vida a los dragones")', style: 'width:100%', maxlength: '200' });
  // El pipeline no despliega un cambio de datos sin su línea en las novedades (D-560).
  const novedad = h('input', { type: 'text', placeholder: 'Qué van a leer los jugadores en Novedades (ej.: "Los dragones tienen más vida.")', style: 'width:100%', maxlength: '400' });
  const noSeNota = h('input', { type: 'checkbox' });
  noSeNota.addEventListener('change', () => { novedad.disabled = noSeNota.checked; });
  const resultado = h('div');
  const boton = h('button', { class: 'primario', disabled: v.bloqueos.length > 0 }, 'Publicar');
  boton.addEventListener('click', async () => {
    if (!mensaje.value.trim()) { toast('Escribí un mensaje corto.', true); mensaje.focus(); return; }
    const sinNovedad = noSeNota.checked || !v.pide_novedad;
    if (!sinNovedad && !novedad.value.trim()) { toast('Escribí la línea para Novedades, o marcá que no se nota jugando.', true); novedad.focus(); return; }
    if (!confirm(`Se va a hacer commit y push a la rama ${v.rama}.` + (RAMAS_DESPLIEGUE.includes(v.rama) ? ' Eso DESPLIEGA a producción en 20 a 50 minutos (los jugadores conectados se desconectan unos segundos).' : '') + ' ¿Seguir?')) return;
    boton.disabled = true;
    resultado.replaceChildren(h('p', { class: 'gris' }, 'Publicando…'));
    try {
      const p = await api('/api/publicar', {
        mensaje: mensaje.value, novedad: sinNovedad ? '' : novedad.value, sin_novedades: sinNovedad,
        dia: new Date().toLocaleDateString('es-AR', { day: 'numeric', month: 'long', year: 'numeric' }),
      });
      resultado.replaceChildren(h('div', { class: 'msg ok' }, `Publicado: commit ${p.commit.slice(0, 7)} en ${p.rama} (${p.archivos} archivo(s)).`,
        p.despliega ? ' El pipeline lo prueba y lo despliega en 20 a 50 minutos.' : ' Esta rama no se despliega sola.'),
        p.url_actions ? h('p', null, h('a', { href: p.url_actions, target: '_blank', rel: 'noopener' }, 'Ver el pipeline en GitHub Actions'), ' · ',
          h('a', { href: p.url_commit, target: '_blank', rel: 'noopener' }, 'ver el commit')) : null,
        h('p', null, h('button', { onclick: () => pintarPublicar(panel) }, 'Volver a revisar')));
      await actualizarEstado();
    } catch (e) {
      resultado.replaceChildren(h('div', { class: 'msg error', style: 'white-space:pre-wrap' }, e.message));
      boton.disabled = false;
    }
  });
  const actualizar = v.puede_actualizar ? h('button', {
    onclick: async () => {
      if (!confirmarSalir()) return;
      try {
        const x = await api('/api/publicar/actualizar', {});
        toast(x.mensaje);
        await Promise.all(['npcs', 'objetos', 'hechizos'].map(cargarLista));
        await actualizarEstado();
      } catch (e) { toast(e.message, true); }
      pintarPublicar(panel);
    },
  }, 'Traer lo nuevo (git pull)') : null;
  panel.replaceChildren(h('div', { class: 'tarjeta' },
    h('h2', null, 'Publicar los cambios'),
    h('p', null, 'Rama ', h('b', null, v.rama || '—'), v.web ? [' de ', h('a', { href: v.web, target: '_blank', rel: 'noopener' }, v.web)] : null,
      '. Se suben las novedades, las guías y ', r.carpetas.map((c, i) => [i ? ' y ' : '', h('code', null, c + '/')]), ' (commit + push con el git de esta PC, nunca forzado).'),
    tabla,
    v.bloqueos.length ? h('div', { class: 'msg error' }, h('b', null, 'No se puede publicar todavía:'), h('ul', null, v.bloqueos.map(b => h('li', null, b)))) : null,
    v.errores.length ? h('details', { open: v.errores.length < 15 }, h('summary', null, `Errores de validación (${v.errores.length})`), h('ul', { class: 'chico' }, v.errores.map(e => h('li', null, e)))) : null,
    v.ajenos.length ? h('details', null, h('summary', null, `Archivos modificados fuera de los datos (${v.ajenos.length})`), h('ul', { class: 'chico mono' }, v.ajenos.map(e => h('li', null, e)))) : null,
    v.avisos.length ? h('ul', { class: 'chico gris' }, v.avisos.map(a => h('li', null, a))) : null,
    h('p', null, mensaje),
    v.pide_novedad ? h('p', null, novedad) : null,
    v.pide_novedad && !v.pendiente_sin_contar ? h('p', null, h('label', null, noSeNota, ' No se nota jugando')) : null,
    h('div', { class: 'fila-botones' }, boton, actualizar, h('button', { onclick: () => pintarPublicar(panel) }, 'Volver a revisar')),
    resultado));
}
const RAMAS_DESPLIEGUE = ['master', 'claude/sweet-lovelace-ym0n01'];

// ---------------------------------------------------------------------------------------
// Editor de personajes (D-449): copias de charfiles
// ---------------------------------------------------------------------------------------
const PJ = { catalogo: null, abierto: null, listas: null };

async function catalogoPj() {
  if (!PJ.catalogo) {
    const c = await api('/api/pj/catalogo');
    PJ.catalogo = {
      ...c,
      obj: new Map(c.objetos.map(([n, nom, g]) => [n, { nom, g }])),
      hech: new Map(c.hechizos.map(([n, nom]) => [n, nom])),
      npc: new Map(c.npcs.map(([n, nom]) => [n, nom])),
    };
  }
  return PJ.catalogo;
}

// Selector con buscador: objetos (con ícono), hechizos o NPCs.
function elegirDe(tipo, elegir) {
  const cat = PJ.catalogo;
  const items = tipo === 'obj' ? cat.objetos : tipo === 'hechizo' ? cat.hechizos : cat.npcs;
  const buscar = h('input', { type: 'search', placeholder: 'Buscar por nombre o número…', style: 'width:100%' });
  const lista = h('div', { class: 'galeria' });
  const m = modal(tipo === 'obj' ? 'Elegir objeto' : tipo === 'hechizo' ? 'Elegir hechizo' : 'Elegir criatura', buscar, lista);
  const pintar = () => {
    const q = sinTildes(buscar.value.trim());
    lista.replaceChildren();
    let n = 0;
    for (const it of items) {
      if (q && !(String(it[0]) === q || sinTildes(it[1]).includes(q))) continue;
      if (++n > 200) break;
      lista.append(h('button', { class: 'celda', title: it[1], onclick: () => { elegir(it[0]); m.cerrar(); } },
        tipo === 'obj' && hayGraficos() && it[2] > 0 ? imagen(urlGrh(it[2])) : null,
        h('span', { class: 'n' }, String(it[0])), h('span', { class: 'nom' }, it[1])));
    }
    if (!n) lista.append(h('div', { class: 'gris' }, 'No encontré ninguno.'));
  };
  let t = null;
  buscar.addEventListener('input', () => { clearTimeout(t); t = setTimeout(pintar, 200); });
  pintar();
  buscar.focus();
}

async function pintarPersonajes(panel) {
  let l;
  try { l = await api('/api/pj/lista'); await catalogoPj(); } catch (e) { panel.replaceChildren(h('div', { class: 'msg error' }, e.message)); return; }
  PJ.listas = l.listas;
  const carpeta = h('input', { type: 'text', value: l.carpeta, style: 'width:min(560px,100%)' });
  const cambiar = h('button', {
    onclick: async () => {
      try { await api('/api/pj/carpeta', { carpeta: carpeta.value }); pintarPersonajes(panel); } catch (e) { toast(e.message, true); }
    },
  }, 'Usar esta carpeta');
  const detalle = h('div');
  const lista = l.existe
    ? (l.personajes.length ? h('div', { class: 'scroll-x' }, h('table', { class: 'tabla' },
      h('tr', null, h('th', null, 'Personaje'), h('th', null, 'Nivel'), h('th', null, 'Clase'), h('th', null, '')),
      l.personajes.map(p => h('tr', null, h('td', null, p.nombre, p.conectado ? h('span', { class: 'etiqueta-borrado', title: 'Logged=1: figura en juego' }, ' conectado') : null),
        h('td', null, p.nivel), h('td', null, p.clase),
        h('td', null, h('button', { class: 'chico', onclick: () => abrirPj(detalle, p.nombre) }, 'Abrir'))))))
      : h('p', { class: 'gris' }, 'La carpeta no tiene archivos .chr.'))
    : h('p', { class: 'msg aviso' }, 'La carpeta no existe. Creala y copiá ahí los .chr del servidor (ver EDITAR.md, "Editor de personajes").');
  panel.replaceChildren(h('div', { class: 'tarjeta' },
    h('h2', null, 'Editor de personajes'),
    h('p', { class: 'chico' }, 'Trabaja sobre COPIAS de los charfiles (los del servidor están en ', h('code', null, '/var/lib/coverao/Charfile'),
      '). Bajá el .chr con el personaje desconectado, editalo acá y volvé a subirlo con el servidor apagado o el personaje afuera. Antes de cada guardado queda un ', h('code', null, '.bak'), '.'),
    h('div', { class: 'fila-botones' }, h('span', { class: 'chico' }, 'Carpeta:'), carpeta, cambiar,
      h('button', { onclick: () => pintarPersonajes(panel) }, 'Releer')),
    lista), detalle);
  if (PJ.abierto && l.personajes.some(p => p.nombre.toUpperCase() === PJ.abierto.nombre.toUpperCase())) abrirPj(detalle, PJ.abierto.nombre);
}

async function abrirPj(cont, nombre) {
  let a;
  try { a = await api('/api/pj?nombre=' + encodeURIComponent(nombre)); } catch (e) { toast(e.message, true); return; }
  PJ.abierto = a;
  pintarPj(cont, a);
}

function pintarPj(cont, a) {
  const f = JSON.parse(JSON.stringify(a.ficha));
  const cat = PJ.catalogo, L = PJ.listas;
  const num = (obj, k, attrs = {}) => {
    const i = h('input', { type: 'number', value: obj[k], class: 'num', ...attrs });
    i.addEventListener('input', () => { obj[k] = i.value === '' ? 0 : Number(i.value); });
    return i;
  };
  const sel = (obj, k, opciones) => {
    const s = h('select', null, opciones.map(([v, t]) => h('option', { value: v }, t)));
    if (!opciones.some(([v]) => Number(v) === Number(obj[k]))) s.append(h('option', { value: obj[k] }, `${obj[k]} (desconocido)`));
    s.value = String(obj[k]);
    s.addEventListener('change', () => { obj[k] = Number(s.value); });
    return s;
  };
  const campo = (et, ...c) => h('label', { class: 'pj-campo' }, h('span', { class: 'chico gris' }, et), ...c);
  const seccion = (tit, ...c) => h('details', { class: 'tarjeta pj-sec', open: true }, h('summary', null, h('b', null, tit)), ...c);
  const nomObj = n => (cat.obj.get(Number(n)) || {}).nom;

  // Casilla de objeto: ícono, número, cantidad, nombre y botón para elegir.
  const casilla = (c, editable, titulo) => {
    const ico = h('span', { class: 'pj-ico' });
    const nom = h('span', { class: 'chico' });
    const io = h('input', { type: 'number', class: 'num', value: c.obj || '', disabled: !editable, title: 'Número de objeto' });
    const ic = h('input', { type: 'number', class: 'cant', value: c.cant || '', disabled: !editable, title: 'Cantidad' });
    const refrescar = () => {
      const o = cat.obj.get(Number(c.obj));
      ico.replaceChildren(o && o.g > 0 && hayGraficos() ? imagen(urlGrh(o.g)) : '');
      nom.textContent = c.obj > 0 ? (o ? o.nom : '¡no existe!') : '(vacía)';
      nom.className = 'chico' + (c.obj > 0 && !o ? ' msg error' : '');
    };
    io.addEventListener('input', () => { c.obj = Number(io.value) || 0; if (c.obj > 0 && !c.cant) { c.cant = 1; ic.value = 1; } refrescar(); });
    ic.addEventListener('input', () => { c.cant = Number(ic.value) || 0; });
    refrescar();
    return h('div', { class: 'pj-casilla' + (c.equipado ? ' equipado' : '') },
      h('span', { class: 'chico gris' }, titulo || String(c.slot)), ico, io, '×', ic,
      editable ? h('button', { class: 'chico', onclick: () => elegirDe('obj', n => { c.obj = n; io.value = n; if (!c.cant) { c.cant = 1; ic.value = 1; } refrescar(); }) }, 'Elegir') : null,
      c.equipado ? h('span', { class: 'chico', title: 'Equipado: se puede cambiar la cantidad, no el objeto' }, '⚔') : null,
      nom);
  };
  const equipo = new Map((L.equipo || []).map(([s, k]) => [s, k]));
  const inv = f.inventario.map(c => casilla(c, c.slot <= L.inventario_6x6, equipo.get(c.slot)));
  const refHech = (i, ref) => { const n = f.hechizos[i]; ref.textContent = n > 0 ? (cat.hech.get(n) || '¡no existe!') : ''; };
  const hechizos = f.hechizos.map((v, i) => {
    const ref = h('span', { class: 'chico' });
    const inp = h('input', { type: 'number', class: 'num', value: v || '' });
    inp.addEventListener('input', () => { f.hechizos[i] = Number(inp.value) || 0; refHech(i, ref); });
    refHech(i, ref);
    return h('div', { class: 'pj-casilla' }, h('span', { class: 'chico gris' }, 'H' + (i + 1)), inp,
      h('button', { class: 'chico', onclick: () => elegirDe('hechizo', n => { f.hechizos[i] = n; inp.value = n; refHech(i, ref); }) }, 'Elegir'), ref);
  });
  const mascotas = f.mascotas.map((v, i) => {
    const ref = h('span', { class: 'chico' });
    const inp = h('input', { type: 'number', class: 'num', value: v || '' });
    const r = () => { ref.textContent = f.mascotas[i] > 0 ? (cat.npc.get(f.mascotas[i]) || '¿?') : '(vacía)'; };
    inp.addEventListener('input', () => { f.mascotas[i] = Number(inp.value) || 0; r(); });
    r();
    return h('div', { class: 'pj-casilla' }, h('span', { class: 'chico gris' }, 'Mascota ' + (i + 1)), inp,
      h('button', { class: 'chico', onclick: () => elegirDe('npc', n => { f.mascotas[i] = n; inp.value = n; r(); }) }, 'Elegir'), ref);
  });
  const familiar = ['Tipo', 'Nombre', 'Nivel', 'Exp', 'MinHP', 'Muerto'].map(k => {
    const inp = h('input', { type: 'text', value: f.familiar[k] ?? '', class: k === 'Nombre' ? '' : 'num' });
    inp.addEventListener('input', () => { f.familiar[k] = inp.value; });
    const extra = k === 'Tipo' ? h('button', { class: 'chico', onclick: () => elegirDe('npc', n => { f.familiar.Tipo = String(n); inp.value = n; }) }, 'Elegir') : null;
    return campo(k, inp, extra);
  });
  const fac = ['EjercitoReal', 'EjercitoCaos', 'EjercitoMili', 'Republicano', 'Ciudadano', 'Renegado'].map(k => {
    const cb = h('input', { type: 'checkbox', checked: !!f.faccion[k] });
    cb.addEventListener('change', () => { f.faccion[k] = cb.checked ? 1 : 0; });
    return h('label', { class: 'pj-campo' }, cb, ' ', k);
  });
  const errores = h('div');
  const guardar = h('button', { class: 'primario', disabled: a.conectado }, 'Guardar en ' + a.archivo);
  guardar.addEventListener('click', async () => {
    guardar.disabled = true;
    try {
      const n = await api('/api/pj/guardar', { nombre: a.nombre, version: a.version, ficha: f });
      PJ.abierto = n;
      toast(`Guardado ${a.nombre} (quedó ${a.nombre}.chr.bak con lo anterior).`);
      pintarPj(cont, n);
    } catch (e) {
      errores.replaceChildren(h('div', { class: 'msg error', style: 'white-space:pre-wrap' }, e.message));
      guardar.disabled = false;
    }
  });
  const ciudades = [[0, '0 — ninguna'], ...cat.ciudades.map(([n, nom]) => [n, `${n} — ${nom}`])];
  cont.replaceChildren(
    h('div', { class: 'tarjeta' }, h('h2', null, a.nombre),
      h('p', { class: 'chico gris mono' }, a.archivo),
      a.conectado ? h('div', { class: 'msg error' }, 'Este personaje figura CONECTADO (Logged=1). No se puede guardar: el servidor pisaría los cambios. Copiá el archivo de nuevo cuando salga del juego (o con el servidor apagado).') : null),
    seccion('Nivel, oro y datos básicos', h('div', { class: 'pj-grilla' },
      campo('Nivel', num(f, 'nivel', { min: 1, max: 255 })), campo('Experiencia', num(f, 'exp', { min: 0 })),
      campo('Exp. para subir (ELU)', num(f, 'elu', { min: 0 })), campo('Oro', num(f, 'oro', { min: 0, max: 90000000 })),
      campo('Oro en el banco', num(f, 'banco_oro', { min: 0 })), campo('Skills libres', num(f, 'skill_pts', { min: 0 })),
      campo('Clase', sel(f, 'clase', L.clases.map((c, i) => [i + 1, c]))), campo('Raza', sel(f, 'raza', L.razas.map((c, i) => [i + 1, c]))),
      campo('Género', sel(f, 'genero', [[1, 'Hombre'], [2, 'Mujer']])), campo('Ciudad de hogar', sel(f, 'hogar', ciudades)),
      campo('Muerto', sel(f, 'muerto', [[0, 'No'], [1, 'Sí']])))),
    seccion('Posición', h('div', { class: 'pj-grilla' }, campo('Mapa', num(f, 'mapa', { min: 1 })), campo('X', num(f, 'x', { min: 1, max: 100 })), campo('Y', num(f, 'y', { min: 1, max: 100 })))),
    seccion('Atributos y estadísticas', h('div', { class: 'pj-grilla' },
      L.atributos.map((nom, i) => campo(nom, num(f.atributos, i, { min: 1, max: 60 }))),
      [['Vida', 'hp'], ['Energía', 'sta'], ['Maná', 'man'], ['Golpe', 'hit'], ['Sed', 'agu'], ['Hambre', 'ham']].map(([t, k]) =>
        campo(`${t} (actual / máx.)`, h('span', null, num(f, 'min_' + k, { min: 0 }), ' / ', num(f, 'max_' + k, { min: 0 })))))),
    seccion('Skills', h('div', { class: 'pj-grilla' }, L.skills.map((nom, i) => campo(nom, num(f.skills, i, { min: 0, max: 100 }))))),
    seccion('Facción', h('div', { class: 'pj-grilla' }, fac, campo('Rango', num(f.faccion, 'Rango', { min: 0, max: 255 })))),
    seccion('Inventario (1 a 36) y equipo puesto', h('p', { class: 'chico gris' }, 'Lo equipado (⚔) sólo cambia de cantidad; las ranuras de equipo (Arma, Armadura...) no se editan. Para dar un objeto, ponelo en una casilla libre.'),
      h('div', { class: 'pj-casillas' }, inv)),
    seccion('Bóveda', h('div', { class: 'pj-casillas' }, f.banco.map(c => casilla(c, true)))),
    seccion('Hechizos', h('div', { class: 'pj-casillas' }, hechizos)),
    seccion('Mascotas y familiar', h('div', { class: 'pj-casillas' }, mascotas), h('div', { class: 'pj-grilla' }, familiar),
      a.familiares.length ? h('p', { class: 'chico gris' }, 'Otras criaturas del familiar (sólo lectura): ', a.familiares.map(([k, v]) => `${k}=${v}`).join(' · ')) : null),
    h('div', { class: 'tarjeta' }, errores, h('div', { class: 'fila-botones' }, guardar,
      h('button', { onclick: () => abrirPj(cont, a.nombre) }, 'Descartar cambios'))));
}

iniciar();
