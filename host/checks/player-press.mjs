// The player pressed with a real mouse (the recording plan's S5.10, after Rotem's trial of
// 2026-12-30: the play button did nothing while Space played).
//
//   node host/checks/player-press.mjs <checks exe> <scratch folder>
//
// The page's own checks send it pointer events, and such an event cannot be held by an
// element: a press the stage takes for its own drag looks harmless to them. Here the
// browser itself is told to press, move and release at a place, as a mouse does, on a
// desktop nobody sees. A recording comes on screen after a capture, the state the trial was
// in, and then after a capture with a tool in hand. The film is muted before it plays. The
// trim's frame (S5.13) is dragged the same way: each side pressed where it stands and carried.
import { spawn } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const [exe, out] = process.argv.slice(2).map((p) => resolve(p));
if (!exe || !out) {
  console.error('usage: node host/checks/player-press.mjs <checks exe> <scratch folder>');
  process.exit(2);
}
const here = resolve('host/checks');
const port = 9364;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const until = async (test, ms = 20000) => {
  const started = Date.now();
  let value = await test();
  while (!value && Date.now() - started < ms) { await sleep(50); value = await test(); }
  return value;
};
let failed = 0;
const check = (holds, what) => {
  console.log(`${holds ? 'pass' : 'FAIL'} ${what}`);
  if (!holds) failed += 1;
};

mkdirSync(out, { recursive: true });
rmSync(join(out, 'stop'), { force: true });
rmSync(join(out, 'data'), { recursive: true, force: true });
const child = spawn('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', join(here, 'hidden.ps1'), '-Exe', exe, '-Line', '--editor-demo',
  '-Out', join(out, 'run.log'), '-Data', join(out, 'data'), '-Profile', join(out, 'profile'), '-Browser', `--remote-debugging-port=${port}`,
  '-Seconds', '180', '-Stop', join(out, 'stop')], { stdio: ['ignore', 'ignore', 'inherit'] });
