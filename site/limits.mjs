// Checks the page against its limits: words, links, height, first download, no outside requests,
// and nothing wider than the screen. Needs Chrome.
// Run from the top of the repo:
//   npm install --no-save playwright@1.66.1
//   node site/limits.mjs [folder]
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { extname, join, resolve } from 'node:path';
import { gzipSync } from 'node:zlib';
import { chromium } from 'playwright';

const folder = process.argv[2] ? resolve(process.argv[2]) : import.meta.dirname;
const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' };
const SCREENS = [[360, 740], [390, 844], [768, 1024], [1440, 900], [1920, 1080]];

const server = createServer((request, response) => {
  const path = new URL(request.url, 'http://localhost').pathname.replace(/\/$/, '/index.html');
  try {
    const body = readFileSync(join(folder, path));
    response.writeHead(200, { 'content-type': TYPES[extname(path)] ?? 'application/octet-stream' }).end(body);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise((ready) => server.listen(0, '127.0.0.1', ready));
const home = `http://127.0.0.1:${server.address().port}/`;
const browser = await chromium.launch({ channel: 'chrome' });
let failed = 0;

async function look([width, height]) {
  const page = await browser.newPage({ viewport: { width, height }, reducedMotion: 'reduce' });
  const wrong = [], files = new Map();
  page.on('pageerror', (e) => wrong.push(`error: ${e.message}`));
  page.on('console', (m) => m.type() === 'error' && wrong.push(`console: ${m.text()}`));
  page.on('request', (r) => /^https?:/.test(r.url()) && !r.url().startsWith(home) && wrong.push(`outside request: ${r.url()}`));
  page.on('response', async (r) => {
    if (!r.url().startsWith(home)) return;
    if (!r.ok()) return wrong.push(`${r.status()}: ${r.url()}`);
    const name = r.url().slice(home.length) || 'index.html';
    const body = readFileSync(join(folder, name));
    files.set(name, name.endsWith('.woff2') ? body.length : gzipSync(body).length);
  });
  await page.goto(home);
  await page.waitForSelector('.live', { timeout: 20000 });
  await page.evaluate(() => document.fonts.ready);
  const seen = await page.evaluate(() => ({
    words: document.body.innerText.split(/\s+/).filter((w) => /[\p{L}\p{N}]/u.test(w)).length,
    links: document.querySelectorAll('a, button:not(.reach *)').length,
    screens: document.documentElement.scrollHeight / innerHeight,
    sideways: document.documentElement.scrollWidth - innerWidth,
  }));
  // The router itself loads after the page is up, so it doesn't count toward the first download.
  const kilobytes = [...files].reduce((sum, [name, size]) => sum + (name === 'router.js' ? 0 : size), 0) / 1000;
  if (seen.words > 450) wrong.push(`${seen.words} words, limit 450`);
  if (seen.links > 12) wrong.push(`${seen.links} links and buttons, limit 12`);
  if (width === 1440 && seen.screens > 5.5) wrong.push(`${seen.screens.toFixed(2)} screens tall, limit 5.5`);
  if (seen.sideways > 0) wrong.push(`${seen.sideways} px wider than the screen`);
  if (kilobytes > 300) wrong.push(`${kilobytes.toFixed(0)} KB first download, limit 300`);
  console.log(`${width}x${height}: ${seen.words} words, ${seen.links} links and buttons, ${seen.screens.toFixed(2)} screens, ${kilobytes.toFixed(0)} KB`);
  for (const w of wrong) console.log(`  FAILED ${w}`);
  failed += wrong.length;
  await page.close();
}

try {
  await Promise.all(SCREENS.map(look));
} finally {
  await browser.close();
  server.close();
}
if (failed) process.exitCode = 1;
else console.log('within every limit');
