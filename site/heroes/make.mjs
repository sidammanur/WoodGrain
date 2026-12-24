// Routes one frame for every place the knot can rest, and checks the numbers the page draws.
//   node make.mjs <path to woodgrain>
import { execFile } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const tool = process.argv[2] ?? '../../target/release/woodgrain';
const base = JSON.parse(readFileSync(new URL('problem.json', import.meta.url)));
const FRAMES = 61, KNOT = 0, GRID = 100; // the page draws in tenths of a micrometre
const folder = mkdtempSync(join(tmpdir(), 'heroes-'));
const run = (...args) => new Promise((done, fail) =>
  execFile(tool, args, { maxBuffer: 1e9 }, (e, out, err) => (e ? fail(new Error(err)) : done(out))));

// The knot's path: down through the bundle, bowing a little.
const place = (i) => {
  const t = i / (FRAMES - 1);
  return { x: Math.round(350 + 24 * Math.sin(Math.PI * 2 * (t - 0.08))) * 1000, y: Math.round(92 + 236 * t) * 1000 };
};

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

async function frame(i) {
  const q = structuredClone(base);
  Object.assign(q.obstacles[KNOT].circle, place(i));
  const file = (name, v) => { const f = join(folder, `${name}-${i}.json`); writeFileSync(f, JSON.stringify(v)); return f; };
  const routed = JSON.parse(await run('route', file('problem', q)));
  const wires = routed.wires.map((w) => thin(w).map((p) => ({ x: Math.round(p.x / GRID) * GRID, y: Math.round(p.y / GRID) * GRID })));
  // Routed with 200 nm to spare between wires and 100 elsewhere, so the thinned and rounded wires still pass the real rules.
  const rules = { ...q, pitch: q.pitch - 200, obstacle_clearance: q.obstacle_clearance - 100, edge_clearance: q.edge_clearance - 100 };
  const said = await run('check', file('rules', rules), file('layout', { wires }));
  if (said.trim() !== 'legal') throw new Error(`frame ${i}: ${said}`);
  return { knot: place(i), wires };
}

const frames = [];
let next = 0;
await Promise.all(Array.from({ length: 4 }, async () => { for (let i; (i = next++) < FRAMES;) frames[i] = await frame(i); }));

// Each wire is x, y, then steps, in tenths of a micrometre.
const pack = (w) => w.flatMap((p, i) => [(p.x - (i ? w[i - 1].x : 0)) / GRID, (p.y - (i ? w[i - 1].y : 0)) / GRID]).join(' ');
const um = (c) => ({ x: c.x / 1000, y: c.y / 1000, r: c.r / 1000 });
const data = {
  width: base.width / 1000, height: base.height / 1000,
  left: base.left.map((y) => y / 1000), right: base.right.map((y) => y / 1000),
  knot: { r: base.obstacles[KNOT].circle.r / 1000 },
  others: base.obstacles.filter((_, i) => i !== KNOT).map((o) => um(o.circle)),
  frames: frames.map((f) => ({ x: f.knot.x / 1000, y: f.knot.y / 1000, wires: f.wires.map(pack).join('|') })),
};
writeFileSync(new URL('frames.js', import.meta.url), `// Made by make.mjs. Every frame passed the exact checker at 3.9 um pitch and 3.4 um from obstacles.\nwindow.FRAMES = ${JSON.stringify(data)};\n`);
console.log(`${FRAMES} frames routed and checked, 0 failed`);
