// Draws the fifty wires and lets one knot be dragged through 61 layouts routed beforehand.
// At rest the wires are exactly the ones the checker passed. The easing between them is not checked.
(() => {
  const { width: W, height: H, left, right, others, knot, frames } = window.FRAMES;
  const START = 36, EASE = 170, STOPS = 150;
  const NS = 'http://www.w3.org/2000/svg';
  const box = document.querySelector('.wires');
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  const tall = matchMedia('(max-width: 700px), (max-aspect-ratio: 1/1)');
  const el = (name, at, into) => {
    const e = document.createElementNS(NS, name);
    for (const k in at) e.setAttribute(k, at[k]);
    into?.append(e);
    return e;
  };

  // Wires are stored as steps in tenths of a micrometre.
  const points = (text) => {
    const n = text.split(' ').map(Number), out = [];
    for (let i = 0, x = 0, y = 0; i < n.length; i += 2) out.push([(x += n[i]) / 10, (y += n[i + 1]) / 10]);
    return out;
  };
  const line = (w) => 'M' + w.map((p) => p[0].toFixed(2) + ' ' + p[1].toFixed(2)).join('L');
  // The same number of evenly spaced points on every wire, only for easing between frames.
  const even = (w) => {
    const far = [0];
    for (let i = 1; i < w.length; i++) far.push(far[i - 1] + Math.hypot(w[i][0] - w[i - 1][0], w[i][1] - w[i - 1][1]));
    const out = [], all = far.at(-1);
    for (let s = 0, i = 1; s <= STOPS; s++) {
      const d = (all * s) / STOPS;
      while (i < w.length - 1 && far[i] < d) i++;
      const t = (d - far[i - 1]) / (far[i] - far[i - 1] || 1);
      out.push([w[i - 1][0] + (w[i][0] - w[i - 1][0]) * t, w[i - 1][1] + (w[i][1] - w[i - 1][1]) * t]);
    }
    return out;
  };
  const cache = [];
  const frame = (i) => (cache[i] ??= (() => {
    const wires = frames[i].wires.split('|').map(points);
    return { at: [frames[i].x, frames[i].y], path: wires.map(line).join(''), wires: wires.map(even) };
  })());

  const svg = el('svg', { role: 'group', 'aria-label': 'Fifty copper wires running between two chips, around nine round obstacles' }, null);
  const turned = el('g', {}, svg);
  const pinLength = +(box.dataset.pin ?? 7), pad = 9, chips = [];
  for (const [pins, x, way] of [[left, 0, -1], [right, W, 1]]) {
    const top = pins[0] - pad, tallness = pins.at(-1) - pins[0] + 2 * pad;
    const from = x + way * pinLength;
    chips.push([el('rect', { class: 'chip', y: top, height: tallness }, turned), from, way]);
    for (const y of pins) el('rect', { class: 'pin', x: way < 0 ? from : x, y: y - 1, width: pinLength, height: 2 }, turned);
  }
  const wires = el('path', { class: 'wire' }, turned);
  for (const o of others) el('circle', { class: 'stone', cx: o.x, cy: o.y, r: o.r }, turned);
  const g = el('g', { class: 'knot', tabindex: 0, role: 'slider', 'aria-label': 'Ringed knot', 'aria-valuemin': 1, 'aria-valuemax': frames.length }, turned);
  const R = knot.r;
  el('circle', { class: 'hit', r: R + 6 }, g);
  const halo = el('circle', { class: 'halo' }, g);
  el('circle', { class: 'body', r: R }, g);
  // Growth rings, a little off centre like a real knot.
  [[.84, 0, 0], [.67, .5, .3], [.5, 1.2, .5], [.34, 1.9, .9], [.19, 2.5, 1.2], [.07, 2.8, 1.4]].forEach(([r, x, y]) => el('circle', { class: 'ring', r: R * r, cx: x, cy: y }, g));
  box.append(svg);

  const say = (i) => {
    const third = Math.min(2, Math.floor((3 * i) / frames.length));
    g.setAttribute('aria-valuetext', `${(tall.matches ? ['Left', 'Middle', 'Right'] : ['Top', 'Middle', 'Bottom'])[third]}, place ${i + 1} of ${frames.length}`);
  };
  let now = START, shown = frame(START), ease = 0;
  const put = (f, path) => { wires.setAttribute('d', path ?? f.path); g.setAttribute('transform', `translate(${f.at[0]} ${f.at[1]})`); };
  const rest = () => { shown = frame(now); put(shown); };
  function go(i) {
    i = Math.max(0, Math.min(frames.length - 1, i));
    if (i === now) return;
    now = i;
    g.setAttribute('aria-valuenow', i + 1);
    say(i);
    cancelAnimationFrame(ease);
    if (calm.matches) return rest();
    const from = shown, to = frame(i), began = performance.now();
    const mix = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    const step = (time) => {
      const u = Math.max(0, Math.min(1, (time - began) / EASE)), t = 1 - (1 - u) ** 3;
      if (u === 1) return rest();
      shown = { at: mix(from.at, to.at, t), wires: to.wires.map((w, k) => w.map((p, s) => mix(from.wires[k][s], p, t))) };
      put(shown, shown.wires.map(line).join(''));
      ease = requestAnimationFrame(step);
    };
    ease = requestAnimationFrame(step);
  }

  // On a phone the drawing is turned, so the wires run from top to bottom.
  const view = () => {
    const margins = (box.dataset.margin ?? '0 0').split(' ').map(Number);
    const m = margins[tall.matches ? 1 : 0] + pinLength, [a, b] = [0, H];
    // Chip depth at the two ends: "wide screen, first end on a phone, second end on a phone".
    const depth = (box.dataset.chip ?? '0 0 0').split(' ').map(Number);
    chips.forEach(([chip, from, way], i) => {
      const deep = depth[tall.matches ? 1 + i : 0];
      chip.setAttribute('width', deep);
      chip.setAttribute('x', way < 0 ? from - deep : from);
      // On a phone the first chip may run off the side of the screen.
      const end = i ? right : left;
      chip.setAttribute('height', end.at(-1) - end[0] + 2 * pad + (tall.matches && !i ? +(box.dataset.off ?? 0) : 0));
    });
    svg.setAttribute('viewBox', tall.matches ? `${a} ${-m} ${b - a} ${W + 2 * m}` : `${-m} ${a} ${W + 2 * m} ${b - a}`);
    tall.matches ? turned.setAttribute('transform', 'matrix(0 1 1 0 0 0)') : turned.removeAttribute('transform');
    g.setAttribute('aria-orientation', tall.matches ? 'horizontal' : 'vertical');
  };
  // The ring that shows hover, focus and grab stays the same distance from the knot on screen.
  const fit = () => halo.setAttribute('r', R + 4.5 / Math.hypot(turned.getScreenCTM().a, turned.getScreenCTM().b));
  tall.addEventListener('change', view);
  new ResizeObserver(fit).observe(box);

  const under = (e) => { const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(turned.getScreenCTM().inverse()); return [p.x, p.y]; };
  const nearest = (x, y) => {
    let best = 0, near = Infinity;
    frames.forEach((f, i) => { const d = (f.x - x) ** 2 + (f.y - y) ** 2; if (d < near) [near, best] = [d, i]; });
    return best;
  };
  let grip = null, touched = false;
  g.addEventListener('pointerdown', (e) => {
    if (e.button) return;
    touched = true;
    const p = under(e);
    grip = [p[0] - shown.at[0], p[1] - shown.at[1]];
    g.setPointerCapture(e.pointerId);
    g.classList.add('held');
  });
  g.addEventListener('pointermove', (e) => {
    if (!grip) return;
    const p = under(e), x = p[0] - grip[0], y = p[1] - grip[1];
    go(nearest(x, y));
  });
  // Dragging is never the only way: a click beside the knot brings it there.
  box.addEventListener('click', (e) => { if (!g.contains(e.target)) { touched = true; go(nearest(...under(e))); } });
  g.addEventListener('touchstart', (e) => e.preventDefault(), { passive: false });
  g.addEventListener('focus', () => { touched = true; });
  for (const end of ['pointerup', 'pointercancel']) g.addEventListener(end, () => { grip = null; g.classList.remove('held'); });
  g.addEventListener('keydown', (e) => {
    if (e.altKey || e.ctrlKey || e.metaKey) return;
    const to = { ArrowDown: now + 1, ArrowRight: now + 1, ArrowUp: now - 1, ArrowLeft: now - 1, PageDown: now + 10, PageUp: now - 10, Home: 0, End: frames.length - 1 }[e.key];
    if (to === undefined) return;
    touched = true;
    e.preventDefault();
    go(to);
  });

  view();
  rest();
  g.setAttribute('aria-valuenow', now + 1);
  say(now);

  // Once, the knot slides a little and comes back, to show that it can move.
  if (!calm.matches) [1, 2, 3, 4, 5, 4, 3, 2, 1, 0].forEach((d, i) => setTimeout(() => touched || go(START + d), 1200 + i * 90));
})();
