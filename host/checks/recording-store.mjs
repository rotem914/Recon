// A recording as a document, across Recons (the recording plan's S5.9): the store this build
// writes, read by the release from before recordings; and a store and a trash that release
// wrote, read by this build. Each Recon is started for real, in a window station of its own
// (`hidden.ps1`) and on a data folder of its own, never the user's.
//
//   node host/checks/recording-store.mjs <recon-host.exe built with stage0-checks> <the release from before recordings> <scratch folder>
//
// The scratch folder is emptied first. Prints one line a check and ends with 1 when any failed.
// The first part records the window that counts, on the real screen, for a few seconds.
import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { crc32, deflateSync } from 'node:zlib';

const [checks, release, scratch] = process.argv.slice(2).map((p) => resolve(p));
if (!checks || !release || !scratch || !existsSync(checks) || !existsSync(release)) throw new Error('usage: node recording-store.mjs <checks build> <release from before recordings> <scratch folder>');
const here = dirname(fileURLToPath(import.meta.url));
const port = 9362;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let failures = 0;
const check = (name, ok, detail = '') => { if (!ok) failures += 1; console.log(`  ${ok ? 'pass' : 'FAIL'}  ${name}${detail ? `   ${detail}` : ''}`); };
const until = async (test, ms = 20000) => {
  const started = Date.now();
  let value = await test();
  while (!value && Date.now() - started < ms) { await sleep(20); value = await test(); }
  return value;
};

// Every file under a folder, by its path from there, as a hash of its bytes.
const hashes = (root) => {
  const found = {};
  const walk = (dir) => {
    for (const name of readdirSync(dir)) {
      const path = join(dir, name);
      if (statSync(path).isDirectory()) walk(path);
      else found[relative(root, path).replaceAll('\\', '/')] = createHash('sha256').update(readFileSync(path)).digest('hex');
    }
  };
  if (existsSync(root)) walk(root);
  return found;
};

// ---------------------------------------------------------------- the release, started for real
let data;
let running = null;
const start = async () => {
  mkdirSync(join(data, 'Roaming', 'Recon'), { recursive: true });
  // A shortcut nobody presses, should this ever run where Windows would grant it.
  writeFileSync(join(data, 'Roaming', 'Recon', 'recon.json'), JSON.stringify({ hotkey: 'Ctrl+Alt+Shift+F23' }));
  const log = join(data, `run-${Date.now()}.log`);
  const child = spawn('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', join(here, 'hidden.ps1'), '-Exe', release, '-Out', log,
    '-Data', data, '-Profile', join(data, 'profile'), '-Browser', `--remote-debugging-port=${port}`, '-Seconds', '120', '-Stop', join(data, 'stop')], { stdio: ['ignore', 'ignore', 'inherit'] });
  const ended = new Promise((r) => child.on('exit', r));
  running = { log: () => (existsSync(log) ? readFileSync(log, 'utf8') : ''), stop: async () => { writeFileSync(join(data, 'stop'), ''); await ended; rmSync(join(data, 'stop'), { force: true }); running = null; } };
  if (!(await until(() => running.log().includes('ready: waiting on the hotkey')))) throw new Error(`the release did not start: ${running.log()}`);
  return running;
};
// Asks the page itself, through the browser's own debugging port.
const ask = async (expression) => {
  const page = await until(async () => (await fetch(`http://127.0.0.1:${port}/json/list`).then((r) => r.json()).catch(() => [])).find((t) => t.type === 'page' && t.url.includes('tauri.localhost')));
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((r) => { ws.onopen = r; });
  const answer = await new Promise((r) => { ws.onmessage = (m) => r(JSON.parse(m.data)); ws.send(JSON.stringify({ id: 1, method: 'Runtime.evaluate', params: { expression, awaitPromise: true, returnByValue: true } })); });
  ws.close();
  if (!answer.result || answer.result.exceptionDetails) throw new Error(JSON.stringify(answer));
  return answer.result.result && answer.result.result.value;
};
const invoked = (command) => ask(`window.__TAURI__.core.invoke('${command}').then((lines) => JSON.stringify(lines))`).then(JSON.parse);

// ---------------------------------------------------------------- a Lasso, for the release to make documents of
const chunk = (kind, body) => {
  const out = Buffer.alloc(12 + body.length);
  out.writeUInt32BE(body.length, 0);
  out.write(kind, 4, 'latin1');
  body.copy(out, 8);
  out.writeUInt32BE(crc32(out.subarray(4, 8 + body.length)), 8 + body.length);
  return out;
};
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
const put = (id, seed, text) => {
  const folder = join(data, 'Local', 'Recon', 'from-lasso');
  const writing = join(folder, `.${id}`);
  mkdirSync(writing, { recursive: true });
  writeFileSync(join(writing, 'picture.png'), picture(900, 600, seed));
  writeFileSync(join(writing, 'note.json'), JSON.stringify({ version: 1, id, width: 900, height: 600, scale: 1, point: { x: 100 + seed * 60, y: 80 + seed * 40 }, clicked: true, onRecon: false, text }));
  renameSync(writing, join(folder, id));
};
const stored = (root) => (existsSync(root) ? readdirSync(root).filter((n) => /^\d+$/.test(n)) : []);

