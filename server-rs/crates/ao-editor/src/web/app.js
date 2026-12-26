'use strict';
// Editor de mapas de CoverAO. JS sin dependencias: dibuja el mapa en un <canvas> igual que el
// cliente (clsEngineDX8.cls: capa 1 y 2, luego objetos/capa 3/personajes, luego capa 4).

const $ = (id) => document.getElementById(id);
const T = 32; // tamaño de casilla en píxeles
const ANCHO = 100;
const ZOOMS = [0.25, 0.375, 0.5, 0.75, 1, 1.5, 2, 3];
const TRIGGERS = [
  'Nada',
  'Bajo techo',
  'Trigger 2 (sin uso)',
  'Posición inválida para NPCs',
  'Zona segura (sin combate)',
  'Anti piquete',
  'Zona de pelea (combate libre)',
];
const TONO_TRIGGER = [0, 205, 0, 30, 140, 305, 0];
// Color de la marca de un trigger (los ≥ 20 son "bajo techo" de cada casa: un tono por número).
function colorTrigger(t, alfa) {
  const h = t < TONO_TRIGGER.length ? TONO_TRIGGER[t] : (t * 47) % 360;
  const sat = t === 2 ? 0 : 85;
  return `hsla(${h}, ${sat}%, 55%, ${alfa})`;
}

// ---------------------------------------------------------------- estado
let D = null; // datos fijos: graficos, cuerpos, cabezas, npcs, objs, particulas
let INFO = null;
const npcPorNum = new Map();
const objPorNum = new Map();
const partPorNum = new Map();

let M = null; // mapa abierto (mismo formato que el JSON del servidor)
let DAT = {}; // claves de MapaN.dat
let DAT_EXISTE = false;
let numero = 0;
let origen = '';
let sucio = false;
let G = null; // índices por casilla (se rearman con reindexar())

const st = {
  zoom: 1, camX: 0, camY: 0,
  tab: 'graficos', modo: 'poner', pincel: 1, capa: 1, grh: 1,
  ver: { c1: true, c2: true, c3: true, c4: true, bloq: true, trig: true, sal: true, npc: true, obj: true, luz: true, part: true, grilla: false, anim: false },
  hover: null,
  trig: 1,
  npc: 0, obj: 0, part: 0,
};

const idx = (x, y) => (y - 1) * ANCHO + (x - 1);

// ---------------------------------------------------------------- imágenes
// Cada archivo de Graficos/ se carga una vez; el negro puro pasa a transparente (el cliente
// usa color key &HFF000000).
const imgs = new Map();
function imagen(file) {
  let e = imgs.get(file);
  if (e) return e.c;
  e = { c: null };
  imgs.set(file, e);
  const im = new Image();
  im.onload = () => {
    const c = document.createElement('canvas');
    c.width = im.width;
    c.height = im.height;
    const x = c.getContext('2d', { willReadFrequently: true });
    x.drawImage(im, 0, 0);
    try {
      const d = x.getImageData(0, 0, c.width, c.height);
      const p = d.data;
      for (let i = 0; i < p.length; i += 4) {
        if (p[i] === 0 && p[i + 1] === 0 && p[i + 2] === 0) p[i + 3] = 0;
      }
      x.putImageData(d, 0, 0);
    } catch (err) { /* sin transparencia */ }
    e.c = c;
    pedirDibujo(true);
  };
  im.onerror = () => { e.error = true; };
  im.src = '/grafico/' + file;
  return null;
}

// Cuadro a dibujar de un gráfico (el primero, o el que toca si "Animar" está activo).
function grhCuadro(g, t) {
  const d = D.graficos[g];
  if (!d) return null;
  if (Array.isArray(d)) return d;
  const f = d.f;
  if (!f || !f.length) return null;
  const i = st.ver.anim && t >= 0 ? Math.floor(t / 120) % f.length : 0;
  const s = D.graficos[f[i]];
  return Array.isArray(s) ? s : null;
}

// Draw_Grh del cliente: con "centrar", los gráficos más grandes que una casilla se centran en X
// y se apoyan sobre la casilla en Y.
function dibujarGrh(ctx, g, px, py, centrar, t) {
  const s = grhCuadro(g, t);
  if (!s) return false;
  const [file, sx, sy, w, h] = s;
  const im = imagen(file);
  if (!im) return true;
  if (centrar) {
    if (w !== T) px -= Math.floor(w / 2) - T / 2;
    if (h !== T) py -= h - T;
  }
  ctx.drawImage(im, sx, sy, w, h, px, py, w, h);
  return true;
}

// Dibuja un gráfico ajustado a un recuadro (vistas previas).
function dibujarGrhEn(ctx, g, W, H, t, maxEscala = 2) {
  const s = grhCuadro(g, t || 0);
  if (!s) return false;
  const [file, sx, sy, w, h] = s;
  const im = imagen(file);
  if (!im) return true;
  const k = Math.min(W / w, H / h, maxEscala);
  const dw = w * k, dh = h * k;
  ctx.imageSmoothingEnabled = k < 1;
  ctx.drawImage(im, sx, sy, w, h, Math.floor((W - dw) / 2), Math.floor((H - dh) / 2), dw, dh);
  return true;
}

// Personaje de un NPC: cuerpo (personajes.ind) + cabeza (cabezas.ind), como Char_Render.
function dibujarNpc(ctx, n, px, py, t) {
  const npc = npcPorNum.get(n);
  if (!npc) return false;
  const cuerpo = D.cuerpos[npc.cuerpo];
  if (!cuerpo || !cuerpo[0]) return false;
  const dir = npc.dir >= 1 && npc.dir <= 4 ? npc.dir : 3;
  const ok = dibujarGrh(ctx, cuerpo[dir - 1], px, py, true, -1); // quieto: primer cuadro
  const cab = D.cabezas[npc.cabeza];
  if (cab && cab[dir - 1]) dibujarGrh(ctx, cab[dir - 1], px + cuerpo[4], py + cuerpo[5], true, -1);
  return ok;
}

// ---------------------------------------------------------------- índices por casilla
function reindexar() {
  const N = ANCHO * ANCHO;
  G = {
    capa: [new Int32Array(N), new Int32Array(N), new Int32Array(N)],
    bloq: new Uint8Array(N),
    trig: new Int16Array(N),
    obj: new Map(), sal: new Map(), npc: new Map(), luz: new Map(), part: new Map(),
  };
  const dentro = (e) => e[0] >= 1 && e[0] <= ANCHO && e[1] >= 1 && e[1] <= ANCHO;
  M.capas.forEach((c, k) => { for (const e of c) if (dentro(e)) G.capa[k][idx(e[0], e[1])] = e[2]; });
  for (const e of M.bloqueos) if (dentro(e)) G.bloq[idx(e[0], e[1])] = 1;
  for (const e of M.triggers) if (dentro(e)) G.trig[idx(e[0], e[1])] = e[2];
  for (const e of M.objetos) if (dentro(e)) G.obj.set(idx(e[0], e[1]), e);
  for (const e of M.salidas) if (dentro(e)) G.sal.set(idx(e[0], e[1]), e);
  for (const e of M.luces) if (dentro(e)) G.luz.set(idx(e[0], e[1]), e);
  for (const e of M.particulas) if (dentro(e)) G.part.set(idx(e[0], e[1]), e);
  for (const e of M.npcs) {
    if (!dentro(e)) continue;
    const i = idx(e[0], e[1]);
    if (!G.npc.has(i)) G.npc.set(i, []);
    G.npc.get(i).push(e);
  }
  const b = $('bloqCuenta');
  if (b) b.textContent = `Casillas bloqueadas: ${G.bloq.reduce((a, v) => a + v, 0)}`;
}

