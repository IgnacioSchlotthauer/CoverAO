// Buscador, tablas que se ordenan y filtros de la wiki de LegionAO. Sin dependencias.
(() => {
  const RAIZ = document.currentScript.dataset.raiz;
  const plano = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();

  // ---------------------------------------------------------------- buscador
  const q = document.getElementById('q'), caja = document.getElementById('resultados');
  let datos, elegido = -1;
  const cargar = () => datos ||= fetch(RAIZ + 'buscar.json').then(r => r.json())
    .then(l => l.map(([n, s, u, i]) => ({ n, s, u, i, p: plano(n) })));

  function puntaje(d, palabras, todo) {
    if (!palabras.every(w => d.p.includes(w))) return 0;
    return (d.p === todo ? 100 : d.p.startsWith(todo) ? 60 : d.p.split(/[ (]/).some(w => w.startsWith(palabras[0])) ? 40 : 10)
      - d.p.length / 100;
  }
  async function buscar() {
    const todo = plano(q.value.trim());
    if (todo.length < 2) return cerrar();
    const palabras = todo.split(/\s+/);
    let l;
    try { l = await cargar(); } catch { datos = null; return mostrar([], 'No se pudo cargar el buscador. Probá de nuevo.'); }
    if (plano(q.value.trim()) !== todo) return;
    const r = l.map(d => [puntaje(d, palabras, todo), d]).filter(x => x[0]).sort((a, b) => b[0] - a[0]).slice(0, 12);
    mostrar(r.map(x => x[1]), 'No hay nada con ese nombre.');
  }
  function mostrar(l, vacio) {
    caja.replaceChildren(...(l.length ? l.map((d, i) => {
      const a = document.createElement('a');
      a.href = RAIZ + d.u; a.id = 'r' + i; a.setAttribute('role', 'option'); a.tabIndex = -1;
      if (d.i) { const im = new Image(); im.src = RAIZ + d.i; im.alt = ''; a.append(im); }
      const t = document.createElement('span'), s = document.createElement('small');
      t.textContent = d.n; s.textContent = d.s; a.append(t, s);
      return a;
    }) : [Object.assign(document.createElement('p'), { textContent: vacio })]));
    caja.hidden = false; elegir(l.length ? 0 : -1); q.setAttribute('aria-expanded', 'true');
  }
  function elegir(i) {
    const l = caja.querySelectorAll('a');
    elegido = l.length ? (i + l.length) % l.length : -1;
    l.forEach((a, k) => a.setAttribute('aria-selected', k === elegido));
    if (elegido >= 0) { l[elegido].scrollIntoView({ block: 'nearest' }); q.setAttribute('aria-activedescendant', 'r' + elegido); }
    else q.removeAttribute('aria-activedescendant');
  }
  function cerrar() { caja.hidden = true; elegido = -1; q.setAttribute('aria-expanded', 'false'); q.removeAttribute('aria-activedescendant'); }
  q.addEventListener('focus', () => { cargar().catch(() => { datos = null; }); if (q.value) buscar(); });
  q.addEventListener('input', buscar);
  q.addEventListener('keydown', e => {
    if (e.key === 'ArrowDown') { elegir(elegido + 1); e.preventDefault(); }
    else if (e.key === 'ArrowUp') { elegir(elegido - 1); e.preventDefault(); }
    else if (e.key === 'Escape') cerrar();
  });
  q.form.addEventListener('submit', e => { e.preventDefault(); caja.querySelectorAll('a')[Math.max(elegido, 0)]?.click(); });
  document.addEventListener('click', e => { if (!q.form.contains(e.target)) cerrar(); });

  // ---------------------------------------------------------------- tablas
  for (const t of document.querySelectorAll('table[data-ordenar]')) {
    const ths = [...t.tHead.rows[0].cells];
    ths.forEach((th, k) => {
      const b = document.createElement('button');
      b.type = 'button'; b.textContent = th.textContent; th.replaceChildren(b);
      b.addEventListener('click', () => {
        const baja = th.getAttribute('aria-sort') === 'ascending';
        ths.forEach(o => o.removeAttribute('aria-sort'));
        th.setAttribute('aria-sort', baja ? 'descending' : 'ascending');
        const v = tr => tr.cells[k].dataset.o ?? tr.cells[k].textContent, num = th.classList.contains('n');
        const filas = [...t.tBodies[0].rows].sort((a, c) => num ? v(a) - v(c) : v(a).localeCompare(v(c), 'es'));
        if (baja) filas.reverse();
        t.tBodies[0].append(...filas);
      });
    });
  }

  // ---------------------------------------------------------------- filtros
  // Cada campo del formulario se compara con el `data-` de la fila que tiene su nombre (ver `filtros` en sitio.py).
  const CLASE = (() => { try { return String((JSON.parse(localStorage.getItem('legion-avatar')) || {}).clase || ''); } catch { return ''; } })();
  for (const f of document.querySelectorAll('form[data-filtros]')) {
    const sigue = f.nextElementSibling, tabla = sigue.querySelector('table'), e = f.elements;
    const filas = [...tabla.tBodies[0].rows].map(tr => [tr, plano(tr.cells[0].textContent)]);
    const campos = [...e].filter(c => c.name), listas = campos.filter(c => c.tagName === 'SELECT');
    const salida = f.querySelector('output'), limpiar = f.querySelector('[type=reset]'), mio = f.querySelector('[data-mio]');
    const url = new URLSearchParams(location.search);
    for (const c of campos) if (url.has(c.name)) { c.value = url.get(c.name); if (c.tagName === 'SELECT' && c.selectedIndex < 0) c.value = ''; }
    const filtrar = () => {
      const texto = plano(e.texto.value.trim()), desde = +e.desde?.value || 0, hasta = +e.hasta?.value || 1e9;
      const usados = listas.filter(c => c.value).map(c => [c.name, c.value.split('|')]);
      let n = 0;
      for (const [tr, nombre] of filas) {
        const nivel = +tr.dataset.nivel || 0;
        const ve = nombre.includes(texto) && nivel >= desde && nivel <= hasta
          && usados.every(([k, v]) => { const hay = tr.dataset[k].split(' '); return v.some(x => hay.includes(x)); });
        tr.hidden = !ve; n += ve;
      }
      const algo = campos.some(c => c.value);
      salida.textContent = !algo ? '' : n ? `${n} de ${filas.length}` : 'No hay nada con esos filtros. Probá sacando alguno.';
      limpiar.hidden = !algo; sigue.hidden = !n;
      if (mio) mio.hidden = ![...e.clase.options].some(o => o.value === CLASE) || !CLASE || e.clase.value === CLASE;
      const q2 = new URLSearchParams(); for (const c of campos) if (c.value) q2.set(c.name, c.value);
      history.replaceState(null, '', (q2.size ? '?' + q2 : location.pathname) + location.hash);
    };
    if (mio && CLASE) {
      const o = [...e.clase.options].find(x => x.value === CLASE);
      if (o) { mio.textContent = `Lo de mi ${o.textContent}`; mio.addEventListener('click', () => { e.clase.value = CLASE; filtrar(); }); }
    }
    f.addEventListener('input', filtrar);
    f.addEventListener('reset', () => setTimeout(filtrar));
    f.addEventListener('submit', ev => ev.preventDefault());
    filtrar();
  }

  // ---------------------------------------------------------------- el personaje de la portada entra caminando
  const tierra = document.querySelector('.tierra');
  if (tierra) fetch(RAIZ + 'img/mundo/clases.json').then(r => r.json()).then(h => {
    let yo = {}; try { yo = JSON.parse(localStorage.getItem('legion-avatar')) || {}; } catch { /* sin permiso */ }
    const c = h[yo.clase] || h[3], el = document.createElement('i'), ESTE = 1, SUR = 2;
    Object.assign(el.style, { width: c.w + 'px', height: c.h + 'px', backgroundImage: `url(${RAIZ + c.i})` });
    const ver = (d, j) => { el.style.backgroundPosition = `${-(j % c.n[d]) * c.w}px ${-d * c.h}px`; };
    const fin = Math.max(24, document.querySelector('main').getBoundingClientRect().left + 40), t0 = performance.now();
    const paso = t => {
      const x = Math.min(fin, fin - 230 + (t - t0) * .15);
      el.style.transform = `translateX(${Math.round(x)}px)`;
      if (x < fin) { ver(ESTE, Math.floor(x / 9 + 99)); requestAnimationFrame(paso); } else ver(SUR, 0);
    };
    tierra.append(el);
    paso(matchMedia('(prefers-reduced-motion: reduce)').matches ? 1e9 : t0);
  }).catch(() => {});
})();
