// The notes Lasso leaves, across starts: the product build itself, started for real, in a
// window station of its own (`hidden.ps1`) and on a data folder of its own, never the user's.
// What `--editor-check` cannot do from inside one run: notes that wait when Recon starts, a
// start by Windows with no window shown, a broken note tried again by the next start, a Recon
// killed in the middle of taking fifteen in, and the bubbles read back by the next start; and
// letters really typed, which the engine's undo groups in its own way, around words that come
// into a bubble.
//
//   node host/checks/lasso-start.mjs <recon-host.exe, a build without stage0-checks> <scratch folder>
//
// The scratch folder is emptied first. Prints one line a check and ends with 1 when any failed.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { crc32, deflateSync } from 'node:zlib';

const [exe, scratch] = process.argv.slice(2).map((p) => resolve(p));
if (!exe || !scratch || !existsSync(exe)) throw new Error('usage: node lasso-start.mjs <recon-host.exe> <scratch folder>');
const here = dirname(fileURLToPath(import.meta.url));
const port = 9361;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let failures = 0;
const check = (name, ok, detail = '') => { if (!ok) failures += 1; console.log(`  ${ok ? 'pass' : 'FAIL'}  ${name}${detail ? `   ${detail}` : ''}`); };
const until = async (test, ms = 15000) => {
  const started = Date.now();
  let value = await test();
  while (!value && Date.now() - started < ms) { await sleep(20); value = await test(); }
  return value;
};

// ---------------------------------------------------------------- a Lasso
const chunk = (kind, body) => {
  const out = Buffer.alloc(12 + body.length);
  out.writeUInt32BE(body.length, 0);
  out.write(kind, 4, 'latin1');
  body.copy(out, 8);
  out.writeUInt32BE(crc32(out.subarray(4, 8 + body.length)), 8 + body.length);
  return out;
};
// An 8 bit RGB PNG, a different picture for every seed.
const picture = (width, height, seed) => {
  const rows = Buffer.alloc((width * 3 + 1) * height);
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      const at = y * (width * 3 + 1) + 1 + x * 3;
      rows[at] = (x + seed * 40) & 255; rows[at + 1] = (y * 2) & 255; rows[at + 2] = ((x ^ y) + seed) & 255;
    }
  }
  const head = Buffer.alloc(13);
  head.writeUInt32BE(width, 0); head.writeUInt32BE(height, 4); head[8] = 8; head[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', deflateSync(rows, { level: 1 })), chunk('IEND', Buffer.alloc(0))]);
};
let data;
const folder = () => join(data, 'Local', 'Recon', 'from-lasso');
const put = (id, seed, text, width = 1600, height = 900, more = {}) => {
  const writing = join(folder(), `.${id}`);
  mkdirSync(writing, { recursive: true });
  writeFileSync(join(writing, 'picture.png'), picture(width, height, seed));
  writeFileSync(join(writing, 'note.json'), JSON.stringify({ version: 1, id, width, height, scale: 1, point: { x: 100 + seed * 60, y: 80 + seed * 40 }, clicked: true, onRecon: false, text, ...more }));
  renameSync(writing, join(folder(), id));
};
const waiting = () => (existsSync(folder()) ? readdirSync(folder()).filter((n) => !n.startsWith('.')) : []);
// Every document on disk that a start would read: its record parses and its picture is there.
const documents = () => {
  const store = join(data, 'Local', 'Recon', 'documents');
  if (!existsSync(store)) return [];
  return readdirSync(store).filter((n) => /^\d+$/.test(n)).sort().flatMap((n) => {
    try {
      const record = JSON.parse(readFileSync(join(store, n, 'document.json'), 'utf8'));
      return existsSync(join(store, n, 'source.png')) ? [record] : [];
    } catch { return []; }
  });
};
// What a crash in the middle of a write leaves: a folder no start reads, or one with a part missing.
const halves = () => {
  const store = join(data, 'Local', 'Recon', 'documents');
  if (!existsSync(store)) return [];
  return readdirSync(store).filter((n) => !/^\d+$/.test(n) || !['document.json', 'source.png'].every((file) => existsSync(join(store, n, file))));
};
const textsOf = (records) => records.map((r) => r.notes.callouts.map((c) => c.text).join('+'));