// ---------------------------------------------------------------- dibujo
let dibujoPedido = false;
let prevPedida = false;
function pedirDibujo(tambienPrevias) {
  if (tambienPrevias) prevPedida = true;
  if (dibujoPedido) return;
  dibujoPedido = true;
  requestAnimationFrame((t) => {
    dibujoPedido = false;
    dibujar(t);
    if (prevPedida) { prevPedida = false; dibujarPrevias(t); }
  });
}

function dibujar(t) {
  const cv = $('lienzo');
  const W = cv.clientWidth, H = cv.clientHeight;
  if (cv.width !== W || cv.height !== H) { cv.width = W; cv.height = H; }
  const ctx = cv.getContext('2d');
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.fillStyle = '#0c0d0f';
  ctx.fillRect(0, 0, W, H);
  if (!M) return;
  const z = st.zoom;
  ctx.imageSmoothingEnabled = false;
  ctx.setTransform(z, 0, 0, z, -st.camX * z, -st.camY * z);
  ctx.fillStyle = '#000';
  ctx.fillRect(0, 0, ANCHO * T, ANCHO * T);
  // Casillas visibles, con margen para los gráficos grandes (árboles, techos).
  const x0 = Math.max(1, Math.floor(st.camX / T) + 1 - 8);
  const x1 = Math.min(ANCHO, Math.floor((st.camX + W / z) / T) + 1 + 8);
  const y0 = Math.max(1, Math.floor(st.camY / T) + 1 - 2);
  const y1 = Math.min(ANCHO, Math.floor((st.camY + H / z) / T) + 1 + 14);
  const v = st.ver;

  // Capa 1 (piso) y capa 2
  for (let y = y0; y <= y1; y++) {
    for (let x = x0; x <= x1; x++) {
      const i = idx(x, y), px = (x - 1) * T, py = (y - 1) * T;
      if (v.c1 && M.l1[i] > 0) dibujarGrh(ctx, M.l1[i], px, py, false, t);
      if (v.c2 && G.capa[0][i]) dibujarGrh(ctx, G.capa[0][i], px, py, true, t);
    }
  }
  // Objetos, capa 3 y NPCs
  for (let y = y0; y <= y1; y++) {
    for (let x = x0; x <= x1; x++) {
      const i = idx(x, y), px = (x - 1) * T, py = (y - 1) * T;
      if (v.obj) {
        const o = G.obj.get(i);
        if (o) {
          const od = objPorNum.get(o[2]);
          if (!od || !od.grh || !dibujarGrh(ctx, od.grh, px, py, true, t)) marcador(ctx, px, py, '#3ddc84', 'O');
        }
      }
      if (v.c3 && G.capa[1][i]) dibujarGrh(ctx, G.capa[1][i], px, py, true, t);
      if (v.npc) {
        const l = G.npc.get(i);
        if (l) for (const e of l) if (!dibujarNpc(ctx, e[2], px, py, t)) marcador(ctx, px, py, '#ffd400', String(e[2]));
      }
    }
  }
  // Capa 4 (techos)
  if (v.c4) {
    for (let y = y0; y <= y1; y++) {
      for (let x = x0; x <= x1; x++) {
        const i = idx(x, y);
        if (G.capa[2][i]) dibujarGrh(ctx, G.capa[2][i], (x - 1) * T, (y - 1) * T, true, t);
      }
    }
  }
  // Marcas: bloqueos, triggers, salidas, luces, partículas, NPCs y objetos
  const texto = z >= 0.75;
  ctx.font = 'bold 10px sans-serif';
  ctx.textBaseline = 'top';
  for (let y = Math.max(1, y0); y <= Math.min(ANCHO, y1); y++) {
    for (let x = Math.max(1, x0); x <= Math.min(ANCHO, x1); x++) {
      const i = idx(x, y), px = (x - 1) * T, py = (y - 1) * T;
      if (v.bloq && G.bloq[i]) {
        ctx.fillStyle = 'rgba(255,40,40,0.33)';
        ctx.fillRect(px, py, T, T);
        ctx.strokeStyle = 'rgba(255,60,60,0.7)';
        ctx.lineWidth = 1 / z;
        ctx.beginPath(); ctx.moveTo(px + 4, py + 4); ctx.lineTo(px + T - 4, py + T - 4); ctx.stroke();
      }
      if (v.trig && G.trig[i]) {
        ctx.fillStyle = colorTrigger(G.trig[i], 0.28);
        ctx.fillRect(px, py, T, T);
        if (z >= 1) { ctx.fillStyle = colorTrigger(G.trig[i], 1); ctx.fillText('T' + G.trig[i], px + 2, py + 2); }
      }
      if (v.sal && G.sal.has(i)) {
        const s = G.sal.get(i);
        ctx.fillStyle = 'rgba(40,120,255,0.45)';
        ctx.fillRect(px, py, T, T);
        ctx.strokeStyle = '#4da3ff';
        ctx.lineWidth = 2 / z;
        ctx.strokeRect(px + 1, py + 1, T - 2, T - 2);
        if (texto) { ctx.fillStyle = '#fff'; ctx.fillText('→' + s[2], px + 2, py + T - 12); }
      }
      if (v.npc && G.npc.has(i)) {
        ctx.strokeStyle = 'rgba(255,212,0,0.9)';
        ctx.lineWidth = 1 / z;
        ctx.strokeRect(px + 0.5, py + 0.5, T - 1, T - 1);
      }
      if (v.obj && G.obj.has(i)) {
        ctx.strokeStyle = 'rgba(61,220,132,0.8)';
        ctx.lineWidth = 1 / z;
        ctx.strokeRect(px + 2.5, py + 2.5, T - 5, T - 5);
      }
      if (v.part && G.part.has(i)) {
        const p = G.part.get(i);
        ctx.fillStyle = '#e04cff';
        ctx.beginPath();
        ctx.moveTo(px + 16, py + 6); ctx.lineTo(px + 26, py + 16); ctx.lineTo(px + 16, py + 26); ctx.lineTo(px + 6, py + 16);
        ctx.closePath(); ctx.fill();
        if (texto) { ctx.fillStyle = '#fff'; ctx.fillText(String(p[2]), px + 10, py + 11); }
      }
      if (v.luz && G.luz.has(i)) {
        const l = G.luz.get(i);
        const col = '#' + (l[2] & 0xffffff).toString(16).padStart(6, '0');
        ctx.fillStyle = col;
        ctx.beginPath(); ctx.arc(px + 16, py + 16, 5, 0, Math.PI * 2); ctx.fill();
        ctx.strokeStyle = col;
        ctx.lineWidth = 1 / z;
        ctx.setLineDash([4 / z, 4 / z]);
        ctx.beginPath(); ctx.arc(px + 16, py + 16, Math.max(1, l[3]) * T, 0, Math.PI * 2); ctx.stroke();
        ctx.setLineDash([]);
      }
    }
  }
  if (v.grilla) {
    ctx.strokeStyle = 'rgba(255,255,255,0.18)';
    ctx.lineWidth = 1 / z;
    ctx.beginPath();
    for (let x = x0; x <= x1 + 1; x++) { ctx.moveTo((x - 1) * T, (y0 - 1) * T); ctx.lineTo((x - 1) * T, y1 * T); }
    for (let y = y0; y <= y1 + 1; y++) { ctx.moveTo((x0 - 1) * T, (y - 1) * T); ctx.lineTo(x1 * T, (y - 1) * T); }
    ctx.stroke();
  }
  // Casilla bajo el mouse (y vista previa del gráfico a pintar)
  if (st.hover) {
    const [hx, hy] = st.hover;
    const r = usaPincel() ? (st.pincel - 1) / 2 : 0;
    if (st.tab === 'graficos' && st.modo === 'poner' && st.grh > 0) {
      ctx.globalAlpha = 0.6;
      dibujarGrh(ctx, st.grh, (hx - 1) * T, (hy - 1) * T, st.capa !== 1, t);
      ctx.globalAlpha = 1;
    }
    ctx.strokeStyle = st.modo === 'quitar' ? '#ff5050' : '#ffffff';
    ctx.lineWidth = 2 / z;
    ctx.strokeRect((hx - 1 - r) * T, (hy - 1 - r) * T, T * (2 * r + 1), T * (2 * r + 1));
  }
  ctx.strokeStyle = '#555';
  ctx.lineWidth = 2 / z;
  ctx.strokeRect(0, 0, ANCHO * T, ANCHO * T);
}

