// Capture the real app, scene by scene: each card's markup at the size it has when
// its scene is the active one. Chromium then renders the same HTML, so the only
// difference left is the engine.
//
//   node capture.mjs http://127.0.0.1:8420 real
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const url = process.argv[2] || 'http://127.0.0.1:8420';
const outDir = process.argv[3] || 'real';
mkdirSync(outDir, { recursive: true });

const CHROME = 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe';
const PORT = 9541;

const chrome = spawn(CHROME, [
  '--headless=new', '--disable-gpu', '--no-first-run', '--no-default-browser-check',
  '--hide-scrollbars', '--force-device-scale-factor=1',
  '--remote-debugging-port=' + PORT,
  '--user-data-dir=C:/Core/IA-Local/temp/corion/chrome-real',
  '--window-size=1600,1200', 'about:blank',
], { stdio: 'ignore' });

let version = null;
for (let i = 0; i < 150 && !version; i++) {
  try { version = await (await fetch('http://127.0.0.1:' + PORT + '/json/version')).json(); }
  catch { await new Promise((r) => setTimeout(r, 100)); }
}
if (!version) { chrome.kill(); console.error('chrome did not start'); process.exit(1); }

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
await send('Runtime.enable', {}, session);
await send('Emulation.setDeviceMetricsOverride', { width: 1600, height: 1200, deviceScaleFactor: 1, mobile: false }, session);

await send('Page.navigate', { url }, session);
// The SPA has to boot, fetch state and build the scene bar.
await new Promise((r) => setTimeout(r, 7000));

const pageInfo = await send('Runtime.evaluate', {
  expression: '(function(){var w=window.__wc;if(!w)return {scenes:[]};return {scenes:Object.keys(w._scenes||{}),active:w._activeScene};})()',
  returnByValue: true,
}, session);
const info = pageInfo.result?.result?.value || { scenes: [] };
console.log('scenes: ' + info.scenes.join(', '));

const collected = await send('Runtime.evaluate', {
  expression: '(function(){var out=[];for(var i=0;i<document.styleSheets.length;i++){try{var rules=document.styleSheets[i].cssRules;for(var j=0;j<rules.length;j++){var text=rules[j].cssText||"";if(/^@(keyframes|-webkit-keyframes|media|supports|font-face)/.test(text))continue;out.push(text);}}catch(e){}}var b=getComputedStyle(document.body);return {css:out.join(String.fromCharCode(10)),bodyBg:b.backgroundColor,bodyFont:b.fontFamily,bodyColor:b.color};})()',
  returnByValue: true,
}, session);
const style = collected.result?.result?.value;
if (!style) {
  console.error('no styles:', JSON.stringify(collected.result && collected.result.exceptionDetails && collected.result.exceptionDetails.text));
  console.error(JSON.stringify(collected.result && collected.result.result && collected.result.result.description || {}).slice(0, 300));
  process.exit(1);
}

const byId = new Map();
const scenes = [info.active, ...info.scenes.filter((id) => id !== info.active)].filter(Boolean);
for (const sceneId of scenes) {
  await send('Runtime.evaluate', {
    expression: 'window.__wc && window.__wc.switchScene(' + JSON.stringify(sceneId) + ')',
  }, session);
  await new Promise((r) => setTimeout(r, 2500));
  const cards = await send('Runtime.evaluate', {
    expression: '(function(){var out=[];document.querySelectorAll(".widget-extension").forEach(function(c){var id=[...c.classList].find(function(x){return x.indexOf("ext-")===0});if(!id)return;var r=c.getBoundingClientRect();if(r.width<8||r.height<8)return;out.push({id:id.slice(4),width:c.offsetWidth,height:c.offsetHeight,html:c.outerHTML,body:(c.querySelector(".widget-body")||c).innerHTML.length});});return out;})()',
    returnByValue: true,
  }, session);
  const list = cards.result?.result?.value || [];
  let best = 0;
  for (const card of list) {
    const previous = byId.get(card.id);
    if (!previous || card.body > previous.body) { byId.set(card.id, card); }
    best = Math.max(best, card.body);
  }
  console.log('scene ' + sceneId + ': ' + list.length + ' cards, largest body ' + best);
}

const manifest = [];
for (const card of byId.values()) {
  const page = '<!doctype html><html><head><meta charset="utf-8"><style>' + style.css + '</style></head>' +
    '<body style="margin:0;background:' + style.bodyBg + ';font-family:' + style.bodyFont + ';color:' + style.bodyColor + '">' +
    card.html + '</body></html>';
  writeFileSync(join(outDir, card.id + '.html'), page);
  manifest.push({ id: card.id, width: card.width, height: card.height });
  console.log('real ' + card.id + ' ' + card.width + 'x' + card.height + ' body ' + card.body);
}
writeFileSync(join(outDir, 'manifest.json'), JSON.stringify(manifest, null, 1));
console.log(manifest.length + ' cards captured');

ws.close();
chrome.kill();