const ended = new Promise((r) => child.on('exit', r));
try {
  const page = await until(async () => (await fetch(`http://127.0.0.1:${port}/json/list`).then((r) => r.json()).catch(() => []))
    .find((t) => t.type === 'page' && t.url.includes('tauri.localhost')), 40000);
  if (!page) throw new Error('the page did not come up');
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((r) => { ws.onopen = r; });
  let next = 0;
  const send = (method, params = {}) => new Promise((r) => {
    const id = (next += 1);
    const heard = (m) => { const answer = JSON.parse(m.data); if (answer.id === id) { ws.removeEventListener('message', heard); r(answer); } };
    ws.addEventListener('message', heard);
    ws.send(JSON.stringify({ id, method, params }));
  });
  const ask = async (expression) => {
    const answer = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (!answer.result || answer.result.exceptionDetails) throw new Error(JSON.stringify(answer));
    return answer.result.result.value;
  };
  const invoke = (name, args = {}) => ask(`window.__TAURI__.core.invoke(${JSON.stringify(name)}, ${JSON.stringify(args)})`);
  // The middle of an element, or a place along its width, in the page's own pixels.
  const placeOf = (selector, along = 0.5) => ask(`(() => { const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect();
    return { x: r.left + r.width * ${along}, y: r.top + r.height / 2 }; })()`);
  const mouse = (type, at, more = {}) => send('Input.dispatchMouseEvent', { type, x: at.x, y: at.y, button: 'left', pointerType: 'mouse', ...more });
  // A press and a release where a person's mouse would make them.
  const press = async (selector) => {
    const at = await placeOf(selector);
    await mouse('mouseMoved', at, { button: 'none' });
    await mouse('mousePressed', at, { buttons: 1, clickCount: 1 });
    await mouse('mouseReleased', at, { buttons: 0, clickCount: 1 });
  };
  const film = (what) => ask(`reconEditor.film.${what}`);
  const state = () => ask('({ mode: reconEditor.model.mode, tool: reconEditor.model.tool, notes: reconEditor.model.callouts.length + reconEditor.model.shapes.length, placing: !!reconEditor.model.placing, recording: !!reconEditor.model.image.recording })');
  const onRecording = (id) => until(() => ask(`reconEditor.model.image.document_id === ${id} && !!reconEditor.model.image.recording && reconEditor.film.videoWidth > 0 && reconEditor.film.readyState >= 2`));

  await until(() => ask('typeof reconEditor !== "undefined" && reconEditor.model.image.width > 0').catch(() => false), 40000);
  await sleep(1000);
  await invoke('editor_check_recordings_clear');

  console.log('=== a recording that comes on screen after a capture, no tool in hand');
  const shot = (await invoke('editor_capture_probe', { width: 900, height: 560 })).document_id;
  await until(() => ask(`reconEditor.model.image.document_id === ${shot} && reconEditor.model.image.width > 0`));
  const first = await invoke('editor_check_recording', { recovered: false, seconds: 12 });
  const shown = await onRecording(first);
  const before = await state();
  check(!!shown && before.mode === 'annotate' && before.tool == null,
    `the recording is on screen as the trial had it: after a capture, the window still in the capture's mode (${before.mode}) with no tool in hand (${before.tool})`);

  // Muted first, by its own button, so nothing is heard when it plays.
  const mutedBefore = await film('muted');
  await press('#film-mute');
  const muted = await until(() => film('muted'), 3000);
  check(mutedBefore === false && muted === true, `a press on the sound button mutes: muted ${mutedBefore}, then ${muted}`);

  await press('#film-play');
  const playing = await until(() => ask('!reconEditor.film.paused && reconEditor.film.currentTime > 0.2'), 6000);
  check(!!playing, `a press on the play button plays: paused ${await film('paused')}, at ${(await film('currentTime')).toFixed(2)} s`);
  await press('#film-play');
  const paused = await until(() => film('paused'), 4000);
  const stoodAt = await film('currentTime');
  check(!!playing && !!paused, `a second press pauses: paused ${await film('paused')} at ${stoodAt.toFixed(2)} s`);

  // A drag along the line: pressed at a quarter, carried to three quarters, let go there.
  const length = await film('duration');
  const [from, mid, to] = [await placeOf('#film-line', 0.25), await placeOf('#film-line', 0.5), await placeOf('#film-line', 0.75)];
  await mouse('mouseMoved', from, { button: 'none' });
  await mouse('mousePressed', from, { buttons: 1, clickCount: 1 });
  const atPress = await until(() => ask(`Math.abs(reconEditor.film.currentTime - ${length * 0.25}) < 0.4 && !reconEditor.film.seeking`), 5000);
  await mouse('mouseMoved', mid, { buttons: 1 });
  const atMid = await until(() => ask(`Math.abs(reconEditor.film.currentTime - ${length * 0.5}) < 0.4 && !reconEditor.film.seeking`), 5000);
  await mouse('mouseMoved', to, { buttons: 1 });
  await mouse('mouseReleased', to, { buttons: 0, clickCount: 1 });
  const atEnd = await until(() => ask(`Math.abs(reconEditor.film.currentTime - ${length * 0.75}) < 0.4 && !reconEditor.film.seeking`), 5000);
  check(!!atPress && !!atMid && !!atEnd,
    `a drag along the line follows the hand: at the press ${!!atPress}, half way ${!!atMid}, at the release ${!!atEnd}; it stands at ${(await film('currentTime')).toFixed(2)} of ${length.toFixed(2)} s`);
  const after = await state();
  check(after.notes === 0 && !after.placing && after.recording, `none of it made a note or moved a picture: ${JSON.stringify(after)}`);

  console.log('=== the two sides of the trim\'s frame, dragged (S5.13)');
  // A side as a person sees it: the frame's own edge, half way up the line.
  const side = (which) => ask(`(() => { const r = document.querySelector('#film-trim').getBoundingClientRect();
    return { x: ${which === 'from' ? 'r.left + 2' : 'r.right - 2'}, y: r.top + r.height / 2 }; })()`);
  const trim = () => ask('reconEditor.model.image.recording && reconEditor.model.image.recording.trim');
  const carry = async (which, along) => {
    const [at, on, end] = [await side(which), await placeOf('#film-line', which === 'from' ? along / 2 : (1 + along) / 2), await placeOf('#film-line', along)];
    await mouse('mouseMoved', at, { button: 'none' });
    await mouse('mousePressed', at, { buttons: 1, clickCount: 1 });
    await mouse('mouseMoved', on, { buttons: 1 });
    await mouse('mouseMoved', end, { buttons: 1 });
    await mouse('mouseReleased', end, { buttons: 0, clickCount: 1 });
    await ask('reconEditor.trimSettled().then(() => true)');
  };
  const untrimmed = await trim();
  await carry('from', 0.25);
  const front = await until(async () => { const t = await trim(); return t && Math.abs(t[0] - length * 0.25) < 0.1 ? t : null; }, 5000);
  check(untrimmed == null && !!front, `the left side, pressed and carried to a quarter of the line, cuts the start: ${JSON.stringify(untrimmed)}, then ${JSON.stringify(await trim())}`);
  await carry('to', 0.6);
  const both = await until(async () => { const t = await trim(); return t && Math.abs(t[0] - length * 0.25) < 0.1 && Math.abs(t[1] - length * 0.6) < 0.1 ? t : null; }, 5000);
  await until(async () => { const t = await trim(); return t && (await film('currentTime')) < t[1] && !(await film('seeking')); }, 3000);
  const stands = await film('currentTime');
  check(!!both && stands >= both[0] && stands < both[1],
    `the right side, carried to six tenths, cuts the end, and the player stands inside the kept part: ${JSON.stringify(await trim())}, at ${stands.toFixed(2)} s`);
  // Inside the frame the line is the line still: a press there moves the player, not a side.
  const inside = await placeOf('#film-line', 0.4);
  await mouse('mouseMoved', inside, { button: 'none' });
  await mouse('mousePressed', inside, { buttons: 1, clickCount: 1 });
  await mouse('mouseReleased', inside, { buttons: 0, clickCount: 1 });
  const moved = await until(() => ask(`Math.abs(reconEditor.film.currentTime - ${length * 0.4}) < 0.4 && !reconEditor.film.seeking`), 5000);
  const kept = await trim();
  check(!!moved && !!both && !!kept && kept[0] === both[0] && kept[1] === both[1],
    `a press inside the frame moves the player and leaves the trim: at ${(await film('currentTime')).toFixed(2)} s, ${JSON.stringify(kept)}`);
  await carry('from', 0);
  await carry('to', 1);
  const whole = await until(async () => (await trim()) == null, 5000);
  const quiet = await state();
  check(!!whole && quiet.notes === 0 && !quiet.placing && quiet.recording, `both sides carried back to the ends keep the whole again, and no note was made: ${JSON.stringify(await trim())}, ${JSON.stringify(quiet)}`);

  console.log('=== and after a capture with a tool in hand');
  await ask(`reconEditor.strip.querySelector('.thumb[data-id="${shot}"]').click() || true`);
  await until(() => ask(`reconEditor.model.image.document_id === ${shot} && reconEditor.model.image.width > 0`));
  await press('#tools button[data-tool="callout"]');
  const armed = await until(() => ask('reconEditor.model.tool === "callout"'), 4000);
  const second = await invoke('editor_check_recording', { recovered: false, seconds: 12 });
  const shownAgain = await onRecording(second);
  const inHand = await state();
  await ask('reconEditor.film.muted = true');
  await press('#film');
  await sleep(400);
  const pressed = await state();
  check(!!armed && !!shownAgain && pressed.notes === 0 && !pressed.placing && pressed.recording,
    `with the callout tool left in hand (${inHand.tool}), a press on the recording makes no note: ${JSON.stringify(pressed)}`);
  await press('#film-play');
  const playingToo = await until(() => ask('!reconEditor.film.paused && reconEditor.film.currentTime > 0.2'), 6000);
  await press('#film-play');
  const pausedToo = await until(() => film('paused'), 4000);
  check(!!playingToo && !!pausedToo, `and the play button plays and pauses all the same: played ${!!playingToo}, paused ${!!pausedToo}`);

  await invoke('editor_check_recordings_clear');
  ws.close();
} catch (err) {
  check(false, `the check itself stopped: ${err && err.message ? err.message : err}`);
} finally {
  writeFileSync(join(out, 'stop'), '');
  await ended;
  rmSync(join(out, 'stop'), { force: true });
}
console.log(failed ? `RESULT: ${failed} line(s) failed.` : 'RESULT: the player answers a real press.');
process.exit(failed ? 1 : 0);