function marcador(ctx, px, py, color, txt) {
  ctx.fillStyle = color;
  ctx.beginPath(); ctx.arc(px + 16, py + 16, 10, 0, Math.PI * 2); ctx.fill();
  ctx.fillStyle = '#000';
  ctx.font = 'bold 9px sans-serif';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillText(txt, px + 16, py + 16);
  ctx.textAlign = 'start';
  ctx.textBaseline = 'top';
  ctx.font = 'bold 10px sans-serif';
}

// ---------------------------------------------------------------- vistas previas del panel
function dibujarPrevias(t) {
  if (!D) return;
  const cv = $('grhPrev');
  const c = cv.getContext('2d');
  c.clearRect(0, 0, cv.width, cv.height);
  if (st.grh > 0) dibujarGrhEn(c, st.grh, cv.width, cv.height, t);
  if (st.tab === 'graficos') {
    for (const el of document.querySelectorAll('#grhGrilla .mini')) {
      const k = el.firstChild.getContext('2d');
      k.clearRect(0, 0, 48, 48);
      dibujarGrhEn(k, +el.dataset.g, 48, 48, t, 1.5);
    }
  }
  const np = $('npcPrev').getContext('2d');
  np.clearRect(0, 0, 96, 96);
  if (st.npc) { np.save(); np.translate(32, 48); dibujarNpc(np, st.npc, 0, 0, 0); np.restore(); }
  const op = $('objPrev').getContext('2d');
  op.clearRect(0, 0, 96, 96);
  const o = objPorNum.get(st.obj);
  if (o && o.grh) dibujarGrhEn(op, o.grh, 96, 96, 0);
}

function describirGrh(g) {
  const d = D.graficos[g];
  if (!d) return `El gráfico ${g} no existe en graficos.ind.`;
  if (Array.isArray(d)) return `Grh ${g}: archivo ${d[0]}.bmp, recorte (${d[1]}, ${d[2]}), ${d[3]}×${d[4]} px`;
  const s = D.graficos[d.f[0]];
  const tam = Array.isArray(s) ? `, ${s[3]}×${s[4]} px, archivo ${s[0]}.bmp` : '';
  return `Grh ${g}: animación de ${d.f.length} cuadros (${d.f.slice(0, 6).join(', ')}${d.f.length > 6 ? '…' : ''})${tam}`;
}

function elegirGrh(g) {
  st.grh = g;
  $('grhNum').value = g;
  $('grhInfo').textContent = describirGrh(g);
  for (const el of document.querySelectorAll('#grhGrilla .mini')) el.classList.toggle('sel', +el.dataset.g === g);
  pedirDibujo(true);
}

function armarGrilla() {
  const cont = $('grhGrilla');
  cont.textContent = '';
  let g = Math.max(1, +$('grhDesde').value || 1);
  let n = 0;
  const limite = D.graficos.length;
  for (; g < limite && n < 40; g++) {
    if (!D.graficos[g]) continue;
    const d = document.createElement('div');
    d.className = 'mini' + (g === st.grh ? ' sel' : '');
    d.dataset.g = g;
    d.title = describirGrh(g);
    const c = document.createElement('canvas');
    c.width = c.height = 48;
    const s = document.createElement('span');
    s.textContent = g;
    d.append(c, s);
    d.onclick = () => elegirGrh(+d.dataset.g);
    cont.append(d);
    n++;
  }
  cont.dataset.ultimo = g;
  pedirDibujo(true);
}

// ---------------------------------------------------------------- edición y deshacer
let trazo = null;
const pilaDeshacer = [];
const pilaRehacer = [];

function obtener(nombre) {
  if (nombre === 'l1') return M.l1;
  if (nombre.startsWith('capa')) return M.capas[+nombre[4] - 2];
  if (nombre === 'info') return M.info;
  if (nombre === 'dat') return DAT;
  return M[nombre];
}
function asignar(nombre, v) {
  if (nombre === 'l1') M.l1 = v;
  else if (nombre.startsWith('capa')) M.capas[+nombre[4] - 2] = v;
  else if (nombre === 'info') M.info = v;
  else if (nombre === 'dat') DAT = v;
  else M[nombre] = v;
}
const copiar = (v) => (Array.isArray(v) ? v.slice() : { ...v });

function empezarTrazo() { if (!trazo) trazo = { listas: {}, cambios: 0 }; }
function tocar(nombre) {
  empezarTrazo();
  if (!(nombre in trazo.listas)) trazo.listas[nombre] = copiar(obtener(nombre));
}
function terminarTrazo() {
  if (trazo && trazo.cambios) {
    pilaDeshacer.push(trazo);
    if (pilaDeshacer.length > 300) pilaDeshacer.shift();
    pilaRehacer.length = 0;
    marcarSucio(true);
  }
  trazo = null;
  actualizarBotones();
}
function aplicarPila(desde, hacia) {
  const t = desde.pop();
  if (!t) return;
  const r = { listas: {}, cambios: t.cambios };
  for (const n in t.listas) { r.listas[n] = obtener(n); asignar(n, t.listas[n]); }
  hacia.push(r);
  reindexar();
  marcarSucio(true);
  actualizarBotones();
  if ('info' in t.listas || 'dat' in t.listas) armarPropiedades();
  pedirDibujo();
}
const deshacer = () => aplicarPila(pilaDeshacer, pilaRehacer);
const rehacer = () => aplicarPila(pilaRehacer, pilaDeshacer);

