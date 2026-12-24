// Writes the two files the page needs besides its own code:
//   layouts.js  the layout it opens with, for wide and for tall screens, routed and checked here
//   router.js   the router and the checker, compiled for the browser by crates/woodgrain-web
// Then it draws what a page without JavaScript shows: stills/*.svg, the numbers in index.html, and
// the wires that compare the two routers' times. Last comes preview.png, the picture that a link to
// the page shows. Those parts need Chrome.
// Run from the top of the repo:
//   cargo build --release -p woodgrain-cli
//   rustup target add wasm32-unknown-unknown
//   node site/make.mjs
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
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

// The times, as wires. For each number of obstacles, the median of the rubber band's time over
// WoodGrain's, from bench/results/bench.md (`woodgrain bench report`).
const RATIOS = [['0 or 1 knots', 1.1], ['2 to 5 knots', 2.8], ['10 knots', 13.9], ['20 knots', 21.0]];
function lead({ name, wide, margin, chip, unit, run, fold, below }) {
  const x = chip + 14, r = fold / 2, out = [];
  let y = 24;
  const pin = (px, py) => `<rect class="pin" x="${px}" y="${py - 2}" width="14" height="4"/>`;
  RATIOS.forEach(([count, ratio], i) => {
    out.push(`<text class="on" x="${margin}" y="${y + 14}">${count}</text>`, pin(chip, y), `<path class="wire" d="M${x} ${y}h${unit}"/>`, pin(x + unit, y));
    if (!i) out.push(`<text x="${x + unit + (below ? 22 : 24)}" y="${y}">WoodGrain</text>`);
    y += 28;
    // Runs to and fro, joined by half circles, until the length is used up.
    const first = y;
    let d = `M${x} ${y}`, rest = ratio * unit, way = 1, px = x;
    out.push(pin(chip, y));
    for (;;) {
      const go = Math.min(run, rest);
      d += `h${+(way * go).toFixed(3)}`; px += way * go; rest -= go;
      if (rest < 1e-6) break;
      if (rest < Math.PI * r) throw new Error('the wire ends inside a turn: change the run');
      d += `a${r} ${r} 0 0 ${way > 0 ? 1 : 0} 0 ${fold}`; y += fold; rest -= Math.PI * r; way = -way;
    }
    out.push(`<path class="wire" data-times="${ratio}" d="${d}"/>`, pin(way > 0 ? px : px - 14, y));
    const words = `${i || below ? '' : 'rubber band, '}${ratio.toFixed(1)} times as long`;
    if (below && !i) out.push(`<text x="${px + 22}" y="${y}">rubber band</text>`);
    if (below) out.push(`<text x="${x}" y="${(y += 24)}">${words}</text>`);
    else out.push(`<text x="${y > first ? x + run + r + 16 : px + 24}" y="${(first + y) / 2}">${words}</text>`);
    y += below ? 44 : 56;
  });
  const high = y - (below ? 20 : 32);
  const label = `Each router's time drawn as a wire. The rubber band takes ${RATIOS.map(([c, n]) => `${n.toFixed(1)} times as long as WoodGrain with ${c}`).join(', ')}. These are medians.`;
  return `<svg class="${name}" role="img" aria-label="${label}" width="${wide}" height="${high}" viewBox="0 0 ${wide} ${high}"><rect class="chip" width="${chip}" height="${high}"/>${out.join('')}</svg>`;
}
const page = new URL('index.html', import.meta.url);
let html = readFileSync(page, 'utf8');
const swap = (from, to) => { if (!from.test(html)) throw new Error(`index.html has no ${from}`); html = html.replace(from, to); };
swap(/(<!-- lead[^>]*-->)[^]*?(<!-- \/lead -->)/, (_, a, b) => a
  + lead({ name: 'w', wide: 850, margin: 40, chip: 184, unit: 150, run: 420, fold: 12 })
  + lead({ name: 't', wide: 320, margin: 20, chip: 144, unit: 40, run: 136, fold: 10, below: true }) + b);
writeFileSync(page, html);

