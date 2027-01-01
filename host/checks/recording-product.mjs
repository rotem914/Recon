// Recording in the product itself (the recording plan's S5.12, the day it left the checks build):
// the Recon a person runs, with no command of the checks in it, started for real in a window
// station of its own (`hidden.ps1`) and on a data folder of its own, never the user's.
//
//   node host/checks/recording-product.mjs <recon-host.exe, a build without stage0-checks> <the same built with stage0-checks> <scratch folder>
//
// The checks build is asked for one thing, a film of made pictures; nothing of the screen is
// recorded and nothing is heard. Two folders are left in the store as a Recon that died leaves
// them, one with its recording whole and one with its working file torn, and the product does
// the rest, the smaller copy from the Export menu among it; a picture is there too, brought
// by a note of Lasso's. What it cannot reach is the release with Ctrl counting: a desktop nobody sees has
// no screen to take. The scratch folder is emptied first. One line a check; 1 when any failed.
import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, truncateSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const [exe, checks, scratch] = process.argv.slice(2).map((p) => resolve(p));
if (!exe || !checks || !scratch || !existsSync(exe) || !existsSync(checks)) throw new Error('usage: node recording-product.mjs <product build> <checks build> <scratch folder>');
const here = dirname(fileURLToPath(import.meta.url));
const port = 9365;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const until = async (test, ms = 20000) => {
  const started = Date.now();
  let value = await test();
  while (!value && Date.now() - started < ms) { await sleep(50); value = await test(); }
  return value;
};
let failures = 0;
const check = (name, ok, detail = '') => { if (!ok) failures += 1; console.log(`  ${ok ? 'pass' : 'FAIL'}  ${name}${detail ? `   ${detail}` : ''}`); };
const hash = (file) => createHash('sha256').update(readFileSync(file)).digest('hex');

rmSync(scratch, { recursive: true, force: true, maxRetries: 25, retryDelay: 100 });
const data = join(scratch, 'data');
const recon = join(data, 'Local', 'Recon');
const settings = join(data, 'Roaming', 'Recon', 'recon.json');
const documents = join(recon, 'documents');
const outbox = join(recon, 'outbox');
const record = (id) => JSON.parse(readFileSync(join(documents, String(id), 'document.json'), 'utf8'));
mkdirSync(documents, { recursive: true });
mkdirSync(dirname(settings), { recursive: true });
// A shortcut nobody presses, should this ever run where Windows would grant it.
writeFileSync(settings, JSON.stringify({ hotkey: 'Ctrl+Alt+Shift+F23', kept_by_hand: 'yes' }));

// ---------------------------------------------------------------- the product, started for real
let running = null;
const hidden = (line, log, more = []) => ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', join(here, 'hidden.ps1'), '-Exe', exe, '-Line', line, '-Out', log,
  '-Data', data, '-Profile', join(scratch, 'profile'), ...more];