function igual(a, b) { return a.length === b.length && a.every((v, i) => v === b[i]); }

// Pone (o con entrada = null, quita) lo que haya en (x, y) de una lista. Conserva el orden del
// archivo: si ya había algo en la casilla se reemplaza en su lugar.
function ponerEn(nombre, x, y, entrada) {
  const L = obtener(nombre);
  let primero = -1, otros = false;
  for (let i = 0; i < L.length; i++) {
    if (L[i][0] === x && L[i][1] === y) { if (primero < 0) primero = i; else otros = true; }
  }
  if (entrada) {
    if (primero >= 0 && !otros && igual(L[primero], entrada)) return;
    tocar(nombre);
    const L2 = obtener(nombre);
    if (primero >= 0) {
      L2[primero] = entrada;
      if (otros) asignar(nombre, L2.filter((e, i) => i === primero || !(e[0] === x && e[1] === y)));
    } else {
      L2.push(entrada);
    }
  } else {
    if (primero < 0) return;
    tocar(nombre);
    asignar(nombre, obtener(nombre).filter((e) => !(e[0] === x && e[1] === y)));
  }
  trazo.cambios++;
}
function ponerPiso(x, y, g) {
  const i = idx(x, y);
  if (M.l1[i] === g) return;
  tocar('l1');
  M.l1[i] = g;
  trazo.cambios++;
}

const usaPincel = () => ['graficos', 'bloqueos', 'triggers'].includes(st.tab);
const colorLuz = () => parseInt($('luzColor').value.slice(1), 16);

// Acción sobre una casilla según la pestaña y el modo.
function accion(x, y, modo) {
  if (x < 1 || y < 1 || x > ANCHO || y > ANCHO) return;
  if (modo === 'copiar') return copiarDe(x, y);
  const quitar = modo === 'quitar';
  switch (st.tab) {
    case 'graficos':
      if (st.capa === 1) ponerPiso(x, y, quitar ? 0 : st.grh);
      else ponerEn('capa' + st.capa, x, y, quitar || !st.grh ? null : [x, y, st.grh]);
      break;
    case 'bloqueos': ponerEn('bloqueos', x, y, quitar ? null : [x, y]); break;
    case 'triggers': ponerEn('triggers', x, y, quitar || !st.trig ? null : [x, y, st.trig]); break;
    case 'salidas': {
      const m = +$('salMapa').value, dx = +$('salX').value, dy = +$('salY').value;
      if (!quitar && !(m >= 1 && dx >= 1 && dx <= 100 && dy >= 1 && dy <= 100)) {
        aviso('Completá mapa, X e Y de destino (X e Y entre 1 y 100).', true);
        return;
      }
      ponerEn('salidas', x, y, quitar ? null : [x, y, m, dx, dy]);
      break;
    }
    case 'npcs':
      if (!quitar && !st.npc) { aviso('Elegí un NPC de la lista.', true); return; }
      ponerEn('npcs', x, y, quitar ? null : [x, y, st.npc]);
      break;
    case 'objetos': {
      if (!quitar && !st.obj) { aviso('Elegí un objeto de la lista.', true); return; }
      const c = Math.max(1, Math.min(10000, +$('objCant').value || 1));
      ponerEn('objetos', x, y, quitar ? null : [x, y, st.obj, c]);
      break;
    }
    case 'luces': {
      const r = Math.max(1, Math.min(255, +$('luzRango').value || 1));
      ponerEn('luces', x, y, quitar ? null : [x, y, colorLuz(), r]);
      break;
    }
    case 'particulas':
      if (!quitar && !st.part) { aviso('Elegí una partícula de la lista.', true); return; }
      ponerEn('particulas', x, y, quitar ? null : [x, y, st.part]);
      break;
    default:
      return;
  }
}

function copiarDe(x, y) {
  const i = idx(x, y);
  switch (st.tab) {
    case 'graficos': {
      let g = st.capa === 1 ? M.l1[i] : G.capa[st.capa - 2][i];
      if (!g) {
        for (const c of [4, 3, 2, 1]) {
          const v = c === 1 ? M.l1[i] : G.capa[c - 2][i];
          if (v) { g = v; elegirCapa(c); break; }
        }
      }
      if (g) { elegirGrh(g); $('grhDesde').value = g; armarGrilla(); }
      break;
    }
    case 'triggers': if (G.trig[i]) elegirTrigger(G.trig[i]); break;
    case 'salidas': {
      const s = G.sal.get(i);
      if (s) { $('salMapa').value = s[2]; $('salX').value = s[3]; $('salY').value = s[4]; }
      break;
    }
    case 'npcs': { const l = G.npc.get(i); if (l) elegirNpc(l[l.length - 1][2], true); break; }
    case 'objetos': {
      const o = G.obj.get(i);
      if (o) { elegirObj(o[2], true); $('objCant').value = o[3]; }
      break;
    }
    case 'luces': {
      const l = G.luz.get(i);
      if (l) { $('luzColor').value = '#' + (l[2] & 0xffffff).toString(16).padStart(6, '0'); $('luzRango').value = l[3]; }
      break;
    }
    case 'particulas': { const p = G.part.get(i); if (p) elegirPart(p[2], true); break; }
  }
}

function nombreTrigger(t) {
  if (t >= 20) return 'Bajo techo (casa ' + t + ')';
  return TRIGGERS[t] || 'sin uso conocido';
}
function elegirTrigger(t, desdeNumero) {
  st.trig = Math.max(0, Math.min(32767, Math.trunc(t) || 0));
  if (!desdeNumero) $('trigNum').value = st.trig;
  $('trigSel').value = st.trig >= 20 ? 20 : st.trig;
}

function elegirCapa(c) {
  st.capa = c;
  for (const r of document.querySelectorAll('input[name=capa]')) r.checked = +r.value === c;
}

// ---------------------------------------------------------------- mouse y teclado
const lienzo = $('lienzo');
let arrastre = null; // { tipo: 'pintar'|'mover', modo, ultimo, x0, y0, camX, camY }
let espacio = false;

function casillaDe(ev) {
  const r = lienzo.getBoundingClientRect();
  const wx = (ev.clientX - r.left) / st.zoom + st.camX;
  const wy = (ev.clientY - r.top) / st.zoom + st.camY;
  return [Math.floor(wx / T) + 1, Math.floor(wy / T) + 1];
}

function pintarEn(x, y, modo) {
  const r = usaPincel() && modo !== 'copiar' ? (st.pincel - 1) / 2 : 0;
  const antes = trazo ? trazo.cambios : 0;
  for (let dy = -r; dy <= r; dy++) for (let dx = -r; dx <= r; dx++) accion(x + dx, y + dy, modo);
  // Se rearman los índices completos: son pocas miles de entradas.
  if (trazo && trazo.cambios !== antes) { reindexar(); mostrarCasilla(); }
  pedirDibujo();
}