rmSync(scratch, { recursive: true, force: true, maxRetries: 25, retryDelay: 100 });
mkdirSync(scratch, { recursive: true });
try {
  console.log('A recording as a document, in a store of the check\'s own');
  const made = spawnSync(checks, ['--video-document', join(scratch, 'new')], { encoding: 'utf8' });
  const lines = made.stdout.split(/\r?\n/).filter((line) => /^(pass|FAIL|===) /.test(line));
  for (const line of lines) console.log(`  ${line}`);
  check('the store\'s own check passes', made.status === 0 && lines.some((line) => line.startsWith('pass')), `ended with ${made.status}`);

  console.log('The release from before recordings, on the store this build wrote');
  data = join(scratch, 'old-on-new');
  cpSync(join(scratch, 'new', 'data'), data, { recursive: true });
  const recon = join(data, 'Local', 'Recon');
  const before = { ...hashes(join(recon, 'documents')), ...Object.fromEntries(Object.entries(hashes(join(recon, 'trash'))).map(([name, hash]) => [`trash/${name}`, hash])) };
  const kinds = (root) => stored(root).map((n) => { try { return JSON.parse(readFileSync(join(root, n, 'document.json'), 'utf8')).source.kind; } catch { return 'unread'; } });
  const [kept, thrown] = [kinds(join(recon, 'documents')), kinds(join(recon, 'trash'))];
  check('the store handed over holds a recording among the documents and one in the trash, a picture beside each', kept.includes('recording') && kept.includes('capture') && thrown.includes('recording') && thrown.includes('capture'), `documents: ${kept.join(', ')}; trash: ${thrown.join(', ')}`);
  let old = await start();
  const listed = await until(async () => { const lines = await invoked('editor_documents').catch(() => null); return lines && lines.length ? lines : null; });
  const trashed = await invoked('editor_trash_documents');
  await sleep(2500); // the page has asked for its thumbnails and whatever else a start asks for
  const said = old.log();
  await old.stop();
  const after = { ...hashes(join(recon, 'documents')), ...Object.fromEntries(Object.entries(hashes(join(recon, 'trash'))).map(([name, hash]) => [`trash/${name}`, hash])) };
  const changed = Object.keys(before).filter((name) => after[name] !== before[name]);
  const added = Object.keys(after).filter((name) => !(name in before));
  check('every file of the documents and the trash is byte for byte what it was, and none is added', changed.length === 0 && added.length === 0, `${Object.keys(before).length} files; changed or gone: ${changed.join(', ') || 'none'}; added: ${added.join(', ') || 'none'}`);
  const skipped = said.split(/\r?\n/).filter((line) => line.includes('store: skipped') && line.includes('recording'));
  check('its log says it skipped the recording, by the kind it does not know', skipped.length === 1 && skipped[0].includes('unknown variant'), skipped.join(' | ') || 'no such line');
  check('it lists the picture and not the recording, on the timeline and in the trash', listed && listed.length === 1 && trashed.length === 1, `timeline: ${JSON.stringify((listed || []).map((d) => d.id))}; trash: ${JSON.stringify(trashed.map((d) => d.id))}`);

  console.log('This build, on a store and a trash the release from before recordings wrote');
  data = join(scratch, 'old-store');
  mkdirSync(join(data, 'Local', 'Recon', 'from-lasso'), { recursive: true });
  const id = (n) => `17667890${String(12000 + n * 137).padStart(5, '0')}-0001`;
  for (const n of [0, 1, 2, 3, 4]) put(id(n), n, `remark ${n}, הערה`);
  old = await start();
  const store = join(data, 'Local', 'Recon', 'documents');
  await until(() => stored(store).length === 5 && !readdirSync(join(data, 'Local', 'Recon', 'from-lasso')).length, 30000);
  await until(async () => !(await ask('reconEditor.isLanding()')));
  await ask('reconEditor.addTab() && true');
  const ids = (await invoked('editor_documents')).map((d) => d.id);
  for (const gone of ids.slice(0, 2)) await ask(`reconEditor.deleteDocument(${gone}).then(() => true)`);
  await until(() => stored(join(data, 'Local', 'Recon', 'trash')).length === 2 && existsSync(join(data, 'Local', 'Recon', 'tabs.json')));
  await sleep(1500); // what was typed into the store has landed
  await old.stop();
  check('the release left three documents with their notes, two in its trash, and its tabs', stored(store).length === 3 && stored(join(data, 'Local', 'Recon', 'trash')).length === 2 && existsSync(join(data, 'Local', 'Recon', 'tabs.json')), `${stored(store).length} documents, ${stored(join(data, 'Local', 'Recon', 'trash')).length} in the trash`);
  const on = join(scratch, 'new-on-old');
  cpSync(data, on, { recursive: true });
  const read = spawnSync(checks, ['--video-document-child', on, 'compat'], { encoding: 'utf8' });
  const told = read.stdout.split(/\r?\n/).filter((line) => /^(pass|FAIL) /.test(line));
  for (const line of told) console.log(`  ${line}`);
  check('this build reads it all as before', read.status === 0 && told.length > 0, `ended with ${read.status}`);

} finally {
  if (running) await running.stop();
}
console.log(failures ? `RESULT: ${failures} check(s) failed.` : 'RESULT: every check passed.');
process.exit(failures ? 1 : 0);
