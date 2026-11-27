// Reference renderer: Chromium draws the same DOM the engine drew, at the same
// size, so the diff is layout and paint only (not scripting).
//
//   node shot.mjs <audit dir> <out dir> [WxH]
import { createServer } from 'node:http';
import { readFileSync, readdirSync, mkdirSync, writeFileSync, existsSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { join, basename } from 'node:path';

const auditDir = process.argv[2] || 'audit';
const outDir = process.argv[3] || 'ref';
const size = (process.argv[4] || '320x220').split('x').map(Number);
const [width, height] = size;
mkdirSync(outDir, { recursive: true });

const pages = readdirSync(auditDir).filter((name) => name.endsWith('.dom.html'));
if (pages.length === 0) {
  console.error('no .dom.html files: run the audit first');
  process.exit(1);
}

const CHROME = 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
const DEBUG_PORT = 9531;

const server = createServer((req, res) => {
  const path = decodeURIComponent(new URL(req.url, 'http://127.0.0.1').pathname).slice(1);
  const file = join(auditDir, path);
  if (!existsSync(file)) {
    res.writeHead(404);
    res.end('missing');
    return;
  }
  res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
  res.end(readFileSync(file));
});

const port = await new Promise((resolve) => server.listen(0, () => resolve(server.address().port)));

const chrome = spawn(CHROME, [
  '--headless=new',
  '--disable-gpu',
  '--no-first-run',
  '--no-default-browser-check',
  '--hide-scrollbars',
  `--remote-debugging-port=${DEBUG_PORT}`,
  '--user-data-dir=C:/Core/IA-Local/temp/corion/chrome-ref',
  `--window-size=${width},${height}`,
  'about:blank',
], { stdio: 'ignore' });

let version = null;
for (let i = 0; i < 120 && !version; i++) {
  try {
    version = await (await fetch(`http://127.0.0.1:${DEBUG_PORT}/json/version`)).json();
  } catch {
    await new Promise((r) => setTimeout(r, 100));
  }
}
if (!version) {
  chrome.kill();
  server.close();
  console.error('chrome did not start');
  process.exit(1);
}

const ws = new WebSocket(version.webSocketDebuggerUrl);
await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = reject; });
let nextId = 0;
const pending = new Map();
ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  if (message.id && pending.has(message.id)) {
    pending.get(message.id)(message);
    pending.delete(message.id);
  }
};
const send = (method, params = {}, sessionId) => new Promise((resolve) => {
  const id = ++nextId;
  pending.set(id, resolve);
  ws.send(JSON.stringify({ id, method, params, sessionId }));
});

const target = await send('Target.createTarget', { url: 'about:blank' });
const attached = await send('Target.attachToTarget', { targetId: target.result.targetId, flatten: true });
const session = attached.result.sessionId;
await send('Page.enable', {}, session);
await send('Emulation.setDeviceMetricsOverride', {
  width, height, deviceScaleFactor: 1, mobile: false,
}, session);

for (const page of pages) {
  const name = basename(page, '.dom.html');
  await send('Page.navigate', { url: `http://127.0.0.1:${port}/${encodeURIComponent(page)}` }, session);
  await new Promise((r) => setTimeout(r, 700));
  const shot = await send('Page.captureScreenshot', { format: 'png', fromSurface: true }, session);
  if (shot.result?.data) {
    writeFileSync(join(outDir, `${name}.png`), Buffer.from(shot.result.data, 'base64'));
    console.log(`ref ${name}.png`);
  } else {
    console.error(`failed ${name}: ${JSON.stringify(shot.error || {})}`);
  }
}

ws.close();
chrome.kill();
server.close();