lienzo.addEventListener('contextmenu', (e) => e.preventDefault());
lienzo.addEventListener('mousedown', (ev) => {
  if (!M) return;
  ev.preventDefault();
  // Que los atajos (Ctrl+Z, flechas) funcionen después de tocar el mapa.
  if (document.activeElement && document.activeElement !== document.body) document.activeElement.blur();
  if (ev.button === 1 || (ev.button === 0 && espacio)) {
    arrastre = { tipo: 'mover', x0: ev.clientX, y0: ev.clientY, camX: st.camX, camY: st.camY };
    lienzo.style.cursor = 'grabbing';
    return;
  }
  if (st.tab === 'propiedades') return;
  let modo = st.modo;
  if (ev.button === 2) modo = 'quitar';
  if (ev.altKey) modo = 'copiar';
  const [x, y] = casillaDe(ev);
  empezarTrazo();
  pintarEn(x, y, modo);
  arrastre = { tipo: 'pintar', modo, ultimo: x + ',' + y };
});
window.addEventListener('mousemove', (ev) => {
  if (!M) return;
  if (arrastre && arrastre.tipo === 'mover') {
    st.camX = arrastre.camX - (ev.clientX - arrastre.x0) / st.zoom;
    st.camY = arrastre.camY - (ev.clientY - arrastre.y0) / st.zoom;
    limitarCamara();
    pedirDibujo();
    return;
  }
  if (ev.target !== lienzo && !arrastre) return;
  const [x, y] = casillaDe(ev);
  const dentro = x >= 1 && y >= 1 && x <= ANCHO && y <= ANCHO;
  const h = dentro ? [x, y] : null;
  if (String(h) !== String(st.hover)) {
    st.hover = h;
    mostrarCasilla();
    pedirDibujo();
  }
  if (arrastre && arrastre.tipo === 'pintar' && dentro) {
    const k = x + ',' + y;
    const arrastrable = usaPincel() || arrastre.modo === 'quitar';
    if (k !== arrastre.ultimo && arrastrable && arrastre.modo !== 'copiar') {
      arrastre.ultimo = k;
      pintarEn(x, y, arrastre.modo);
    }
  }
});
window.addEventListener('mouseup', () => {
  if (!arrastre) return;
  if (arrastre.tipo === 'pintar') terminarTrazo();
  arrastre = null;
  lienzo.style.cursor = '';
});
lienzo.addEventListener('mouseleave', () => { st.hover = null; mostrarCasilla(); pedirDibujo(); });
lienzo.addEventListener('dblclick', (ev) => {
  if (!M) return;
  const [x, y] = casillaDe(ev);
  const s = x >= 1 && y >= 1 && x <= ANCHO && y <= ANCHO ? G.sal.get(idx(x, y)) : null;
  if (s && st.tab === 'salidas' && confirm(`¿Abrir el mapa ${s[2]} (destino de esta salida)?`)) {
    $('numMapa').value = s[2];
    abrirMapa(s[2], 'auto', [s[3], s[4]]);
  }
});
lienzo.addEventListener('wheel', (ev) => {
  if (!M) return;
  ev.preventDefault();
  const r = lienzo.getBoundingClientRect();
  zoomEn(ev.deltaY < 0 ? 1 : -1, ev.clientX - r.left, ev.clientY - r.top);
}, { passive: false });

function zoomEn(paso, sx, sy) {
  const i = ZOOMS.indexOf(st.zoom);
  const n = ZOOMS[Math.max(0, Math.min(ZOOMS.length - 1, i + paso))];
  if (n === st.zoom) return;
  if (sx === undefined) { sx = lienzo.clientWidth / 2; sy = lienzo.clientHeight / 2; }
  const wx = sx / st.zoom + st.camX, wy = sy / st.zoom + st.camY;
  st.zoom = n;
  st.camX = wx - sx / n;
  st.camY = wy - sy / n;
  limitarCamara();
  $('zoomTxt').textContent = Math.round(n * 100) + '%';
  pedirDibujo();
}
function limitarCamara() {
  const w = lienzo.clientWidth / st.zoom, h = lienzo.clientHeight / st.zoom;
  const max = ANCHO * T;
  st.camX = Math.max(-w / 2, Math.min(max - w / 2, st.camX));
  st.camY = Math.max(-h / 2, Math.min(max - h / 2, st.camY));
}
function centrarEn(x, y) {
  st.camX = (x - 0.5) * T - lienzo.clientWidth / st.zoom / 2;
  st.camY = (y - 0.5) * T - lienzo.clientHeight / st.zoom / 2;
  limitarCamara();
  pedirDibujo();
}

window.addEventListener('keydown', (ev) => {
  const enCampo = ['INPUT', 'SELECT', 'TEXTAREA'].includes(document.activeElement.tagName);
  if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 's') { ev.preventDefault(); guardar(); return; }
  if (enCampo) return;
  if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'z') { ev.preventDefault(); ev.shiftKey ? rehacer() : deshacer(); return; }
  if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'y') { ev.preventDefault(); rehacer(); return; }
  if (ev.key === ' ') { espacio = true; ev.preventDefault(); return; }
  const paso = (ev.shiftKey ? 10 : 3) * T;
  const mov = { ArrowLeft: [-paso, 0], ArrowRight: [paso, 0], ArrowUp: [0, -paso], ArrowDown: [0, paso] }[ev.key];
  if (mov && M) { ev.preventDefault(); st.camX += mov[0]; st.camY += mov[1]; limitarCamara(); pedirDibujo(); return; }
  if (ev.key === '+' || ev.key === '=') zoomEn(1);
  else if (ev.key === '-') zoomEn(-1);
  else if (ev.key.toLowerCase() === 'g') alternarVer('grilla');
});
window.addEventListener('keyup', (ev) => { if (ev.key === ' ') espacio = false; });
window.addEventListener('resize', () => pedirDibujo());

function alternarVer(k) {
  st.ver[k] = !st.ver[k];
  const cb = document.querySelector(`[data-ver=${k}]`);
  if (cb) cb.checked = st.ver[k];
  verAnimacion();
  pedirDibujo();
}
let relojAnim = null;
function verAnimacion() {
  if (st.ver.anim && !relojAnim) relojAnim = setInterval(() => pedirDibujo(true), 120);
  if (!st.ver.anim && relojAnim) { clearInterval(relojAnim); relojAnim = null; }
}

