// Draws fifty routed wires and lets the big knot be dragged through 61 layouts routed beforehand.
// At rest the wires are exactly the ones the checker passed. The easing between them is not checked.
(() => {
  const NS = 'http://www.w3.org/2000/svg';
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  const narrow = matchMedia('(max-width: 56em), (max-aspect-ratio: 1/1)');
  const EASE = 170, STOPS = 150, PIN = 7;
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
  // The same number of evenly spaced points on every wire, for easing and for finding the nearest wire.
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

  // Growth rings. Each knot has its own, and they are the same on every visit. They are drawn
  // inside the knot; its edge is the true circle that the router sees.
  function rings(k, r, clear, into) {
    let s = 7919 * (k + 3);
    const any = () => { s = (s * 48271) % 2147483647; return s / 2147483647; };
    const waves = [1, 2, 3, 5, 7].map((n) => [n, [.13, .1, .055, .022, .014][[1, 2, 3, 5, 7].indexOf(n)] * (.6 + .8 * any()), any() * 6.283]);
    const shape = (a, t) => t * r * (1 + (1 - t) * waves.reduce((sum, [n, size, turn]) => sum + size * Math.cos(n * a + turn), 0));
    let at = r - (1.6 + any());
    while (at > clear) {
      const t = at / r;
      let d = '';
      for (let i = 0; i < 72; i++) { const a = (i / 72) * 6.28319, q = shape(a, t); d += (i ? 'L' : 'M') + (q * Math.cos(a)).toFixed(2) + ' ' + (q * Math.sin(a)).toFixed(2); }
      el('path', { class: 'ring', d: d + 'Z', 'stroke-width': (.35 + .4 * any()).toFixed(2) }, into);
      at -= 1.7 + 2.2 * any();
    }
  }

  function draw(L, turn) {
    // On a phone x and y change places, so the wires run from top to bottom.
    const { width: W, height: H, knots, frames, start, left, right } = L;
    const box = document.getElementById('wires');
    box.replaceChildren();
    const spin = (x, y) => (turn ? [y, x] : [x, y]);
    const base = turn ? 'matrix(0 1 1 0 0 0)' : 'matrix(1 0 0 1 0 0)';
    // Text must not be mirrored, so it is placed in a layer that is not turned.
    const word = (text, x, y, size, into, more) => { const [a, b] = spin(x, y); const e = el('text', { x: a, y: b, 'font-size': size, ...more }, into); e.textContent = text; return e; };
    const BIG = turn ? 11 : 14, SMALL = turn ? 12.6 : 8.6;
    const size = (r) => (r < BIG ? SMALL : Math.max(turn ? 12.5 : 9, r * .46));
    const where = turn ? ['to the left of', 'to the right of'] : ['above', 'below'];

    // Two hidden range inputs give the keyboard and screen readers the knot and the wires.
    const range = (name, max, way) => {
      const e = document.createElement('input');
      Object.assign(e, { type: 'range', className: 'reach', min: 1, max, value: 1 });
      e.setAttribute('aria-label', name); e.setAttribute('aria-orientation', way);
      box.append(e);
      return e;
    };
    const across = turn ? 'horizontal' : 'vertical';
    const mover = range('Big knot', frames.length, across), picker = range('Wire', left.length, across);
    const svg = el('svg', { role: 'img' });
    const under = el('g', { transform: base }, svg);
    for (const [pins, x, way] of [[left, 0, -1], [right, W, 1]]) {
      const from = x + way * PIN, deep = turn ? 0 : 400;
      if (deep) el('rect', { class: 'chip', x: way < 0 ? from - deep : from, y: pins[0] - 9, width: deep, height: pins.at(-1) - pins[0] + 18 }, under);
      for (const y of pins) el('rect', { class: 'pin', x: way < 0 ? from : x, y: y - 1, width: PIN, height: 2 }, under);
    }

    const wires = left.map(() => el('path', { class: 'wire' }, under));

    // Where the big knot can go, shown while it is held. Its places are whole micrometres, so
    // the line through them is averaged to keep it from looking jagged.
    const track = frames.map((_, i) => {
      const n = Math.min(4, i, frames.length - 1 - i), near = frames.slice(i - n, i + n + 1);
      return [0, 1].map((k) => near.reduce((sum, f) => sum + f.at[k], 0) / near.length);
    });
    el('path', { class: 'path', d: line(track) }, under);
    const faces = knots.map((k, i) => {
      const g = el('g', { class: 'knot' + (i ? '' : ' grab'), transform: `translate(${k.x} ${k.y})` }, under);
      if (!i) el('circle', { class: 'hit', r: k.r + 6 }, g);
      const halo = i ? null : el('circle', { class: 'halo' }, g);
      el('circle', { class: 'body', r: k.r }, g);
      rings(i, k.r, k.label ? 1.2 : size(k.r) * .74, g);
      return { g, halo };
    });
    const top = el('g', { 'aria-hidden': 'true' }, svg);
    const counts = knots.map((k) => word('', ...(k.label ?? [k.x, k.y]), size(k.r), top, { class: 'count' + (k.label ? '' : ' in') }));
    const { g, halo } = faces[0];
    box.append(svg);

    const cache = [];
    const frame = (i) => (cache[i] ??= (() => {
      const w = frames[i].wires.split('|').map(points);
      return { at: frames[i].at, paths: w.map(line), wires: w.map(even) };
    })());

    // The three steps show the same place in the same drawing, wherever the big knot now rests.
    // On a wide screen the third picture, the one with the knot to drag, shows more of it.
    const spans = turn ? [212, 212, 212] : [200, 200, 380], tall = turn ? 212 : 216;
    const steps = [...document.querySelectorAll('.proof')].map((home, step) => {
      const s = el('svg', { role: 'img' }), u = el('g', { transform: base }, s), words = el('g', {}, s);
      const lines = step ? left.map(() => el('path', { class: 'wire', 'stroke-width': turn ? .62 : .9 }, u)) : [];
      if (step === 2) el('path', { class: 'path', d: line(track) }, u);
      const gap = step === 1 ? el('line', { class: 'gap' }, u) : null;
      const discs = knots.map((k, i) => {
        const q = el('g', { class: 'knot' + (step === 2 && !i ? ' grab' : '') }, u);
        if (step === 2 && !i) el('circle', { class: 'hit', r: k.r + 4 }, q);
        el('circle', { class: 'body', r: k.r }, q);
        rings(i, k.r, k.label ? 1.2 : size(k.r) * .74, q);
        return { q, n: word('', 0, 0, k.label ? 10 : size(k.r), words, { class: 'count' + (k.label ? '' : ' in') }) };
      });
      home.replaceChildren(s);
      return { s, u, lines, gap, discs };
    });
    const fill = (name, n) => document.querySelectorAll(`[data-${name}]`).forEach((e) => { e.textContent = n; });
    const within = ([p, q], r, step) => { const [x, y] = views[step]; return p - r > x && p + r < x + spans[step] && q - r > y && q + r < y + tall; };
    // While the knot is dragged in the third picture, the view stays where it is.
    let views = [], inside = null;
    function explain() {
      const { above, gap: [near, need, room] } = frames[now], big = frame(now).at;
      const at = knots.map((k, i) => (i ? [k.x, k.y] : big)), spots = knots.map((k, i) => spin(...(k.label ?? at[i])));
      const a = spin(...big), b = spin(...at[near]), [w, h] = spin(W, H);
      const hold = (v, half, most) => Math.max(half, Math.min(most - half, v));
      if (!inside) views = spans.map((span) => [hold((a[0] + b[0]) / 2, span / 2, w) - span / 2, hold((a[1] + b[1]) / 2, tall / 2, h) - tall / 2]);
      const far = Math.hypot(b[0] - a[0], b[1] - a[1]), v = [(b[0] - a[0]) / far, (b[1] - a[1]) / far];
      const ends = [[a[0] + v[0] * knots[0].r, a[1] + v[1] * knots[0].r], [b[0] - v[0] * knots[near].r, b[1] - v[1] * knots[near].r]];
      steps.forEach(({ s, lines, gap, discs }, step) => {
        s.setAttribute('viewBox', `${views[step].join(' ')} ${spans[step]} ${tall}`);
        lines.forEach((e, k) => {
          const needed = step === 2 || (k >= Math.min(above[0], above[near]) && k < Math.max(above[0], above[near]));
          e.setAttribute('d', needed ? frame(now).paths[k] : '');
        });
        discs.forEach(({ q, n }, i) => {
          const whole = within(spin(...at[i]), knots[i].r, step), shown = step === 2 || (whole && within(spots[i], 6, step) && (step === 0 || i === 0 || i === near));
          q.setAttribute('transform', `translate(${at[i]})`);
          q.style.display = shown ? '' : 'none';
          n.style.display = shown && within(spots[i], 6, step) ? '' : 'none';
          n.setAttribute('x', spots[i][0]); n.setAttribute('y', spots[i][1]); n.textContent = above[i];
        });
        if (!gap) return;
        [['x1', 0, 0], ['y1', 0, 1], ['x2', 1, 0], ['y2', 1, 1]].forEach(([k, e, c]) => gap.setAttribute(k, spin(...ends[e])[c]));
      });
      const names = [`Knots with their numbers and no wires yet. The big knot says ${above[0]}`, `The gap between the big knot, ${above[0]}, and its neighbor, ${above[near]}: ${need} wires, with room for ${room}`, 'The same knots with the wires pulled tight around them'];
      steps.forEach(({ s }, i) => s.setAttribute('aria-label', names[i]));
      fill('big', above[0]); fill('rest', left.length - above[0]); fill('near', above[near]); fill('need', need); fill('have', need === 1 ? 'wire has' : 'wires have'); fill('room', room);
    }

    // The hint sits in the open space beside the big knot.
    const hint = el('g', { 'aria-hidden': 'true' }, svg);
    const placeHint = ([x, y]) => {
      hint.replaceChildren();
      const r = knots[0].r;
      if (turn) {
        const [a, b] = spin(x, y);
        // On a phone the nearest open paper is past the outer wires, down and to the right.
        el('line', { class: 'lead', x1: a + r * .6 + 2, y1: b + r * .8 + 3, x2: H - 87, y2: b + 126 }, hint);
        ['Grab this', 'one.'].forEach((t, i) => { el('text', { class: 'hint', x: H - 82, y: b + 135 + i * 20, 'font-size': 17 }, hint).textContent = t; });
      } else el('text', { class: 'hint', x: x + r + 6, y: y - 14, 'font-size': 9.4 }, hint).textContent = 'Grab this one.';
    };

    let now = start, shown = frame(start), ease = 0, touched = false, moved = false, picked = -1, scale = 1;
    const note = document.querySelector('.note');
    note.textContent = '';
    const put = (f, paths) => {
      paths.forEach((d, k) => wires[k].setAttribute('d', d));
      g.setAttribute('transform', `translate(${f.at[0]} ${f.at[1]})`);
      const [a, b] = spin(...f.at);
      counts[0].setAttribute('x', a); counts[0].setAttribute('y', b);
      if (!inside) return;
      const { lines, discs } = steps[2];
      paths.forEach((d, k) => lines[k].setAttribute('d', d));
      discs[0].q.setAttribute('transform', `translate(${f.at})`);
      discs[0].n.setAttribute('x', a); discs[0].n.setAttribute('y', b);
    };
    const tell = () => {
      const { above } = frames[now];
      counts.forEach((c, i) => { c.textContent = above[i]; });
      svg.setAttribute('aria-label', `Fifty copper wires running between two chips, around nine knots. Wires ${where[0]} each knot: ${above.join(', ')}`);
      mover.value = now + 1;
      mover.setAttribute('aria-valuetext', `Place ${now + 1} of ${frames.length}. ${above[0]} wires ${where[0]} it, ${left.length - above[0]} ${where[1]} it`);
    };
    const rest = () => { shown = frame(now); put(shown, shown.paths); };
    // `mine` is true when a person moved the knot, not the page.
    function go(i, mine) {
      i = Math.max(0, Math.min(frames.length - 1, i));
      if (i === now) return;
      const before = frames[now].above;
      now = i;
      tell();
      explain();
      if (mine) {
        if (!moved) { moved = true; hint.childNodes.forEach((e) => e.classList.add('gone')); }
        if (!note.textContent && frames[now].above.some((n, k) => n !== before[k])) note.textContent = `Each number counts the wires ${turn ? 'to its left' : 'above it'}.`;
      }
      cancelAnimationFrame(ease);
      if (calm.matches) return rest();
      const from = shown, to = frame(i), began = performance.now();
      const mix = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
      const step = (time) => {
        const u = Math.max(0, Math.min(1, (time - began) / EASE)), t = 1 - (1 - u) ** 3;
        if (u === 1) return rest();
        shown = { at: mix(from.at, to.at, t), wires: to.wires.map((w, k) => w.map((p, s) => mix(from.wires[k][s], p, t))) };
        put(shown, shown.wires.map(line));
        ease = requestAnimationFrame(step);
      };
      ease = requestAnimationFrame(step);
    }

    const fit = () => {
      const m = el('g', {}, svg).getScreenCTM();
      svg.lastChild.remove();
      scale = Math.hypot(m.a, m.b);
      halo.setAttribute('r', knots[0].r + 4.5 / scale);
      const thin = (turn ? 1.2 : 1.5) / scale;
      wires.forEach((w, k) => w.setAttribute('stroke-width', k === picked ? thin * 1.9 : thin));
    };
    const whole = turn ? [0, -PIN, H, W + 2 * PIN] : [-PIN - 14, 0, W + 2 * PIN + 28, H];
    svg.setAttribute('viewBox', whole.join(' '));
    const watch = new ResizeObserver(fit);
    watch.observe(box);

    // One wire, from pin to pin.
    let last = 0;
    function pick(k) {
      if (k < 0 && picker.matches(':focus-visible')) return;
      if (k === picked) return;
      picked = k;
      svg.classList.toggle('picked', k >= 0);
      wires.forEach((w, i) => w.classList.toggle('on', i === k));
      if (k >= 0) {
        const over = frames[now].above.filter((n) => k < n).length;
        last = k;
        picker.value = k + 1;
        picker.setAttribute('aria-valuetext', `Wire ${k + 1} of ${left.length}. ${turn ? 'Left of' : 'Above'} ${over} knots, ${turn ? 'right of' : 'below'} ${knots.length - over}`);
      }
      fit();
    }
    const spot = (e) => { const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(under.getScreenCTM().inverse()); return [p.x, p.y]; };
    const closest = ([x, y]) => {
      let best = -1, near = Math.max(3.2, 9 / scale);
      shown.wires.forEach((w, k) => { for (let i = 1; i < w.length; i++) {
        const [a, b] = [w[i - 1], w[i]];
        if (Math.abs(a[0] - x) > 12) continue;
        const dx = b[0] - a[0], dy = b[1] - a[1], t = Math.max(0, Math.min(1, ((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy || 1)));
        const d = Math.hypot(a[0] + dx * t - x, a[1] + dy * t - y);
        if (d < near) [near, best] = [d, k];
      } });
      return best;
    };
    const nearest = (x, y, may) => {
      let best = may ? -1 : 0, near = Infinity;
      frames.forEach((f, i) => { if (may && !may[i]) return; const d = (f.at[0] - x) ** 2 + (f.at[1] - y) ** 2; if (d < near) [near, best] = [d, i]; });
      return best;
    };

    const stop = new AbortController(), on = (what, type, f, more) => what.addEventListener(type, f, { signal: stop.signal, ...more });
    let grip = null, slid = false, lifted = false;
    on(svg, 'pointermove', (e) => { if (e.pointerType === 'mouse' && !grip) pick(g.contains(e.target) || lifted ? -1 : closest(spot(e))); });
    on(svg, 'pointerleave', (e) => { if (e.pointerType === 'mouse') pick(-1); });
    // Dragging is not the only way: tap the knot, then tap where it should go. Other taps pick a wire.
    on(svg, 'click', (e) => {
      if (g.contains(e.target)) return;
      if (lifted) { lifted = false; g.classList.remove('held'); svg.classList.remove('held'); return go(nearest(...spot(e)), true); }
      const k = closest(spot(e));
      pick(k === picked && e.pointerType !== 'mouse' ? -1 : k);
    });
    on(picker, 'focus', () => pick(last));
    on(picker, 'blur', () => pick(-1));
    on(picker, 'input', () => pick(picker.value - 1));
    const keys = (e, at, last) => (e.altKey || e.ctrlKey || e.metaKey ? undefined
      : { ArrowDown: at + 1, ArrowRight: at + 1, ArrowUp: at - 1, ArrowLeft: at - 1, PageDown: at + 10, PageUp: at - 10, Home: 0, End: last }[e.key]);
    on(picker, 'keydown', (e) => { const to = keys(e, picked, left.length - 1); if (to !== undefined) { e.preventDefault(); pick(Math.max(0, Math.min(left.length - 1, to))); } });

    on(g, 'pointerdown', (e) => {
      if (e.button) return;
      touched = true; slid = false;
      pick(-1);
      const p = spot(e);
      grip = [p[0] - shown.at[0], p[1] - shown.at[1], e.clientX, e.clientY];
      g.setPointerCapture(e.pointerId);
      g.classList.add('held'); svg.classList.add('held');
    });
    on(g, 'pointermove', (e) => {
      if (!grip) return;
      if (Math.hypot(e.clientX - grip[2], e.clientY - grip[3]) > 4) slid = true;
      const p = spot(e);
      if (slid) go(nearest(p[0] - grip[0], p[1] - grip[1]), true);
    });
    on(g, 'pointerup', () => { grip = null; lifted = !slid && !lifted; g.classList.toggle('held', lifted); svg.classList.toggle('held', lifted); mover.focus({ preventScroll: true }); });
    on(g, 'pointercancel', () => { grip = null; g.classList.remove('held'); svg.classList.remove('held'); });
    // The same knot can be dragged in the third picture, as far as that view shows it and its neighbor.
    const twin = steps[2].discs[0].q, home = steps[2];
    const there = (e) => { const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(home.u.getScreenCTM().inverse()); return [p.x, p.y]; };
    on(twin, 'pointerdown', (e) => {
      if (e.button) return;
      touched = true;
      const p = there(e), seen = (i, at, r) => within(spin(...at), r, 0) && (!knots[i].label || within(spin(...knots[i].label), 6, 0));
      inside = { off: [p[0] - shown.at[0], p[1] - shown.at[1]], may: frames.map((f) => seen(0, f.at, knots[0].r) && seen(f.gap[0], [knots[f.gap[0]].x, knots[f.gap[0]].y], knots[f.gap[0]].r)) };
      twin.setPointerCapture(e.pointerId);
      twin.classList.add('held'); home.s.classList.add('held');
    });
    on(twin, 'pointermove', (e) => {
      if (!inside) return;
      const p = there(e), to = nearest(p[0] - inside.off[0], p[1] - inside.off[1], inside.may);
      if (to >= 0) go(to, true);
    });
    const drop = () => { if (!inside) return; cancelAnimationFrame(ease); rest(); inside = null; twin.classList.remove('held'); home.s.classList.remove('held'); };
    on(twin, 'pointerup', drop);
    on(twin, 'pointercancel', drop);
    on(twin, 'touchstart', (e) => e.preventDefault(), { passive: false });
    on(g, 'touchstart', (e) => e.preventDefault(), { passive: false });
    on(mover, 'focus', () => { touched = true; g.classList.toggle('near', mover.matches(':focus-visible')); });
    on(mover, 'blur', () => g.classList.remove('near'));
    on(mover, 'input', () => go(mover.value - 1, true));
    on(mover, 'keydown', (e) => { const to = keys(e, now, frames.length - 1); if (to !== undefined) { touched = true; e.preventDefault(); go(to, true); } });

    rest(); tell(); explain(); fit(); placeHint(shown.at);

    // Once: the wires are drawn from chip to chip, then the big knot slides a little and comes back.
    if (!calm.matches && !draw.done) {
      wires.forEach((w, k) => {
        const long = w.getTotalLength();
        w.animate([{ strokeDasharray: `${long} ${long}`, strokeDashoffset: long }, { strokeDasharray: `${long} ${long}`, strokeDashoffset: 0 }], { duration: 950, delay: k * 8, easing: 'cubic-bezier(.5,0,.3,1)', fill: 'backwards' });
      });
      [1, 2, 3, 4, 3, 2, 1, 0].forEach((d, i) => setTimeout(() => { if (!touched && !stop.signal.aborted) go(start + d, false); }, 1900 + i * 100));
    }
    draw.done = true;

    return () => { stop.abort(); watch.disconnect(); cancelAnimationFrame(ease); };
  }

  let undo = null;
  const load = () => {
    const turn = narrow.matches, script = document.createElement('script');
    script.src = turn ? 'tall.js' : 'wide.js';
    script.onload = () => { if (turn !== narrow.matches) return; undo?.(); undo = draw(window.LAYOUTS, turn); };
    document.body.append(script);
  };
  narrow.addEventListener('change', load);
  load();
})();
