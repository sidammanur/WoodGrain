// Routes one layout for every place the big knot can rest, checks the numbers the page draws,
// and counts the wires above each knot. Writes wide.js (desktop) and tall.js (phone).
//   node make.mjs <path to woodgrain> [wide|tall]
import { execFile } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const tool = process.argv[2] ?? '../target/release/woodgrain';
const FRAMES = 61, KNOT = 0, GRID = 100; // the page draws in tenths of a micrometre
const folder = mkdtempSync(join(tmpdir(), 'site-'));
const run = (...args) => new Promise((done, fail) =>
  execFile(tool, args, { maxBuffer: 1e9 }, (e, out, err) => (e ? fail(new Error(err)) : done(out))));

// Leaves out points that move the line by less than 20 nm.
function thin(w) {
  const keep = new Set([0, w.length - 1]);
  const cut = (a, b) => {
    let worst = 20, at = 0;
    const dx = w[b].x - w[a].x, dy = w[b].y - w[a].y, l = Math.hypot(dx, dy);
    for (let i = a + 1; i < b; i++) {
      const d = Math.abs((w[i].x - w[a].x) * dy - (w[i].y - w[a].y) * dx) / l;
      if (d > worst) [worst, at] = [d, i];
    }
    if (at) { keep.add(at); cut(a, at); cut(at, b); }
  };
  cut(0, w.length - 1);
  return w.filter((_, i) => keep.has(i));
}

// Wires above a knot. Wires keep their order, so these must be the first ones.
// This reads each wire's first crossing, which is its only one: no wire here turns back.
function above(wires, c) {
  const over = wires.map((w) => {
    const i = w.findIndex((p) => p.x >= c.x), a = w[i - 1], b = w[i];
    return a.y + (b.y - a.y) * ((c.x - a.x) / (b.x - a.x)) < c.y;
  });
  const n = over.filter(Boolean).length;
  if (over.some((o, k) => o !== k < n)) throw new Error('wires out of order');
  return n;
}

// Where a small knot's number fits beside it, clear of every wire and knot in every frame.
function labelSpot(k, frames, circles, box) {
  let best = { room: -Infinity };
  const c = circles(0)[k];
  for (let turn = 0; turn < 360; turn += 5) for (let far = 1; far < 14; far += 1) {
    const u = [Math.cos(turn * Math.PI / 180), Math.sin(turn * Math.PI / 180)];
    // Distance from the centre at which a box of this size clears the knot in this direction.
    const reach = c.r / 1000 + far + Math.abs(u[0]) * box[0] / 2 + Math.abs(u[1]) * box[1] / 2;
    const at = [c.x / 1000 + u[0] * reach, c.y / 1000 + u[1] * reach];
    const gap = (x, y) => Math.hypot(Math.max(Math.abs(x - at[0]) - box[0] / 2, 0), Math.max(Math.abs(y - at[1]) - box[1] / 2, 0));
    let room = Infinity;
    for (let f = 0; f < frames.length && room > best.room; f++) {
      circles(f).forEach((o, i) => { room = Math.min(room, gapTo(at, box, o) - (i === k ? -1 : 0)); });
      for (const w of frames[f]) for (let i = 1; i < w.length && room > best.room; i++) {
        const a = w[i - 1], b = w[i];
        if (Math.min(a.x, b.x) / 1000 > at[0] + 30 || Math.max(a.x, b.x) / 1000 < at[0] - 30) continue;
        const n = Math.ceil(Math.hypot(a.x - b.x, a.y - b.y) / 1000) || 1;
        for (let s = 0; s <= n; s++) room = Math.min(room, gap((a.x + (b.x - a.x) * s / n) / 1000, (a.y + (b.y - a.y) * s / n) / 1000));
      }
    }
    if (room > best.room) best = { room, at };
  }
  return best;
}
const gapTo = (at, box, o) => Math.hypot(Math.max(Math.abs(o.x / 1000 - at[0]) - box[0] / 2, 0), Math.max(Math.abs(o.y / 1000 - at[1]) - box[1] / 2, 0)) - o.r / 1000;

