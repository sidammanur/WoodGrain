// Draws fifty routed wires and lets any knot be dragged. The router and the exact checker run in
// the browser, in a worker (crates/woodgrain-web). While a knot moves, the page shows the
// router's first answer for each place. Where it comes to rest, the layout must also pass the
// checker, or the knot goes back. The easing from one answer to the next is not checked.
(() => {
  const NS = 'http://www.w3.org/2000/svg';
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  const narrow = matchMedia('(max-width: 56em), (max-aspect-ratio: 1/1)');
  const EASE = 120, STOPS = 150, PIN = 7;
  const SPARE = 200; // nm less between wires when checking than when routing, as in make.mjs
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
  // To the nanometre, so what is drawn is exactly what was checked.
  const line = (w) => 'M' + w.map((p) => p[0].toFixed(3) + ' ' + p[1].toFixed(3)).join('L');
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

  // The corners of the smallest convex shape around some points, going the same way round.
  function round(points) {
    const p = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
    const half = (list) => {
      const out = [];
      for (const c of list) {
        while (out.length > 1) {
          const [a, b] = out.slice(-2);
          if ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0) break;
          out.pop();
        }
        out.push(c);
      }
      return out.slice(0, -1);
    };
    return [...half(p), ...half(p.reverse())];
  }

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

  // Runs inside the worker. It answers one question at a time.
  function router() {
    let run;
    onmessage = async ({ data }) => {
      if (data.wasm) {
        run = (await WebAssembly.instantiate(Uint8Array.from(atob(data.wasm), (c) => c.charCodeAt(0)))).instance.exports;
        return postMessage({ ready: true });
      }
      const text = new TextEncoder().encode(JSON.stringify(data.problem)), at = run.input(text.length);
      new Uint8Array(run.memory.buffer, at, text.length).set(text);
      const n = run.first();
      if (n < 0) return postMessage({ code: n });
      const out = new Int32Array(run.memory.buffer, run.output(), n).slice();
      postMessage({ code: 0, out, legal: data.check ? run.legal(data.spare) === 1 : null }, [out.buffer]);
    };
  }
  // The newest question waits while one is being answered; any older one waiting is dropped.
  const solver = (() => {
    let worker = null, busy = null, next = null, waiting = [];
    const pump = () => {
      if (!worker || busy || !next) return;
      [busy, next] = [next, null];
      worker.postMessage({ problem: busy.problem, check: busy.check, spare: SPARE });
    };
    return {
      start(wasm) {
        const w = new Worker(URL.createObjectURL(new Blob([`(${router})()`], { type: 'text/javascript' })));
        w.onmessage = ({ data }) => {
          if (data.ready) { worker = w; waiting.forEach((f) => f()); waiting = []; return; }
          const { done } = busy;
          busy = null;
          done(data);
          pump();
        };
        w.postMessage({ wasm });
      },
      ready: (f) => (worker ? f() : waiting.push(f)),
      ask(problem, check, done) { next = { problem, check, done }; pump(); },
      drop() { next = null; },
    };
  })();
  const WHY = { '-1': 'No layout exists there', '-2': 'No layout found there', '-3': 'That’s too close to the pins', 1: 'Knots can’t overlap', 2: 'The checker said no', 3: 'That would hit the words' };

  function draw(L, turn) {
    // On a phone x and y change places, so the wires run from top to bottom.
    const { problem } = L, W = problem.width / 1000, H = problem.height / 1000;
    const left = problem.left.map((y) => y / 1000), right = problem.right.map((y) => y / 1000);
    const knots = problem.obstacles.map(({ circle }) => ({ r: circle.r / 1000 }));
    const edge = (problem.edge_clearance + problem.wire_width / 2) / 1000;
    const box = document.getElementById('wires');
    box.replaceChildren();
    const spin = (x, y) => (turn ? [y, x] : [x, y]);
    const base = turn ? 'matrix(0 1 1 0 0 0)' : 'matrix(1 0 0 1 0 0)';
    // Numbers go inside big knots. Text must not be mirrored, so it is in a layer that is not turned.
    const SMALL = turn ? 12.6 : 8.6, small = (k) => k.r < (turn ? 11.5 : 14);
    const size = (k) => (small(k) ? SMALL : Math.max(turn ? 12.5 : 9, k.r * .46));
    const half = turn ? [5, 8] : [5.4, 3.6]; // half the size of a small number, across x and y
    const where = turn ? ['to the left of', 'to the right of'] : ['above', 'below'];
    const stop = new AbortController(), on = (what, type, f, more) => what.addEventListener(type, f, { signal: stop.signal, ...more });

    // Hidden controls give the keyboard and screen readers the knots and the wires.
    const group = Object.assign(document.createElement('div'), { className: 'reach' });
    group.setAttribute('role', 'application'); group.setAttribute('aria-label', 'Knots. The arrow keys move one');
    const movers = knots.map((_, i) => {
      const b = Object.assign(document.createElement('button'), { type: 'button', hidden: true });
      group.append(b);
      return b;
    });
    const picker = Object.assign(document.createElement('input'), { type: 'range', className: 'reach', min: 1, max: left.length, value: 1 });
    picker.setAttribute('aria-label', 'Wire'); picker.setAttribute('aria-orientation', turn ? 'horizontal' : 'vertical');
    const said = Object.assign(document.createElement('p'), { className: 'reach' });
    said.setAttribute('role', 'status');
    box.append(group, picker, said);
    const svg = el('svg', { role: 'img' });
    const under = el('g', { transform: base }, svg);
    for (const [pins, x, way] of [[left, 0, -1], [right, W, 1]]) {
      const from = x + way * PIN, deep = turn ? 0 : 400;
      if (deep) el('rect', { class: 'chip', x: way < 0 ? from - deep : from, y: pins[0] - 9, width: deep, height: pins.at(-1) - pins[0] + 18 }, under);
      for (const y of pins) el('rect', { class: 'pin', x: way < 0 ? from : x, y: y - 1, width: PIN, height: 2 }, under);
    }
    const wires = left.map(() => el('path', { class: 'wire' }, under));

    // A knot, with its number. The plate hides the inner rings when a small knot has to hold its number.
    // The places to grab lie under all the knots, so none covers a neighbor.
    const face = (k, i, into, words, text, hits) => {
      const hit = el('circle', { class: 'hit', r: k.r + 6 }, hits), g = el('g', { class: 'knot' }, into);
      const halo = el('circle', { class: 'halo', r: k.r + 3 }, g);
      el('circle', { class: 'body', r: k.r }, g);
      rings(i, k.r, small(k) ? 1.2 : size(k) * .74, g);
      const plate = el('circle', { class: 'body', r: k.r - 1.2 }, g);
      return { g, hit, halo, plate, n: el('text', { class: 'count', 'font-size': text }, words) };
    };
    const above = el('g', { 'aria-hidden': 'true' });
    const hits = el('g', {}, under), faces = knots.map((k, i) => face(k, i, under, above, size(k), hits));
    const ghosts = [el('circle', { class: 'ghost' }, under)];
    svg.append(above);
    box.append(svg);
    // Puts a knot and its number at a place. `off` is where the number is, from the knot's centre.
    const place = ({ g, hit, plate, n }, k, at, off) => {
      hit.setAttribute('cx', at[0]); hit.setAttribute('cy', at[1]);
      g.setAttribute('transform', `translate(${at[0]} ${at[1]})`);
      const [a, b] = spin(at[0] + off[0], at[1] + off[1]), inside = !off[0] && !off[1];
      n.setAttribute('x', a); n.setAttribute('y', b);
      n.classList.toggle('in', inside);
      plate.style.display = inside && small(k) ? '' : 'none';
    };

    // A layout, ready to draw. `last` is the one before it, so numbers stay put if they can.
    function ready(at, counts, raw, last) {
      const s = { at, above: counts, raw, paths: raw.map(line), wires: raw.map(even) };
      s.off = knots.map((k, i) => (small(k) ? beside(s, i, last?.off[i]) : [0, 0]));
      return s;
    }
    // Where a small number fits beside its knot, clear of every wire and knot. If it fits
    // nowhere, it goes inside.
    function beside(s, i, before) {
      const [x, y] = s.at[i], r = knots[i].r, near = [];
      const far = r + 26;
      for (const w of s.wires) for (let j = 1; j < w.length; j++) {
        const a = w[j - 1], b = w[j];
        if (Math.abs(b[0] - x) > far || Math.abs(b[1] - y) > far) continue;
        near.push([b[0] - x, b[1] - y], [(a[0] + b[0]) / 2 - x, (a[1] + b[1]) / 2 - y]);
      }
      const gap = (p, o) => Math.hypot(Math.max(Math.abs(p[0] - o[0]) - half[0], 0), Math.max(Math.abs(p[1] - o[1]) - half[1], 0));
      const room = (o) => {
        let least = Math.min(o[0] + x - half[0], W - (o[0] + x + half[0]), o[1] + y - half[1], H - (o[1] + y + half[1]));
        s.at.forEach((c, j) => { if (j !== i) least = Math.min(least, gap([c[0] - x, c[1] - y], o) - knots[j].r); });
        for (const p of near) { if (least < 1.4) break; least = Math.min(least, gap(p, o)); }
        return least;
      };
      if (before && (before[0] || before[1]) && room(before) >= 1.4) return before;
      let best = [0, 0], most = 1.8;
      for (let t = 0; t < 36; t++) for (const out of [1.5, 3.5, 6]) {
        const u = [Math.cos(t * Math.PI / 18), Math.sin(t * Math.PI / 18)];
        const reach = r + out + Math.abs(u[0]) * half[0] + Math.abs(u[1]) * half[1], o = [u[0] * reach, u[1] * reach];
        const free = Math.min(room(o), 6) - out / 10;
        if (free > most) [most, best] = [free, o];
      }
      return best;
    }

    // The tightest gap that wires run through, beside the big knot if there is one. Room is one
    // clearance at each end and one pitch between wires. Each wire counted crosses it once.
    function tightest({ at, above: n, raw }) {
      const D = (problem.obstacle_clearance + problem.wire_width / 2) / 1000, side = (p, q, r) => Math.sign((q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]));
      const look = (i, j) => {
        const a = at[i], b = at[j], far = Math.hypot(a[0] - b[0], a[1] - b[1]), gap = far - knots[i].r - knots[j].r, need = Math.abs(n[i] - n[j]);
        if (!need || far > 125) return null;
        const dx = (b[0] - a[0]) / far, dy = (b[1] - a[1]) / far;
        if (at.some((c, k) => { const u = (c[0] - a[0]) * dx + (c[1] - a[1]) * dy; return k !== i && k !== j && u > 0 && u < far && Math.abs((c[1] - a[1]) * dx - (c[0] - a[0]) * dy) < knots[k].r + 2; })) return null;
        let crossed = 0;
        for (const w of raw) for (let k = 1; k < w.length; k++) if (side(a, b, w[k - 1]) !== side(a, b, w[k]) && side(w[k - 1], w[k], a) !== side(w[k - 1], w[k], b)) crossed++;
        const room = gap < 2 * D ? 0 : Math.floor((gap - 2 * D) / (problem.pitch / 1000) + 1e-9) + 1;
        return crossed === need && room >= need ? { i, j, need, room } : null;
      };
      const best = (list) => list.filter(Boolean).sort((p, q) => p.room - p.need - (q.room - q.need))[0];
      return best(knots.map((_, j) => (j ? look(0, j) : null))) ?? best(knots.flatMap((_, i) => knots.map((_, j) => (i && j > i ? look(i, j) : null))));
    }

    // The three steps show the same place in the same drawing, as it is now. On a wide screen the
    // third picture shows more of it.
    const spans = turn ? [212, 212, 212] : [200, 200, 380], tall = turn ? 212 : 216;
    const steps = [...document.querySelectorAll('.proof')].map((home, step) => {
      const s = el('svg', { role: 'img' }), u = el('g', { transform: base }, s), words = el('g');
      const lines = step ? left.map(() => el('path', { class: 'wire', 'stroke-width': turn ? .62 : .9 }, u)) : [];
      const gap = step === 1 ? el('line', { class: 'gap' }, u) : null;
      const hits = el('g', {}, u), discs = knots.map((k, i) => face(k, i, u, words, small(k) ? 10 : size(k), hits));
      if (step === 2) ghosts.push(el('circle', { class: 'ghost' }, u));
      s.append(words);
      home.replaceChildren(s);
      return { s, u, lines, gap, discs };
    });
    const fill = (name, n) => document.querySelectorAll(`[data-${name}]`).forEach((e) => { e.textContent = n; });
    let views = [], hold = false; // views stay where they are while a knot is dragged in the third picture
    const within = ([p, q], r, step) => { const [x, y] = views[step]; return p - r > x && p + r < x + spans[step] && q - r > y && q + r < y + tall; };
    // Moves the third view a little if that keeps its edges from cutting through knots.
    const whole = ([x, y]) => {
      const [w, h] = spin(W, H);
      let best = [x, y], least = Infinity;
      for (let dx = -48; dx <= 48; dx += 4) for (let dy = -40; dy <= 40; dy += 4) {
        const a = x + dx, b = y + dy;
        if (a < 0 || b < 0 || a + spans[2] > w || b + tall > h) continue;
        const cut = now.at.filter((c, i) => {
          const [p, q] = spin(...c), r = knots[i].r + 2;
          return p + r > a && p - r < a + spans[2] && q + r > b && q - r < b + tall && !(p - r > a && p + r < a + spans[2] && q - r > b && q + r < b + tall);
        }).length;
        const cost = cut * 1000 + Math.hypot(dx, dy);
        if (cost < least) [least, best] = [cost, [a, b]];
      }
      return best;
    };
    function explain() {
      const { above: n, at, off, paths } = now, gap = tightest(now), [w, h] = spin(W, H);
      const middle = (g) => spin((at[g.i][0] + at[g.j][0]) / 2, (at[g.i][1] + at[g.j][1]) / 2), keep = (v, half, most) => Math.max(half, Math.min(most - half, v));
      const look = (c, step) => [keep(c[0], spans[step] / 2, w) - spans[step] / 2, keep(c[1], tall / 2, h) - tall / 2];
      const mine = gap && gap.i === 0 ? middle(gap) : spin(...at[0]);
      if (!hold) views = [look(mine, 0), gap ? look(middle(gap), 1) : look(mine, 1), whole(look(mine, 2))];
      else {
        if (gap && ![gap.i, gap.j].every((i) => within(spin(...at[i]), knots[i].r, 1))) views[1] = look(middle(gap), 1);
        if (!within(spin(...at[0]), knots[0].r, 0)) views[0] = look(mine, 0);
      }
      steps.forEach(({ s, lines, gap: mark, discs }, step) => {
        s.setAttribute('viewBox', `${views[step].join(' ')} ${spans[step]} ${tall}`);
        const from = step === 2 ? 0 : gap ? Math.min(n[gap.i], n[gap.j]) : 0, to = step === 2 ? left.length : gap ? Math.max(n[gap.i], n[gap.j]) : 0;
        lines.forEach((e, k) => e.setAttribute('d', k >= from && k < to ? paths[k] : ''));
        discs.forEach((d, i) => {
          const spot = spin(at[i][0] + off[i][0], at[i][1] + off[i][1]), clear = within(spot, 6, step), whole = clear && within(spin(...at[i]), knots[i].r, step);
          const shown = step === 2 || (step === 0 ? whole : gap && (i === gap.i || i === gap.j));
          place(d, knots[i], at[i], off[i]);
          d.g.style.display = shown ? '' : 'none';
          d.n.style.display = shown && clear ? '' : 'none';
          d.n.textContent = n[i];
        });
        if (!mark) return;
        mark.style.display = gap ? '' : 'none';
        if (!gap) return;
        const a = at[gap.i], b = at[gap.j], far = Math.hypot(b[0] - a[0], b[1] - a[1]), v = [(b[0] - a[0]) / far, (b[1] - a[1]) / far];
        [['x1', a, gap.i, 1, 0], ['y1', a, gap.i, 1, 1], ['x2', b, gap.j, -1, 0], ['y2', b, gap.j, -1, 1]].forEach(([name, c, i, way, k]) => mark.setAttribute(name, c[k] + way * v[k] * knots[i].r));
      });
      document.querySelector('[data-gap]').hidden = !gap; document.querySelector('[data-nogap]').hidden = !!gap;
      fill('big', n[0]); fill('rest', left.length - n[0]);
      const names = [`Knots with their numbers and no wires yet. The big knot says ${n[0]}`, 'No gap to show here', 'The same knots with the wires pulled tight around them'];
      if (gap) {
        fill('one', gap.i ? 'One knot' : 'The big knot'); fill('this', n[gap.i]); fill('near', n[gap.j]); fill('need', gap.need); fill('have', gap.need === 1 ? 'wire has' : 'wires have'); fill('room', gap.room);
        names[1] = `The gap between two knots that say ${n[gap.i]} and ${n[gap.j]}: ${gap.need} wires, with room for ${gap.room}`;
      }
      steps.forEach(({ s }, i) => s.setAttribute('aria-label', names[i]));
    }

    // The hint sits in open space near the big knot.
    const hint = el('g', { 'aria-hidden': 'true' }, svg);
    {
      const { x, y, r } = problem.obstacles[0].circle, [a, b] = spin(x / 1000, y / 1000), R = r / 1000;
      if (turn) {
        // On a phone the nearest open paper is past the outer wires, down and to the right.
        el('line', { class: 'lead', x1: a + R * .6 + 2, y1: b + R * .8 + 3, x2: H - 87, y2: b + 126 }, hint);
        ['Grab this', 'one.'].forEach((t, i) => { el('text', { class: 'hint', x: H - 82, y: b + 135 + i * 20, 'font-size': 17 }, hint).textContent = t; });
      } else el('text', { class: 'hint', x: a + R + 6, y: b - 14, 'font-size': 9.4 }, hint).textContent = 'Grab this one.';
    }

    const opening = ready(problem.obstacles.map(({ circle }) => [circle.x / 1000, circle.y / 1000]), L.above, L.wires.split('|').map(points));
    // `now` is the layout on screen, `good` the last one at rest that passed the checker.
    let now = opening, good = opening, shown = opening, ease = 0, touched = false, picked = -1, scale = 1;
    const note = document.querySelector('.note');
    note.textContent = '';
    let told = '';
    // Words about a move go by the headline. After a bad move in the third picture, they also go under it.
    const tryIt = document.querySelector('.try'), invite = tryIt.dataset.words ??= tryIt.textContent;
    tryIt.textContent = invite;
    const say = (words, bad) => { note.textContent = words; tryIt.textContent = bad && hold ? words : invite; };
    const put = (s, paths) => {
      paths.forEach((d, k) => wires[k].setAttribute('d', d));
      faces.forEach((f, i) => place(f, knots[i], s.at[i], s.off[i]));
      if (!hold) return;
      paths.forEach((d, k) => steps[2].lines[k].setAttribute('d', d));
      steps[2].discs.forEach((f, i) => place(f, knots[i], s.at[i], s.off[i]));
    };
    const tell = () => {
      const n = now.above;
      faces.forEach((f, i) => { f.n.textContent = n[i]; });
      svg.setAttribute('aria-label', `Fifty copper wires running between two chips, around nine knots. Wires ${where[0]} each knot: ${n.join(', ')}`);
      movers.forEach((b, i) => b.setAttribute('aria-label', `${i ? `Knot ${i + 1}` : 'Big knot'}, ${n[i]} wires ${where[0]} it, ${left.length - n[i]} ${where[1]} it`));
    };
    const rest = () => { shown = now; put(now, now.paths); };
    function show(next) {
      if (next === now) return;
      now = next;
      tell(); explain();
      cancelAnimationFrame(ease);
      if (calm.matches) return rest();
      const from = shown, to = next, began = performance.now();
      const mix = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
      const step = (time) => {
        const u = Math.max(0, Math.min(1, (time - began) / EASE)), t = 1 - (1 - u) ** 3;
        if (u === 1) return rest();
        shown = { at: to.at.map((p, i) => mix(from.at[i], p, t)), off: to.off, wires: to.wires.map((w, k) => w.map((p, s) => mix(from.wires[k][s], p, t))) };
        put(shown, shown.wires.map(line));
        ease = requestAnimationFrame(step);
      };
      ease = requestAnimationFrame(step);
    }

    // Asks for the first answer with knot `i` at `to`. At rest the checker must pass it too.
    let aim = null, tried = 0, stale = 0; // answers up to number `stale` came too late to use
    const blocked = (i, to) => now.at.some((c, j) => j !== i && Math.hypot(c[0] - to[0], c[1] - to[1]) < knots[i].r + knots[j].r + 2);
    const ghost = (i, to) => ghosts.forEach((c) => {
      c.style.display = to ? 'block' : 'none';
      if (to) { c.setAttribute('r', knots[i].r); c.setAttribute('cx', to[0]); c.setAttribute('cy', to[1]); }
    });
    // On a wide screen the words share the drawing's space, so the router is given them as
    // obstacles too: one shape around the headline and the note's three lines, and one around
    // each of the other corners.
    let words = [];
    const measure = () => {
      words = [];
      if (turn) return;
      const back = under.getScreenCTM().inverse(), box = (sel) => {
        const e = document.querySelector('.hero ' + sel), range = document.createRange();
        range.selectNodeContents(e);
        const c = sel === '.note' ? e.getBoundingClientRect() : range.getBoundingClientRect();
        const p = new DOMPoint(c.left, c.top).matrixTransform(back), q = new DOMPoint(c.right, sel === '.note' ? c.top + 3 * parseFloat(getComputedStyle(e).lineHeight) : c.bottom).matrixTransform(back);
        return [p.x, p.y, q.x, q.y];
      };
      const [credit, title, tale, how, link] = ['.credit', 'h1', '.note', '.how', '.github'].map(box);
      for (const shape of [
        [[0, 0], [credit[2], 0], [credit[2], credit[3]], [title[2], title[3]], [tale[2], tale[3]], [0, tale[3]]],
        [[how[0], how[1]], [W, how[1]], [W, H], [how[0], H]],
        [[link[0], 0], [W, 0], [W, link[3]], [link[0], link[3]]],
      ]) {
        const p = shape.map(([x, y]) => [Math.round(Math.max(0, Math.min(W, x)) * 1000), Math.round(Math.max(0, Math.min(H, y)) * 1000)]);
        const hull = round(p);
        if (hull.length > 2) words.push(hull);
      }
    };
    // How far a point is from the nearest words, or 0 inside them.
    const toWords = ([x, y]) => Math.min(Infinity, ...words.map((w) => {
      let far = Infinity, inside = true;
      w.forEach(([ax, ay], k) => {
        const [bx, by] = w[(k + 1) % w.length], dx = bx - ax, dy = by - ay, px = x * 1000 - ax, py = y * 1000 - ay;
        if (dx * py - dy * px < 0) inside = false;
        const u = Math.max(0, Math.min(1, (px * dx + py * dy) / (dx * dx + dy * dy)));
        far = Math.min(far, Math.hypot(px - u * dx, py - u * dy) / 1000);
      });
      return inside ? 0 : far;
    }));
    const unpack = (out, at) => {
      const n = knots.length, raw = [];
      for (let k = n + words.length; k < out.length;) {
        const w = [];
        for (let j = 0; j < out[k]; j++) w.push([out[k + 1 + 2 * j] / 1000, out[k + 2 + 2 * j] / 1000]);
        raw.push(w);
        k += 1 + 2 * out[k];
      }
      return ready(at, [...out.slice(0, n)], raw, now);
    };
    const ask = (at, check, done) => {
      const id = ++tried;
      solver.ask({ ...problem, obstacles: at.map((p, i) => ({ circle: { x: Math.round(p[0] * 1000), y: Math.round(p[1] * 1000), r: problem.obstacles[i].circle.r } })).concat(words.map((w) => ({ polygon: { points: w.map(([x, y]) => ({ x, y })) } }))) }, check, (a) => { if (!stop.signal.aborted && id > stale) done(a, id === tried); });
    };
    const moved = () => {
      if (!hint.classList.contains('gone')) hint.classList.add('gone');
      if (!told && now.above.some((n, k) => n !== opening.above[k])) told = `Each number counts the wires ${turn ? 'to its left' : 'above it'}.`;
    };
    function move(i, to, final) {
      const x = Math.max(knots[i].r + edge, Math.min(W - knots[i].r - edge, to[0])), y = Math.max(knots[i].r + edge, Math.min(H - knots[i].r - edge, to[1]));
      const at = now.at.map((p, j) => (j === i ? [x, y] : p));
      aim = { i, to: [x, y] };
      if (blocked(i, aim.to)) { solver.drop(); stale = tried; return refuse(1, i, aim.to, final); }
      if (toWords(aim.to) < knots[i].r + 2) { solver.drop(); stale = tried; return refuse(3, i, aim.to, final); }
      ask(at, final, (a, newest) => {
        if (a.code) { if (newest) refuse(a.code, i, [x, y], final); return; }
        if (final && !a.legal) { if (newest) refuse(2, i, [x, y], true); return; }
        show(unpack(a.out, at));
        moved();
        ghost();
        say(told);
        if (!final) return;
        good = now;
        if (newest) { aim = null; said.textContent = movers[i].getAttribute('aria-label'); }
      });
    }
    // Says in words why there is no layout, and at rest takes the knot back to the last good one.
    function refuse(why, i, to, final) {
      if (!final) { ghost(i, to); say(`${WHY[why]}.`, true); return; }
      aim = null;
      ghost();
      say(`${WHY[why]}, so it went back.`, true);
      if (now === good) return;
      // The last answer on screen has not been checked yet. Rest there if it passes.
      ask(now.at, true, (a, newest) => {
        if (!newest) return;
        if (a.code || !a.legal) return show(good);
        show(unpack(a.out, now.at));
        good = now;
      });
    }

    const fit = () => {
      const m = el('g', {}, svg).getScreenCTM();
      svg.lastChild.remove();
      scale = Math.hypot(m.a, m.b);
      faces.forEach((f, i) => f.halo.setAttribute('r', knots[i].r + 4.5 / scale));
      const thin = (turn ? 1.2 : 1.5) / scale;
      wires.forEach((w, k) => w.setAttribute('stroke-width', k === picked ? thin * 1.9 : thin));
      measure();
    };
    svg.setAttribute('viewBox', (turn ? [0, -PIN, H, W + 2 * PIN] : [-PIN - 14, 0, W + 2 * PIN + 28, H]).join(' '));
    const watch = new ResizeObserver(fit);
    watch.observe(box);
    document.fonts.ready.then(() => { if (!stop.signal.aborted) measure(); }); // the words change size when the font loads

    // One wire, from pin to pin.
    let last = 0;
    function pick(k) {
      if (k < 0 && picker.matches(':focus-visible')) return;
      if (k === picked) return;
      picked = k;
      svg.classList.toggle('picked', k >= 0);
      wires.forEach((w, i) => w.classList.toggle('on', i === k));
      if (k >= 0) {
        const over = now.above.filter((n) => k < n).length;
        last = k;
        picker.value = k + 1;
        picker.setAttribute('aria-valuetext', `Wire ${k + 1} of ${left.length}. ${turn ? 'Left of' : 'Above'} ${over} knots, ${turn ? 'right of' : 'below'} ${knots.length - over}`);
      }
      fit();
    }
    const spotIn = (layer) => (e) => { const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(layer.getScreenCTM().inverse()); return [p.x, p.y]; };
    const spot = spotIn(under);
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

    let grip = null, lifted = -1;
    const lift = (i) => { lifted = i; faces.forEach((f, j) => f.g.classList.toggle('held', j === i)); };
    on(svg, 'pointermove', (e) => { if (e.pointerType === 'mouse' && !grip) pick(e.target.closest('.knot, .hit') || lifted >= 0 ? -1 : closest(spot(e))); });
    on(svg, 'pointerleave', (e) => { if (e.pointerType === 'mouse') pick(-1); });
    // Dragging is not the only way: tap a knot, then tap where it should go. Other taps pick a wire.
    on(svg, 'click', (e) => {
      if (e.target.closest('.knot, .hit')) return;
      if (lifted >= 0) { const i = lifted; lift(-1); return move(i, spot(e), true); }
      const k = closest(spot(e));
      pick(k === picked && e.pointerType !== 'mouse' ? -1 : k);
    });
    on(picker, 'focus', () => pick(last));
    on(picker, 'blur', () => pick(-1));
    on(picker, 'input', () => pick(picker.value - 1));
    on(picker, 'keydown', (e) => {
      const to = e.altKey || e.ctrlKey || e.metaKey ? undefined : { ArrowDown: picked + 1, ArrowRight: picked + 1, ArrowUp: picked - 1, ArrowLeft: picked - 1, PageDown: picked + 10, PageUp: picked - 10, Home: 0, End: left.length - 1 }[e.key];
      if (to !== undefined) { e.preventDefault(); pick(Math.max(0, Math.min(left.length - 1, to))); }
    });

    // The same knots can be dragged in the main drawing and in the third picture. The picture
    // does not follow, so there a knot can only go as far as the picture shows.
    function grab({ g, hit }, i, where, picture) {
      const bound = ([x, y]) => {
        if (!picture) return [x, y];
        const [p, q] = spin(x, y), [a, b] = views[2], r = knots[i].r + 1, [p0, q0] = spin(...grip.start), clamp = (v, lo, hi, was) => Math.max(Math.min(lo, was), Math.min(Math.max(hi, was), v));
        return spin(clamp(p, a + r, a + spans[2] - r, p0), clamp(q, b + r, b + tall - r, q0));
      };
      const to = (e) => { const p = where(e); return bound([p[0] - grip.off[0], p[1] - grip.off[1]]); };
      for (const part of [g, hit]) {
        on(part, 'pointerdown', (e) => {
          if (e.button || grip) return;
          touched = true;
          pick(-1);
          const p = where(e);
          grip = { start: now.at[i], off: [p[0] - shown.at[i][0], p[1] - shown.at[i][1]], from: [e.clientX, e.clientY], slid: false };
          part.setPointerCapture(e.pointerId);
          g.classList.add('held');
          hold = picture;
        });
        on(part, 'pointermove', (e) => {
          if (!grip || !part.hasPointerCapture(e.pointerId)) return;
          if (Math.hypot(e.clientX - grip.from[0], e.clientY - grip.from[1]) > 4) grip.slid = true;
          if (grip.slid) move(i, to(e), false);
        });
        on(part, 'pointerup', (e) => {
          if (!grip) return;
          const { slid } = grip, end = slid && to(e);
          grip = null;
          g.classList.remove('held');
          if (slid) { lift(-1); move(i, end, true); } else if (!picture) lift(lifted === i ? -1 : i);
          movers[i].focus({ preventScroll: true });
        });
        on(part, 'pointercancel', () => { if (!grip) return; const { slid } = grip; grip = null; g.classList.remove('held'); if (slid && aim) move(i, aim.to, true); });
        on(part, 'touchstart', (e) => e.preventDefault(), { passive: false });
      }
    }
    movers.forEach((b, i) => {
      on(b, 'focus', () => { touched = true; faces[i].g.classList.toggle('near', b.matches(':focus-visible')); });
      on(b, 'blur', () => faces[i].g.classList.remove('near'));
      on(b, 'keydown', (e) => {
        const way = { ArrowDown: [0, 1], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowLeft: [-1, 0] }[e.key];
        if (!way || e.altKey || e.ctrlKey || e.metaKey) return;
        e.preventDefault();
        const far = e.shiftKey ? 16 : 4, [x, y] = spin(...way), from = aim?.i === i ? aim.to : now.at[i];
        hold = false;
        move(i, [from[0] + x * far, from[1] + y * far], true);
      });
    });

    rest(); tell(); explain(); fit(); ghost();
    // Knots can be moved once the router has loaded. Without it, the page is a drawing.
    solver.ready(() => {
      if (stop.signal.aborted) return;
      document.documentElement.classList.add('live');
      movers.forEach((b) => { b.hidden = false; });
      faces.forEach((f, i) => { f.g.classList.add('grab'); f.hit.classList.add('grab'); grab(f, i, spot, false); });
      steps[2].discs.forEach((f, i) => { f.g.classList.add('grab'); f.hit.classList.add('grab'); grab(f, i, spotIn(steps[2].u), true); });
    });

    // Once: the wires are drawn from chip to chip, then the big knot slides a little and comes back.
    if (!calm.matches && !draw.done) {
      wires.forEach((w, k) => {
        const long = w.getTotalLength();
        w.animate([{ strokeDasharray: `${long} ${long}`, strokeDashoffset: long }, { strokeDasharray: `${long} ${long}`, strokeDashoffset: 0 }], { duration: 950, delay: k * 8, easing: 'cubic-bezier(.5,0,.3,1)', fill: 'backwards' });
      });
      setTimeout(() => solver.ready(() => {
        if (touched || stop.signal.aborted) return;
        const at = opening.at.map((p, i) => (i ? p : [p[0], p[1] + 14]));
        ask(at, true, (a) => {
          if (touched || a.code || !a.legal) return;
          show(unpack(a.out, at));
          setTimeout(() => { if (!touched && !stop.signal.aborted) show(opening); }, 450);
        });
      }), 1900);
    }
    draw.done = true;

    return () => { stop.abort(); watch.disconnect(); cancelAnimationFrame(ease); solver.drop(); };
  }

  let undo = null;
  const load = () => { undo?.(); undo = draw(window.LAYOUTS[narrow.matches ? 'tall' : 'wide'], narrow.matches); };
  narrow.addEventListener('change', load);
  load();
  const script = Object.assign(document.createElement('script'), { src: 'router.js' });
  script.onload = () => solver.start(window.ROUTER);
  document.body.append(script);
})();