const start = async (name) => {
  const log = join(scratch, `${name}.log`);
  const stop = join(scratch, 'stop');
  rmSync(stop, { force: true });
  const child = spawn('powershell', hidden('', log, ['-Browser', `--remote-debugging-port=${port}`, '-Seconds', '180', '-Stop', stop]), { stdio: ['ignore', 'ignore', 'inherit'] });
  const ended = new Promise((r) => child.on('exit', r));
  const said = () => (existsSync(log) ? readFileSync(log, 'utf8') : '');
  running = { said, stop: async () => { writeFileSync(stop, ''); await ended; running = null; } };
  if (!(await until(() => said().includes('ready: waiting on the hotkey')))) throw new Error(`it did not start: ${said()}`);
  const page = await until(async () => (await fetch(`http://127.0.0.1:${port}/json/list`).then((r) => r.json()).catch(() => []))
    .find((t) => t.type === 'page' && t.url.includes('tauri.localhost')));
  if (!page) throw new Error('its page did not come up');
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((r) => { ws.onopen = r; });
  let next = 0;
  const send = (method, params = {}) => new Promise((r) => {
    const id = (next += 1);
    const heard = (m) => { const answer = JSON.parse(m.data); if (answer.id === id) { ws.removeEventListener('message', heard); r(answer); } };
    ws.addEventListener('message', heard);
    ws.send(JSON.stringify({ id, method, params }));
  });
  running.send = send;
  running.ask = async (expression) => {
    const answer = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (!answer.result || answer.result.exceptionDetails) throw new Error(JSON.stringify(answer));
    return answer.result.result.value;
  };
  await until(() => running.ask('typeof reconEditor !== "undefined"').catch(() => false));
  return running;
};
const ask = (expression) => running.ask(expression);
const invoke = (name, args = {}) => ask(`window.__TAURI__.core.invoke(${JSON.stringify(name)}, ${JSON.stringify(args)})`);
const refusal = (name, args = {}) => ask(`window.__TAURI__.core.invoke(${JSON.stringify(name)}, ${JSON.stringify(args)}).then(() => '', (err) => String(err))`);
const placeOf = (selector, along = 0.5) => ask(`(() => { const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return { x: r.left + r.width * ${along}, y: r.top + r.height / 2 }; })()`);
const mouse = (type, at, more = {}) => running.send('Input.dispatchMouseEvent', { type, x: at.x, y: at.y, button: 'left', pointerType: 'mouse', ...more });
const drag = async (...places) => {
  await mouse('mouseMoved', places[0], { button: 'none' });
  await mouse('mousePressed', places[0], { buttons: 1, clickCount: 1 });
  for (const at of places.slice(1)) await mouse('mouseMoved', at, { buttons: 1 });
  await mouse('mouseReleased', places.at(-1), { buttons: 0, clickCount: 1 });
};
const press = async (selector) => drag(await placeOf(selector));
const key = async (name, code, number, modifiers = 0) => {
  await running.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', key: name, code, windowsVirtualKeyCode: number, modifiers });
  await running.send('Input.dispatchKeyEvent', { type: 'keyUp', key: name, code, windowsVirtualKeyCode: number, modifiers });
};
const [CTRL, SHIFT] = [2, 8];
const line = () => ask('document.getElementById("hud").textContent');
const says = (what, ms) => until(async () => { const said = await line(); return said.includes(what) ? said : null; }, ms);
const onRecording = (id) => until(() => ask(`reconEditor.model.image.document_id === ${id} && !!reconEditor.model.image.recording && reconEditor.film.videoWidth > 0 && reconEditor.film.readyState >= 2`));
const listed = async () => invoke('editor_documents');

