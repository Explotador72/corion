// Screenshot a local file in Chromium: the target Corion has to match.
import { spawn } from 'node:child_process';
import { tmpdir } from 'node:os';
import { existsSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const file = process.argv[2];
const out = process.argv[3] || 'page.ref.png';
const [width, height] = (process.argv[4] || '1440x900').split('x').map(Number);
if (!file || !existsSync(file)) {
  console.error('missing file');
  process.exit(1);
}

const CHROME = 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
const PORT = 9500 + (process.pid % 400);
const chrome = spawn(CHROME, [
  '--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check',
  '--hide-scrollbars', '--force-device-scale-factor=1',
  `--remote-debugging-port=${PORT}`,
  // One profile per run: a Chrome that dies without cleaning leaves a lock behind, and the
  // next capture waits on it forever. It lives outside the repository, because a profile
  // holds cookies and keys and must never be committable.
  `--user-data-dir=${tmpdir().replace(/\\/g, '/')}/corion-chrome-page-${process.pid}`,
  `--window-size=${width},${height}`, 'about:blank',
], { stdio: 'ignore' });

let version = null;
for (let i = 0; i < 150 && !version; i++) {
  try { version = await (await fetch(`http://127.0.0.1:${PORT}/json/version`)).json(); }
  catch { await new Promise((r) => setTimeout(r, 100)); }
}
if (!version) { chrome.kill(); process.exit(1); }

const ws = new WebSocket(version.webSocketDebuggerUrl);
await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = reject; });
let nextId = 0;
const pending = new Map();
ws.onmessage = (event) => {
  const message = JSON.parse(event.data);
  if (message.id && pending.has(message.id)) { pending.get(message.id)(message); pending.delete(message.id); }
};
const send = (method, params = {}, sessionId) => new Promise((resolve) => {
  const id = ++nextId; pending.set(id, resolve);
  ws.send(JSON.stringify({ id, method, params, sessionId }));
});

const target = await send('Target.createTarget', { url: 'about:blank' });
const attached = await send('Target.attachToTarget', { targetId: target.result.targetId, flatten: true });
const session = attached.result.sessionId;
await send('Page.enable', {}, session);
await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false }, session);
// The engine paints a still frame, so the reference is taken in the state the page
// itself declares for reduced motion: its own CSS turns the animations off.
await send('Emulation.setEmulatedMedia', {
  features: [
    { name: 'prefers-reduced-motion', value: 'reduce' },
    { name: 'prefers-color-scheme', value: 'dark' },
  ],
}, session);
await send('Page.navigate', { url: pathToFileURL(file).href }, session);
await new Promise((r) => setTimeout(r, 3000));
const shot = await send('Page.captureScreenshot', { format: 'png', fromSurface: true }, session);
if (shot.result?.data) {
  writeFileSync(out, Buffer.from(shot.result.data, 'base64'));
  console.log(out);
}
ws.close();
chrome.kill();
