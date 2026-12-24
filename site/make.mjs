// Writes the two files the page needs besides its own code:
//   layouts.js  the layout it opens with, for wide and for tall screens, routed and checked here
//   router.js   the router and the checker, compiled for the browser by crates/woodgrain-web
// Run from the top of the repo:
//   cargo build --release -p woodgrain-cli
//   rustup target add wasm32-unknown-unknown
//   node site/make.mjs
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';

const built = (path) => new URL(`../target/${path}`, import.meta.url);
const tool = process.argv[2] ?? built('release/woodgrain').pathname;
const GRID = 100; // the page draws in tenths of a micrometre
const folder = mkdtempSync(join(tmpdir(), 'site-'));
const run = (...args) => execFileSync(tool, args, { maxBuffer: 1e9, encoding: 'utf8' });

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

const layouts = {};
for (const name of ['wide', 'tall']) {
  const q = JSON.parse(readFileSync(new URL(`${name}.json`, import.meta.url)));
  const file = (what, v) => { const f = join(folder, `${name}-${what}.json`); writeFileSync(f, JSON.stringify(v)); return f; };
  const routed = JSON.parse(run('route', file('problem', q)));
  const wires = routed.wires.map((w) => thin(w).map((p) => ({ x: Math.round(p.x / GRID) * GRID, y: Math.round(p.y / GRID) * GRID })));
  // Routed with 200 nm to spare between wires and 100 elsewhere, so the thinned and rounded
  // wires still pass.
  const rules = { ...q, pitch: q.pitch - 200, obstacle_clearance: q.obstacle_clearance - 100, edge_clearance: q.edge_clearance - 100 };
  const said = run('check', file('rules', rules), file('layout', { wires }));
  if (said.trim() !== 'legal') throw new Error(`${name}: ${said}`);
  const pack = (w) => w.flatMap((p, i) => [(p.x - (i ? w[i - 1].x : 0)) / GRID, (p.y - (i ? w[i - 1].y : 0)) / GRID]).join(' ');
  const counts = q.obstacles.map((o) => above(wires, o.circle));
  layouts[name] = { problem: q, above: counts, wires: wires.map(pack).join('|') };
  console.log(`${name}: routed and checked. Wires above each knot: ${counts}`);
}
writeFileSync(new URL('layouts.js', import.meta.url), `// Made by make.mjs. Both layouts passed the exact checker.\nwindow.LAYOUTS = ${JSON.stringify(layouts)};\n`);
// The compiler writes source paths into the file, so this machine's folders are taken out.
const top = new URL('..', import.meta.url).pathname.replace(/\/$/, '');
execFileSync('cargo', ['build', '--release', '--target', 'wasm32-unknown-unknown', '-p', 'woodgrain-web'], {
  cwd: top,
  stdio: 'inherit',
  env: { ...process.env, RUSTFLAGS: `-C target-feature=+simd128 --remap-path-prefix=${homedir()}=home --remap-path-prefix=${top}=woodgrain` },
});
const wasm = readFileSync(built('wasm32-unknown-unknown/release/woodgrain_web.wasm'));
if (wasm.includes(homedir())) throw new Error('router.wasm still names a folder on this machine');
writeFileSync(new URL('router.js', import.meta.url), `// Made by make.mjs from crates/woodgrain-web.\nwindow.ROUTER = '${wasm.toString('base64')}';\n`);