// The tightest gap that wires run through between the big knot and a neighbor whose centre is
// within 125 um: [neighbor, wires, room].
// Room is one clearance at each end and one pitch between wires.
function tightest(wires, knots, { obstacle_clearance, wire_width, pitch }) {
  const D = obstacle_clearance + wire_width / 2, a = knots[KNOT], n = above(wires, a);
  const side = (p, q, r) => Math.sign((q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x));
  let best = null;
  knots.forEach((b, k) => {
    if (k === KNOT) return;
    const far = Math.hypot(a.x - b.x, a.y - b.y), gap = far - a.r - b.r, need = Math.abs(n - above(wires, b));
    if (gap < 2000) throw new Error('knots too close');
    if (!need || far > 125000) return;
    // Skip it if another knot stands in between, or if a wire crosses the gap and comes back.
    if (knots.some((o, i) => i !== k && i !== KNOT && Math.abs((b.x - a.x) * (o.y - a.y) - (b.y - a.y) * (o.x - a.x)) / far < o.r + 2000
      && (o.x - a.x) * (b.x - a.x) + (o.y - a.y) * (b.y - a.y) > 0 && Math.hypot(o.x - a.x, o.y - a.y) < far)) return;
    let crossings = 0;
    for (const w of wires) for (let i = 1; i < w.length; i++)
      if (side(a, b, w[i - 1]) !== side(a, b, w[i]) && side(w[i - 1], w[i], a) !== side(w[i - 1], w[i], b)) crossings++;
    if (crossings !== need) return;
    const room = gap < 2 * D ? 0 : Math.floor((gap - 2 * D) / pitch) + 1;
    if (need > room) throw new Error('more wires than fit');
    if (!best || room - need < best[2] - best[1]) best = [k, need, room];
  });
  if (!best) throw new Error('no gap to show');
  return best;
}

async function make(name, { path, box, inside, START }) {
  const base = JSON.parse(readFileSync(new URL(`${name}.json`, import.meta.url)));
  const place = (i) => path(i / (FRAMES - 1)).map((v) => Math.round(v) * 1000);
  const circles = (i) => base.obstacles.map((o, k) => (k === KNOT ? { ...o.circle, x: place(i)[0], y: place(i)[1] } : o.circle));
  const frames = [];
  let next = 0;
  await Promise.all(Array.from({ length: 3 }, async () => {
    for (let i; (i = next++) < FRAMES;) {
      const q = { ...base, obstacles: circles(i).map((circle) => ({ circle })) };
      const file = (what, v) => { const f = join(folder, `${name}-${what}-${i}.json`); writeFileSync(f, JSON.stringify(v)); return f; };
      const routed = JSON.parse(await run('route', file('problem', q)).catch((e) => { throw new Error(`${name} ${i}: ${e.message}`); }));
      const wires = routed.wires.map((w) => thin(w).map((p) => ({ x: Math.round(p.x / GRID) * GRID, y: Math.round(p.y / GRID) * GRID })));
      // Routed with 200 nm to spare between wires and 100 elsewhere, so the thinned and
      // rounded wires still pass.
      const rules = { ...q, pitch: q.pitch - 200, obstacle_clearance: q.obstacle_clearance - 100, edge_clearance: q.edge_clearance - 100 };
      const said = await run('check', file('rules', rules), file('layout', { wires }));
      if (said.trim() !== 'legal') throw new Error(`${name} ${i}: ${said}`);
      frames[i] = wires;
    }
  }));

  const start = circles(START), counts = start.map((c) => above(frames[START], c));
  const gaps = frames.map((wires, i) => tightest(wires, circles(i), base));
  const pack = (w) => w.flatMap((p, i) => [(p.x - (i ? w[i - 1].x : 0)) / GRID, (p.y - (i ? w[i - 1].y : 0)) / GRID]).join(' ');
  const data = {
    width: base.width / 1000, height: base.height / 1000, start: START,
    left: base.left.map((y) => y / 1000), right: base.right.map((y) => y / 1000),
    knots: start.map((c, k) => {
      const spot = c.r / 1000 < inside ? labelSpot(k, frames, circles, box) : null;
      if (spot) console.log(name, 'knot', k, 'number clears everything by', spot.room.toFixed(1));
      return { x: c.x / 1000, y: c.y / 1000, r: c.r / 1000, label: spot?.at.map((v) => +v.toFixed(1)) };
    }),
    frames: frames.map((wires, i) => ({ at: place(i).map((v) => v / 1000), above: circles(i).map((c) => above(wires, c)), gap: gaps[i], wires: wires.map(pack).join('|') })),
  };
  writeFileSync(new URL(`${name}.js`, import.meta.url), `// Made by make.mjs. Every frame passed the exact checker at ${(base.pitch - 200) / 1000} um pitch and ${(base.obstacle_clearance - 100) / 1000} um from obstacles.\nwindow.LAYOUTS = ${JSON.stringify(data)};\n`);
  console.log(`${name}: ${FRAMES} layouts routed and checked, 0 failed. Numbers at the start: ${counts}`);
}

// The path goes down through the bundle, bowing a little. Boxes are the size of a small number,
// in micrometres of the drawing (the phone drawing is turned, so its box is too).
const bow = (x, by) => (t) => [x + by * Math.sin(Math.PI * 2 * (t - 0.08)), 92 + 236 * t];
// On a wide screen the knot starts where the opening beside it has room for the hint.
const sets = {
  wide: { path: bow(350, 24), box: [9.5, 7], inside: 14, START: 46 },
  tall: { path: bow(271, 2), box: [10, 16], inside: 11.5, START: 36 },
};
await Promise.all(Object.keys(sets).filter((n) => !process.argv[3] || n === process.argv[3]).map((n) => make(n, sets[n])));