// ---------------------------------------------------------------- a Recon
const fresh = (name) => {
  data = join(scratch, name);
  rmSync(data, { recursive: true, force: true, maxRetries: 25, retryDelay: 100 }); // the browser of the one just killed may hold its files a moment longer
  mkdirSync(join(data, 'Roaming', 'Recon'), { recursive: true });
  // A shortcut nobody presses, should this ever run where Windows would grant it.
  writeFileSync(join(data, 'Roaming', 'Recon', 'recon.json'), JSON.stringify({ hotkey: 'Ctrl+Alt+Shift+F23' }));
};
let running = null;
const start = async (line = '') => {
  const log = join(data, `run-${Date.now()}.log`);
  const child = spawn('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', join(here, 'hidden.ps1'), '-Exe', exe, '-Line', line, '-Out', log,
    '-Data', data, '-Profile', join(data, 'profile'), '-Browser', `--remote-debugging-port=${port}`, '-Seconds', '120', '-Stop', join(data, 'stop')], { stdio: ['ignore', 'ignore', 'inherit'] });
  const ended = new Promise((r) => child.on('exit', r));
  running = { log: () => (existsSync(log) ? readFileSync(log, 'utf8') : ''), stop: async () => { writeFileSync(join(data, 'stop'), ''); await ended; rmSync(join(data, 'stop'), { force: true }); running = null; } };
  await until(() => running.log().includes('ready: waiting on the hotkey'));
  return running;
};
// Asks the page itself, through the browser's own debugging port, one call after the other.
const browser = async (...calls) => {
  const page = await until(async () => (await fetch(`http://127.0.0.1:${port}/json/list`).then((r) => r.json()).catch(() => [])).find((t) => t.type === 'page' && t.url.includes('tauri.localhost')));
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((r) => { ws.onopen = r; });
  let answer = null;
  for (const [method, params] of calls) answer = await new Promise((r) => { ws.onmessage = (m) => r(JSON.parse(m.data)); ws.send(JSON.stringify({ id: 1, method, params })); });
  ws.close();
  if (!answer.result || answer.result.exceptionDetails) throw new Error(JSON.stringify(answer));
  return answer.result.result && answer.result.result.value;
};
const ask = (expression) => browser(['Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }]);
const key = (name, code, number, text, modifiers = 0) => [['Input.dispatchKeyEvent', { type: text ? 'keyDown' : 'rawKeyDown', key: name, code, windowsVirtualKeyCode: number, modifiers, text }], ['Input.dispatchKeyEvent', { type: 'keyUp', key: name, code, windowsVirtualKeyCode: number, modifiers }]];
const letters = (text) => [...text].flatMap((c) => (c === ' ' ? key(' ', 'Space', 32, ' ') : key(c, `Key${c.toUpperCase()}`, c.toUpperCase().charCodeAt(0), c)));
const onScreen = () => ask('typeof reconEditor === "undefined" ? \'{"texts":[]}\' : JSON.stringify({ id: reconEditor.model.image.document_id || 0, texts: reconEditor.model.callouts.map((c) => c.text), box: reconEditor.model.callouts[0] && { ...reconEditor.model.callouts[0].box }, tall: reconEditor.model.callouts[0] && reconEditor.heightOf(reconEditor.model.callouts[0]) })').then(JSON.parse);

const id = (n) => `17667890${String(12000 + n * 137).padStart(5, '0')}-0001`;
try {
  console.log('Lasso: notes that wait when Recon starts are taken in, the oldest first');
  fresh('waiting');
  mkdirSync(folder(), { recursive: true });
  for (const n of [2, 0, 1]) put(id(n), n, `הערה ${n} on the start`);
  mkdirSync(join(folder(), '.1766789099999-0001'));
  let recon = await start();
  await until(() => waiting().length === 0);
  let records = documents();
  check('three waiting, put there in another order, are three documents in the order of their names, their folders gone', textsOf(records).join('|') === [0, 1, 2].map((n) => `הערה ${n} on the start`).join('|') && records.every((r, n) => r.lasso.length === 1 && r.lasso[0] === id(n)) && waiting().length === 0, textsOf(records).join(' | '));
  check('one still being written was left alone', existsSync(join(folder(), '.1766789099999-0001')));
  const last = await until(async () => { const s = await onScreen(); return s.texts[0] === 'הערה 2 on the start' ? s : null; });
  check('the newest is on screen', !!last, JSON.stringify(last));

  console.log('Lasso: words said over Recon go into the bubble he types in, among letters really typed, each a step of the typing\'s own Ctrl+Z');
  const writing = 'document.activeElement.textContent';
  await until(async () => !(await ask('reconEditor.isLanding()'))); // a key pressed as a note lands is let go
  await ask('reconEditor.startEditing(reconEditor.model.callouts[0])');
  await browser(...letters(' it is'));
  // The next letters are pressed the moment the words are in: a little later other work of the
  // page has ended the engine's go of typing by itself.
  const atOnce = browser(['Runtime.evaluate', { expression: 'new Promise((r) => addEventListener("input", () => r(true), { once: true }))', awaitPromise: true, returnByValue: true }], ...letters('then typed'));
  await sleep(300);
  put(`${Date.now()}-0001`, 3, 'said aloud', 900, 600, { clicked: false, onRecon: true });
  await atOnce;
  await until(() => waiting().length === 0);
  const steps = [await ask(writing)];
  const own = 'הערה 2 on the start';
  for (let n = 0; n < 12 && steps[steps.length - 1] !== own; n += 1) { await browser(...key('z', 'KeyZ', 90, undefined, 2)); steps.push(await ask(writing)); }
  // A save redraws the line under the picture, and that ends a go of typing wherever it stands, so
  // the letters may go in more than one step; the words go in one, and none of the letters with them.
  const said = steps.indexOf(`${own} it is said aloud `);
  check('the words are taken back in one step, and what was typed before and after them in others', steps[0] === `${own} it is said aloud then typed` && said > 0 && steps[said + 1] === `${own} it is` && steps[steps.length - 1] === own, JSON.stringify(steps));
  await browser(...key('Enter', 'Enter', 13, '\r'));
  await until(async () => (await ask('reconEditor.saveNow()')) === 'saved');
  check('no new picture was made of them', documents().length === 3, `${documents().length} documents`);
  await recon.stop();

  console.log('Lasso: the next start reads them back, and an id already in a document makes no second one');
  put(id(1), 1, 'הערה 1 on the start');
  // The first as one that was never on screen: its thumbnail the picture alone.
  const small = join(data, 'Local', 'Recon', 'documents', String(records[0].id), 'thumb.png');
  const withBubble = readFileSync(small);
  writeFileSync(small, picture(320, 180, 0));
  recon = await start();
  await until(() => waiting().length === 0);
  const back = await until(async () => { const s = await onScreen(); return s.texts[0] === 'הערה 2 on the start' ? s : null; });
  check('the last one reopens with the same words in the same place, laid out as tall', !!back && !!last && back.id === last.id && back.texts.length === 1 && back.tall === last.tall && ['x', 'y', 'width'].every((k) => back.box[k] === last.box[k]), JSON.stringify(back));
  check('the note put there a second time, across the restart, only lost its folder', waiting().length === 0 && documents().length === 3, `${documents().length} documents`);
  await until(async () => !(await ask('reconEditor.inHand()')));
  await ask(`document.querySelector('.thumb[data-id="${records[0].id}"]').click()`);
  check('one that was never on screen before the restart gets its bubble on its thumbnail when it is opened', (await until(() => readFileSync(small).equals(withBubble), 5000)) === true, `${readFileSync(small).length} bytes`);
  // Deleted, then across another start the same id again: it stays in the trash.
  await ask(`reconEditor.deleteDocument(${records[1].id}).then(() => true)`);
  await until(() => documents().length === 2);
  await recon.stop();
  put(id(1), 1, 'הערה 1 on the start');
  recon = await start();
  const gone = await until(() => waiting().length === 0);
  await sleep(600);
  check('one he deleted before the restart does not come back by its folder', !!gone && documents().length === 2 && !documents().some((r) => r.lasso.includes(id(1))), `${documents().length} documents`);
  await recon.stop();

  console.log('Lasso: Recon started by a file he opened, a note waiting: he sees his file first');
  fresh('file');
  mkdirSync(folder(), { recursive: true });
  const file = join(data, 'his-file.png');
  writeFileSync(file, picture(700, 500, 4));
  put(id(6), 6, 'said before he opened a file');
  recon = await start(`--open ${file}`);
  const wide = async () => ask('typeof reconEditor === "undefined" ? 0 : reconEditor.model.image.width');
  await until(async () => (await wide()) === 700);
  const his = Date.now();
  await until(async () => (await wide()) === 1600);
  check('his file is on screen for two seconds, and then the note comes', Date.now() - his > 1700 && Date.now() - his < 3500 && textsOf(documents()).join() === 'said before he opened a file', `${Date.now() - his} ms`);
  await recon.stop();

  console.log('Lasso: a note that cannot be read stays in its folder, and the next start tries it again');
  fresh('broken');
  mkdirSync(folder(), { recursive: true });
  put(id(7), 7, 'said first, and torn');
  const unread = join(folder(), id(7), 'note.json');
  const whole = readFileSync(unread);
  writeFileSync(unread, whole.subarray(0, 40));
  put(id(8), 8, 'said after it');
  recon = await start();
  await until(() => waiting().length === 1);
  await sleep(1500);
  const lines = readFileSync(join(data, 'Local', 'Recon', 'timing.log'), 'utf8').split('\n').filter((line) => line.includes(`lasso note ${id(7)} `));
  check('the one after it is taken in, it lies where it was, and the log says so once', waiting().join() === id(7) && readdirSync(join(folder(), id(7))).length === 2 && textsOf(documents()).join() === 'said after it' && lines.length === 1 && lines[0].includes('cannot be read, '), lines.join(' | '));
  await recon.stop();
  writeFileSync(unread, whole);
  recon = await start();
  await until(() => waiting().length === 0);
  check('readable by the next start, it is taken in then', textsOf(documents()).join('|') === 'said after it|said first, and torn', textsOf(documents()).join('|'));
  await recon.stop();

  console.log('Lasso: a start by Windows, in the tray with no window shown, takes them in too');
  fresh('tray');
  mkdirSync(folder(), { recursive: true });
  put(id(5), 5, 'said before the computer was on');
  recon = await start('--startup');
  await until(() => waiting().length === 0);
  check('taken in, and no window was shown', textsOf(documents()).join() === 'said before the computer was on' && recon.log().includes('in the tray, no window shown') && !recon.log().includes('editor shown'), textsOf(documents()).join());
  await recon.stop();

  console.log('Lasso: a Recon killed in the middle of taking fifteen in loses none of them and doubles none of them');
  const wrong = [];
  const cut = [];
  let torn = 0;
  for (const after of Array.from({ length: 12 }, (_, n) => 280 + n * 65)) {
    fresh('killed');
    mkdirSync(folder(), { recursive: true });
    const said = Array.from({ length: 15 }, (_, n) => `remark ${n}, הערה`);
    for (const [n, text] of said.entries()) put(id(n), n, text, 900, 600);
    recon = await start();
    await sleep(after);
    await recon.stop(); // the whole process at once, as a crash or a power cut would take it
    const then = documents().length;
    cut.push(then);
    torn += halves().length;
    recon = await start();
    await until(() => waiting().length === 0, 30000);
    records = documents();
    if (halves().length) wrong.push(`${after} ms: left half made ${halves().join(' ')}`);
    if (textsOf(records).sort().join('|') !== [...said].sort().join('|') || records.some((r) => r.lasso.length !== 1) || new Set(records.map((r) => r.lasso[0])).size !== 15) wrong.push(`${after} ms: ${records.length} documents, ${textsOf(records).join(' | ')}`);
    await recon.stop();
  }
  check(`twelve times, at another moment each: every one of the fifteen is there once after the next start, and nothing half made is left`, wrong.length === 0 && cut.some((n) => n > 0 && n < 15), wrong.join('; ') || `cut off with ${cut.join(', ')} of 15 taken in, ${torn} in the middle of one`);
} finally {
  if (running) await running.stop();
}
console.log(failures ? `RESULT: ${failures} check(s) failed.` : 'RESULT: every check passed.');
process.exit(failures ? 1 : 0);