// Barra de estado: coordenadas y contenido de la casilla.
function mostrarCasilla() {
  if (!st.hover || !M) { $('posTxt').textContent = '—'; $('infoTxt').textContent = ''; return; }
  const [x, y] = st.hover;
  const i = idx(x, y);
  $('posTxt').textContent = `X: ${x}  Y: ${y}`;
  const p = [];
  p.push('Capa1: ' + (M.l1[i] || '—'));
  for (let k = 0; k < 3; k++) p.push(`Capa${k + 2}: ` + (G.capa[k][i] || '—'));
  if (G.bloq[i]) p.push('BLOQUEADO');
  if (G.trig[i]) p.push(`Trigger ${G.trig[i]} (${nombreTrigger(G.trig[i])})`);
  const s = G.sal.get(i);
  if (s) p.push(`Salida → mapa ${s[2]} (${s[3]}, ${s[4]})`);
  const n = G.npc.get(i);
  if (n) for (const e of n) p.push(`NPC ${e[2]} ${npcPorNum.get(e[2])?.nombre ?? '(no está en NPCs.dat)'}`);
  const o = G.obj.get(i);
  if (o) p.push(`Objeto ${o[2]} ${objPorNum.get(o[2])?.nombre ?? '(no está en obj.dat)'} ×${o[3]}`);
  const l = G.luz.get(i);
  if (l) p.push(`Luz #${(l[2] & 0xffffff).toString(16).padStart(6, '0')} rango ${l[3]}`);
  const pa = G.part.get(i);
  if (pa) p.push(`Partícula ${pa[2]} ${partPorNum.get(pa[2])?.nombre ?? ''}`);
  $('infoTxt').textContent = p.join(' · ');
}

// ---------------------------------------------------------------- buscadores
function normalizar(s) { return s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase(); }
function armarBuscador(inputId, listaId, items, alElegir, etiqueta) {
  const inp = $(inputId), sel = $(listaId);
  const llenar = () => {
    const q = normalizar(inp.value.trim());
    sel.textContent = '';
    let n = 0;
    for (const it of items) {
      if (q && !(String(it.n) === q || normalizar(it.nombre).includes(q))) continue;
      const op = document.createElement('option');
      op.value = it.n;
      op.textContent = etiqueta(it);
      sel.append(op);
      if (++n >= 500) break;
    }
  };
  inp.addEventListener('input', llenar);
  sel.addEventListener('change', () => alElegir(+sel.value));
  llenar();
}
function elegirNpc(n, buscar) {
  st.npc = n;
  const d = npcPorNum.get(n);
  $('npcInfo').textContent = d ? `NPC ${n}: ${d.nombre} · cuerpo ${d.cuerpo}, cabeza ${d.cabeza}${d.hostil ? ' · hostil' : ''}` : `NPC ${n} (no está en NPCs.dat)`;
  if (buscar) { $('npcBuscar').value = n; $('npcBuscar').dispatchEvent(new Event('input')); $('npcLista').value = n; }
  pedirDibujo(true);
}
function elegirObj(n, buscar) {
  st.obj = n;
  const d = objPorNum.get(n);
  $('objInfo').textContent = d ? `Objeto ${n}: ${d.nombre} · tipo ${d.tipo} · grh ${d.grh}` : `Objeto ${n} (no está en obj.dat)`;
  if (buscar) { $('objBuscar').value = n; $('objBuscar').dispatchEvent(new Event('input')); $('objLista').value = n; }
  pedirDibujo(true);
}
function elegirPart(n, buscar) {
  st.part = n;
  if (buscar) { $('partBuscar').value = n; $('partBuscar').dispatchEvent(new Event('input')); $('partLista').value = n; }
}

// ---------------------------------------------------------------- propiedades
const recortar = (s) => (s || '').replace(/[\s\u0000]+$/, '');
const CAMPOS_INFO = [
  ['nombre', 'Nombre', 'texto', 64, ''],
  ['musica', 'Música', 'texto', 16, 'Número de MIDI (p. ej. 9). El servidor usa lo que está antes del primer "-".'],
  ['zona', 'Zona', 'texto', 16, 'CAMPO, CIUDAD o DUNGEON.', ['CAMPO', 'CIUDAD', 'DUNGEON']],
  ['terreno', 'Terreno', 'texto', 16, 'BOSQUE, NIEVE, DESIERTO o INFRAMUNDO.', ['BOSQUE', 'NIEVE', 'DESIERTO', 'INFRAMUNDO']],
  ['restringir', 'Restringir', 'texto', 4, '"No" o "Si" (máx. 4 letras).', ['No', 'Si']],
  ['ambiente', 'Sonido ambiente', 'texto', 16, 'Sonidos de ambiente del cliente, p. ej. 73-107.'],
  ['luz_base', 'Luz base', 'luz', 0, 'Color de la luz del mapa. Sin marcar = luz normal del día.'],
  ['extra1', 'Seguro (extra1)', 'numero', 0, '1 = mapa seguro (no se puede tirar objetos, etc.).'],
  ['battle_mode', 'Modo batalla', 'numero', 0, 'Byte 0 a 255.'],
  ['backup_mode', 'Backup', 'numero', 0, '1 = el servidor guarda el estado del mapa en el backup del mundo.'],
  ['letter_grh', 'Grh del cartel', 'numero', 0, ''],
  ['extra2', 'extra2', 'numero', 0, ''],
];
const CAMPOS_DAT = [
  ['Pk', 'Pk', 'Vacío o 0 = se puede atacar (inseguro). 1 = no se puede atacar.'],
  ['StartPos', 'Posición inicial', 'mapa-x-y, p. ej. 1-50-50.'],
  ['MagiaSinEfecto', 'Magia sin efecto', '1 = no se pueden usar hechizos.'],
  ['InviSinEfecto', 'Invisibilidad sin efecto', '1 = no funciona la invisibilidad.'],
  ['ResuSinEfecto', 'Resucitar sin efecto', '1 = no funciona resucitar.'],
  ['NoEncriptarMP', 'NoEncriptarMP', ''],
  ['BackUp', 'BackUp (.dat)', ''],
];

function cambioPropiedad(nombre, f) {
  const prueba = copiar(obtener(nombre));
  f(prueba);
  if (JSON.stringify(prueba) === JSON.stringify(obtener(nombre))) return;
  empezarTrazo();
  tocar(nombre);
  f(obtener(nombre));
  trazo.cambios++;
  terminarTrazo();
  actualizarTitulo();
}