// The page draws its own stills: Chrome opens it and hands back what it drew.
const chrome = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome';
const seen = {};
for (const [name, size] of [['wide', '1440,900'], ['tall', '500,900']]) {
  // Chrome now and then fails to start, so it gets three tries.
  for (let left = 3; !seen[name]; left--) {
    try {
      seen[name] = execFileSync(chrome, ['--headless', '--disable-gpu', '--force-prefers-reduced-motion', '--allow-file-access-from-files', `--user-data-dir=${join(folder, name + left)}`, `--window-size=${size}`, '--dump-dom', page.href], { maxBuffer: 1e9, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] });
    } catch (e) { if (left === 1) throw e; }
  }
}
const LOOK = `.wire,.gap,.ring,.halo,.ghost{fill:none}.wire{stroke:#A4441B;stroke-linejoin:round}.chip,.pin,.body,.count{fill:#15211C}.ring{stroke:#E6EBE6}.gap{stroke:#15211C;stroke-width:2px;vector-effect:non-scaling-stroke}.hit,.halo,.ghost,.hint{display:none}.apart{font-family:Archivo,Helvetica,Arial,sans-serif;font-weight:640;text-anchor:middle;dominant-baseline:central;fill:#15211C}.count{font-family:Archivo,Helvetica,Arial,sans-serif;font-weight:640;text-anchor:middle;dominant-baseline:central}.count.in{fill:#E6EBE6}.at0 .wire,.at1 .wire:not(.in),.at0 .gap,.at2 .gap{display:none}.close .wire{stroke:#D3A48F}.close .wire.on{stroke:#A4441B}`;
mkdirSync(new URL('stills', import.meta.url), { recursive: true });
const still = (name, svg) => writeFileSync(new URL(`stills/${name}.svg`, import.meta.url), svg.replace('<svg ', '<svg xmlns="http://www.w3.org/2000/svg" ').replace(/>/, `><style>${LOOK}</style>`) + '\n');
for (const name of ['wide', 'tall']) {
  const cut = (start) => { const at = seen[name].indexOf(start); if (at < 0) throw new Error(`nothing drawn at ${start}`); const from = seen[name].indexOf('<svg', at); return seen[name].slice(from, seen[name].indexOf('</svg>', from) + 6); };
  still(`hero-${name}`, cut('id="wires"'));
  still(`close-${name}`, cut('class="close"').replace('<svg ', '<svg class="close" '));
  if (name === 'wide') for (const k of [0, 1, 2]) still(`step-${k + 1}-wide`, cut('class="stage"').replace('class="at0"', `class="at${k}"`));
  else seen.tall.split('class="proof"').slice(1).forEach((_, k) => { const part = seen.tall.split('class="proof"')[k + 1], from = part.indexOf('<svg'); still(`step-${k + 1}-tall`, part.slice(from, part.indexOf('</svg>', from) + 6)); });
}
// Numbers in the text: what the page wrote for each kind of screen.
const found = (name, key) => seen[name].match(new RegExp(`<b data-${key}="">([^<]+)</b>`))[1];
html = html.replace(/<b data-([a-z]+)>.*?<\/b>/g, (_, key) => `<b data-${key}><span class="w">${found('wide', key)}</span><span class="t">${found('tall', key)}</span></b>`);
writeFileSync(page, html);

// The picture for links: the opening layout with the headline in the corner it leaves open.
const headline = html.match(/<h1>.*?<\/h1>/)[0];
const card = join(folder, 'preview.html');
writeFileSync(card, `<!doctype html><meta charset="utf-8"><base href="${new URL('.', import.meta.url)}"><style>
@font-face { font-family: Archivo; src: url(archivo.woff2) format("woff2"); font-weight: 100 900; font-stretch: 62% 125%; }
body { margin: 0; width: 1200px; height: 630px; position: relative; overflow: hidden; background: #E6EBE6; color: #15211C; }
h1 { position: absolute; left: 40px; top: 32px; margin: 0; font: 640 50px/1.04 Archivo; font-stretch: 112%; letter-spacing: -.022em; }
svg { position: absolute; left: 0; bottom: 0; width: 1200px; height: 540px; overflow: visible; }
</style>${readFileSync(new URL('stills/hero-wide.svg', import.meta.url), 'utf8')}${headline}`);
execFileSync(chrome, ['--headless', '--disable-gpu', '--hide-scrollbars', '--allow-file-access-from-files', '--force-device-scale-factor=1', `--user-data-dir=${join(folder, 'preview')}`, '--window-size=1200,630', '--virtual-time-budget=3000', `--screenshot=${new URL('preview.png', import.meta.url).pathname}`, `file://${card}`], { stdio: 'ignore' });