try {
  // Two folders as a Recon that died leaves them: ids a start would give, and no record.
  const [whole, torn] = [1766789000001, 1766789000002];
  const film = join(scratch, 'film.mp4');
  const working = join(scratch, 'working.mp4');
  // A working file as the recorder writes it, and the kept one Recon makes of it.
  for (const asked of [['--video-make', working, '--size', '1280x720', '--seconds', '12', '--direct'], ['--video-keep', working, '--into', film, '--at-stop']]) {
    const made = spawnSync(checks, asked, { encoding: 'utf8' });
    if (made.status !== 0) throw new Error(`no film: ${made.stdout}`);
  }
  for (const id of [whole, torn]) mkdirSync(join(documents, String(id)));
  copyFileSync(film, join(documents, String(whole), 'recording.mp4'));
  copyFileSync(working, join(documents, String(torn), 'recording.part.mp4'));
  truncateSync(join(documents, String(torn), 'recording.part.mp4'), Math.floor(statSync(working).size * 0.6));
  const note = join(recon, 'from-lasso', '1766788012000-0001');
  const icon = readFileSync(join(here, '..', 'icons', 'icon.png'));
  mkdirSync(note, { recursive: true });
  writeFileSync(join(note, 'picture.png'), icon);
  writeFileSync(join(note, 'note.json'), JSON.stringify({ version: 1, id: '1766788012000-0001', width: icon.readUInt32BE(16), height: icon.readUInt32BE(20), scale: 1, point: { x: 20, y: 20 }, clicked: true, onRecon: false, text: 'a picture beside them' }));

  console.log('A start of the product, on two recordings a Recon left when it died');
  await start('first');
  const both = await until(async () => { const lines = await listed(); return lines.length === 3 ? lines.filter((l) => l.seconds != null) : null; }, 30000);
  check('both are on the timeline beside the picture, marked as recovered, each with its length', !!both && both.length === 2 && both.every((l) => l.recovered && l.seconds > 0), JSON.stringify((both || []).map((l) => [l.id, l.seconds, l.recovered])));
  if (!both) throw new Error(running.said());
  const [one, two] = [both.find((l) => l.id === whole), both.find((l) => l.id === torn)];
  check('the whole one runs its twelve seconds, and the torn one what was whole of it', Math.abs(one.seconds - 12) < 0.05 && two.seconds > 3 && two.seconds < 11.5, `${one.seconds} and ${two.seconds} s`);
  const thumb = await ask(`fetch('http://region.localhost/?thumb=${whole}').then((r) => r.blob()).then(createImageBitmap).then((b) => b.width * b.height)`);
  check('its thumbnail is drawn', thumb > 1000, `${thumb} pixels`);
  const [asked, probed] = [await refusal('editor_check_recording', { recovered: false, seconds: 2 }), await refusal('editor_capture_probe', { width: 100, height: 100 })];
  check('no command of the checks is there', /not found/i.test(asked) && /not found/i.test(probed), `${asked} | ${probed}`);

  console.log('Playing it, by the mouse');
  await until(async () => !(await ask('reconEditor.isLanding()')));
  await until(() => ask(`!!reconEditor.strip.querySelector('.thumb[data-id="${whole}"]')`));
  await press(`#strip .thumb[data-id="${whole}"]`);
  const shown = await onRecording(whole);
  check('it is on screen in the player, at its own size', !!shown && (await ask('reconEditor.film.videoWidth')) === 1280, `${await ask('reconEditor.film.videoWidth')} by ${await ask('reconEditor.film.videoHeight')}`);
  await press('#film-mute'); // so nothing is heard
  await until(() => ask('reconEditor.film.muted'), 3000);
  await press('#film-play');
  const plays = await until(() => ask('!reconEditor.film.paused && reconEditor.film.currentTime > 0.3'), 6000);
  await press('#film-play');
  check('it plays and pauses', !!plays && !!(await until(() => ask('reconEditor.film.paused'), 3000)), `at ${(await ask('reconEditor.film.currentTime')).toFixed(2)} s`);

  console.log('A trim, and what leaves');
  const before = hash(join(documents, String(whole), 'recording.mp4'));
  await press('#film-trim-button');
  const side = await ask('(() => { const r = document.querySelector("#film-trim").getBoundingClientRect(); return { x: r.left + 2, y: r.top + r.height / 2 }; })()');
  await drag(side, await placeOf('#film-line', 0.25), await placeOf('#film-line', 0.5));
  await sleep(300);
  const unsaved = record(whole).source.trim;
  await press('#film-save');
  await ask('reconEditor.trimSettled().then(() => true)');
  const trim = await until(() => record(whole).source.trim, 5000);
  check('nothing is kept before Save', unsaved === undefined, JSON.stringify(unsaved));
  check('trim switched on, the frame\'s left side carried to the middle, and Save: the second half is kept, in the document', !!trim && Math.abs(trim[0] - 6) < 0.15 && Math.abs(trim[1] - 12) < 0.05, JSON.stringify(trim));
  await key('c', 'KeyC', 67, CTRL);
  const copied = await says('copied Recon ', 30000);
  const waiting = existsSync(outbox) ? readdirSync(outbox) : [];
  check('Ctrl+C puts one file with a readable name in the outbox, lighter than the whole', !!copied && waiting.length === 1 && /^Recon \d{4}-\d\d-\d\d \d\d\.\d\d\.mp4$/.test(waiting[0]) && statSync(join(outbox, waiting[0])).size < statSync(film).size, waiting.join(', '));
  check('and it is on the clipboard', running.said().includes('copied as a file') && running.said().includes('on the clipboard'));
  console.log('A smaller copy, from the Export menu');
  await press('#win-export');
  await until(() => ask('document.getElementById("export-menu").classList.contains("open")'), 3000);
  await press('#export-menu [data-smaller]');
  const under = await says('it was under 25 MB as it is', 30000);
  const both2 = existsSync(outbox) ? readdirSync(outbox) : [];
  check('Copy under 25 MB, pressed in the menu, copies the kept part as it is, since it is under the size, as a second file', !!under && both2.length === 2 && both2.some((n) => / \(2\)\.mp4$/.test(n))
    && (await ask('!document.getElementById("export-menu").classList.contains("open")')), both2.join(', '));

  console.log('Undo, and the recording\'s own file');
  await key('z', 'KeyZ', 90, CTRL);
  await ask('reconEditor.trimSettled().then(() => true)');
  check('Ctrl+Z takes the trim back', !!(await until(() => record(whole).source.trim === undefined, 5000)));
  await key('z', 'KeyZ', 90, CTRL | SHIFT);
  check('Ctrl+Shift+Z trims it again', !!(await until(() => record(whole).source.trim, 5000)));
  check('the recording\'s own file is what it was', hash(join(documents, String(whole), 'recording.mp4')) === before);

  // Export itself is not pressed here (2026-12-31). This is the product build, which shows
  // Windows' own notification when an export ends, and writes the name Windows knows it by
  // into the user's registry: both reached Rotem's own screen and registry from a desktop
  // nobody sees. An export refused for want of a registration is proved in the checks build,
  // where no notification is shown: the page's checks and `--video-drive`.
  console.log('Export, the button');
  check('the button is there over a recording', (await ask('getComputedStyle(document.getElementById("win-export")).display')) !== 'none');

  console.log('A tool over it, and a delete');
  await press('#tools button[data-tool="callout"]');
  const framed = await until(async () => { const lines = await listed(); return lines.find((l) => l.seconds == null && l.width === 1280); }, 10000);
  check('a tool picked over it makes the picture on screen a document of its own', !!framed && framed.width === 1280 && framed.height === 720, JSON.stringify(framed || null));
  console.log('The history of exports, over a picture');
  const overPicture = await until(() => ask('!reconEditor.model.image.recording && getComputedStyle(document.getElementById("win-export")).display !== "none"'), 5000);
  await press('#win-export');
  const none = await until(() => ask('(() => { const m = document.getElementById("export-menu"); const n = m.querySelector("#export-past .none"); return m.classList.contains("open") && !!n && n.textContent === "No exports yet" && getComputedStyle(m.children[0]).display === "none"; })()'), 3000);
  await press('#win-export');
  check('over a picture the button is there, and its menu is the history alone, which says no export was made yet', !!overPicture && !!none && (await ask('!document.getElementById("export-menu").classList.contains("open")')));
  await ask(`reconEditor.deleteDocument(${torn}).then(() => true)`);
  const gone = await until(async () => !(await listed()).some((l) => l.id === torn) && existsSync(join(recon, 'trash', String(torn), 'recording.mp4')), 5000);
  check('a recording deleted is in the trash, whole', !!gone);
  await running.stop();

  console.log('The registration, written by its flag');
  const told = join(scratch, 'register.log');
  spawnSync('powershell', hidden('--drive-register 12-a.apps.googleusercontent.com made-up-key', told, ['-Seconds', '30']));
  const file = JSON.parse(readFileSync(settings, 'utf8'));
  check('it is in the settings file, and every other setting stands', file.drive_client_id === '12-a.apps.googleusercontent.com' && file.drive_client_secret === 'made-up-key' && file.kept_by_hand === 'yes' && file.hotkey === 'Ctrl+Alt+Shift+F23', readFileSync(told, 'utf8').trim().split('\n').at(-1));

  console.log('The next start');
  await start('second');
  const again = await until(async () => { const lines = await listed(); return lines.length === 3 ? lines : null; });
  const kept = (again || []).find((l) => l.id === whole);
  check('the recording, the picture made of it and the other are there, the trim with it', !!kept && Math.abs(kept.seconds - 6) < 0.15 && again.filter((l) => l.seconds == null).length === 2, JSON.stringify((again || []).map((l) => [l.id, l.seconds])));
  check('the two copies, one of which the clipboard may still name, were left in the outbox', existsSync(outbox) && readdirSync(outbox).length === 2, existsSync(outbox) ? readdirSync(outbox).join(', ') : 'no outbox');
} finally {
  if (running) await running.stop();
}
console.log(failures ? `RESULT: ${failures} check(s) failed.` : 'RESULT: every check passed.');
process.exit(failures ? 1 : 0);