function armarPropiedades() {
  const f = $('formProps');
  f.textContent = '';
  if (!M) return;
  const h = document.createElement('h4');
  h.textContent = 'Encabezado del .csm (cliente y servidor)';
  f.append(h);
  for (const [k, etiqueta, tipo, ancho, nota, opciones] of CAMPOS_INFO) {
    const l = document.createElement('label');
    l.append(etiqueta);
    let inp;
    if (tipo === 'luz') {
      const cont = document.createElement('span');
      const chk = document.createElement('input');
      chk.type = 'checkbox';
      chk.checked = M.info.luz_base !== 0;
      const col = document.createElement('input');
      col.type = 'color';
      col.value = '#' + ((M.info.luz_base || 0xffffff) & 0xffffff).toString(16).padStart(6, '0');
      col.disabled = !chk.checked;
      const upd = () => {
        col.disabled = !chk.checked;
        const v = chk.checked ? parseInt(col.value.slice(1), 16) || 1 : 0;
        if (v !== M.info.luz_base) cambioPropiedad('info', (o) => { o.luz_base = v; });
      };
      chk.onchange = upd;
      col.onchange = upd;
      cont.append(chk, ' ', col);
      l.append(cont);
    } else {
      inp = document.createElement('input');
      inp.name = k;
      if (tipo === 'numero') {
        inp.type = 'number';
        inp.value = M.info[k];
        inp.onchange = () => {
          const v = Math.trunc(+inp.value || 0);
          cambioPropiedad('info', (o) => { o[k] = k.endsWith('_mode') ? Math.max(0, Math.min(255, v)) : v; });
        };
      } else {
        inp.type = 'text';
        inp.maxLength = ancho;
        inp.value = recortar(M.info[k]);
        inp.onchange = () => cambioPropiedad('info', (o) => { o[k] = inp.value; });
        if (opciones) {
          const dl = document.createElement('datalist');
          dl.id = 'dl_' + k;
          for (const o of opciones) { const op = document.createElement('option'); op.value = o; dl.append(op); }
          f.append(dl);
          inp.setAttribute('list', dl.id);
        }
      }
      l.append(inp);
    }
    f.append(l);
    if (nota) { const n = document.createElement('div'); n.className = 'nota'; n.textContent = nota; l.append(n); }
  }
  const h2 = document.createElement('h4');
  h2.textContent = `Mapa${numero}.dat (sólo servidor)`;
  f.append(h2);
  const p = document.createElement('p');
  p.className = 'chico';
  p.textContent = DAT_EXISTE ? 'Este mapa tiene archivo .dat.' : 'Este mapa no tiene archivo .dat (se crea al guardar si completás algún valor).';
  f.append(p);
  for (const [k, etiqueta, nota] of CAMPOS_DAT) {
    const l = document.createElement('label');
    l.append(etiqueta);
    const inp = document.createElement('input');
    inp.type = 'text';
    inp.value = DAT[k] ?? '';
    inp.onchange = () => cambioPropiedad('dat', (o) => { if (inp.value.trim()) o[k] = inp.value.trim(); else delete o[k]; });
    l.append(inp);
    if (nota) { const n = document.createElement('div'); n.className = 'nota'; n.textContent = nota; l.append(n); }
    f.append(l);
  }
}

// ---------------------------------------------------------------- abrir / nuevo / guardar
function aviso(txt, error) {
  const t = $('toast');
  t.textContent = txt;
  t.className = error ? 'error' : '';
  t.hidden = false;
  clearTimeout(aviso.reloj);
  aviso.reloj = setTimeout(() => { t.hidden = true; }, error ? 9000 : 6000);
}
function marcarSucio(v) { sucio = v; actualizarTitulo(); }
function actualizarTitulo() {
  if (!M) { $('titulo').textContent = ''; return; }
  const nom = recortar(M.info.nombre) || '(sin nombre)';
  const orig = { servidor: 'original del servidor', cliente: 'original del cliente', salida: 'editado', nuevo: 'nuevo, sin guardar' }[origen] || origen;
  $('titulo').innerHTML = '';
  const b = document.createElement('b');
  b.textContent = `Mapa ${numero}: ${nom}`;
  $('titulo').append(b, ` · ${orig}${sucio ? ' · ● cambios sin guardar' : ''}`);
  document.title = `${sucio ? '● ' : ''}Mapa ${numero} · Editor de mapas`;
}
function actualizarBotones() {
  $('btnDeshacer').disabled = !pilaDeshacer.length;
  $('btnRehacer').disabled = !pilaRehacer.length;
  $('btnGuardar').disabled = !M;
  $('btnDuplicar').disabled = !M;
}
function confirmarDescartar() {
  return !sucio || confirm('Hay cambios sin guardar en este mapa. ¿Descartarlos?');
}

function cargarEnEditor(mapa, n, org, dat, datExiste, centro) {
  if (!mapa.tam || mapa.tam.join() !== '100,1,100,1') {
    aviso(`Ojo: este mapa no es de 100×100 (${mapa.tam}). El editor sólo maneja 100×100.`, true);
  }
  M = mapa;
  numero = n;
  origen = org;
  DAT = dat || {};
  DAT_EXISTE = !!datExiste;
  pilaDeshacer.length = 0;
  pilaRehacer.length = 0;
  reindexar();
  marcarSucio(org === 'nuevo');
  actualizarBotones();
  armarPropiedades();
  if (centro) centrarEn(centro[0], centro[1]);
  pedirDibujo(true);
}

async function abrirMapa(n, org, centro) {
  if (!confirmarDescartar()) return;
  $('cargando').hidden = false;
  try {
    const r = await fetch(`/api/mapa/${n}?origen=${org}`);
    const j = await r.json();
    if (!r.ok) throw new Error(j.error || r.statusText);
    cargarEnEditor(j.mapa, j.numero, j.origen, j.dat, j.dat_existe, centro || (M ? null : [50, 50]));
    if (!centro && st.camX === 0 && st.camY === 0) centrarEn(50, 50);
    const avisos = [];
    if (j.difiere_cliente) avisos.push('Este mapa es DISTINTO en el cliente y en el servidor (se abrió el del servidor). Si cambiás gráficos, el parche no se lo manda al cliente salvo que el mapa tenga los gráficos del cliente.');
    if (!j.existe_servidor) avisos.push('Este mapa no existe en Servidor/Maps.');
    if (INFO && INFO.num_maps && n > INFO.num_maps) avisos.push(`El servidor sólo carga hasta el mapa ${INFO.num_maps} (Map.dat).`);
    const a = $('aviso');
    a.textContent = avisos.join(' ');
    a.hidden = !avisos.length;
    $('destino').textContent = j.archivo;
  } catch (e) {
    aviso('No se pudo abrir el mapa ' + n + ': ' + e.message, true);
  } finally {
    $('cargando').hidden = true;
  }
}

function siguienteLibre() {
  const usados = new Set([...(INFO?.mapas || []), ...(INFO?.editados || [])]);
  let n = Math.max(0, ...usados) + 1;
  return n;
}

function nuevoMapa() {
  if (!confirmarDescartar()) return;
  const n = +prompt('Número del mapa nuevo:', siguienteLibre());
  if (!n || n < 1 || n > 32767) return;
  if (existeMapa(n) && !confirm(`El mapa ${n} ya existe. Si lo guardás, lo vas a reemplazar. ¿Seguir?`)) return;
  const piso = +prompt('Gráfico del piso para todo el mapa (0 = negro). Ej.: 1 es pasto.', st.grh || 1) || 0;
  const mapa = {
    tam: [100, 1, 100, 1],
    info: { nombre: 'Mapa nuevo', battle_mode: 0, backup_mode: 0, restringir: 'No', musica: '1', zona: 'CAMPO', terreno: 'BOSQUE', ambiente: '', luz_base: 0, letter_grh: 0, extra1: 0, extra2: 0, extra3: '' },
    l1: new Array(10000).fill(piso),
    bloqueos: [], capas: [[], [], []], triggers: [], particulas: [], luces: [], objetos: [], npcs: [], salidas: [],
  };
  $('numMapa').value = n;
  $('aviso').hidden = true;
  cargarEnEditor(mapa, n, 'nuevo', {}, false, [50, 50]);
  aviso(`Mapa ${n} creado. Todavía no está guardado.`);
}

function existeMapa(n) {
  return (INFO?.mapas || []).includes(n) || (INFO?.editados || []).includes(n);
}

