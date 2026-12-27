// La portada: el personaje camina por los mapas del juego a medida que se baja la página.
// Los mapas los arma ../mundo.py; acá se dibujan casilla por casilla, en el mismo orden que el juego.
// La página funciona igual sin esto: las secciones son texto común.
(() => {
  const cv = document.getElementById('mundo'), dat = document.getElementById('mundo-datos');
  if (!cv || !dat) return;
  const M = JSON.parse(dat.textContent), RAIZ = M.raiz, T = 32, g = cv.getContext('2d', { alpha: false });
  const lt = document.getElementById('letras'), gl = lt.getContext('2d');
  const quieto = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const N = 0, E = 1, S = 2, O = 3, PASO = [[0, -1], [1, 0], [0, 1], [-1, 0]];
  const COLOR = { imperio: '#7fa8ff', republica: '#ffa53c', caos: '#ff5a4d', neutral: '#c9cdc8', blanco: '#fff' };
  const PX_POR_CASILLA = 19, VEL = 8.5;
  const suave = (a, b, k, dt) => a + (b - a) * (1 - Math.exp(-k * dt));
  const entre = (v, a, b) => Math.max(a, Math.min(b, v));
  const azar = l => l[Math.floor(Math.random() * l.length)];

  // ---------------------------------------------------------------- el que camina
  const yo = Object.assign({ clase: 3, nombre: '', bando: 'neutral' }, leer());
  function leer() { try { return JSON.parse(localStorage.getItem('legion-avatar')) || {}; } catch { return {}; } }
  function guardar() { try { localStorage.setItem('legion-avatar', JSON.stringify(yo)); } catch { /* sin permiso: queda para esta visita */ } }

  // ---------------------------------------------------------------- imágenes y zonas
  const hojas = {};
  function hoja(n) {
    if (!hojas[n]) { const im = new Image(); im.src = RAIZ + M.hojas[n].i; hojas[n] = { ...M.hojas[n], im }; }
    return hojas[n];
  }
  let suma = 0;
  const zonas = M.zonas.map(z => { const r = { ...z, s0: suma }; suma += z.largo; r.s1 = suma; return r; });
  const FIN = suma - 1.001;
  function cargar(z) {
    z.carga ||= Promise.all([
      fetch(RAIZ + `img/mundo/${z.id}.json`).then(r => { if (!r.ok) throw Error(r.status); return r.json(); }),
      new Promise((si, no) => { const im = new Image(); im.onload = () => si(im); im.onerror = no; im.src = RAIZ + `img/mundo/${z.id}.webp`; }),
    ]).then(([d, im]) => {
      const filas = capa => { const f = []; for (const c of d[capa]) (f[c[1]] ||= []).push(c); return f; };
      d.f2 = filas('c2'); d.f3 = filas('c3'); d.f4 = filas('c4'); d.im = im; d.bloq = new Set(d.bloq);
      for (const a of d.gente) Object.assign(a, { cx: a.x, cy: a.y, px: a.x, py: a.y, s: 0, hp: a.presa, prox: 1 + Math.random() * 4, alfa: 1 });
      z.d = d;
    }).catch(() => { z.carga = null; });
    return z.carga;
  }
  const zonaEn = s => zonas.find(z => s < z.s1) || zonas.at(-1);

  // ---------------------------------------------------------------- paradas: qué casilla va con qué altura de la página
  const secciones = [...document.querySelectorAll('[data-parada]')];
  const paradas = [];
  for (const z of zonas) for (const [id, i] of z.paradas) paradas.push({ id, s: z.s0 + i, el: secciones.find(e => e.dataset.parada === id) });
  let ancho, alto, k = 2, angosta, anclas = [];
  function medir() {
    const dpr = window.devicePixelRatio || 1;
    ancho = document.documentElement.clientWidth; alto = innerHeight; angosta = ancho < 900;
    k = Math.max(1, Math.round(Math.max(1.25, Math.min(ancho / 860, alto / 430) + .2) * dpr) / dpr);
    if (!angosta) k = Math.max(1, Math.round(k));
    cv.width = Math.ceil(ancho / k); cv.height = Math.ceil(alto / k);
    cv.style.width = cv.width * k + 'px'; cv.style.height = cv.height * k + 'px';
    lt.width = Math.round(ancho * dpr); lt.height = Math.round(alto * dpr); lt.style.width = ancho + 'px'; lt.style.height = alto + 'px';
    gl.setTransform(dpr, 0, 0, dpr, 0, 0);
    paradas.forEach((p, i) => { if (i) p.el.style.marginTop = Math.round(alto * .55 + (p.s - paradas[i - 1].s) * PX_POR_CASILLA) + 'px'; });
    anclas = paradas.map((p, i) => {
      const r = p.el.getBoundingClientRect(), y = r.top + scrollY, c = y + r.height / 2 - alto / 2;
      // En el celular el panel ocupa todo el ancho: se para cuando el panel todavía deja ver al personaje.
      if (angosta) return { ...p, a: i ? y - alto * .5 : -1, b: Math.max(y - alto * .3, y + r.height - alto * .6), c: y - alto * .42 };
      return { ...p, a: i ? Math.min(c - 60, y - alto * .3) : -1, b: Math.max(c + 60, y + r.height - alto * .72), c };
    });
  }
  function lugar(y) {
    let i = anclas.findIndex(p => y <= p.b);
    if (i < 0) i = anclas.length - 1;
    const p = anclas[i], q = anclas[i - 1];
    return y >= p.a || !q ? [p.s, p] : [q.s + (p.s - q.s) * (y - q.b) / (p.a - q.b), null];
  }
  function irA(id) {
    const p = anclas.find(q => q.id === id);
    if (p) scrollTo({ top: Math.max(0, !angosta && p.el.offsetHeight > alto * .8 ? p.el.getBoundingClientRect().top + scrollY - 76 : p.c), behavior: 'auto' });
    return !!p;
  }

  // ---------------------------------------------------------------- estado
  let s = 0, dir = S, andado = 0, parado = 1, fondo = 0, cam = .5, camY = .56, ahora = 0, zona = null, salto = null, muerto = 0, titulo = { t: '', v: 0 }, luz = 0;
  const textos = [], brasas = [], teclas = new Set();
  let mouse = null;

  // ---------------------------------------------------------------- la consola del juego
  const consola = document.getElementById('consola');
  function decir(t, c = '') {
    const p = document.createElement('p'); p.textContent = t; if (c) p.className = c;
    consola.append(p); setTimeout(() => p.classList.add('viejo'), 9000);
    while (consola.children.length > 4) consola.firstChild.remove();
  }

  // ---------------------------------------------------------------- dibujo
  const cuadro = (z, i) => { const l = z.tabla[i - 1]; return z.rect[l.length > 1 && !quieto ? l[Math.floor(ahora / .11) % l.length] : l[0]]; };
  function poner(z, i, x, y, ox, oy) {
    const [sx, sy, w, h] = cuadro(z, i);
    const px = x * T - ox - (w === T ? 0 : (w >> 1) - T / 2), py = y * T - oy - (h === T ? 0 : h - T);
    if (px < cv.width && py < cv.height && px + w > 0 && py + h > 0) g.drawImage(z.im, sx, sy, w, h, px, py, w, h);
  }
  function figura(h, d, j, px, py) {
    if (!h.im.complete || !h.im.naturalWidth) return;
    g.drawImage(h.im, (j % h.n[d]) * h.w, d * h.h, h.w, h.h, Math.round(px) - h.x, Math.round(py) - h.y, h.w, h.h);
  }
  function letra(t, x, y, c, tam = 13, alfa = 1, ancla = 'center') {
    gl.globalAlpha = alfa; gl.font = `700 ${tam}px Alegreya, sans-serif`; gl.textAlign = ancla; gl.lineJoin = 'round';
    gl.lineWidth = 3.5; gl.strokeStyle = '#000'; gl.strokeText(t, x, y); gl.fillStyle = c; gl.fillText(t, x, y); gl.globalAlpha = 1;
  }
  const punto = (z, i) => {
    const l = z.camino, a = l[entre(Math.floor(i), 0, l.length - 1)], b = l[entre(Math.floor(i) + 1, 0, l.length - 1)], f = i - Math.floor(i);
    return [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a, b];
  };

  function pintar() {
    g.fillStyle = '#000'; g.fillRect(0, 0, cv.width, cv.height); gl.clearRect(0, 0, ancho, alto);
    const z = zona && zona.d;
    if (!z) return;
    const [x, y] = punto(z, s - zona.s0);
    const ox = Math.round(x * T + T / 2 - cv.width * cam), oy = Math.round(y * T + T / 2 - cv.height * camY);
    z.ox = ox; z.oy = oy;
    const x0 = Math.floor(ox / T), x1 = Math.ceil((ox + cv.width) / T), y0 = Math.floor(oy / T), y1 = Math.ceil((oy + cv.height) / T);
    const xf = z.x + z.an - 1, yf = z.y + z.piso.length / z.an - 1;
    for (let j = Math.max(y0, z.y); j <= Math.min(y1, yf); j++)
      for (let i = Math.max(x0, z.x); i <= Math.min(x1, xf); i++) {
        const n = z.piso[(j - z.y) * z.an + i - z.x];
        if (n) { const [sx, sy, w, h] = cuadro(z, n); g.drawImage(z.im, sx, sy, w, h, i * T - ox, j * T - oy, w, h); }
      }
    for (let j = y0; j <= y1 + 8; j++) for (const c of z.f2[j] || []) if (c[0] > x0 - 9 && c[0] < x1 + 9) poner(z, c[2], c[0], c[1], ox, oy);
    // Lo que está parado en el piso, de atrás para adelante.
    const gente = {};
    for (const a of z.gente) if (a.alfa > 0) (gente[Math.round(a.cy)] ||= []).push(a);
    const mia = Math.round(y);
    for (let j = y0 - 1; j <= y1 + 9; j++) {
      for (const c of z.f3[j] || []) if (c[0] > x0 - 9 && c[0] < x1 + 9) poner(z, c[2], c[0], c[1], ox, oy);
      for (const a of gente[j] || []) {
        const h = hoja(a.h); g.globalAlpha = a.alfa;
        figura(h, a.d, a.anda ? Math.floor(ahora * 9) : 0, a.cx * T - ox, a.cy * T - oy); g.globalAlpha = 1;
      }
      if (j === mia) {
        const enMar = s - zona.s0 >= z.barca - .5, h = hoja(muerto > 0 ? 'fantasma' : enMar ? 'barca' : `clase-${yo.clase}`);
        if (muerto > 0) g.globalAlpha = .75;
        figura(h, dir, parado > .12 && !enMar ? 0 : Math.floor(andado * 3.4), x * T - ox, y * T - oy); g.globalAlpha = 1;
      }
    }
    for (let j = y0; j <= y1 + 9; j++) for (const c of z.f4[j] || []) if (c[0] > x0 - 9 && c[0] < x1 + 9) poner(z, c[2], c[0], c[1], ox, oy);
    // Luz de antorcha en los dungeons y brasas sobre la lava.
    if (luz > .01) {
      const cx = x * T - ox + 16, cy = y * T - oy, r = g.createRadialGradient(cx, cy, 60, cx, cy, Math.max(cv.width, cv.height) * .62);
      r.addColorStop(0, 'rgba(0,0,0,0)'); r.addColorStop(1, `rgba(0,0,0,${luz})`); g.fillStyle = r; g.fillRect(0, 0, cv.width, cv.height);
    }
    if (z.brasas && !quieto) {
      while (brasas.length < 46) brasas.push({ x: Math.random() * cv.width, y: Math.random() * cv.height, v: 9 + Math.random() * 22, f: Math.random() * 7 });
      for (const b of brasas) {
        b.y -= b.v / 60; if (b.y < 0) { b.y = cv.height; b.x = Math.random() * cv.width; }
        g.fillStyle = `rgba(255,${120 + (b.f * 17 | 0)},40,${.35 + .35 * Math.sin(ahora * 3 + b.f)})`; g.fillRect((b.x + Math.sin(ahora + b.f) * 6) | 0, b.y | 0, b.f > 5 ? 2 : 1, b.f > 5 ? 2 : 1);
      }
    }
    // Nombres, como en el juego: abajo y con el color del bando.
    const aca = (cx, cy) => [(cx * T - ox + T / 2) * k, (cy * T - oy + T) * k];
    for (const a of z.gente) {
      if (a.alfa < .5 || a.cx < x0 - 1 || a.cx > x1 || a.cy < y0 - 1 || a.cy > y1) continue;
      const [px, py] = aca(a.cx, a.cy), enc = mouse && a === sobre(z);
      if (a.clase || a.presa || a.jefe || a.c !== 'neutral' || enc) letra(a.t, px, py + 13, enc ? '#fff' : COLOR[a.c] || '#fff', 13);
      if (a.presa && a.hp < a.presa) { gl.fillStyle = '#000'; gl.fillRect(px - 21, py + 18, 42, 6); gl.fillStyle = '#c22'; gl.fillRect(px - 20, py + 19, 40 * Math.max(0, a.hp) / a.presa, 4); }
      if (a.dice > 0) hablar(a.frase, px, py - (hoja(a.h).h + 6) * k, a.dice);
    }
    const [mx, my] = aca(x, y);
    letra(yo.nombre || 'Vos', mx, my + 13, COLOR[yo.bando], 14);
    for (const t of textos) { const [px, py] = aca(t.x, t.y); letra(t.t, px, py - 60 - t.v * 46, t.c, t.g || 17, entre((1.5 - t.v) * 2.4, 0, 1)); }
    if (titulo.v > 0 && !angosta) { gl.save(); gl.shadowColor = '#000'; gl.shadowBlur = 14; gl.globalAlpha = entre(titulo.v, 0, 1) * (1 - fondo); gl.font = `400 34px Almendra, serif`; gl.textAlign = 'center'; gl.fillStyle = '#f2c65e'; gl.fillText(titulo.t, ancho / 2, 116); gl.restore(); }
    if (fondo > 0) { g.fillStyle = `rgba(0,0,0,${fondo})`; g.fillRect(0, 0, cv.width, cv.height); lt.style.opacity = 1 - fondo; } else lt.style.opacity = 1;
  }
  function hablar(t, x, y, resta) {
    const l = []; let r = '';
    for (const w of t.split(' ')) if ((r + w).length > 30) { l.push(r.trim()); r = w + ' '; } else r += w + ' ';
    l.push(r.trim());
    l.slice(0, 5).forEach((f, i, m) => letra(f, x, y - (m.length - 1 - i) * 17, '#fff', 14, entre(resta * 2, 0, 1)));
  }

  // ---------------------------------------------------------------- la gente del mapa
  function vivir(z, dt) {
    const [x, y] = punto(z, s - zona.s0);
    for (const a of z.gente) {
      if (a.dice > 0) a.dice -= dt;
      if (a.hp <= 0) { a.alfa = Math.max(0, a.alfa - dt * 2.5); a.vuelve -= dt; if (a.vuelve < 0) { a.hp = a.presa; a.alfa = 1; a.cx = a.px = a.x; a.cy = a.py = a.y; } continue; }
      if (a.px !== a.cx || a.py !== a.cy) {
        const v = 3.2 * dt, dx = a.px - a.cx, dy = a.py - a.cy;
        a.cx = Math.abs(dx) <= v ? a.px : a.cx + Math.sign(dx) * v; a.cy = Math.abs(dy) <= v ? a.py : a.cy + Math.sign(dy) * v;
        a.anda = a.px !== a.cx || a.py !== a.cy;
      } else if (a.v && !quieto && (a.prox -= dt) < 0) {
        a.prox = 1 + Math.random() * 3.5;
        const d = Math.floor(Math.random() * 4), nx = a.px + PASO[d][0], ny = a.py + PASO[d][1];
        a.d = d;
        if (Math.abs(nx - a.x) < 3 && Math.abs(ny - a.y) < 3 && !z.bloq.has((ny - z.y) * z.an + nx - z.x) && !(Math.round(x) === nx && Math.round(y) === ny) && !z.gente.some(o => o !== a && o.px === nx && o.py === ny)) { a.px = nx; a.py = ny; }
      }
    }
  }
  function sobre(z) {
    if (!mouse || !z || z.ox === undefined) return null;
    const mx = mouse[0] / k + z.ox, my = mouse[1] / k + z.oy;
    return z.gente.filter(a => {
      if (a.alfa < .5) return false;
      const h = hoja(a.h), px = a.cx * T - h.x, py = a.cy * T - h.y;
      return mx > px + h.w * .15 && mx < px + h.w * .85 && my > py && my < py + h.h;
    }).sort((a, b) => b.cy - a.cy)[0] || null;
  }
  const flotar = (x, y, t, c, g) => textos.push({ x, y, t, c, g, v: 0 });
  function mirarA(a) {
    const [x, y] = punto(zona.d, s - zona.s0), dx = a.cx - x, dy = a.cy - y;
    dir = Math.abs(dx) > Math.abs(dy) ? (dx > 0 ? E : O) : dy > 0 ? S : N; parado = .2;
  }
  let ultimo = 0;
  function pegar(a) {
    if (muerto > 0) return decir('¡Estás muerto! Esperá un momento.', 'info');
    if (ahora - ultimo < .45) return;
    ultimo = ahora; mirarA(a);
    const [x, y] = punto(zona.d, s - zona.s0);
    if (a.jefe) {
      flotar(a.cx, a.cy - 1.4, String(3 + Math.floor(Math.random() * 9)), '#ff5a4d');
      decir(`Le pegaste a ${a.t} por casi nada.`, 'pelea');
      setTimeout(() => {
        flotar(x, y, String(a.jefe), '#ff5a4d', 24); decir(`¡¡${a.t} te ha pegado en la cabeza por ${a.jefe}!!`, 'pelea'); decir('¡Has muerto! A los jefes se los pelea en grupo.', 'info'); muerto = 6;
      }, 550);
      return;
    }
    const d = Math.random() < .14 ? 0 : 11 + Math.floor(Math.random() * 13);
    if (!d) { flotar(a.cx, a.cy, '¡Falla!', '#ff5a4d'); return decir('¡¡Has fallado el golpe!!', 'pelea'); }
    a.hp -= d; flotar(a.cx, a.cy, String(d), '#ff5a4d', 20); decir(`¡¡Le has pegado a la criatura por ${d}!!`, 'pelea');
    if (a.hp <= 0) {
      a.vuelve = 7; flotar(a.cx, a.cy - .9, `+${a.exp} exp`, '#7fd6ff'); decir(`¡Mataste a ${a.t}! Ganaste ${a.exp} puntos de experiencia.`, 'exp');
      document.querySelectorAll('[data-logro]').forEach(e => { e.hidden = false; });
    }
  }
  function tocar(a) {
    if (a.clase) elegir({ clase: a.clase });
    else if (a.presa || a.jefe) pegar(a);
    else if (a.q) { a.frase = a.q; a.dice = 5; mirarA(a); }
  }

  // ---------------------------------------------------------------- elegir personaje, nombre y bando
  function elegir(c) {
    Object.assign(yo, c); guardar(); hoja(`clase-${yo.clase}`);
    document.querySelectorAll('input[name=clase]').forEach(i => { i.checked = +i.value === +yo.clase; });
    document.querySelectorAll('input[name=bando]').forEach(i => { i.checked = i.value === yo.bando; });
    document.querySelectorAll('[data-clase]').forEach(e => { e.hidden = +e.dataset.clase !== +yo.clase; });
    document.dispatchEvent(new CustomEvent('avatar', { detail: yo }));
  }
  document.addEventListener('change', e => {
    if (e.target.name === 'clase') { elegir({ clase: +e.target.value }); decir(`Ahora sos ${e.target.dataset.n}.`, 'info'); }
    if (e.target.name === 'bando') { elegir({ bando: e.target.value }); decir(e.target.dataset.d, e.target.value); }
  });
  const nom = document.getElementById('tu-nombre');
  if (nom) { nom.value = yo.nombre; nom.addEventListener('input', () => { yo.nombre = nom.value.trim().slice(0, 15); guardar(); }); nom.form?.addEventListener('submit', e => { e.preventDefault(); nom.blur(); }); }
  elegir({});
  document.querySelector('[data-pegar]')?.addEventListener('click', () => {
    const z = zona?.d; if (!z) return;
    const [x, y] = punto(z, s - zona.s0), a = z.gente.filter(b => b.presa && b.hp > 0).sort((p, q) => Math.hypot(p.cx - x, p.cy - y) - Math.hypot(q.cx - x, q.cy - y))[0];
    if (a) pegar(a); else decir('Ya no queda ninguna. Enseguida vuelven.', 'info');
  });

  // ---------------------------------------------------------------- música: apagada hasta que la piden
  const son = document.getElementById('sonido'); let pista = null, suena = false;
  function musica() {
    const q = suena && zona ? M.musica[zona.id] : null;
    if (pista && pista.q !== q) { const p = pista; pista = null; const b = setInterval(() => { p.volume = Math.max(0, p.volume - .03); if (!p.volume) { p.pause(); clearInterval(b); } }, 60); }
    if (q && !pista) { pista = new Audio(RAIZ + q); pista.q = q; pista.loop = true; pista.volume = .22; pista.play().catch(() => { suena = false; marcar(); }); }
  }
  function marcar() { son.setAttribute('aria-pressed', suena); }
  son?.addEventListener('click', () => { suena = !suena; marcar(); musica(); });
  document.addEventListener('visibilitychange', () => { if (pista) document.hidden ? pista.pause() : pista.play().catch(() => {}); });

  // ---------------------------------------------------------------- controles
  const escribe = e => e.target.closest?.('input:not([type=radio]), textarea, select, [contenteditable]');
  const AND = { ArrowDown: 1, KeyS: 1, ArrowUp: -1, KeyW: -1 };
  addEventListener('keydown', e => {
    if (escribe(e) || e.ctrlKey || e.metaKey || e.altKey || !AND[e.code] || e.target.type === 'radio') return;
    teclas.add(e.code); e.preventDefault();
  });
  addEventListener('keyup', e => teclas.delete(e.code)); addEventListener('blur', () => teclas.clear());
  cv.addEventListener('pointermove', e => { mouse = e.pointerType === 'mouse' ? [e.clientX, e.clientY] : null; cv.classList.toggle('toca', !!sobre(zona?.d)); });
  cv.addEventListener('pointerleave', () => { mouse = null; });
  cv.addEventListener('click', e => { mouse = [e.clientX, e.clientY]; const a = sobre(zona?.d); if (a) tocar(a); });
  document.addEventListener('click', e => {
    const a = e.target.closest('a[href*="#"]');
    if (a && a.pathname === location.pathname && irA(a.hash.slice(1))) { e.preventDefault(); history.replaceState(null, '', a.hash); }
  });
  addEventListener('resize', () => { const [, p] = lugar(scrollY), id = p?.id; medir(); if (id && angosta === ancho < 900) lugar(scrollY); });

  const marcas = [...document.querySelectorAll('.recorrido a')];
  function marcarParada(id) { marcas.forEach(a => a.hash === '#' + id ? a.setAttribute('aria-current', 'step') : a.removeAttribute('aria-current')); }

  // ---------------------------------------------------------------- cada cuadro
  let antes = 0, en = null, saludo = 0;
  function paso(t) {
    const dt = Math.min(.05, (t - antes) / 1000 || .016); antes = t; ahora += dt;
    let v = 0; for (const c of teclas) v += AND[c];
    if (v) scrollBy({ top: v * dt * PX_POR_CASILLA * VEL * 5, behavior: 'instant' });
    let [meta, p] = lugar(scrollY); meta = entre(meta, 0, FIN);
    if (p !== en) { en = p; document.body.dataset.en = p ? p.id : ''; if (p) marcarParada(p.id); }
    // Lejos (un enlace del menú): se funde a negro y aparece cerca, como en un portal.
    if (!salto && (Math.abs(meta - s) > 75 || quieto && Math.abs(meta - s) > 3)) salto = { f: 0 };
    if (salto) {
      salto.f += dt * (quieto ? 9 : 4.5);
      if (salto.f >= 1 && !salto.ya) { salto.ya = 1; const z = zonaEn(meta); s = quieto ? meta : entre(meta - Math.sign(meta - s) * 7, z.s0, Math.min(z.s1 - .01, FIN)); }
      if (salto.f >= 2) salto = null;
    } else {
      const falta = meta - s, vel = Math.max(VEL, Math.abs(falta) * 2.1), m = Math.sign(falta) * Math.min(Math.abs(falta), vel * dt);
      if (Math.abs(falta) > .004) {
        s += m; andado += Math.abs(m); parado = 0;
        const z = zonaEn(s); if (z.d) { const [, , a, b] = punto(z.d, s - z.s0); if (a !== b) { dir = PASO.findIndex(q => q[0] === b[0] - a[0] && q[1] === b[1] - a[1]); if (m < 0) dir = (dir + 2) % 4; } }
      } else { parado += dt; if (parado > .45 && parado - dt <= .45 && p && s - zona.s0 < (zona.d?.barca ?? 1e9) - 1) dir = S; }
    }
    const z = zonaEn(s);
    if (z !== zona) {
      const primera = !zona; zona = z; cargar(z);
      const i = zonas.indexOf(z); if (zonas[i + 1]) (window.requestIdleCallback || setTimeout)(() => cargar(zonas[i + 1]));
      if (!primera) { titulo = { t: z.nombre, v: 3.2 }; decir(M.entrar[z.id] || `Entraste a ${z.nombre}.`, 'info'); musica(); }
    }
    const borde = Math.min(s - z.s0 + (z === zonas[0] ? 9 : 0), z.s1 - s + (z === zonas.at(-1) ? 9 : 0));
    fondo = Math.max(1 - entre(borde / 1.3, 0, 1), salto ? 1 - Math.abs(1 - salto.f) : 0, z.d ? 0 : 1);
    if (titulo.v > 0) titulo.v -= dt;
    if (muerto > 0 && (muerto -= dt) <= 0) { flotar(...punto(z.d, s - z.s0).slice(0, 2), '¡Has sido resucitado!', '#fff'); decir('¡Has sido resucitado!', 'exp'); }
    luz = suave(luz, z.d?.oscura || 0, 3, dt);
    const lado = p?.el.dataset.lado;
    if (lado) consola.dataset.lado = lado;
    consola.classList.toggle('fin', scrollY + alto > document.documentElement.scrollHeight - 130);
    cam = suave(cam, angosta || !lado ? .5 : lado === 'izq' ? .74 : .26, quieto ? 99 : 2.6, dt);
    camY = suave(camY, p?.el.dataset.alto ? (angosta ? .36 : +p.el.dataset.alto) : angosta && p ? .27 : .56, quieto ? 99 : 2.6, dt);
    if (z.d) vivir(z.d, dt);
    for (let i = textos.length - 1; i >= 0; i--) if ((textos[i].v += dt) > 1.5) textos.splice(i, 1);
    // Los guardias y mercaderes saludan al pasar.
    if (z.d && ahora - saludo > 7) {
      const [x, y] = punto(z.d, s - z.s0), a = z.d.gente.find(b => b.q && !b.jefe && !b.presa && b.q.length < 110 && !b.saludo && Math.abs(b.cx - x) < 6 && Math.abs(b.cy - y) < 4);
      if (a) { a.saludo = 1; a.frase = a.q; a.dice = 4.5; saludo = ahora; }
    }
    pintar();
    requestAnimationFrame(paso);
  }
  medir();
  document.fonts?.ready.then(medir); addEventListener('load', medir);
  if (location.hash) irA(location.hash.slice(1));
  s = entre(lugar(scrollY)[0], 0, FIN); zona = null;
  document.body.classList.add('viva');
  cargar(zonaEn(s)).then(() => { decir(matchMedia('(pointer: coarse)').matches ? '¡Bienvenido a Legion AO! Deslizá para caminar.' : M.entrar.hola, 'exp'); requestAnimationFrame(paso); });
})();
