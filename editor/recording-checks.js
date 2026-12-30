// A recording on the page (the recording plan's S5.9 (b) and S5.10): the evidence for the page's
// half in index.html and the host's in editor.rs and video/recorded.rs, run by --editor-check
// with the rest, or alone by --editor-check --only-recordings. The recordings are made by a flag
// of the checks: made pictures written through the way a recording goes and kept as a document,
// the screen not recorded, then announced exactly as a finished recording is, or as one a start
// kept. What the recorder itself does is S5.7's check, what the store does is --video-document's,
// and that the picture the player shows is the picture the host decodes is S5.5's.
//
// The films are played muted, so nothing is heard while a person works at the computer.

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export async function recordingChecks({ editor, invoke, say, check }) {
  const { model } = editor;
  const strip = editor.strip;
  const controls = document.getElementById('controls');
  const film = editor.film;
  const bar = document.getElementById('film-bar');
  const hud = document.getElementById('hud');
  const until = async (test, ms = 20000) => {
    const started = performance.now();
    let value = await test();
    while (!value && performance.now() - started < ms) { await sleep(25); value = await test(); }
    return value;
  };
  const cellOf = (id) => strip.querySelector(`.thumb[data-id="${id}"]`);
  const lineOf = async (id) => (await invoke('editor_documents')).find((d) => d.id === id);
  const inTrash = async (id) => (await invoke('editor_trash_documents')).some((t) => t.id === id);
  const key = (name, more = {}) => window.dispatchEvent(new KeyboardEvent('keydown', { key: name, code: name, bubbles: true, cancelable: true, ...more }));
  // The window's two modes, as a person would tell them apart: what is drawn, never an attribute
  // alone. The tools stay beside a recording (Rotem, 2026-12-30): a pick annotates its frame.
  const drawn = (el) => getComputedStyle(el).display !== 'none';
  const onRecording = (id) => model.image.document_id === id && !!model.image.recording && document.body.classList.contains('filming')
    && drawn(controls) && !drawn(editor.canvas) && drawn(film) && drawn(bar);
  const onPicture = (id) => model.image.document_id === id && !model.image.recording && !document.body.classList.contains('filming')
    && drawn(controls) && drawn(editor.canvas) && !drawn(film) && !drawn(bar);
  const showsFilm = () => until(() => film.readyState >= 2 && film.videoWidth > 0 && drawn(film));
  const tabOf = (id) => editor.tabsOf().list.find((t) => t.id === id);
  const MAIN = 0;
  let made = 0;
  const record = async (more = {}) => { made += 1; return invoke('editor_check_recording', { recovered: false, ...more }); };

  say('');
  say('=== S5.9: a recording as a document, on the page ===');
  await invoke('editor_check_recordings_clear'); // whatever a run that stopped short left
  // On screen, as a person would have it: a film in a window that is not shown is not played.
  await invoke('editor_show');
  await until(() => document.visibilityState === 'visible', 5000);
  editor.selectTab(MAIN);
  const shot = await invoke('editor_capture_probe', { width: 640, height: 400 });
  await until(() => onPicture(shot.document_id) && hud.textContent.includes('copied 640x400'));

  say('a finished recording announces itself');
  const first = await record();
  await until(() => onRecording(first));
  await showsFilm();
  const stage = editor.stage.getBoundingClientRect();
  const shown = film.getBoundingClientRect();
  check('it takes the screen in the window\'s other mode: no picture held, the recording itself where the picture was, waiting on its first picture',
    onRecording(first) && model.image.width === 0 && film.videoWidth === 480 && film.videoHeight === 270 && film.paused && film.currentTime === 0,
    `on it ${onRecording(first)}, the film ${film.videoWidth}x${film.videoHeight}, paused ${film.paused} at ${film.currentTime}`);
  check('it is fitted into the stage above its bar and never larger than the recording',
    shown.left >= stage.left - 0.5 && shown.right <= stage.right + 0.5 && shown.top >= stage.top - 0.5 && shown.bottom <= bar.getBoundingClientRect().top + 0.5
      && shown.width <= 480 / editor.ratioOf() + 0.5 && Math.abs(shown.width / shown.height - 480 / 270) < 0.01,
    `${shown.width.toFixed(1)} by ${shown.height.toFixed(1)} in a stage ${stage.width.toFixed(0)} by ${stage.height.toFixed(0)}`);
  const line = await lineOf(first);
  const cell = await until(() => cellOf(first));
  const length = cell && cell.querySelector('.length');
  check('the timeline shows it with its length at the bottom right of its thumbnail, and no word Recovered',
    !!length && length.textContent === '0:03' && getComputedStyle(length).right === '2px' && getComputedStyle(length).bottom === '2px'
      && !cell.querySelector('.recovered') && cell.classList.contains('picked') && cell.title.startsWith('recording') && Math.abs(line.seconds - 3) < 0.1,
    `label ${length ? JSON.stringify(length.textContent) : 'none'}, ${line ? line.seconds.toFixed(3) : '?'} s by the host, the blue line ${cell ? cell.classList.contains('picked') : '?'}`);
  await until(() => cell.querySelector('img'));
  check('its thumbnail is a picture of the recording, the label over it', !!cell.querySelector('img') && cell.querySelector('img').nextSibling !== null);
  check('the status line says what it is, its size and its length', hud.textContent.startsWith('480x270  recording  0:03'), JSON.stringify(hud.textContent.split('\n')[0]));
  const size = document.getElementById('image-size');
  check('the band under it shows the recording\'s size, and the tabs stay in it',
    size.textContent === '480x270' && document.body.classList.contains('sized') && getComputedStyle(editor.tabbar).display !== 'none'
      && shown.bottom <= size.getBoundingClientRect().top + 0.5,
    `the size ${JSON.stringify(size.textContent)}, the tabs drawn ${getComputedStyle(editor.tabbar).display !== 'none'}`);
  const clipboard = await invoke('editor_clipboard_readback');
  check('it was not copied as a capture is: the clipboard still holds the capture from before it',
    clipboard.width === 640 && clipboard.height === 400, `the clipboard holds ${clipboard.width}x${clipboard.height}`);

  say('over a recording the copy, the save and the zoom have nothing to work on');
  const visibleBefore = invoke('editor_window_visible');
  key('c', { code: 'KeyC', ctrlKey: true });
  key('Enter', { ctrlKey: true });
  key('s', { code: 'KeyS', ctrlKey: true });
  key('1');
  await sleep(400);
  const after = await invoke('editor_clipboard_readback');
  editor.stage.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, clientX: stage.left + 40, clientY: stage.top + 40, button: 0 }));
  editor.stage.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, clientX: stage.left + 40, clientY: stage.top + 40, button: 0 }));
  check('a press on the stage places nothing, Ctrl+C, Ctrl+Enter and Ctrl+S do nothing yet, and the recording stays on screen',
    model.tool == null && model.callouts.length === 0 && after.width === 640 && after.height === 400 && !hud.textContent.includes('NOT')
      && onRecording(first) && (await invoke('editor_window_visible')) === (await visibleBefore),
    `tool ${model.tool}, callouts ${model.callouts.length}, the clipboard ${after.width}x${after.height}, the status line ${JSON.stringify(hud.textContent.split('\n').pop())}`);

  say('a recording made with a tab after Main selected joins that tab');
  const tab = editor.addTab();
  await until(() => editor.tabsOf().selected === tab.id);
  const second = await record();
  await until(() => onRecording(second));
  await until(() => cellOf(second));
  const inTab = tabOf(tab.id).docs.includes(second) && !!cellOf(second) && !cellOf(first);
  editor.selectTab(MAIN);
  await until(() => cellOf(first) && cellOf(second));
  check('it is in that tab, and in Main with the one made before it', inTab && !!cellOf(first) && !!cellOf(second),
    `in the tab ${inTab}; in Main: ${!!cellOf(first)} and ${!!cellOf(second)}`);
  const onDisk = async () => { const kept = await invoke('editor_tabs'); return kept && Array.isArray(kept.tabs) ? kept.tabs.find((t) => t.id === tab.id) : null; };
  const saved = await until(async () => { const kept = await onDisk(); return kept && kept.docs.includes(second) ? kept : null; });
  await editor.loadTabs();
  check('the tabs\' file on disk holds it there, and read again as a start reads it the tab still has it', !!saved && tabOf(tab.id) && tabOf(tab.id).docs.includes(second),
    saved ? `the tab's pictures on disk: ${saved.docs.length}` : 'the tab is not on disk with it');

  // A restart, without the process, as the other sections make one: the host drops its lists
  // and reads the store from the disk again, and the page reads its tabs again.
  await editor.loadImage(await invoke('editor_store_reload'));
  await editor.loadTabs();
  const reopened = await until(() => onRecording(second));
  editor.selectTab(tab.id);
  const inTabAgain = await until(() => cellOf(second) && cellOf(second).querySelector('.length') && !cellOf(first));
  editor.selectTab(MAIN);
  const inMainAgain = await until(() => cellOf(first) && cellOf(second) && cellOf(second).querySelector('.length'));
  check('after a restart it reopens as the latest document, and is in that tab and in Main with its length on it',
    !!reopened && !!inTabAgain && !!inMainAgain && tabOf(tab.id).docs.includes(second),
    `reopened ${!!reopened}, in the tab ${!!inTabAgain}, in Main ${!!inMainAgain}`);

  say('Page Up and Page Down walk onto a recording and off it');
  editor.selectTab(MAIN);
  key('PageUp');
  const ontoFirst = await until(() => onRecording(first));
  await showsFilm();
  key('PageUp');
  const ontoPicture = await until(() => onPicture(shot.document_id));
  key('PageDown');
  const back = await until(() => onRecording(first));
  await showsFilm();
  check('from a recording onto the recording before it, onto the picture before that, and onto the recording again',
    !!ontoFirst && !!ontoPicture && !!back, `recording ${!!ontoFirst}, picture ${!!ontoPicture}, recording again ${!!back}`);
  (await until(() => cellOf(shot.document_id))).click();
  await until(() => onPicture(shot.document_id));
  cellOf(second).click();
  const clicked = await until(() => onRecording(second));
  await showsFilm();
  check('a click on a recording\'s thumbnail shows it, and its length is still on it', !!clicked && cellOf(second).querySelector('.length').textContent === '0:03');

  say('a recording is deleted and Ctrl+Z brings it back (rule 23)');
  key('Delete', { ctrlKey: true });
  const gone = await until(async () => onRecording(first) && !cellOf(second) && hud.textContent.includes('deleted') && await inTrash(second));
  check('Ctrl+Delete on the recording on screen takes it off the timeline into the trash, says so, and the recording before it shows',
    !!gone, `on the one before it ${onRecording(first)}, in the trash ${await inTrash(second)}, the status line ${JSON.stringify(hud.textContent.split('\n').pop())}`);
  editor.undo();
  const undone = await until(async () => onRecording(second) && !!cellOf(second) && !(await inTrash(second)));
  await showsFilm();
  check('Ctrl+Z puts it back on screen and on the timeline, out of the trash, its length on it, and still in its tab',
    !!undone && cellOf(second).querySelector('.length').textContent === '0:03' && tabOf(tab.id).docs.includes(second),
    `on it ${onRecording(second)}, in the trash ${await inTrash(second)}, in its tab ${tabOf(tab.id).docs.includes(second)}`);
  editor.redo();
  const redone = await until(async () => !cellOf(second) && await inTrash(second));
  editor.undo();
  const again = await until(async () => onRecording(second) && !(await inTrash(second)));
  check('Ctrl+Shift+Z deletes it again and Ctrl+Z brings it back again', !!redone && !!again, `deleted again ${!!redone}, back again ${!!again}`);
  (await until(() => cellOf(shot.document_id))).click();
  await until(() => onPicture(shot.document_id));
  await editor.deleteDocuments([first]);
  const offScreen = await until(async () => !cellOf(first) && await inTrash(first));
  editor.undo();
  const rejoined = await until(async () => !!cellOf(first) && !(await inTrash(first)));
  check('deleted from the timeline while a picture is on screen, it goes and comes back without taking the screen',
    !!offScreen && !!rejoined && onPicture(shot.document_id), `gone ${!!offScreen}, back ${!!rejoined}, the picture still on screen ${onPicture(shot.document_id)}`);

  say('a recording that a start kept appears marked, and changes nothing else');
  editor.selectTab(tab.id);
  await until(() => editor.tabsOf().selected === tab.id);
  made += 1;
  const recovered = await invoke('editor_check_recording', { recovered: true });
  await sleep(600);
  const stays = onPicture(shot.document_id) && !tabOf(tab.id).docs.includes(recovered) && !cellOf(recovered);
  editor.selectTab(MAIN);
  const marked = await until(() => cellOf(recovered) && cellOf(recovered).querySelector('.recovered'));
  check('the picture on screen stays and the tab does not take it; in Main it has the word Recovered at the bottom left and its length at the bottom right',
    stays && !!marked && marked.textContent === 'Recovered' && getComputedStyle(marked).left === '2px' && getComputedStyle(marked).bottom === '2px'
      && cellOf(recovered).querySelector('.length').textContent === '0:03' && (await lineOf(recovered)).recovered === true,
    `stays ${stays}, the word ${marked ? JSON.stringify(marked.textContent) : 'none'}`);
  cellOf(recovered).click();
  await until(() => onRecording(recovered));
  check('shown, its status line says recovered', hud.textContent.split('\n')[0].includes('recovered'), JSON.stringify(hud.textContent.split('\n')[0]));

  // ---------------------------------------------------------------- S5.10: playing
  say('');
  say('=== S5.10: playing a recording ===');
  const refused = [];
  const refusedBy = (event) => refused.push(`${event.effectiveDirective} ${event.blockedURI}`);
  document.addEventListener('securitypolicyviolation', refusedBy);
  const at = document.getElementById('film-at');
  const total = document.getElementById('film-length');
  const lineEl = document.getElementById('film-line');
  const done = () => parseFloat(lineEl.firstElementChild.style.width) || 0;
  const near = (seconds, by = 0.12) => Math.abs(film.currentTime - seconds) <= by && !film.seeking;
  // The picture the player shows now, as the host numbers it, once the player has shown it;
  // and whether the number is the player's own word for that picture or the place it stands at.
  let ownWord = 0;
  let placeOnly = 0;
  const shownPicture = async (id) => {
    const moment = await editor.settledMoment();
    if (moment.own) ownWord += 1; else placeOnly += 1;
    return invoke('editor_check_recording_picture', { id, ...moment });
  };
  editor.selectTab(MAIN);
  const long = await record({ seconds: 12 });
  await until(() => onRecording(long));
  await showsFilm();
  check('it plays from an address the host hands out, which names its number and its file\'s version, and the content policy refuses nothing',
    film.currentSrc.startsWith(`http://video.localhost/${long}?`) && refused.length === 0 && film.videoWidth === 480 && !film.controls,
    `${film.currentSrc.replace(/\?.*/, '?…')}; refused: ${refused.join(', ') || 'nothing'}`);
  check('it waits on its first picture (C17), its bar under it saying 0:00 of 0:12, nothing played',
    film.paused && film.currentTime === 0 && at.textContent === '0:00' && total.textContent === '0:12' && !bar.classList.contains('playing') && done() === 0,
    `paused ${film.paused} at ${film.currentTime}, the bar ${at.textContent} of ${total.textContent}`);

  say('the keys of a recording on screen (C15)');
  key('m', { code: 'KeyM' });
  await until(() => film.muted && bar.classList.contains('muted'));
  check('M mutes, and picks no tool', film.muted && bar.classList.contains('muted') && model.tool == null && onRecording(long), `muted ${film.muted}, the bar says so ${bar.classList.contains('muted')}, tool ${model.tool}`);
  key(' ', { code: 'Space' });
  const playing = await until(() => !film.paused && film.currentTime > 0.6, 10000);
  check('Space plays it, the time and the line moving', !!playing && bar.classList.contains('playing') && done() > 0,
    `at ${film.currentTime.toFixed(2)} s, the line ${done().toFixed(1)}% done, the page ${document.visibilityState}, ${JSON.stringify(hud.textContent.split('\n').pop())}`);
  key(' ', { code: 'Space' });
  await until(() => film.paused);
  const held = film.currentTime;
  await sleep(350);
  check('Space again pauses it where it is', film.paused && film.currentTime === held && !bar.classList.contains('playing'), `at ${held.toFixed(2)} s, then ${film.currentTime.toFixed(2)}`);
  editor.seekFilm(6);
  await until(() => near(6));
  key('ArrowRight');
  const forward = await until(() => near(11));
  key('ArrowLeft');
  const backward = await until(() => near(6));
  key('ArrowLeft');
  key('ArrowLeft');
  const atStart = await until(() => near(0, 0.05));
  check('the right and left arrows move five seconds along the line, and stop at its start',
    !!forward && !!backward && !!atStart && at.textContent === '0:00', `to 11 s ${!!forward}, back to 6 s ${!!backward}, at the start ${!!atStart}`);
  const loud = film.volume;
  key('ArrowDown');
  key('ArrowDown');
  const lower = film.volume;
  key('ArrowUp');
  const raised = film.volume;
  await sleep(600);
  const kept = await invoke('editor_player_sound');
  check('the down and up arrows change the volume by a tenth, a change unmutes, and it is remembered',
    Math.abs(lower - (loud - 0.2)) < 0.001 && Math.abs(raised - (loud - 0.1)) < 0.001 && !film.muted && Math.abs(kept.volume - raised) < 0.001 && kept.muted === false,
    `${loud} then ${lower} then ${raised}; kept as ${kept.volume}, muted ${kept.muted}`);
  key('m', { code: 'KeyM' });
  await sleep(600);
  const keptMuted = await invoke('editor_player_sound');
  check('muted again, that is remembered too', film.muted && keptMuted.muted === true && Math.abs(keptMuted.volume - raised) < 0.001, `kept as ${keptMuted.volume}, muted ${keptMuted.muted}`);

  say('one picture at a time, and a drag along the line');
  editor.seekFilm(2);
  await until(() => near(2));
  const from = await shownPicture(long);
  key(']', { code: 'BracketRight' });
  await until(async () => (await shownPicture(long)) !== from, 5000);
  const stepped = await shownPicture(long);
  key('[', { code: 'BracketLeft' });
  await until(async () => (await shownPicture(long)) !== stepped, 5000);
  const steppedBack = await shownPicture(long);
  check('] shows the very next picture and [ the one before it again', stepped === from + 1 && steppedBack === from && film.paused,
    `picture ${from}, then ${stepped}, then ${steppedBack}`);
  const rail = lineEl.getBoundingClientRect();
  const hand = (type, part) => lineEl.dispatchEvent(new PointerEvent(type, { bubbles: true, pointerId: 7, button: 0, clientX: rail.left + rail.width * part, clientY: rail.top + rail.height / 2 }));
  hand('pointerdown', 0.25);
  const pressed = await until(() => near(3, 0.2));
  hand('pointermove', 0.5);
  hand('pointermove', 0.75);
  const dragged = await until(() => near(9, 0.2));
  hand('pointerup', 0.75);
  check('a press on the line goes there, and a drag along it follows the hand to where it is let go',
    !!pressed && !!dragged && film.paused && Math.abs(done() - 75) < 2, `to 3 s ${!!pressed}, then 9 s ${!!dragged}, the line ${done().toFixed(1)}% done`);

  say('"annotate this frame", by picking a tool');
  editor.selectTab(tab.id);
  await until(() => editor.tabsOf().selected === tab.id);
  editor.selectTab(MAIN);
  (await until(() => cellOf(long))).click();
  await until(() => onRecording(long));
  await showsFilm();
  editor.seekFilm(4);
  await until(() => near(4));
  const framed = await shownPicture(long);
  const moment = await editor.settledMoment();
  const before = (await invoke('editor_documents')).length;
  editor.selectTab(tab.id);
  await editor.pickTool('callout');
  const picture = model.image.document_id;
  const listed = await invoke('editor_documents');
  const taken = await invoke('editor_check_recording_framed');
  check('a tool picked over a paused recording makes the picture on screen an ordinary document at the recording\'s own size, the tool in hand',
    onPicture(picture) && picture !== long && model.image.width === 480 && model.image.height === 270 && model.image.managed === true
      && model.mode === 'annotate' && model.tool === 'callout' && listed.length === before + 1,
    `document ${picture}, ${model.image.width}x${model.image.height}, tool ${model.tool}`);
  check('it is made from the very picture the player showed, four seconds in',
    !!taken && taken[0] === long && taken[1] === framed && framed === 120,
    `the player showed picture ${framed}, at ${moment.seconds.toFixed(4)} s by ${moment.own ? 'its own word' : 'where it stood'}; the host took picture ${taken ? taken[1] : 'none'}; asked ${ownWord + placeOnly} times in this section, ${ownWord} answered by the player's own word`);
  const note = editor.createCallout({ x: 200, y: 120 });
  editor.layoutScene();
  check('it takes a note as any picture does, it joined the selected tab as a capture does, and the recording is still on the timeline',
    !!note && model.callouts.length === 1 && tabOf(tab.id).docs.includes(picture) && listed.some((d) => d.id === long && d.seconds != null),
    `notes ${model.callouts.length}, in the tab ${tabOf(tab.id).docs.includes(picture)}`);
  await editor.saveNow();
  editor.selectTab(MAIN);

  say('deleted while it plays, paused by a new recording, and let go when the timeline is walked off it');
  (await until(() => cellOf(long))).click();
  await until(() => onRecording(long));
  await showsFilm();
  check('shown again, it has the sound it was left with: muted, a tenth under full', film.muted && Math.abs(film.volume - raised) < 0.001, `muted ${film.muted}, volume ${film.volume}`);
  key(' ', { code: 'Space' });
  const wasPlaying = await until(() => !film.paused && film.currentTime > 0.3, 10000);
  key('Delete', { ctrlKey: true });
  const deleted = await until(async () => !onRecording(long) && !cellOf(long) && hud.textContent.includes('deleted') && await inTrash(long));
  check('Ctrl+Delete while it plays takes it to the trash: the player had let go of the file',
    !!wasPlaying && !!deleted && !hud.textContent.includes('NOT DELETED'), `it was playing ${!!wasPlaying}; ${JSON.stringify(hud.textContent.split('\n').pop())}`);
  editor.undo();
  const restored = await until(async () => onRecording(long) && !(await inTrash(long)));
  await showsFilm();
  check('Ctrl+Z brings it back, waiting on its first picture again', !!restored && film.paused && film.currentTime === 0, `paused ${film.paused} at ${film.currentTime}`);
  key(' ', { code: 'Space' });
  const playingAgain = await until(() => !film.paused && film.currentTime > 0.3, 10000);
  await invoke('editor_check_recording_began');
  const paused = await until(() => film.paused, 5000);
  check('a new recording being made pauses the one that is playing', !!playingAgain && !!paused && film.currentTime > 0.3,
    `it was playing ${!!playingAgain}; paused ${film.paused} at ${film.currentTime.toFixed(2)} s`);
  key(' ', { code: 'Space' });
  const playingOnce = await until(() => !film.paused, 5000);
  key('PageUp');
  // The one before it in the timeline is a recording too: the player holds that one now, waiting.
  const left = await until(() => !!model.image.document_id && model.image.document_id !== long && !film.currentSrc.includes(`/${long}?`));
  check('walked off while it plays, the player lets go of it, and what comes on screen is not playing',
    !!playingOnce && !!left && film.paused, `it was playing ${!!playingOnce}; the player holds ${film.currentSrc.replace(/\?.*/, '?…') || 'nothing'}, paused ${film.paused}`);
  check('through all of it the content policy refused nothing', refused.length === 0, refused.join(', ') || 'nothing');
  document.removeEventListener('securitypolicyviolation', refusedBy);

  // ---------------------------------------------------------------- S5.11: the end of one a person made
  say('');
  say('=== S5.11: a recording a person made ends ===');
  // Recon is down while he records, as after any capture he sent away. At Stop the recording is
  // announced as every finished one is, and Recon comes forward on it (C10).
  await invoke('editor_hide');
  await until(async () => !(await invoke('editor_window_visible')), 5000);
  const stopped = await record();
  await invoke('editor_check_recording_ended', { line: null });
  const onIt = await until(() => onRecording(stopped));
  check('at Stop the recording is on screen, waiting on its first picture',
    !!onIt && film.paused && film.currentTime === 0, `on screen ${onRecording(stopped)}, paused ${film.paused} at ${film.currentTime}`);
  // Like every "the window is brought up": a desktop that is never shown has no window Windows
  // counts as shown, so this one passes only on a screen someone looks at.
  const cameUp = await until(() => invoke('editor_window_visible'), 3000);
  check('and Recon\'s window is brought up for it', !!cameUp, `the window shown ${cameUp}`);
  // One that ended by itself says why, in a line that stays until the next one.
  const why = 'The computer was locked, so the recording ended there.';
  await invoke('editor_check_recording_ended', { line: why });
  const said = await until(() => hud.textContent.includes(why), 5000);
  await sleep(5200); // longer than any line that goes by itself
  check('a recording that ended by itself says why, and the line stays', !!said && hud.textContent.includes(why) && onRecording(stopped),
    `"${hud.textContent.split('\n').pop()}"`);

  // The tab this section made goes, a picture is left on screen, and the recordings are taken
  // out of the checks' store for good: the other sections know pictures only.
  (await until(() => cellOf(shot.document_id))).click();
  await until(() => onPicture(shot.document_id));
  editor.deleteTab(tab.id);
  const cleared = await invoke('editor_check_recordings_clear');
  await editor.refreshStrip();
  check('the section leaves no recording behind in the checks\' store', cleared === made && !(await invoke('editor_documents')).some((d) => d.seconds != null),
    `${cleared} of ${made} taken out`);
}
