// Every element's geometry and computed type, straight from Chromium.
import { spawn } from 'node:child_process';
import { tmpdir } from 'node:os';
import { writeFileSync, existsSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const file = process.argv[2];
const out = process.argv[3] || 'chromium-dom.json';
const [width, height] = (process.argv[4] || '1440x900').split('x').map(Number);
if (!file || !existsSync(file)) { console.error('missing file'); process.exit(1); }

const CHROME = 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
const PORT = 9553;
const chrome = spawn(CHROME, [
  '--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check',
  '--hide-scrollbars', '--force-device-scale-factor=1',
  `--remote-debugging-port=${PORT}`,
  // Outside the repository: a browser profile holds cookies and keys.
  `--user-data-dir=${tmpdir().replace(/\\/g, '/')}/corion-chrome-dom`,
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
await send('Emulation.setEmulatedMedia', {
  features: [
    { name: 'prefers-reduced-motion', value: 'reduce' },
    { name: 'prefers-color-scheme', value: 'dark' },
  ],
}, session);
await send('Page.navigate', { url: pathToFileURL(file).href }, session);
await new Promise((r) => setTimeout(r, 3000));

const script = `(() => {
  const out = [];
  let index = 0;
  const walk = (element, path) => {
    const rect = element.getBoundingClientRect();
    const style = getComputedStyle(element);
    out.push({
      index: index++,
      path,
      tag: element.tagName.toLowerCase(),
      cls: element.getAttribute('class') || '',
      id: element.getAttribute('id') || '',
      x: Math.round(rect.x * 100) / 100,
      y: Math.round(rect.y * 100) / 100,
      w: Math.round(rect.width * 100) / 100,
      h: Math.round(rect.height * 100) / 100,
      fontSize: style.fontSize,
      fontFamily: style.fontFamily.split(",")[0].replace(/"/g, ""),
      letterSpacing: style.letterSpacing,
      marginTop: parseFloat(style.marginTop) || 0,
      marginBottom: parseFloat(style.marginBottom) || 0,
      paddingTop: parseFloat(style.paddingTop) || 0,
      paddingLeft: parseFloat(style.paddingLeft) || 0,
      fontWeight: style.fontWeight,
      fontStyle: style.fontStyle,
      textLength: element.textContent.trim().length,
      lineHeight: style.lineHeight,
      color: style.color,
      display: style.display,\n      svgChild: element.namespaceURI === 'http://www.w3.org/2000/svg' && element.tagName.toLowerCase() !== 'svg',
      text: (element.childNodes.length && element.firstChild && element.firstChild.nodeType === 3)
        ? element.textContent.trim().slice(0, 40) : ''
    });
    let child = 0;
    for (const node of element.children) walk(node, path + '/' + (child++));
  };
  walk(document.documentElement, '0');
  // The engine never lays out the head or the raw text elements, drops boxes that
  // collapse, and paints an <svg> as a leaf without laying out its shapes: the browser
  // list keeps the same elements so both compare by index.
  const visible = out.filter((element) => {
    if (['meta', 'title', 'style', 'link', 'script', 'head'].includes(element.tag)) return false;
    if (element.svgChild) return false;
    if (element.w === 0 && element.h === 0) return false;
    return true;
  });
  visible.forEach((element, index) => { element.index = index; });
  return JSON.stringify(visible);
})()`;

const evaluated = await send('Runtime.evaluate', { expression: script, returnByValue: true }, session);
if (evaluated.result?.result?.value) {
  writeFileSync(out, evaluated.result.result.value);
  console.log(`${out}: ${JSON.parse(evaluated.result.result.value).length} elements`);
}
ws.close();
chrome.kill();