function duplicar() {
  if (!M) return;
  const n = +prompt(`Duplicar el mapa ${numero} como el número:`, siguienteLibre());
  if (!n || n < 1 || n > 32767 || n === numero) return;
  if (existeMapa(n) && !confirm(`El mapa ${n} ya existe. Si guardás, lo vas a reemplazar. ¿Seguir?`)) return;
  numero = n;
  origen = 'nuevo';
  $('numMapa').value = n;
  marcarSucio(true);
  armarPropiedades();
  aviso(`Ahora estás editando una copia como mapa ${n}. Guardá para crearlo.`);
}

async function guardar() {
  if (!M) return;
  try {
    const r = await fetch(`/api/mapa/${numero}`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ mapa: M, dat: DAT, dat_existe: DAT_EXISTE }),
    });
    const j = await r.json();
    if (!r.ok) throw new Error(j.error || r.statusText);
    marcarSucio(false);
    if (!INFO.escribir_en_repo) origen = 'salida';
    actualizarTitulo();
    let txt = `Mapa ${numero} guardado (${j.bytes} bytes) en:\n` + j.archivos.join('\n');
    if (j.avisos.length) txt += '\n\n' + j.avisos.join('\n');
    aviso(txt);
    await cargarInfo();
  } catch (e) {
    aviso('No se guardó: ' + e.message, true);
  }
}

async function cargarInfo() {
  INFO = await (await fetch('/api/info')).json();
  const dl = $('listaMapas');
  dl.textContent = '';
  const ed = new Set(INFO.editados);
  for (const n of INFO.mapas) {
    const op = document.createElement('option');
    op.value = n;
    if (ed.has(n)) op.label = 'editado';
    dl.append(op);
  }
  for (const n of INFO.editados) {
    if (INFO.mapas.includes(n)) continue;
    const op = document.createElement('option');
    op.value = n;
    op.label = 'nuevo (editado)';
    dl.append(op);
  }
  $('btnGuardar').title = INFO.escribir_en_repo
    ? 'Guardar en Servidor/Maps y Cliente/Recursos (Ctrl+S)'
    : `Guardar en ${INFO.salida} (Ctrl+S)`;
}

// ---------------------------------------------------------------- inicio
async function iniciar() {
  $('cargando').hidden = false;
  $('cargando').textContent = 'Cargando gráficos y datos…';
  try {
    const [datos] = await Promise.all([fetch('/api/datos').then((r) => r.json()), cargarInfo()]);
    D = datos;
  } catch (e) {
    $('cargando').textContent = 'No se pudieron cargar los datos: ' + e.message;
    return;
  }
  for (const n of D.npcs) npcPorNum.set(n.n, n);
  for (const o of D.objs) objPorNum.set(o.n, o);
  for (const p of D.particulas) partPorNum.set(p.n, p);

  for (const b of document.querySelectorAll('#pestanas button')) {
    b.onclick = () => {
      st.tab = b.dataset.tab;
      for (const x of document.querySelectorAll('#pestanas button')) x.classList.toggle('activa', x === b);
      for (const s of document.querySelectorAll('section[data-panel]')) s.hidden = s.dataset.panel !== st.tab;
      $('pincelBox').style.visibility = usaPincel() ? 'visible' : 'hidden';
      $('modos').style.display = st.tab === 'propiedades' ? 'none' : '';
      pedirDibujo(true);
    };
  }
  for (const r of document.querySelectorAll('input[name=modo]')) r.onchange = () => { st.modo = r.value; pedirDibujo(); };
  for (const r of document.querySelectorAll('input[name=capa]')) r.onchange = () => { st.capa = +r.value; pedirDibujo(); };
  for (const c of document.querySelectorAll('[data-ver]')) c.onchange = () => { st.ver[c.dataset.ver] = c.checked; verAnimacion(); pedirDibujo(); };
  $('pincel').onchange = () => { st.pincel = +$('pincel').value; pedirDibujo(); };
  $('grhNum').oninput = () => { const g = +$('grhNum').value; if (g > 0) elegirGrh(g); };
  $('grhNum').onchange = () => { $('grhDesde').value = $('grhNum').value; armarGrilla(); };
  $('grhDesde').onchange = armarGrilla;
  $('grhSig').onclick = () => { $('grhDesde').value = +$('grhGrilla').dataset.ultimo || 1; armarGrilla(); };
  $('grhAnt').onclick = () => {
    let g = Math.max(1, +$('grhDesde').value || 1), n = 0;
    while (g > 1 && n < 40) { g--; if (D.graficos[g]) n++; }
    $('grhDesde').value = g;
    armarGrilla();
  };
  const ts = $('trigSel');
  TRIGGERS.forEach((t, i) => { const o = document.createElement('option'); o.value = i; o.textContent = `${i} ${t}`; ts.append(o); });
  const o20 = document.createElement('option');
  o20.value = 20;
  o20.textContent = '20+ Bajo techo de una casa';
  ts.append(o20);
  ts.onchange = () => elegirTrigger(+ts.value);
  $('trigNum').oninput = () => elegirTrigger(+$('trigNum').value, true);
  elegirTrigger(1);
  armarBuscador('npcBuscar', 'npcLista', D.npcs, (n) => elegirNpc(n), (n) => `${n.n} · ${n.nombre}${n.hostil ? ' (hostil)' : ''}`);
  armarBuscador('objBuscar', 'objLista', D.objs, (n) => elegirObj(n), (o) => `${o.n} · ${o.nombre}`);
  armarBuscador('partBuscar', 'partLista', D.particulas, (n) => elegirPart(n), (p) => `${p.n} · ${p.nombre}`);
  $('bloqBordes').onclick = () => {
    if (!M) return;
    empezarTrazo();
    for (let i = 1; i <= ANCHO; i++) for (const [x, y] of [[i, 1], [i, ANCHO], [1, i], [ANCHO, i]]) ponerEn('bloqueos', x, y, [x, y]);
    terminarTrazo();
    reindexar();
    pedirDibujo();
  };

  $('btnAbrir').onclick = () => abrirMapa(+$('numMapa').value, $('origen').value);
  $('numMapa').addEventListener('keydown', (e) => { if (e.key === 'Enter') abrirMapa(+$('numMapa').value, $('origen').value); });
  $('btnNuevo').onclick = nuevoMapa;
  $('btnDuplicar').onclick = duplicar;
  $('btnGuardar').onclick = guardar;
  $('btnDeshacer').onclick = deshacer;
  $('btnRehacer').onclick = rehacer;
  $('zoomMas').onclick = () => zoomEn(1);
  $('zoomMenos').onclick = () => zoomEn(-1);
  window.addEventListener('beforeunload', (e) => { if (sucio) { e.preventDefault(); e.returnValue = ''; } });

  elegirGrh(1);
  armarGrilla();
  actualizarBotones();
  $('cargando').hidden = true;
  $('cargando').textContent = 'Cargando…';
  const desdeUrl = +new URLSearchParams(location.search).get('mapa');
  const n = desdeUrl || 1;
  $('numMapa').value = n;
  await abrirMapa(n, 'auto');
}

iniciar();
