// The notes Lasso leaves (Rotem, 2026-12-26): the evidence for `from_lasso.rs` and the page's
// half in index.html, run by --editor-check with the rest, or alone by
// --editor-check --only-lasso. The checks' own Lasso writes real folders, as the agreement
// between the two programs says and some that break it; nothing here calls the page's own
// taking, it only waits for what the folder brings.
//
// What a hidden desktop cannot show is not claimed: which window is in front is Windows' to say
// only on the screen someone looks at, so here it is what lies over the editor's window that is
// compared, before and after.

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export async function lassoChecks({ editor, invoke, say, check }) {
  const { model, stage } = editor;
  const strip = editor.strip;
  const el = (callout) => document.querySelector(`[data-id="${callout.id}"]`);
  const textOf = (callout) => el(callout).querySelector('.t');
  const until = async (test, ms = 10000) => {
    const started = performance.now();
    let value = await test();
    while (!value && performance.now() - started < ms) { await sleep(25); value = await test(); }
    return value;
  };

  const MIXED = 'הכפתור Send צריך להיות כחול, כמו ב-Figma';
  const ENGLISH = 'The Send button has to be blue, כמו בעמוד הבית';
  const LONG = 'בעמוד הבית הכותרת Welcome back, Dana צריכה להיות הרבה יותר קטנה, והכפתור Get started חייב לעבור לצד ימין, ליד הלוגו של Northwind. '
    + 'חוץ מזה Rachel Cohen ביקשה שהטקסט שמתחת יהיה בעברית בלבד, בלי Lorem ipsum, ושהתמונה של Acme Corporation תופיע רק אחרי שגוללים למטה. '
    + 'ובסוף תבדקו בבקשה שהטופס שולח את המייל גם ל-office@example.com וגם ל-Dana Levi, כי אתמול זה לא הגיע לאף אחד.';
  const WORDS_TOLD = ['Send', 'Figma', 'Northwind', 'Rachel', 'הכפתור', 'הכותרת', 'spoken', 'waits its turn'];

  let made = 0;
  const idOf = () => { made = Math.max(made + 1, Date.now()); return `${made}-0001`; };
  const put = async (over = {}) => {
    const note = { id: idOf(), width: 1200, height: 800, scale: 1, x: 420, y: 300, clicked: true, on_recon: false, text: MIXED, ...over };
    await invoke('editor_lasso_put', { note });
    return note;
  };
  const left = () => invoke('editor_lasso_left');
  const waits = async (id) => (await left()).waiting.includes(id);
  const documents = () => invoke('editor_documents');
  const recordOf = async (id) => JSON.parse(await invoke('editor_store_read', { id }));
  const surroundings = () => invoke('editor_surroundings');
  // The document a note became, once it is on screen; its number is found by its id on disk.
  const documentOf = async (id) => {
    for (const doc of (await documents()).reverse()) {
      const record = await recordOf(doc.id).catch(() => null);
      if (record && (record.lasso || []).includes(id)) return doc.id;
    }
    return null;
  };
  const shown = (text) => until(() => model.callouts.length === 1 && model.callouts[0].text === text && model.image.source === 'capture');
  // The page's own thumbnail, with the bubble, is the last thing a note does; the next check
  // starts after it.
  const quiet = async () => { await until(() => !editor.inHand() && !editor.isLanding()); await editor.thumbnailDone(); await sleep(60); };
  const fresh = async () => {
    await quiet();
    await editor.saveNow();
    await invoke('editor_store_reset');
    await invoke('editor_save_tabs', { tabs: { schema: 1, selected: 0, tabs: [] } });
    await editor.loadTabs();
    editor.documents.clear();
    await editor.loadImage(await invoke('editor_capture_probe', { width: 640, height: 400 }));
    await quiet();
  };

  // Recon has the keyboard, or not, and his pointer is over it, or over the client's site, as
  // the page would be told. A desktop nobody looks at gives the keyboard to no window, and no
  // real pointer moves here.
  const reallyHas = document.hasFocus;
  const keyboard = (has) => { document.hasFocus = () => has; };
  let over = false;
  const page = document.documentElement;
  page.matches = (selector) => (selector === ':hover' ? over : Element.prototype.matches.call(page, selector));
  // Notes pile up while the crop tool is in his hand and his pointer over Recon, and come at once
  // when it leaves: nothing was pressed, so there is no moment to wait.
  const pileUp = async (on) => { if (on) await editor.pickTool('crop'); keyboard(on); over = on; };
  // Whether a document's thumbnail, asked for as the timeline asks, is blue where its bubble is.
  const bubbleOnThumb = async (id, which = 0) => isBlue(await createImageBitmap(await (await fetch(`http://region.localhost/?thumb=${id}`, { cache: 'no-store' })).blob()), await recordOf(id), which);
  const isBlue = (bitmap, { width, height, notes }, which) => {
    const c = notes.callouts[which];
    const canvas = document.createElement('canvas');
    canvas.width = bitmap.width; canvas.height = bitmap.height;
    const g = canvas.getContext('2d');
    g.drawImage(bitmap, 0, 0);
    const k = bitmap.width / (width + notes.margin.left + notes.margin.right);
    let blue = 0;
    for (let i = 1; i <= 9; i += 1) {
      const x = Math.round((notes.margin.left + c.box.x + (c.box.width * i) / 10) * k);
      const y = Math.round((notes.margin.top + Math.min(height - 1, c.box.y + c.textSize)) * k);
      const [r, gr, b] = g.getImageData(x, y, 1, 1).data;
      if (b > 130 && b > r + 25 && b > gr + 25) blue += 1;
    }
    return blue >= 5;
  };

  const css = (x, y) => {
    const box = stage.getBoundingClientRect();
    return { clientX: box.left + model.offset.x + ((x - model.pan.x) * model.zoom) / editor.ratioOf(), clientY: box.top + model.offset.y + ((y - model.pan.y) * model.zoom) / editor.ratioOf() };
  };
  const pointer = (type, target, at) => target.dispatchEvent(new PointerEvent(type, {
    pointerId: 21, button: type === 'pointermove' ? -1 : 0, buttons: type === 'pointerup' ? 0 : 1, bubbles: true, cancelable: true, ...at,
  }));
  const press = (init) => { const e = new KeyboardEvent('keydown', { bubbles: true, cancelable: true, ...init }); (document.activeElement || window).dispatchEvent(e); return e.defaultPrevented; };
  const typed = (text) => document.execCommand('insertText', false, text);
  const undoKey = () => press({ key: 'z', code: 'KeyZ', ctrlKey: true });
  const redoKey = () => press({ key: 'Z', code: 'KeyZ', ctrlKey: true, shiftKey: true });
  const settings = (open) => { if (open) document.getElementById('win-settings').click(); else document.getElementById('settings-close').click(); return until(() => document.body.classList.contains('settings') === open); };

  const open = (text, at = { x: 200, y: 150 }) => {
    const bubble = editor.createCallout(at);
    editor.layoutScene();
    editor.startEditing(bubble);
    if (text) typed(text);
    return bubble;
  };
  const caret = () => { const s = window.getSelection(); return s.isCollapsed ? s.focusOffset : -1; };
  const over_recon = { clicked: false, on_recon: true };
  // Lasso needs a moment to hear his words, so a note comes some time after it was made: `act`
  // is what he does in between.
  const putAfter = async (over, act) => { const id = idOf(); await sleep(10); await act(); return put({ id, ...over }); };

  keyboard(false); // he is on the client's site: that is where a note comes from
  const began = Date.now();

  try {
    // ---------------------------------------------------------------- the one real risk
    say('');
    say('Lasso: a picture, a point and a sentence in the folder become a picture with an editable bubble, and the folder goes only once both are on disk');
    {
      await fresh();
      const id = idOf();
      const watched = invoke('editor_lasso_watch', { id, text: MIXED, atMostMs: 15000 });
      await sleep(60);
      await put({ id });
      const gone = await watched;
      check('at the first look that found the folder gone, the disk held the record with the note\'s id, his words in it, and the picture beside it, pixel for pixel the note\'s',
        gone.gone && gone.record && gone.words && gone.picture, JSON.stringify(gone));
      await shown(MIXED);
      const docs = await documents();
      check('it is one more document, and it is on screen in place of the picture before it', docs.length === 2 && docs[1].id === gone.document && model.image.document_id === gone.document && model.image.width === 1200,
        `${docs.length} documents, ${model.image.document_id} on screen, the note's is ${gone.document}`);
      const [callout] = model.callouts;
      const box = el(callout).getBoundingClientRect();
      check('with one ordinary callout, number 1, on the point he clicked, his words in it, blue and laid out', callout.number === 1 && callout.anchor.x === 420 && callout.anchor.y === 300
        && textOf(callout).textContent === MIXED && getComputedStyle(el(callout)).backgroundColor === 'rgb(45, 65, 215)' && box.width > 40 && box.height > 10, JSON.stringify(callout));

      await quiet();
      // Ctrl+Z pressed as the note lands is not a way to lose his words.
      undoKey();
      check('Ctrl+Z right after it arrived takes nothing off it: its arrival is no step of undo, as a capture\'s is not', model.callouts.length === 1 && model.callouts[0].text === MIXED && model.image.document_id === gone.document,
        `${model.callouts.length} callouts, ${model.image.document_id} on screen`);

      // Moved by a drag on its edge, then the words edited, each one step of Ctrl+Z.
      const was = { ...model.callouts[0].box };
      const edge = css(was.x + 6, was.y + 6);
      const to = css(was.x + 6 + 90, was.y + 6 + 45);
      pointer('pointerdown', el(model.callouts[0]), edge);
      pointer('pointermove', stage, to);
      pointer('pointerup', stage, to);
      const moved = { ...model.callouts[0].box };
      undoKey();
      const back = { ...model.callouts[0].box };
      redoKey();
      check('the bubble is dragged as any is, and Ctrl+Z and Ctrl+Shift+Z walk the move', Math.abs(moved.x - was.x - 90) <= 1 && Math.abs(moved.y - was.y - 45) <= 1 && back.x === was.x && back.y === was.y && model.callouts[0].box.x === moved.x,
        `${was.x},${was.y} to ${moved.x},${moved.y}, back ${back.x},${back.y}, again ${model.callouts[0].box.x}`);
      pointer('pointerdown', textOf(model.callouts[0]), css(moved.x + 60, moved.y + 45));
      const writing = !!model.editing;
      typed(' and larger');
      press({ key: 'Enter', code: 'Enter' });
      const edited = model.callouts[0].text;
      undoKey();
      const unedited = model.callouts[0].text;
      redoKey();
      check('a press on its words edits them, Enter keeps them, and Ctrl+Z and Ctrl+Shift+Z walk the edit', writing && edited === `${MIXED} and larger` && unedited === MIXED && model.callouts[0].text === edited, `"${edited}" then "${unedited}"`);
      const second = editor.createCallout({ x: 900, y: 600 });
      check('the next callout he makes by hand is number 2, in the size it would have been', second.number === 2 && second.textSize === 20, `number ${second.number}, size ${second.textSize}`);
      editor.removeCallout(second);
      model.nextNumber = 2;
      editor.layoutScene();

      // After a restart: the disk's own.
      await editor.saveNow();
      const tall = editor.heightOf(model.callouts[0]);
      const kept = { ...model.callouts[0], box: { ...model.callouts[0].box }, anchor: { ...model.callouts[0].anchor } };
      editor.documents.clear();
      model.callouts = [];
      model.image = { width: 0, height: 0, source: '' };
      await editor.loadImage(await invoke('editor_store_reload'));
      const now = model.callouts[0];
      check('after a restart it is back from the disk: the same words, the same place, the same point', model.callouts.length === 1 && now.text === kept.text && now.text === `${MIXED} and larger` && now.box.x === kept.box.x && now.box.y === kept.box.y && now.box.width === kept.box.width
        && now.anchor.x === 420 && now.anchor.y === 300 && now.number === 1 && model.image.document_id === gone.document && Math.abs(editor.heightOf(now) - tall) < 1, JSON.stringify(now));
    }

    // ---------------------------------------------------------------- fifteen at once
    say('');
    say('Lasso: fifteen notes waiting at once come in the order of their names, one after the other, each with its own words and its own thumbnail');
    {
      await fresh();
      await settings(true); // a dialog open: they pile up
      const base = Date.now();
      made = base + 20000;
      // Three of one millisecond, told apart by their counter, and written in a scrambled order.
      const ids = Array.from({ length: 15 }, (_, i) => (i < 3 ? `${base}-000${i + 1}` : `${base + i * 700}-0001`));
      const scrambled = ids.map((id, i) => ({ id, i })).sort((a, b) => ((a.i * 7) % 15) - ((b.i * 7) % 15));
      await Promise.all(scrambled.map(({ id, i }) => put({ id, text: `Send, remark ${i + 1}, הערה`, x: 60 + i * 70, y: 40 + i * 50, width: 1200, height: 800 })));
      await sleep(900);
      check('while a dialog is open every one of them stays in its folder', (await left()).waiting.length === 15 && (await documents()).length === 1, `${(await left()).waiting.length} waiting, ${(await documents()).length} document`);
      const seen = [];
      let started = 0;
      const watching = setInterval(() => { const id = model.image.document_id; if (seen[seen.length - 1] !== id) { seen.push(id); if (seen.length === 2) started = performance.now(); } }, 5);
      await settings(false);
      await until(async () => (await left()).waiting.length === 0 && model.callouts[0] && model.callouts[0].text === 'Send, remark 15, הערה', 40000);
      const took = performance.now() - started;
      await quiet();
      clearInterval(watching);
      const docs = (await documents()).slice(1);
      const records = [];
      for (const doc of docs) records.push(await recordOf(doc.id));
      check('they are documents in the order of their names, each with its own words, its own point and its own id', docs.length === 15 && records.every((r, i) => r.lasso.length === 1 && r.lasso[0] === ids[i]
        && r.notes.callouts.length === 1 && r.notes.callouts[0].text === `Send, remark ${i + 1}, הערה` && r.notes.callouts[0].anchor.x === 60 + i * 70 && r.notes.callouts[0].anchor.y === 40 + i * 50),
        `${docs.length} documents: ${records.map((r) => r.notes.callouts[0].text.match(/\d+/)[0]).join(' ')}, ${Math.round(took)} ms from the first to the last`);
      check('each was shown, in that order, and the last is on screen', JSON.stringify(seen.slice(-15)) === JSON.stringify(docs.map((d) => d.id)) && model.image.document_id === docs[14].id, `${seen.length} pictures seen`);
      check('the folder is empty', (await until(async () => { const l = await left(); return l.waiting.length + l.writing.length === 0; })) === true, JSON.stringify(await left()));
      const blue = [];
      for (const doc of docs) blue.push(await bubbleOnThumb(doc.id));
      check('every one of the fifteen thumbnails carries its bubble', blue.length === 15 && blue.every(Boolean), blue.map((v) => (v ? 'yes' : 'no')).join(' '));
      const inCells = [...strip.querySelectorAll('.thumb[data-id]')].filter((cell) => docs.some((d) => d.id === Number(cell.dataset.id)));
      const images = inCells.map((cell) => cell.querySelectorAll('img').length);
      const shownBlue = [];
      for (const cell of inCells) shownBlue.push(cell.querySelector('img') ? await isBlue(await createImageBitmap(cell.querySelector('img')), await recordOf(Number(cell.dataset.id)), 0) : false);
      const cellsRight = inCells.length > 3 && images.every((n) => n === 1) && shownBlue.every(Boolean);
      // The answer to a new cell's first ask, the picture alone, held back until after the one with
      // the bubble.
      const fetched = window.fetch;
      let slowed = 0;
      window.fetch = async (url, ...rest) => { const answer = await fetched(url, ...rest); if (String(url).includes('thumb=') && !slowed) { slowed += 1; await sleep(700); } return answer; };
      const slow = await put({ text: 'spoken over a slow thumbnail' });
      await shown(slow.text);
      await quiet();
      await sleep(1000);
      window.fetch = fetched;
      const cell = strip.querySelector(`.thumb[data-id="${model.image.document_id}"]`);
      check('a cell whose first picture comes late keeps the one with the bubble, alone', slowed === 1 && cell.querySelectorAll('img').length === 1 && await isBlue(await createImageBitmap(cell.querySelector('img')), await recordOf(model.image.document_id), 0), `${cell.querySelectorAll('img').length} pictures in it`);
      check('and each of the fifteen\'s cells in the timeline shows that one picture and no other', cellsRight, `${inCells.length} cells on screen, ${images.join(' ')} pictures, blue ${shownBlue.map((v) => (v ? 'yes' : 'no')).join(' ')}`);
    }

    // ---------------------------------------------------------------- twice, and deleted
    say('');
    say('Lasso: an id a document already holds makes no second one, and its folder is removed; a note he deleted does not come back');
    {
      await fresh();
      const note = await put({ text: ENGLISH });
      await shown(ENGLISH);
      await until(async () => !(await waits(note.id)));
      await quiet();
      const before = (await documents()).length;
      await put({ ...note });
      const removed = await until(async () => !(await waits(note.id)), 5000);
      await sleep(500);
      check('the same id a second time: its folder is removed, and there is no second document', removed && (await documents()).length === before, `removed ${removed}, ${(await documents()).length} documents, ${before} before`);
      await pileUp(true);
      const one = await put({ text: 'spoken once, asked for twice' });
      const twice = await invoke('editor_lasso_twice', { id: one.id, notes: editor.notesFor(one) });
      check('asked for twice at the same moment, as by a page that loads again, it is one document', twice.filter((d) => d !== null).length === 1 && (await documents()).length === before + 1, JSON.stringify(twice));
      await editor.deleteDocument(twice.find((d) => d !== null));
      await pileUp(false);
      await quiet();
      const id = await documentOf(note.id);
      await editor.deleteDocument(id);
      await quiet();
      await put({ ...note });
      const again = await until(async () => !(await waits(note.id)), 5000);
      await sleep(500);
      check('deleted, and the same id once more: its folder is removed and the picture stays in the trash', again && (await documentOf(note.id)) === null && (await documents()).length === before - 1 && (await invoke('editor_trash_list')).some(([t]) => t === id),
        `removed ${again}, ${(await documents()).length} documents`);
      undoKey();
      await until(async () => (await documents()).length === before);
      check('Ctrl+Z brings the deleted one back, its id with it', (await documentOf(note.id)) === id, `${await documentOf(note.id)}`);
    }

    // ---------------------------------------------------------------- broken ones between good ones
    say('');
    say('Lasso: a note that cannot be read stays in its folder, whole, so Lasso can tell him it was not taken; it never holds up the ones after it, and the log says so once, without his words');
    {
      await fresh();
      await pileUp(true);
      const flaws = ['torn json', 'words for a number', 'no json', 'no picture', 'torn picture', 'not a png', 'wrong size', 'another id', 'version', 'no words', 'a size there is no room for'];
      const good = [];
      const bad = [];
      good.push(await put({ text: 'spoken 0' }));
      for (const [i, flaw] of flaws.entries()) {
        bad.push(await put({ text: 'spoken, and lost to a parser: הכותרת', flaw }));
        good.push(await put({ text: `spoken ${i + 1}` }));
      }
      const unfinished = await put({ text: 'spoken, still being written', flaw: 'still being written' });
      await pileUp(false);
      await shown(`spoken ${flaws.length}`);
      await until(async () => (await left()).waiting.length === bad.length);
      await quiet();
      const now = await left();
      const words = [];
      for (const doc of (await documents()).slice(1)) words.push((await recordOf(doc.id)).notes.callouts[0].text);
      check(`with a good note before, between and after ${flaws.length} broken ones, every good one is a document, in its order`, JSON.stringify(words) === JSON.stringify(good.map((n) => n.text)), words.join(' | '));
      // Two files each, but for the one with no words and the one with no picture.
      const whole = () => JSON.stringify(now.waiting) === JSON.stringify(bad.map((n) => n.id).sort());
      check('every broken one is still in its folder, with all it had', whole() && now.files === 2 * bad.length - 2, `${now.waiting.length} of ${bad.length}, ${now.files} files`);
      check('a name that starts with a dot is left alone', now.writing.length === 1 && now.writing[0] === `.${unfinished.id}`, JSON.stringify(now.writing));
      // Lying there they cost nothing: the page is not told of them, and nothing looks at them again.
      let told = 0;
      const deaf = await window.__TAURI__.event.listen('lasso-notes', () => { told += 1; });
      await sleep(1700);
      const toldOf = told;
      const later = await put({ text: 'spoken after all of them' });
      await shown(later.text);
      await until(async () => !(await waits(later.id)));
      deaf();
      const log = (await invoke('editor_timing_log')).split('\n');
      const said = bad.map((n) => log.filter((line) => line.includes(`lasso note ${n.id} `)));
      check('the log says each one\'s id and why, once', said.every((lines) => lines.length === 1 && lines[0].includes('cannot be read, ')), said.map((lines, i) => `${flaws[i]}: ${lines.length === 1 ? lines[0].split('cannot be read, ')[1] : `${lines.length} LINES`}`).join(' | '));
      check('while they lie there the page is told of nothing, and the next note comes at once', toldOf === 0 && (await documentOf(later.id)) === model.image.document_id, `told ${toldOf} times in 1.7 s`);

      // Seen within a quarter of a second of the rename that says it is whole.
      let heard = 0;
      const stop = await window.__TAURI__.event.listen('lasso-notes', () => { heard = heard || performance.now(); });
      await sleep(300);
      const renamed = performance.now();
      await invoke('editor_lasso_rename', { id: unfinished.id });
      await shown('spoken, still being written');
      const showed = performance.now() - renamed;
      stop();
      check('renamed, it is noticed within a quarter of a second and shown', heard > 0 && heard - renamed < 250 && model.callouts[0].text === 'spoken, still being written', `noticed ${Math.round(heard - renamed)} ms after the rename, on screen after ${Math.round(showed)} ms in this unoptimized build`);

    }

    // ---------------------------------------------------------------- a file another program holds
    say('');
    say('Lasso: a note whose file another program holds for a moment keeps its place; held for longer, the ones after it go on, and it comes when it is free');
    {
      await fresh();
      await pileUp(true);
      const held = await put({ text: 'held for a moment' });
      const after = await put({ text: 'the one after it' });
      await invoke('editor_lasso_hold', { id: held.id, file: 'picture.png', forMs: 1200, shared: false });
      await pileUp(false);
      await shown('the one after it');
      await until(async () => (await left()).waiting.length === 0);
      const a = await documentOf(held.id);
      const b = await documentOf(after.id);
      check('held for a second, it still comes before the one after it', a !== null && b !== null && a < b, `${a} then ${b}`);
      await quiet();
      await pileUp(true);
      const long = await put({ text: 'held for long' });
      const next = await put({ text: 'not held up by it' });
      await invoke('editor_lasso_hold', { id: long.id, file: 'note.json', forMs: 4500, shared: false });
      await pileUp(false);
      const passed = await until(() => model.callouts[0] && model.callouts[0].text === 'not held up by it', 4400);
      const stillThere = await waits(long.id);
      await shown('held for long');
      check('its words held for longer, the one after it goes on, and it is taken in once it is free', !!passed && stillThere && (await documentOf(long.id)) > (await documentOf(next.id)), `passed ${!!passed}`);
      await quiet();
      await pileUp(true);
      const longer = await put({ text: 'its picture held for long' });
      await put({ text: 'not held up by its picture' });
      await put({ text: 'nor the one after that' });
      await invoke('editor_lasso_hold', { id: longer.id, file: 'picture.png', forMs: 5500, shared: false });
      await pileUp(false);
      const both = await until(() => model.callouts[0] && model.callouts[0].text === 'nor the one after that', 5400);
      const there = await waits(longer.id);
      await shown('its picture held for long');
      check('its picture held for longer, the two after it go on, and it comes when it is free', !!both && there && (await documentOf(longer.id)) === model.image.document_id, `passed ${!!both}, still there ${there}`);

      // Held for as long as it takes: said once, tried less often, and it still comes.
      await quiet();
      await pileUp(true);
      const stuck = await put({ text: 'held for a very long time' });
      const free = await put({ text: 'spoken after the stuck one' });
      await invoke('editor_lasso_hold', { id: stuck.id, file: 'note.json', forMs: 16500, shared: false });
      const from = performance.now();
      await pileUp(false);
      await shown(free.text);
      const past = performance.now() - from;
      await sleep(15800 - past);
      const lines = (await invoke('editor_timing_log')).split('\n').filter((line) => line.includes(`lasso note ${stuck.id} `));
      const inPlace = await waits(stuck.id);
      const came = await until(() => model.callouts[0] && model.callouts[0].text === 'held for a very long time', 9000);
      check('held for more than ten seconds: the one after it came long ago, it stays in its folder, the log says so once, and it is taken in when it is free', past < 4000 && inPlace && lines.length === 1 && lines[0].includes('cannot be read yet, ') && !!came, `the next after ${Math.round(past)} ms, in its place ${inPlace}, came ${!!came}; ${lines.join(' | ')}`);
    }

    // ---------------------------------------------------------------- while he writes
    say('');
    say('Lasso: a bubble open for writing. A note made before the last thing he did in it waits; words said over Recon go into it at the caret, a space on either side and never two');
    {
      await fresh();
      keyboard(true); // his clicks on the site are Lasso's, so nothing takes it from Recon
      const own = model.image.document_id;
      const bubble = open('I was writing');
      const now = () => textOf(bubble).textContent.replace(/\u00a0/g, ' ');
      const lines = () => textOf(bubble).innerText.replace(/\u00a0/g, ' ').replace(/\n+$/, ''); // a line's end is the engine's own, and no letter of textContent
      const waiting = await putAfter({ text: 'waits its turn' }, () => typed(' on'));
      const early = await put({ id: `${Date.now() - 60000}-0001`, text: 'spoken before the bubble', ...over_recon });
      await sleep(2700); // longer than the moment any press gets
      check('a note made before his last key is still in its folder, his picture and his bubble are where they were, and every letter and the caret are in it', (await waits(waiting.id)) && model.image.document_id === own && model.editing === bubble && now() === 'I was writing on' && caret() === 16 && document.activeElement === textOf(bubble),
        `caret ${caret()}, "${now()}"`);

      // Words over Recon, whoever has the keyboard, past the note that waits. After a letter and
      // before a space: one before them, none after.
      keyboard(false);
      window.getSelection().collapse(textOf(bubble).firstChild, 5);
      const say1 = await put({ text: 'spoken words', ...over_recon });
      await until(() => now().includes('spoken words'));
      check('words said over Recon go in at the caret, past the note that waits: a space before them after a letter, none after them where one stands', now() === 'I was spoken words writing on' && caret() === 18 && model.editing === bubble && (await waits(waiting.id)),
        `"${now()}", caret ${caret()}`);
      check('words said over Recon before he opened the bubble are not for it: they wait with the rest', !now().includes('before') && (await waits(early.id)), `"${now()}"`);
      await until(async () => !(await waits(say1.id)));
      const record = await recordOf(own);
      check('that is the whole note: no new document, and its folder went once the words and its id were on disk', (await documents()).length === 1 && !(await waits(say1.id)) && JSON.stringify(record.lasso) === JSON.stringify([say1.id]) && record.notes.callouts[0].text === now(),
        `${(await documents()).length} documents, ${JSON.stringify(record.lasso)}, "${record.notes.callouts[0].text}"`);
      const speak = async (text, at, want) => {
        if (at != null) window.getSelection().collapse(textOf(bubble).firstChild, at);
        await put({ text, ...over_recon });
        await until(() => now().includes(text));
        return now() === want ? '' : `"${now()}" for "${want}"`;
      };
      const wrong = [
        await speak('twice', null, 'I was spoken words twice writing on'),
        await speak('חיפה', 0, 'חיפה I was spoken words twice writing on'),
        await speak('at the end', now().length, 'חיפה I was spoken words twice writing on at the end '),
        await speak('כחול', null, 'חיפה I was spoken words twice writing on at the end כחול '),
        await speak('within', 7, 'חיפה I within was spoken words twice writing on at the end כחול '),
        await speak('split', 8, 'חיפה I w split ithin was spoken words twice writing on at the end כחול '),
      ];
      const above = now();
      window.getSelection().collapse(textOf(bubble).firstChild, above.length);
      press({ key: 'Enter', code: 'Enter', shiftKey: true });
      await speak('a new line', null, '');
      if (lines() !== `${above}\na new line `) wrong.push(`a new line: ${JSON.stringify(lines())}`);
      check('two talks in a row, at the start, at the end, after a space, before one, inside a word and on a new line: one space on either side, never two, none at a line\'s start', wrong.every((w) => !w), wrong.filter(Boolean).join('; ') || JSON.stringify(lines()));

      // A stretch he marked is not typed over; and each thing is a step of the typing's own Ctrl+Z.
      const full = now();
      window.getSelection().setBaseAndExtent(textOf(bubble).firstChild, 4, textOf(bubble).firstChild, 0); // from its end to its start
      await put({ text: 'and more', ...over_recon });
      await until(() => now().includes('and more'));
      check('a stretch he had marked stays, the words after it', now() === `חיפה and more${full.slice(4)}`, `"${now()}"`);
      document.execCommand('undo');
      check('the typing\'s own Ctrl+Z takes the words back as one thing, their spaces with them', now() === full, `"${now()}"`);
      window.getSelection().collapse(textOf(bubble).firstChild, 4);
      typed(' then');
      await put({ text: 'said between', ...over_recon });
      await until(() => now().includes('said between'));
      typed(' mine');
      const steps = [now()];
      for (let i = 0; i < 3; i += 1) { document.execCommand('undo'); steps.push(now()); }
      const rest = full.slice(4);
      check('typed before the words, the words, and typed after them are three steps of it', JSON.stringify(steps) === JSON.stringify([`חיפה then said between mine${rest}`, `חיפה then said between${rest}`, `חיפה then${rest}`, full]), JSON.stringify(steps.map((s) => s.slice(0, 40))));

      // No caret anywhere: another part of the page was pressed since.
      textOf(bubble).blur();
      window.getSelection().removeAllRanges();
      await put({ text: 'with no caret', ...over_recon });
      await until(() => now().includes('with no caret'));
      check('with no caret left in the open bubble they go at its end', now() === `${full}with no caret ` && model.editing === bubble, `"${now().slice(-30)}"`);

      const kept = lines();
      press({ key: 'Enter', code: 'Enter' });
      await shown('waits its turn');
      const mine = await recordOf(own);
      await until(async () => !(await waits(waiting.id)));
      const [earlier, later] = [await documentOf(early.id), await documentOf(waiting.id)];
      check('the bubble closed, the ones that waited come, in the order they were said, and his own words are kept in his own picture', earlier !== null && earlier < later && model.image.document_id === later && (await documents()).length === 3 && mine.notes.callouts[0].text === kept && (await bubbleOnThumb(own)), `${earlier} then ${later}, "${mine.notes.callouts[0].text.slice(-20)}"`);
    }

    // ---------------------------------------------------------------- a bubble he left open
    say('');
    say('Lasso: a bubble he left open. A note made after the last thing he did in it says he has moved on: the bubble is closed as a click beside it closes it, and the notes go in, the oldest first');
    {
      await fresh();
      keyboard(true);
      const seen = [];
      const watching = setInterval(() => { const id = model.image.document_id; if (seen[seen.length - 1] !== id) seen.push(id); }, 5);
      const left1 = model.image.document_id;
      open('corrected and left');
      await sleep(40);
      const newer = await put({ text: 'spoken after he moved on' });
      await shown(newer.text);
      const first = await recordOf(left1);
      check('a clicked note newer than his last key: his bubble is closed and saved, on that picture\'s thumbnail too, and the note is shown, though Recon had the keyboard all along', (await documentOf(newer.id)) === model.image.document_id && !model.editing && first.notes.callouts.length === 1 && first.notes.callouts[0].text === 'corrected and left' && (await bubbleOnThumb(left1)),
        `"${first.notes.callouts.map((c) => c.text).join('|')}"`);

      // Two made before his last key wait, whatever they are, and a newer one lets all three in.
      await quiet();
      const left2 = model.image.document_id;
      const bubble = open('still in it', { x: 300, y: 560 });
      const ids1 = [idOf(), idOf()];
      await sleep(10);
      typed(' and on');
      const one = await put({ id: ids1[0], text: 'waits, the first' });
      const two = await put({ id: ids1[1], text: 'waits, the second', clicked: false });
      await sleep(2700);
      const held = (await waits(one.id)) && (await waits(two.id)) && model.editing === bubble && textOf(bubble).textContent === 'still in it and on';
      const three = await put({ text: 'the newer one', clicked: false });
      await shown(three.text);
      await quiet();
      const ids = [await documentOf(one.id), await documentOf(two.id), await documentOf(three.id)];
      const second = (await recordOf(left2)).notes.callouts;
      check('two made before his last key wait, one of them without a click, and a newer one lets all three in, in their order, each shown', held && JSON.stringify(seen.slice(-3)) === JSON.stringify(ids) && ids[0] < ids[1] && ids[1] < ids[2] && second.length === 2 && second[1].text === 'still in it and on', `waited ${held}, ${ids.join(' ')}, "${second.map((c) => c.text).join('|')}"`);
      clearInterval(watching);

      // Words without a click, his pointer not on Recon: a note like any other, the bubble closed.
      const left3 = model.image.document_id;
      open('left for the site', { x: 300, y: 560 });
      await sleep(40);
      const away = await put({ text: 'spoken over the site', clicked: false });
      await shown(away.text);
      const third = (await recordOf(left3)).notes.callouts;
      check('words said without a click over the site, a bubble open: a picture of their own, and nothing of them in the bubble', (await documentOf(away.id)) === model.image.document_id && third.length === 2 && third[1].text === 'left for the site', `"${third.map((c) => c.text).join('|')}"`);
      await quiet();
      const alone = await put({ text: 'spoken over Recon with no bubble open', x: 600, y: 400, ...over_recon });
      await shown(alone.text);
      check('with no bubble open, words said over Recon are a note like any other', (await documentOf(alone.id)) === model.image.document_id && model.callouts[0].anchor.x === 600, JSON.stringify(model.callouts[0].box));

      // What is, and what is not, something he did in the bubble. Lasso's own key held down
      // repeats in it; a key pressed before he let go may reach the page after it.
      const passes = async (text, act) => {
        await quiet();
        const on = model.image.document_id;
        const mine = open(text, { x: 300, y: 560 });
        await sleep(40);
        const note = await put({ text: `spoken: ${text}`, ...await act(mine) });
        return !!(await until(() => model.callouts.length === 1 && model.callouts[0].text === note.text, 4000)) && (await recordOf(on)).notes.callouts[1].text === text;
      };
      const talk = await passes('the key he holds', async (mine) => {
        const at = Date.now();
        for (let i = 0; i < 6; i += 1) { for (const key of ['Control', 'F9']) textOf(mine).dispatchEvent(new KeyboardEvent('keydown', { key, code: key, repeat: i > 0, bubbles: true, cancelable: true })); await sleep(20); }
        return { id: `${at + 10}-0001` };
      });
      const late = await passes('a key heard late', async (mine) => {
        const event = new KeyboardEvent('keydown', { key: 'Home', code: 'Home', bubbles: true, cancelable: true });
        await sleep(80);
        textOf(mine).dispatchEvent(event);
        return { id: `${Date.now() - 40}-0001` };
      });
      check('Lasso\'s own key held down in the bubble is nothing he did there, and a key counts from when he pressed it, not from when the page heard it', talk && late, `the held key ${talk}, the late one ${late}`);
      const waitsAfter = async (text, act) => {
        await quiet();
        const mine = open(text, { x: 300, y: 560 });
        const note = await putAfter({ text: `spoken: ${text}` }, () => act(mine));
        await sleep(2700);
        const waited = (await waits(note.id)) && model.editing === mine;
        press({ key: 'Enter', code: 'Enter' });
        return waited && !!(await shown(note.text));
      };
      const pasted = await waitsAfter('a paste', (mine) => { const data = new DataTransfer(); data.setData('text/plain', ' pasted'); textOf(mine).dispatchEvent(new ClipboardEvent('paste', { bubbles: true, cancelable: true, clipboardData: data })); });
      const clicked = await waitsAfter('a click', (mine) => { const box = textOf(mine).getBoundingClientRect(); const at = { clientX: box.left + 8, clientY: box.top + 8 }; pointer('pointerdown', textOf(mine), at); pointer('pointerup', textOf(mine), at); textOf(mine).click(); });
      const arrow = await waitsAfter('an arrow key', () => { press({ key: 'ArrowLeft', code: 'ArrowLeft' }); });
      check('a paste, a click in it and an arrow key each say he is still in the bubble', pasted && clicked && arrow, `paste ${pasted}, click ${clicked}, arrow ${arrow}`);

      // The tool that made the bubble is still in hand, and his pointer came back over Recon.
      await quiet();
      const left4 = model.image.document_id;
      await editor.pickTool('callout');
      for (const at of [css(300, 560), css(360, 620)]) { pointer('pointerdown', stage, at); pointer('pointerup', stage, at); stage.click(); }
      typed('made by hand');
      over = true;
      const armed = model.tool === 'callout' && !!model.editing;
      await sleep(40);
      const back = await put({ text: 'spoken, and the pointer came back' });
      await shown(back.text);
      over = false;
      check('the tool a bubble was made with, still in hand, holds nothing up', armed && (await documentOf(back.id)) === model.image.document_id && (await recordOf(left4)).notes.callouts[1].text === 'made by hand', `armed ${armed}, tool ${model.tool}`);

      // An empty one goes, as a click beside it makes it go, its number with it.
      await quiet();
      const left5 = model.image.document_id;
      open('', { x: 300, y: 560 });
      await sleep(40);
      const next = await put({ text: 'spoken over an empty bubble' });
      await shown(next.text);
      const bare = editor.documents.get(left5);
      check('an empty bubble left open is dropped, as a click beside it drops it, and its number is free again', bare.callouts.length === 1 && bare.nextNumber === 2, `${bare.callouts.length} callouts, the next number ${bare.nextNumber}`);

      // Back to typing in the instant the bubble is closed under him: the Backspace was for a
      // letter, and the bubble, closed and still selected, must not go by it.
      await quiet();
      const left6 = model.image.document_id;
      open('not to be deleted', { x: 300, y: 560 });
      await sleep(40);
      await invoke('editor_lasso_slow', { keepMs: 0, showMs: 500 });
      const closing = await put({ text: 'spoken as he came back to type' });
      await until(() => editor.isLanding());
      const closed = !model.editing && model.image.document_id === left6;
      press({ key: 'Backspace', code: 'Backspace' });
      press({ key: 'c', code: 'KeyC' });
      await shown(closing.text);
      await invoke('editor_lasso_slow', { keepMs: 0, showMs: 0 });
      await quiet();
      const safe = (await recordOf(left6)).notes.callouts;
      check('a Backspace in the instant his bubble is closed for a note does not delete the bubble, nor does a letter pick a tool', closed && safe.length === 2 && safe[1].text === 'not to be deleted' && editor.documents.get(left6).callouts.length === 2 && model.tool === null, `closed ${closed}, ${safe.length} callouts on disk`);

      // A text note being typed is a bubble in all of this.
      const plain = editor.createTextNote({ x: 200, y: 560 });
      editor.layoutScene();
      editor.startEditing(plain);
      const forText = await put({ text: 'spoken into plain text', ...over_recon });
      await until(() => textOf(plain).textContent.includes('spoken into plain text'));
      await until(async () => !(await waits(forText.id)));
      check('a text note being typed takes words said over Recon the same way', textOf(plain).textContent === 'spoken into plain text ' && model.editing === plain, `"${textOf(plain).textContent}"`);
      press({ key: 'Enter', code: 'Enter' });
      keyboard(false);
    }

    // ---------------------------------------------------------------- what else can be in his hand
    say('');
    say('Lasso: a note waits for whatever is in his hand, and comes when it is over');
    {
      await fresh();
      const plus = document.getElementById('tab-add');
      const tabbar = editor.tabbar;
      plus.click();
      await editor.loadImage(await invoke('editor_capture_probe', { width: 640, height: 400 }));
      await editor.loadImage(await invoke('editor_capture_probe', { width: 640, height: 400 }));
      await until(() => strip.querySelectorAll('.thumb').length === 2);
      await quiet();
      const thumb = (i) => strip.querySelectorAll('.thumb')[i];
      const middle = (node, dx = 0) => { const r = node.getBoundingClientRect(); return { clientX: r.left + r.width / 2 + dx, clientY: r.top + r.height / 2 }; };
      const nameOf = () => tabbar.querySelector('.tab.selected .name');
      let bubble = null;
      const hands = [
        ['a drag that pans the picture', () => pointer('pointerdown', stage, css(320, 60)), () => pointer('pointerup', stage, css(320, 60))],
        ['a bubble being dragged', async () => {
          bubble = editor.createCallout({ x: 100, y: 80 }); bubble.text = 'dragged'; editor.layoutScene(); editor.record();
          pointer('pointerdown', el(bubble), css(bubble.box.x + 5, bubble.box.y + 5));
          pointer('pointermove', stage, css(bubble.box.x + 25, bubble.box.y + 15));
        }, async () => {
          const at = { ...bubble.box };
          pointer('pointermove', stage, css(at.x + 5 + 30, at.y + 5 + 10));
          const went = { ...bubble.box };
          pointer('pointerup', stage, css(at.x + 5 + 30, at.y + 5 + 10));
          check('and the drag goes on under his hand, the note waiting', went.x === at.x + 30 && went.y === at.y + 10, `${at.x},${at.y} to ${went.x},${went.y}`);
        }],
        ['the crop tool, while his pointer is over Recon', () => pileUp(true), () => { press({ key: 'Escape', code: 'Escape' }); return pileUp(false); }],
        ['a crop handle being dragged', async () => { await editor.pickTool('crop'); const h = document.querySelector('#crop .h[data-edge="e"]'); pointer('pointerdown', h, middle(h)); pointer('pointermove', stage, middle(h, -30)); },
          () => pointer('pointerup', stage, css(500, 200))],
        ['a callout between its two clicks', async () => { keyboard(true); over = true; await editor.pickTool('callout'); pointer('pointerdown', stage, css(200, 200)); pointer('pointerup', stage, css(200, 200)); },
          () => { press({ key: 'Escape', code: 'Escape' }); editor.setTool(null); keyboard(false); over = false; }],
        ['a tab\'s name being edited', () => nameOf().click(), () => nameOf().blur()],
        ['a menu open on a thumbnail', () => thumb(0).dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, button: 2, clientX: 40, clientY: 700 })), () => pointer('pointerdown', document.body, { clientX: 5, clientY: 5 })],
        ['a thumbnail being dragged in its tab', () => { pointer('pointerdown', thumb(0), middle(thumb(0))); pointer('pointermove', strip, middle(thumb(0), 12)); }, () => { pointer('pointerup', strip, middle(thumb(0), 12)); thumb(0).dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true })); }],
        ['thumbnails marked by Ctrl, while his pointer is over Recon', () => { keyboard(true); over = true; thumb(1).dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, ctrlKey: true })); }, () => { keyboard(false); over = false; }],
        ['the timeline\'s edge being dragged', () => pointer('pointerdown', document.getElementById('strip-handle'), { clientX: 400, clientY: 500 }), () => pointer('pointerup', document.getElementById('strip-handle'), { clientX: 400, clientY: 500 })],
        ['Settings', () => settings(true), () => settings(false)],
      ];
      for (const [what, take, letGo] of hands) {
        await take();
        const on = model.image.document_id;
        const note = await put({ text: `waits its turn: ${what}` });
        await sleep(2700); // longer than the moment any press gets
        const waited = (await waits(note.id)) && model.image.document_id === on;
        await letGo();
        const came = await shown(note.text);
        check(`${what}: the note waits, and comes after`, waited && !!came, `waited ${waited}, came ${!!came}`);
        await quiet();
      }
      // Left behind as he went back to the site, a tool and marks hold nothing: by the keyboard,
      // or by the pointer alone, since a click of Lasso's need not reach the site.
      await editor.pickTool('arrow');
      over = true;
      const note = await put({ text: 'spoken over a tool left in hand' });
      check('a tool left in hand while another program has the keyboard holds nothing up', !!(await shown(note.text)) && model.tool === null, `tool ${model.tool}`);
      await quiet();
      await editor.pickTool('crop');
      keyboard(true);
      over = false;
      const pointed = await put({ text: 'spoken with the pointer on the site' });
      check('nor does one while his pointer is over the site, though Recon still has the keyboard', !!(await shown(pointed.text)) && model.tool === null, `tool ${model.tool}`);
      // Out of the window and back, or gone: two seconds tell.
      await quiet();
      await editor.pickTool('crop');
      over = true;
      const slipped = await put({ text: 'spoken as the pointer slipped out' });
      await sleep(2500);
      const waitedFirst = await waits(slipped.id);
      pointer('pointermove', document.body, { clientX: 3, clientY: 3, buttons: 0 });
      over = false;
      const out = performance.now();
      await sleep(1400);
      const waitedStill = (await waits(slipped.id)) && model.tool === 'crop';
      await shown(slipped.text);
      const goneFor = performance.now() - out;
      check('his pointer out of Recon for a moment is not him gone: the tool in his hand holds the note for two seconds more', waitedFirst && waitedStill && goneFor > 1950 && goneFor < 3500, `waited ${waitedFirst} and ${waitedStill}, came ${Math.round(goneFor)} ms after it left`);
      keyboard(false);

      // The timeline's own scroller, dragged: only its scrolling is heard.
      await quiet();
      pointer('pointerdown', strip, middle(strip));
      const scrolled = await put({ text: 'spoken while the timeline scrolled' });
      for (let i = 0; i < 9; i += 1) { await sleep(300); strip.dispatchEvent(new Event('scroll')); }
      const underHand = await waits(scrolled.id);
      pointer('pointerup', strip, middle(strip));
      check('the timeline\'s own scroller dragged for longer than that: the note waits, and comes after', underHand && !!(await shown(scrolled.text)), `waited ${underHand}`);
    }

    // ---------------------------------------------------------------- what the page hears no press of
    say('');
    say('Lasso: a note waits the same moment after what the page hears no press of: Settings closed by a key, Windows\' own dialogs');
    {
      await fresh();
      const after = async (text, close) => {
        const note = await put({ text });
        await sleep(2500);
        const waited = await waits(note.id);
        await close();
        const from = performance.now();
        await shown(note.text);
        const took = performance.now() - from;
        await quiet();
        return waited && took > 1800 && took < 3500 ? '' : `${text}: waited ${waited}, came ${Math.round(took)} ms after it`;
      };
      await settings(true);
      const escaped = await after('spoken over Settings', () => { press({ key: 'Escape', code: 'Escape' }); return until(() => !document.body.classList.contains('settings')); });
      check('Settings closed with Escape', !escaped, escaped);
      let dialogs = [];
      const stop = await window.__TAURI__.event.listen('dialogs-open', (event) => dialogs.push(event.payload));
      press({ key: 'o', code: 'KeyO', ctrlKey: true });
      const opened = await until(() => dialogs.length === 1, 8000);
      const cancelled = await after('spoken over the file picker', async () => {
        await until(async () => (await invoke('editor_lasso_cancel_dialogs')) > 0);
        await until(() => dialogs.length === 2);
      });
      stop();
      check('the real file picker, opened by Ctrl+O and cancelled', opened && !cancelled && JSON.stringify(dialogs) === '[1,0]', `${JSON.stringify(dialogs)} ${cancelled}`);

      // A file that did not open: its line is not the note's to take away.
      const hud = document.getElementById('hud');
      await invoke('editor_lasso_open_named', { path: `${await invoke('editor_make_folder')}\\not-there.png` }).catch(() => {});
      const line = await until(() => hud.textContent.includes('NOT OPENED: not-there.png'));
      const come = await put({ text: 'spoken as a file did not open' });
      await shown(come.text);
      await quiet();
      check('the line about a file that did not open stays when a note comes', !!line && hud.textContent.includes('NOT OPENED: not-there.png'), hud.textContent.split('\n').pop().slice(0, 80));
    }

    // ---------------------------------------------------------------- what was refused of the picture that left
    say('');
    say('Lasso: what was refused of the picture a note takes the place of is said as that picture\'s, and stays said');
    {
      await fresh();
      const hud = document.getElementById('hud');
      const own = model.image.document_id;
      const held = await invoke('editor_hold_clipboard', { on: true });
      press({ key: 'c', code: 'KeyC', ctrlKey: true });
      await until(() => hud.textContent.includes('NOT COPIED'));
      const said = performance.now();
      const note = await put({ text: 'spoken as the copy was refused' });
      await shown(note.text);
      const took = performance.now() - said;
      await invoke('editor_hold_clipboard', { on: false });
      await quiet();
      check('a copy refused: he has two seconds from the line to try again, and over the note it says it was an earlier picture', held && took > 1900 && hud.textContent.includes('NOT COPIED: an earlier picture, not this one'), `held ${held}, ${Math.round(took)} ms, "${hud.textContent.split('\n').pop().slice(0, 80)}"`);

      // That picture's own save alone is refused; the note's own is not.
      strip.querySelector(`.thumb[data-id="${own}"]`).click();
      await until(() => model.image.document_id === own);
      await quiet();
      const holdFrom = performance.now();
      await invoke('editor_lasso_hold_record', { document: own, forMs: 9000 });
      const bubble = open('refused by the disk');
      await until(() => model.save.state === 'failed');
      const next = await put({ text: 'spoken over a refused save' });
      await shown(next.text);
      await quiet();
      const over1 = hud.textContent.includes('NOT SAVED: an earlier picture, not this one');
      // A picture never annotated has no notes on disk; a record that is held does not even read.
      const onDisk = async () => { const r = await recordOf(own).catch(() => null); return r && r.notes ? r.notes.callouts : []; };
      const lost = (await onDisk()).length;
      await sleep(Math.max(0, 9300 - (performance.now() - holdFrom)));
      strip.querySelector(`.thumb[data-id="${own}"]`).click();
      const gone = await until(() => model.image.document_id === own && !hud.textContent.includes('an earlier picture'), 3000);
      const saved = await until(async () => { const c = await onDisk(); return c.length === 1 && c[0].text === 'refused by the disk'; }, 8000);
      await sleep(100);
      check('a save refused: the note comes, the line says an earlier picture is not saved, and opened again the line goes and it is saved', bubble && over1 && lost === 0 && !!gone && !!saved && !hud.textContent.includes('NOT SAVED'), `said ${over1}, gone ${!!gone}, saved after ${!!saved}, "${hud.textContent.split('\n').pop().slice(0, 60)}"`);
    }

    // ---------------------------------------------------------------- the moment around a note
    say('');
    say('Lasso: a note gives him a moment after the last thing he did, and a press made as it lands is let go, so what he presses is about the picture he saw');
    {
      await fresh();
      const hud = document.getElementById('hud');
      const own = model.image.document_id;
      const bubble = editor.createCallout({ x: 200, y: 150 });
      editor.layoutScene();
      editor.startEditing(bubble);
      keyboard(true);
      typed('my own');
      const waited = await putAfter({ text: 'spoken as I wrote' }, () => typed(' words'));
      await sleep(600);
      press({ key: 'Enter', code: 'Enter' });
      await sleep(700);
      press({ key: 'c', code: 'KeyC', ctrlKey: true });
      const pressedAt = performance.now();
      const said = await until(() => hud.textContent.includes('copied 640x400'));
      const copied = await invoke('editor_clipboard_readback');
      const bare = await invoke('editor_clipboard_is_probe', { width: 640, height: 400 });
      const there = model.image.document_id === own && (await waits(waited.id));
      await shown(waited.text);
      const after = performance.now() - pressedAt;
      check('a bubble closed and Ctrl+C right after it copy his own picture with his bubble, the note waiting', !!said && copied.png_matches && copied.width === 640 && copied.height === 400 && !bare && there, JSON.stringify(copied));
      check('and the note comes about two seconds after his last press', after > 1950 && after < 3500, `${Math.round(after)} ms after it`);
      await quiet();
      check('his picture\'s own thumbnail has his bubble', await bubbleOnThumb(own), '');
      keyboard(false);

      // The host has the next note on screen already, and the page has not heard: a bubble taken
      // by its edge, Ctrl+C and Ctrl+Z in that instant are let go.
      const mine = model.image.document_id;
      const was = JSON.stringify(model.callouts);
      const { clipboard } = await surroundings();
      await invoke('editor_lasso_slow', { keepMs: 0, showMs: 600 });
      const reached = await put({ text: 'spoken as I reached for it' });
      await until(() => editor.isLanding());
      const grip = el(model.callouts[0]);
      const { box } = model.callouts[0];
      const still = model.image.document_id === mine;
      pointer('pointerdown', grip, css(box.x + 6, box.y + 6));
      pointer('pointermove', stage, css(box.x + 86, box.y + 46));
      pointer('pointerup', stage, css(box.x + 86, box.y + 46));
      stage.click(); // a real release brings its click
      press({ key: 'c', code: 'KeyC', ctrlKey: true });
      undoKey();
      await shown(reached.text);
      await invoke('editor_lasso_slow', { keepMs: 0, showMs: 0 });
      await quiet();
      const stash = JSON.stringify(editor.documents.get(mine).callouts);
      const disk = (await recordOf(mine)).notes.callouts;
      check('a drag, Ctrl+C and Ctrl+Z pressed in the instant a note lands are let go: the picture that left is as he left it, and nothing was copied', still && stash === was && disk.length === 1 && disk[0].box.x === box.x && (await surroundings()).clipboard === clipboard && model.callouts.length === 1 && model.callouts[0].text === reached.text,
        `${stash.slice(0, 120)}, the clipboard opened ${(await surroundings()).clipboard - clipboard} times`);

      // The tab he added a while ago is the last thing Ctrl+Z could take.
      document.getElementById('tab-add').click();
      const tab = () => editor.tabsOf().list.length;
      const third = await put({ text: 'spoken as I pressed Ctrl+Z' });
      await shown(third.text);
      await until(async () => (await documentOf(third.id)) === model.image.document_id); // that ask is answered once the load is over
      await sleep(120); // the load is over by now, and the note not yet seen
      const landing = editor.isLanding();
      undoKey();
      const stays = tab();
      await quiet();
      undoKey();
      check('Ctrl+Z pressed just as a note took the screen takes away no tab, and a moment later it does', landing && stays === 1 && tab() === 0, `landing ${landing}, ${stays} tab, then ${tab()}`);
      redoKey();

      // A host that does not answer: his keys and his mouse are his again after three seconds. What
      // he does then is on his own picture, and stays there when the answer comes after all; and a
      // copy, which the host would compose with the note's picture, is refused.
      await quiet();
      const asked = model.image.document_id;
      const { clipboard: opened } = await surroundings();
      await invoke('editor_lasso_slow', { keepMs: 0, showMs: 5000 });
      const stalled = await put({ text: 'spoken to a Recon that does not answer' });
      await until(() => editor.isLanding());
      const letFrom = performance.now();
      await until(() => !editor.isLanding(), 6000);
      const letFor = performance.now() - letFrom;
      const [mineStill] = model.callouts;
      const hand = { ...mineStill.box };
      const own2 = model.image.document_id === asked;
      press({ key: 'c', code: 'KeyC', ctrlKey: true });
      await sleep(100);
      const refused = hud.textContent.includes('NOT COPIED: a note from Lasso is taking the place of this picture');
      pointer('pointerdown', el(mineStill), css(hand.x + 6, hand.y + 6));
      pointer('pointermove', stage, css(hand.x + 36, hand.y + 26));
      await shown(stalled.text);
      pointer('pointermove', stage, css(hand.x + 300, hand.y + 300));
      pointer('pointerup', stage, css(hand.x + 300, hand.y + 300));
      await invoke('editor_lasso_slow', { keepMs: 0, showMs: 0 });
      await quiet();
      const there2 = (await recordOf(asked)).notes.callouts[0].box;
      check('a host that does not answer holds his presses for three seconds and no longer; what he drags then stays on his own picture where it was as the note came, and a copy is refused, never made of the two', own2 && letFor > 2700 && letFor < 3400 && refused && there2.x === hand.x + 30 && there2.y === hand.y + 20 && (await surroundings()).clipboard === opened && model.callouts.length === 1 && model.callouts[0].text === stalled.text,
        `${Math.round(letFor)} ms, refused ${refused}, moved ${there2.x - hand.x},${there2.y - hand.y}, the clipboard opened ${(await surroundings()).clipboard - opened} times`);

      // A drag whose release was never heard: the next move, with no button down, says it is over.
      const lost = () => document.body.dispatchEvent(new PointerEvent('pointermove', { pointerId: 21, button: -1, buttons: 0, bubbles: true, clientX: 5, clientY: 5 }));
      const tabEl = editor.tabbar.querySelector('.tab:last-child');
      const r = tabEl.getBoundingClientRect();
      pointer('pointerdown', tabEl, { clientX: r.left + 20, clientY: r.top + 8 });
      pointer('pointermove', tabEl, { clientX: r.left + 34, clientY: r.top + 8 });
      const dragging = tabEl.classList.contains('dragging');
      lost();
      const fourth = await put({ text: 'spoken after a tab was dropped outside' });
      check('a tab whose drop was never heard holds nothing up', dragging && !!(await shown(fourth.text)), `dragging ${dragging}`);
      pointer('pointerup', tabEl, { clientX: r.left + 34, clientY: r.top + 8 });
      tabEl.click(); // and a real release brings its click
      await quiet();
      const dropped = model.image.document_id;
      const [c] = model.callouts;
      pointer('pointerdown', el(c), css(c.box.x + 6, c.box.y + 6));
      pointer('pointermove', stage, css(c.box.x + 46, c.box.y + 26));
      const place = { ...c.box };
      lost();
      const fifth = await put({ text: 'spoken after a bubble was dropped outside' });
      await shown(fifth.text);
      await quiet();
      stage.dispatchEvent(new PointerEvent('pointermove', { pointerId: 21, button: -1, buttons: 0, bubbles: true, ...css(900, 700) }));
      const kept = (await recordOf(dropped)).notes.callouts[0].box;
      const held = editor.documents.get(dropped).callouts[0].box;
      check('nor does a bubble whose drop was never heard: it stays where it was last seen, on disk too, and no longer follows the pointer', kept.x === place.x && kept.y === place.y && held.x === place.x && held.y === place.y && model.callouts[0].text === fifth.text, `${JSON.stringify(place)}, on disk ${JSON.stringify(kept)}, in hand ${JSON.stringify(held)}`);
    }

    // ---------------------------------------------------------------- a document, and not on screen yet
    say('');
    say('Lasso: a note that is a document and waits for his hands is his to delete or open before it comes by itself');
    {
      await fresh();
      const first = model.image.document_id;
      const idle = () => press({ key: 'x', code: 'KeyX' }); // a key Recon has no use for
      // On disk and in the timeline, the page about to hear of it, and he presses something.
      const caught = async (text) => {
        await quiet();
        const before = (await documents()).length;
        await invoke('editor_lasso_slow', { keepMs: 500, showMs: 0 });
        const note = await put({ text });
        await until(async () => (await documents()).length === before + 1);
        idle();
        await sleep(700);
        await invoke('editor_lasso_slow', { keepMs: 0, showMs: 0 });
        return documentOf(note.id);
      };
      const deleted = await caught('spoken and deleted at once');
      const unseen = model.image.document_id === first;
      await editor.deleteDocument(deleted);
      await sleep(2700);
      check('deleted before it came, it does not come', deleted !== null && unseen && model.image.document_id === first && !(await documents()).some((d) => d.id === deleted) && (await invoke('editor_image_info')).document_id === first, `${model.image.document_id} on screen`);

      const opened = await caught('spoken and opened at once');
      await editor.refreshStrip();
      strip.querySelector(`.thumb[data-id="${opened}"]`).click();
      await until(() => model.image.document_id === opened);
      const second = editor.createCallout({ x: 800, y: 600 });
      second.text = 'mine beside it';
      editor.layoutScene();
      editor.record();
      await editor.saveNow();
      const thumb = await until(() => bubbleOnThumb(opened), 3000);
      strip.querySelector(`.thumb[data-id="${first}"]`).click();
      await until(() => model.image.document_id === first);
      await sleep(2700);
      const his = (await recordOf(opened)).notes.callouts;
      check('opened from the timeline before it came, it is not brought again, and what he added to it stays', model.image.document_id === first && his.length === 2 && his[1].text === 'mine beside it' && editor.documents.get(opened).callouts.length === 2 && !!thumb, `${his.length} callouts on disk, ${model.image.document_id === first ? 'his own picture' : 'another picture'} on screen, on its thumbnail ${!!thumb}`);

      // The host already on another picture and the page not told yet, as in the instant a
      // capture lands: that one stays, the note is in the timeline, and its thumbnail takes its
      // bubble when it is opened.
      await quiet();
      await invoke('editor_show_document', { id: opened });
      const refused = await put({ text: 'spoken as another picture came' });
      const id = await until(() => documentOf(refused.id));
      const cell = await until(() => strip.querySelector(`.thumb[data-id="${id}"]`));
      const stayed = model.image.document_id === first && (await invoke('editor_image_info')).document_id === opened;
      await editor.loadImage(await invoke('editor_image_info'));
      await quiet();
      cell.click();
      await until(() => model.image.document_id === id);
      const on = await until(() => bubbleOnThumb(id), 3000);
      check('another picture come in the same instant stays; the note is in the timeline, and its thumbnail has its bubble once it is opened', stayed && !!cell && !!on, `stayed ${stayed}, on the thumbnail ${!!on}`);
    }

    // ---------------------------------------------------------------- the tab, the clipboard, the window
    say('');
    say('Lasso: a note lands in the tab that is selected, as a capture does, the hour unmoved; the clipboard, the window over Recon and Recon\'s own window are left as they were');
    {
      await fresh();
      document.getElementById('tab-add').click();
      const tab = editor.tabsOf().list[0];
      const { since } = editor.tabsOf();
      await invoke('editor_neighbour', { on: true });
      const before = await surroundings();
      const first = await put({ text: ENGLISH });
      await shown(ENGLISH);
      await quiet();
      const id = await documentOf(first.id);
      check('it is in the selected tab\'s feed, on disk too, and in Main', editor.tabsOf().list[0].docs.includes(id) && (await invoke('editor_tabs')).tabs[0].docs.includes(id) && (await documents()).some((d) => d.id === id), JSON.stringify(editor.tabsOf().list[0].docs));
      check('the tab\'s hour is where it was', editor.tabsOf().since === since && editor.tabsOf().selected === tab.id, `${editor.tabsOf().since} against ${since}`);
      const after = await surroundings();
      check('Recon put nothing on the clipboard, the window over Recon\'s is still over it, and Recon\'s is as shown as it was', JSON.stringify(after) === JSON.stringify(before) && before.over >= 1 && before.shown, `${JSON.stringify(before)} then ${JSON.stringify(after)}`);

      await invoke('editor_hide');
      await until(async () => !(await surroundings()).shown);
      const hidden = await surroundings();
      const second = await put({ text: 'spoken with Recon hidden' });
      await shown('spoken with Recon hidden');
      await quiet();
      const stillHidden = await surroundings();
      check('with Recon hidden the note is taken in, the window stays hidden and the clipboard is not touched', (await documentOf(second.id)) === model.image.document_id && JSON.stringify(stillHidden) === JSON.stringify(hidden) && !stillHidden.shown && !(await waits(second.id)), JSON.stringify(stillHidden));
      await invoke('editor_show');
      await until(async () => (await surroundings()).shown);

      await window.__TAURI__.window.getCurrentWindow().minimize();
      await until(async () => (await surroundings()).minimized);
      const down = await surroundings();
      const third = await put({ text: 'spoken with Recon minimized' });
      await shown('spoken with Recon minimized');
      await quiet();
      const stillDown = await surroundings();
      check('minimized, the same: taken in, still minimized', (await documentOf(third.id)) === model.image.document_id && JSON.stringify(stillDown) === JSON.stringify(down) && stillDown.minimized && !(await waits(third.id)), JSON.stringify(stillDown));
      await invoke('editor_show');
      await until(async () => !(await surroundings()).minimized);
      await invoke('editor_neighbour', { on: false });
    }

    // ---------------------------------------------------------------- over a file, and over nothing
    say('');
    say('Lasso: a note takes the screen from a file only looked at, which is neither touched nor imported, and from an empty editor');
    {
      await fresh();
      const dir = await invoke('editor_make_folder');
      const path = `${dir}\\img2.png`;
      const print = await invoke('editor_file_print', { path });
      await editor.loadImage(await invoke('editor_open_file', { path }));
      await quiet();
      const first = await put({ text: 'spoken over a file' });
      await shown('spoken over a file');
      await quiet();
      const docs = await documents();
      check('over a file: the note is on screen, the file stays a pointer in the timeline, byte for byte as it was', (await documentOf(first.id)) === model.image.document_id && docs.filter((d) => d.linked).length === 1 && docs.length === 3 && (await invoke('editor_file_print', { path })) === print && model.mode === 'annotate',
        JSON.stringify(docs.map((d) => [d.file, d.linked])));

      await editor.deleteDocuments((await documents()).map((d) => d.id));
      await until(async () => (await documents()).length === 0);
      const empty = model.image.width === 0;
      const second = await put({ text: 'spoken over nothing' });
      await shown('spoken over nothing');
      check('over an empty editor: the note is on screen', empty && (await documentOf(second.id)) === model.image.document_id && (await documents()).length === 1, `empty before ${empty}, ${(await documents()).length} document`);

      // The only picture annotated and deleted at once, before its save: the empty editor still
      // says one is owed, which nothing will ever make.
      await quiet();
      const brief = editor.createCallout({ x: 700, y: 500 });
      brief.text = 'gone at once';
      editor.layoutScene();
      editor.record();
      await editor.deleteDocument(model.image.document_id);
      const owed = model.save.dirty && model.image.width === 0;
      const last = await put({ text: 'spoken over a picture deleted before its save' });
      check('over an editor emptied before its last save was made: the same', owed && !!(await shown(last.text)), `a save owed ${owed}`);
    }

    // ---------------------------------------------------------------- a capture in the same moment
    say('');
    say('Lasso: a capture taken as a note arrives is copied as every capture is, itself and not the note, whichever of the two is first by a hair');
    {
      await fresh();
      const wrong = [];
      let size = 700;
      for (const gap of [-200, -60, 0, 60, 120, 180, 240, 300, 360, 420, 480, 560, 640]) {
        size += 1; // a copy of the note's picture under this capture would be of the same size
        const { clipboard: before } = await surroundings();
        const note = { width: size, height: 500, x: 100, y: 100, text: `spoken beside capture ${size}` };
        const capture = async () => invoke('editor_capture_probe', { width: size, height: 500 });
        const [, shot] = await Promise.all([sleep(Math.max(0, -gap)).then(() => put(note)), sleep(Math.max(0, gap)).then(capture)]);
        await until(async () => (await surroundings()).clipboard !== before);
        await until(async () => (await left()).waiting.length === 0);
        await quiet();
        const itself = await invoke('editor_clipboard_is_probe', { width: size, height: 500 });
        const info = await invoke('editor_image_info');
        const agree = info.document_id === model.image.document_id;
        const both = (await documents()).some((d) => d.id === shot.document_id) && (await documents()).length === 1 + 2 * (size - 700);
        if (!itself || !agree || !both) wrong.push(`${gap} ms: copied itself ${itself}, page and host on one picture ${agree}, both kept ${both}`);
      }
      check('thirteen captures from 200 ms before a note to 640 ms after it: each on the clipboard itself, pixel for pixel, both pictures kept, the page and the host on the same one', wrong.length === 0, wrong.join('; ') || 'all thirteen');
    }

    // ---------------------------------------------------------------- the disk refuses
    say('');
    say('Lasso: a document that cannot be written leaves the note in its folder, and it is taken in when the disk is back');
    {
      await fresh();
      await invoke('editor_store_break', { on: true });
      const note = await put({ text: 'spoken to a full disk' });
      await sleep(1500);
      const hud = document.getElementById('hud');
      check('the note stays in its folder, no document is made of half of it, and the page says so', (await waits(note.id)) && (await documents()).length === 1 && hud.textContent.includes('NOT SAVED: a note from Lasso'), `${(await documents()).length} documents, "${hud.textContent.split('\n').pop().slice(0, 60)}"`);
      await invoke('editor_store_break', { on: false });
      await shown('spoken to a full disk');
      check('the disk back, it is taken in, and the line goes', (await documentOf(note.id)) === model.image.document_id && !hud.textContent.includes('NOT SAVED'), `${await documentOf(note.id)}`);
      await until(async () => !(await waits(note.id)));

      // Words typed into a bubble whose save is refused: said on screen, never typed twice, the
      // folder kept until a save lands.
      await quiet();
      const bubble = editor.createCallout({ x: 700, y: 100 });
      editor.layoutScene();
      editor.startEditing(bubble);
      keyboard(true);
      await invoke('editor_store_break', { on: true });
      const words = await put({ text: 'spoken once', ...over_recon });
      await until(() => textOf(bubble).textContent.includes('spoken once'));
      await sleep(900);
      const kept = await waits(words.id);
      const failed = model.save.state;
      await invoke('editor_store_break', { on: false });
      editor.markDirty();
      await until(async () => !(await waits(words.id)));
      const record = await recordOf(model.image.document_id);
      check('words typed into a bubble while the disk refuses: typed once, their folder kept, and gone when the next save lands with their id', kept && failed === 'failed' && textOf(bubble).textContent === 'spoken once ' && record.lasso.includes(words.id) && record.notes.callouts[1].text === 'spoken once ' && !(await waits(words.id)),
        `kept ${kept}, the save ${failed}, "${textOf(bubble).textContent}", ${JSON.stringify(record.lasso)}`);
      press({ key: 'Enter', code: 'Enter' });
      keyboard(false);
      await editor.saveNow();
      await quiet();

      // Words typed into a bubble, the save refused, and the picture deleted: they reached no
      // disk but their own folder's, so they come again as a note like any other.
      const doomed = model.image.document_id;
      const last = editor.createCallout({ x: 700, y: 300 });
      editor.layoutScene();
      editor.startEditing(last);
      keyboard(true);
      await invoke('editor_store_break', { on: true });
      const lost = await put({ text: 'spoken and never saved', ...over_recon });
      await until(() => textOf(last).textContent.includes('spoken and never saved'));
      await until(() => model.save.state === 'failed');
      await invoke('editor_store_break', { on: false });
      keyboard(false);
      await editor.deleteDocument(doomed);
      await shown('spoken and never saved');
      check('typed, the save refused and the picture deleted: the words are not lost with it, they come as a note of their own', (await documentOf(lost.id)) === model.image.document_id && model.image.document_id !== doomed, `${await documentOf(lost.id)}`);
    }

    // ---------------------------------------------------------------- where the bubble stands
    say('');
    say('Lasso: the bubble is inside the picture and never over the point, in every corner, and a long text is wide rather than a tall column; the arrow ends exactly on the point');
    {
      await fresh();
      const texts = { short: 'כחול', sentence: MIXED, english: ENGLISH, long: LONG, 'three times as long': `${LONG} ${LONG} ${LONG}` };
      const wrong = [];
      let tried = 0;
      let smaller = 0;
      let grown = 0;
      let closer = 0;
      // How far a bubble stands off its point, in text sizes across and down: three fifths of what Rotem
      // dragged one away himself (2026-12-27, from 787,541 to a corner at 888,655, his text at 20),
      // his pick the same evening, and, where no side of the picture has that much room, as an ordinary callout.
      const FAR = [3, 3.42];
      const NEAR = [1.4, 1.2];
      const inPixels = (size, distance) => distance.map((n) => Math.round(size * n));
      // Whether a bubble this large has room at that distance on any side; it may slide along the
      // edge, so one side is enough.
      const hasRoom = (note, size, w, h, distance) => {
        const pad = Math.round(size * 0.4);
        const [gx, gy] = inPixels(size, distance);
        return w <= note.width - 2 * pad && h <= note.height - 2 * pad
          && (note.x + gx + w + pad <= note.width || note.x - gx - w >= pad || note.y + gy + h + pad <= note.height || note.y - gy - h >= pad);
      };
      // The places in the order that was asked for: the corners around the point, right and below
      // first, then straight beside it, then along the picture's edge.
      const placesAt = (note, size, w, h, distance) => {
        const pad = Math.round(size * 0.4);
        const [gx, gy] = inPixels(size, distance);
        const [right, left, below, above] = [note.x + gx, note.x - gx - w, note.y + gy, note.y - gy - h];
        const [midX, midY] = [note.x - Math.round(w / 2), note.y - Math.round(h / 2)];
        const [alongX, alongY] = [Math.max(pad, Math.min(note.width - pad - w, right)), Math.max(pad, Math.min(note.height - pad - h, below))];
        return [[right, below], [left, below], [right, above], [left, above], [right, midY], [left, midY], [midX, below], [midX, above],
          [alongX, below], [alongX, above], [right, alongY], [left, alongY]];
      };
      // The text and the width a bubble has when only the closer distance is asked of the picture:
      // what the longer one must never change. Null where a margin is all that is left.
      const heights = new Map();
      const heightAt = (text, size, w) => {
        const key = `${size} ${w} ${text}`;
        if (!heights.has(key)) {
          const probe = { id: 'c1', number: 1, anchor: { x: 0, y: 0 }, box: { x: 0, y: 0, width: w }, text, textSize: size, dirMode: 'auto', resolvedDir: 'ltr' };
          model.callouts = [probe];
          editor.layoutScene();
          heights.set(key, editor.heightOf(probe));
        }
        return heights.get(key);
      };
      const sizeWithout = (note, sizes) => {
        for (const size of sizes) {
          for (const ems of [13, 16, 20, 24, 28, 32, 36, 40, 48, 56, 68, 80]) {
            const w = size * ems;
            const h = heightAt(note.text, size, w);
            if ((h <= w * 0.6 || ems >= 40) && hasRoom(note, size, w, h, NEAR)) return { size, w };
          }
        }
        return null;
      };
      // Whether a bubble of this text could stand beside the point at all, at the smallest size
      // the placing may take, tried at every width: asked only where the placing gave up.
      const couldStand = (note, size) => {
        const pad = Math.round(size * 0.4);
        const besideX = Math.max(note.x, note.width - note.x) - Math.round(size * 1.4) - pad;
        const besideY = Math.max(note.y, note.height - note.y) - Math.round(size * 1.2) - pad;
        const probe = { id: 'c1', number: 1, anchor: { x: 0, y: 0 }, box: { x: 0, y: 0, width: 0 }, text: note.text, textSize: size, dirMode: 'auto', resolvedDir: 'ltr' };
        model.callouts = [probe];
        for (let w = 13 * size; w <= note.width - 2 * pad; w += size) {
          probe.box.width = w;
          editor.layoutScene();
          const h = editor.heightOf(probe);
          if ((h <= w * 0.6 || w >= 40 * size) && ((w <= besideX && h <= note.height - 2 * pad) || h <= besideY)) return w;
        }
        return 0;
      };
      for (const [width, height, scale] of [[2560, 1369, 1], [3840, 2160, 2.25], [3840, 2160, 1], [5120, 2160, 1], [1280, 900, 1.5], [900, 700, 1], [640, 480, 1]]) {
        for (const [name, text] of Object.entries(texts)) {
          for (let i = 0; i <= 8; i += 1) {
            for (let j = 0; j <= 8; j += 1) {
              const x = Math.round((i * (width - 1)) / 8);
              const y = Math.round((j * (height - 1)) / 8);
              tried += 1;
              const note = { id: 'n', width, height, scale, x, y, clicked: true, text };
              const notes = editor.notesFor(note);
              const [c] = notes.callouts;
              const wanted = { 1: 20, 1.5: 28, 2.25: 48 }[scale];
              model.callouts = [c];
              editor.layoutScene();
              const h = editor.heightOf(c);
              const pad = Math.round(c.textSize * 0.4);
              const inside = c.box.x >= pad && c.box.y >= pad && c.box.x + c.box.width <= width - pad && c.box.y + h <= height - pad;
              const gap = c.textSize; // a point is at the least one text size away from the bubble
              const clear = x <= c.box.x - gap || x >= c.box.x + c.box.width + gap || y <= c.box.y - gap || y >= c.box.y + h + gap;
              const wide = h <= c.box.width * 0.6 || c.box.width >= 40 * c.textSize;
              const flat = Object.values(notes.margin).every((m) => m === 0);
              const plain = sizeWithout(note, { 1: [20, 18, 16, 14], 1.5: [28, 24, 20, 18], 2.25: [48, 40, 32, 28] }[scale]);
              if (plain ? !flat || plain.size !== c.textSize || plain.w !== c.box.width : flat) wrong.push(`${name} at ${x},${y} of ${width}x${height}@${scale}: the distance cost it, text ${c.textSize} and ${c.box.width} wide, margin ${JSON.stringify(notes.margin)}, where ${JSON.stringify(plain)} had room`);
              if (c.textSize < wanted) smaller += 1;
              if (!flat) {
                grown += 1;
                const w = couldStand(note, { 1: 14, 1.5: 18, 2.25: 28 }[scale]);
                // The bubble right and below at the closer distance, and the margin that asks for.
                const [left, top] = placesAt(note, c.textSize, c.box.width, h, NEAR)[0];
                const due = `${left},${top}, margin 0,0,${Math.max(0, left + c.box.width + pad - width)},${Math.max(0, top + h + pad - height)}`;
                const got = `${c.box.x},${c.box.y}, margin ${Object.values(notes.margin).join()}`;
                if (w || !clear || got !== due) wrong.push(`${name} at ${x},${y} of ${width}x${height}@${scale}: given a margin where a bubble ${w} wide could stand, clear ${clear}, ${got} where ${due} is the closer distance's`);
                continue;
              }
              if (!inside || !clear || !wide || c.textSize > wanted) wrong.push(`${name} at ${x},${y} of ${width}x${height}@${scale}: ${JSON.stringify(c.box)} ${h} tall, inside ${inside}, clear ${clear}, wide ${wide}`);
              // The full distance wherever a side has room for it, and there the first of the places
              // asked for that is whole inside the picture.
              const full = hasRoom(note, c.textSize, c.box.width, h, FAR);
              const asked = placesAt(note, c.textSize, c.box.width, h, full ? FAR : NEAR)
                .find(([left, top]) => left >= pad && top >= pad && left + c.box.width + pad <= width && top + h + pad <= height);
              if (!full) closer += 1;
              if (String(asked) !== `${c.box.x},${c.box.y}`) wrong.push(`${name} at ${x},${y} of ${width}x${height}@${scale}: stands at ${c.box.x},${c.box.y} where ${asked} was asked for, ${full ? 'the full distance away' : 'closer, for want of room'}`);
            }
          }
        }
      }
      model.callouts = [];
      editor.layoutScene();
      check(`${tried} bubbles: seven sizes and scales, five texts, a point at every ninth of the picture, its edges and corners among them; each inside, at least one text size clear of the point, and no taller than three fifths of its width or 40 text sizes wide; a margin only where none could stand; each in the first of the places asked for that has room, three text sizes across from its point and 3.42 down, and at an ordinary callout's distance only where no side has that room; its text, its width and its margin the same as with that distance alone`, wrong.length === 0, wrong.length ? `${wrong.length} wrong, the first: ${wrong[0]}` : `every one; ${closer} closer for want of room, ${smaller} in a smaller text to fit, ${grown} with a margin`);

      // The same in plain numbers. His example's picture and point: the bubble he dragged away stood
      // 101 across and 114 down, and he then picked three fifths of it. On a television the same in its own text's sizes.
      const stand = (over) => {
        const { callouts: [c], margin } = editor.notesFor({ id: 'n', scale: 1, clicked: true, text: texts.short, ...over });
        return `${c.box.x},${c.box.y}, ${c.box.width} wide, text ${c.textSize}, margin ${Object.values(margin).join()}`;
      };
      const his = stand({ width: 1708, height: 1392, x: 787, y: 541 });
      const tv = stand({ width: 3840, height: 2160, scale: 2.25, x: 1500, y: 900 });
      check("a bubble stands off its point three fifths of how far Rotem dragged one away himself, 60 across and 68 down at the text's 20, and on a television as far in its own text, 144 and 164 at 48", his === '847,609, 260 wide, text 20, margin 0,0,0,0' && tv === '1644,1064, 624 wide, text 48, margin 0,0,0,0', `${his}; ${tv}`);
      // A small window, its point at 200,150: 68 down there is room to the pixel, and with one row
      // less there is none on any side, so the bubble stands 24 down, and nothing else gives.
      const tall = heightAt(texts.short, 20, 260);
      const enough = 150 + 68 + tall + 8;
      const [roomy, tight] = [enough, enough - 1].map((height) => stand({ width: 400, height, x: 200, y: 150 }));
      check('a window too small for that distance on every side brings the bubble closer, as an ordinary callout stands: the same text, the same width, no margin; one row more and it stands at the full distance', roomy === '70,218, 260 wide, text 20, margin 0,0,0,0' && tight === '70,174, 260 wide, text 20, margin 0,0,0,0', `400x${enough}: ${roomy}; 400x${enough - 1}: ${tight}`);

      // A picture too small for the words: the bubble beside the point, and the margin it needs.
      const small = editor.notesFor({ id: 'n', width: 260, height: 180, scale: 1, x: 130, y: 90, clicked: true, text: LONG });
      const [c] = small.callouts;
      model.callouts = [c];
      editor.layoutScene();
      const h = editor.heightOf(c);
      check('a picture too small for the words gets the margin an ordinary callout would, the whole bubble in it and clear of the point', c.box.x === 130 + 28 && c.box.y === 90 + 24 && c.box.x + c.box.width + 8 === 260 + small.margin.right && c.box.y + h + 8 === 180 + small.margin.bottom, `${JSON.stringify(c.box)} ${h} tall, margin ${JSON.stringify(small.margin)}`);
      model.callouts = [];
      editor.layoutScene();

      // The corners for real, through the folder and out through the composer, as a copy is made.
      for (const [width, height, scale] of [[2560, 1369, 1], [3840, 2160, 2.25]]) {
        for (const [corner, x, y] of [['top-left', 0, 0], ['top-right', width - 1, 0], ['bottom-left', 0, height - 1], ['bottom-right', width - 1, height - 1]]) {
          const text = `${LONG} ${corner}`;
          await put({ width, height, scale, x, y, text });
          await shown(text);
          await quiet();
          const [callout] = model.callouts;
          const tip = document.querySelector('#arrows polyline').getAttribute('points').split(' ')[1];
          const layer = await editor.exportLayer();
          const report = await invoke('editor_export_check', layer.bytes, { headers: { name: `lasso-${corner}-${width}x${height}`, margin: layer.margin, mode: 'source', sample: `${x},${y}` } });
          const arrowBlue = report.sample && Math.abs(report.sample[0] - 0x7a) < 40 && Math.abs(report.sample[1] - 0xa7) < 40 && report.sample[2] > 200;
          const small = await bubbleOnThumb(model.image.document_id);
          check(`${corner} of ${width}x${height} at ${scale * 100}%: the arrow's tip is on ${x},${y}, the picture's own pixel there is the arrow's blue, the picture has no margin, and its thumbnail has the bubble`, tip === `${x},${y}` && arrowBlue && report.width === width && report.height === height && report.source_mismatches === 0 && small,
            `tip ${tip}, pixel ${report.sample}, bubble ${callout.box.width}x${editor.heightOf(callout)} at ${callout.box.x},${callout.box.y}, text ${callout.textSize}; ${report.path}`);
        }
      }
    }

    // ---------------------------------------------------------------- the log
    say('');
    {
      const lines = (await invoke('editor_timing_log')).split('\n').filter((line) => Number.parseInt(line, 10) >= began); // this run's
      const about = lines.filter((line) => line.includes('lasso'));
      const told = WORDS_TOLD.filter((word) => lines.some((line) => line.includes(word)));
      check('Lasso: the timing log has its ids, sizes and times, and none of his words', about.length > 40 && told.length === 0, `${about.length} lines, words found: ${told.join(', ') || 'none'}; the last: ${about[about.length - 1]}`);
    }
  } catch (err) {
    check('Lasso: the section runs to its end', false, err && err.stack ? err.stack : String(err));
  } finally {
    document.hasFocus = reallyHas;
    delete page.matches;
    await invoke('editor_lasso_slow', { keepMs: 0, showMs: 0 }).catch(() => {});
    await invoke('editor_neighbour', { on: false }).catch(() => {});
    await invoke('editor_store_break', { on: false }).catch(() => {});
    await invoke('editor_show').catch(() => {});
    await invoke('editor_store_reset');
    await sleep(250);
    await invoke('editor_save_tabs', { tabs: { schema: 1, selected: 0, tabs: [] } });
    await editor.loadTabs();
    // A capture on screen and in the timeline, as the check before this one left it: the ones
    // after count on a timeline being there.
    await editor.loadImage(await invoke('editor_capture_probe', { width: 320, height: 200 }));
    await editor.refreshStrip();
  }
}
