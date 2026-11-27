// Chromium renders each captured card at its natural size: the reference the engine
// has to match, same HTML and same CSS.
//
//   node shotreal.mjs real ref
import { createServer } from 'node:http';
import { readFileSync, readdirSync, mkdirSync, writeFileSync, existsSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { join, basename } from 'node:path';

const realDir = process.argv[2] || 'real';
const outDir = process.argv[3] || 'ref';
mkdirSync(outDir, { recursive: true });

const manifest = JSON.parse(readFileSync(join(realDir, 'manifest.json'), 'utf8'));
if (manifest.length === 0) {
  console.error('empty manifest');
  process.exit(1);
}

const CHROME = 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
const PORT = 9542;

const server = createServer((req, res) => {
  const path = decodeURIComponent(new URL(req.url, 'http://127.0.0.1').pathname).slice(1);
  const file = join(realDir, path);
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
  '--force-device-scale-factor=1',
  `--remote-debugging-port=${PORT}`,
  '--user-data-dir=C:/Core/IA-Local/temp/corion/chrome-shot',
  '--window-size=1600,1200',
  'about:blank',
], { stdio: 'ignore' });

let version = null;
for (let i = 0; i < 150 && !version; i++) {
  try {
    version = await (await fetch(`http://127.0.0.1:${PORT}/json/version`)).json();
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

for (const card of manifest) {
  await send('Emulation.setDeviceMetricsOverride', {
    width: Math.max(card.width, 32),
    height: Math.max(card.height, 32),
    deviceScaleFactor: 1,
    mobile: false,
  }, session);
  await send('Page.navigate', { url: `http://127.0.0.1:${port}/${encodeURIComponent(card.id)}.html` }, session);
  await new Promise((r) => setTimeout(r, 400));
  const shot = await send('Page.captureScreenshot', { format: 'png', fromSurface: true }, session);
  if (shot.result?.data) {
    writeFileSync(join(outDir, `${card.id}.png`), Buffer.from(shot.result.data, 'base64'));
    console.log(`ref ${card.id} ${card.width}x${card.height}`);
  } else {
    console.error(`failed ${card.id}`);
  }
}

ws.close();
chrome.kill();
server.close();
