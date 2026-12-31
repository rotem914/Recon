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

  say('over a recording the picture\'s zoom and a press on the stage have nothing to work on');
  const visibleBefore = invoke('editor_window_visible');
  key('1');
  await sleep(400);
  const after = await invoke('editor_clipboard_readback');
  editor.stage.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, clientX: stage.left + 40, clientY: stage.top + 40, button: 0 }));
  editor.stage.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, clientX: stage.left + 40, clientY: stage.top + 40, button: 0 }));
  check('a press on the stage places nothing, the picture on the clipboard is left alone, and the recording stays on screen',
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
  check('it waits on its first picture (C17), its bar under it saying 0:00 / 0:12 at the line\'s left and 0:12 at its right, nothing played',
    film.paused && film.currentTime === 0 && at.textContent === '0:00 / 0:12' && total.textContent === '0:12' && !bar.classList.contains('playing') && done() === 0,
    `paused ${film.paused} at ${film.currentTime}, the bar "${at.textContent}" at its left and ${total.textContent} at its right`);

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
    !!forward && !!backward && !!atStart && at.textContent === '0:00 / 0:12', `to 11 s ${!!forward}, back to 6 s ${!!backward}, at the start ${!!atStart}`);
  const loud = film.volume;
  // The volume's line is off the bar, and its keys open it for a moment (Rotem, 2026-12-31).
  const volumePop = document.getElementById('film-volume-pop');
  const volumeOpen = () => getComputedStyle(volumePop).visibility === 'visible';
  const shutBefore = !volumeOpen();
  key('ArrowDown');
  key('ArrowDown');
  const lower = film.volume;
  const openedByKey = volumeOpen();
  key('ArrowUp');
  const raised = film.volume;
  await sleep(600);
  const stillOpenAtKey = volumeOpen();
  const fillAtKey = parseFloat(document.getElementById('film-volume').firstElementChild.style.height);
  const kept = await invoke('editor_player_sound');
  await sleep(700);
  check('the volume\'s keys open its line for a moment, standing where the volume now does, and it closes a second after the last press',
    shutBefore && openedByKey && Math.abs(fillAtKey - raised * 100) < 0.01 && stillOpenAtKey && !volumeOpen(),
    `shut before ${shutBefore}, open at the key ${openedByKey}, its fill at ${fillAtKey}% for a volume of ${raised}, still open 0.6 s on ${stillOpenAtKey}, open 1.3 s on ${volumeOpen()}`);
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

  // ---------------------------------------------------------------- S5.12: getting it out
  say('');
  say('=== S5.12: a recording goes out as a file ===');
  {
  await invoke('editor_show');
  const out = await record();
  await until(() => onRecording(out));
  await showsFilm();
  const NAME = /^Recon \d{4}-\d\d-\d\d \d\d\.\d\d\.mp4$/;
  const kept = (await lineOf(out));
  const storageBefore = (await invoke('editor_storage')).bytes;
  key('c', { code: 'KeyC', ctrlKey: true });
  const said = await until(() => /copied Recon .*\.mp4, [\d.]+ (KB|MB|GB)/.test(hud.textContent));
  const files = await invoke('editor_check_clipboard_files');
  const [folder, names] = await invoke('editor_check_outbox', { sweep: false });
  const path = files && files.paths.length === 1 ? files.paths[0] : '';
  const name = path.slice(path.lastIndexOf('\\') + 1);
  check('Ctrl+C puts a file on the clipboard: one path, in the outbox, under a name a person can read, and the line says its size',
    !!said && NAME.test(name) && path === `${folder}\\${name}` && names.includes(name),
    `the clipboard names ${JSON.stringify(files && files.paths)}; the outbox ${folder} holds ${JSON.stringify(names)}; "${hud.textContent.split('\n').pop()}"`);
  check('a paste copies it and never moves it, and Windows is told to keep it out of the clipboard\'s history and the synced one',
    !!files && files.effect === 1 && files.in_history === 0 && files.in_cloud === 0 && files.not_monitored === true,
    JSON.stringify(files && { effect: files.effect, in_history: files.in_history, in_cloud: files.in_cloud, not_monitored: files.not_monitored }));
  const storageAfter = (await invoke('editor_storage')).bytes;
  check('the copy counts toward the disk figure, and the recording itself is where it was',
    storageAfter > storageBefore && !!(await lineOf(out)) && (await lineOf(out)).seconds === kept.seconds && onRecording(out),
    `${storageBefore} bytes before, ${storageAfter} after`);
  key('c', { code: 'KeyC', ctrlKey: true });
  const again = await until(async () => { const f = await invoke('editor_check_clipboard_files'); return f && f.paths.length === 1 && f.paths[0] !== path ? f.paths[0] : null; });
  const second = (again || '').slice((again || '').lastIndexOf('\\') + 1);
  check('a second copy in the same minute gets a name of its own, and the first is left for whoever still reads it',
    !!again && second === name.replace('.mp4', ' (2).mp4') && (await invoke('editor_check_outbox', { sweep: true }))[1].length === 2,
    `${name}, then ${second}`);

  // Save As, with the dialog's answer given: a new file, and never over one that is there.
  const target = `${folder}\\..\\saved\\${name}`;
  const saved = await invoke('editor_check_recording_save', { id: out, path: target });
  const twice = await invoke('editor_check_recording_save', { id: out, path: target });
  check('Save As writes a new file, and a name that exists is never written over: a free one is offered',
    saved[0] === 'saved' && twice[0] === 'offered' && twice[1].endsWith(name.replace('.mp4', ' (2).mp4')),
    `${saved[0]} ${saved[1]}; then ${twice[0]} ${twice[1]}`);

  // Copy, delete the recording, start again, then paste: the copy is still there to be pasted.
  key('Delete', { ctrlKey: true });
  await until(async () => !cellOf(out) && await inTrash(out));
  await invoke('editor_store_reload');
  await editor.refreshStrip();
  const [, after, swept] = await invoke('editor_check_outbox', { sweep: true });
  const still = await invoke('editor_check_clipboard_files');
  check('copied, deleted, and Recon started again: the clipboard still names the copy and the copy is still there',
    !!still && still.paths[0] === again && after.includes(second) && swept === 0,
    `the clipboard names ${JSON.stringify(still && still.paths)}; the outbox holds ${JSON.stringify(after)}; ${swept} swept`);
  made += 0; // the deleted one is in the trash, which the clearing below empties of recordings too

  // At his own Stop a recording is copied by itself (C16). One that is only announced, as
  // every recording of these checks is, leaves the clipboard alone: `again` is still on it.
  const stopped = await record();
  await until(() => onRecording(stopped));
  const untouched = await invoke('editor_check_clipboard_files');
  await invoke('editor_check_recording_ended', { line: null, stopped });
  const byItself = await until(async () => { const f = await invoke('editor_check_clipboard_files'); return f && f.paths.length === 1 && f.paths[0] !== again ? f : null; }, 8000);
  const saidCopied = await until(() => /copied Recon .*\.mp4, [\d.]+ (KB|MB|GB)/.test(hud.textContent.split('\n').pop()), 4000);
  const itsName = byItself ? byItself.paths[0].slice(byItself.paths[0].lastIndexOf('\\') + 1) : '';
  check('at his own Stop the recording is on the clipboard by itself, kept out of the history, and the line says so; announced alone, it left the clipboard as it was',
    !!untouched && untouched.paths[0] === again && !!byItself && NAME.test(itsName.replace(/ \(\d+\)\.mp4$/, '.mp4')) && byItself.effect === 1 && byItself.in_history === 0 && !!saidCopied && onRecording(stopped),
    `before the Stop the clipboard named ${JSON.stringify(untouched && untouched.paths)}, after it ${JSON.stringify(byItself && byItself.paths)}; "${hud.textContent.split('\n').pop()}"`);
  await sleep(3400);
  check('and its line goes after a moment, as a copy\'s does', !/copied Recon/.test(hud.textContent.split('\n').pop()), `"${hud.textContent.split('\n').pop()}"`);

  // Copy and Return, last: the editor goes down with the copy on the clipboard.
  const last = await record();
  await until(() => onRecording(last));
  await showsFilm();
  key('Enter', { ctrlKey: true });
  // The clipboard first: a desktop nobody sees has no shown window to wait on going down.
  const lastFiles = await until(async () => { const f = await invoke('editor_check_clipboard_files'); return f && f.paths.length === 1 && f.paths[0] !== again && f.paths[0] !== byItself.paths[0] ? f : null; }, 8000);
  const down = await until(async () => !(await invoke('editor_window_visible')), 8000);
  check('Ctrl+Enter copies it and the editor goes down',
    !!down && !!lastFiles && lastFiles.paths.length === 1 && NAME.test(lastFiles.paths[0].slice(lastFiles.paths[0].lastIndexOf('\\') + 1).replace(/ \(\d+\)\.mp4$/, '.mp4')) && film.paused,
    `hidden ${!!down}; the clipboard names ${JSON.stringify(lastFiles && lastFiles.paths)}`);
  await invoke('editor_show');
  }

  // ---------------------------------------------------------------- S5.16: export to Google Drive
  say('');
  say('=== S5.16: export to Google Drive, against a Google of the checks\' own on this machine ===');
  {
    const button = document.getElementById('win-export');
    const menu = document.getElementById('export-menu');
    const beside = document.getElementById('win-settings');
    await invoke('editor_check_drive', { registered: true });
    await invoke('editor_check_drive_history', { clear: true, plant: 0 });
    await invoke('editor_show');
    (await until(() => cellOf(shot.document_id))).click();
    await until(() => onPicture(shot.document_id));
    const overPicture = drawn(button);
    const sent = await record();
    await until(() => onRecording(sent));
    await showsFilm();
    const at = button.getBoundingClientRect();
    const next = beside.getBoundingClientRect();
    const cloud = button.querySelector('svg').getBoundingClientRect();
    check('Export is at the top right beside Settings, a window button like it with a cloud of 16 px in it, over a picture as over a recording',
      overPicture && drawn(button) && Math.round(at.width) === 48 && Math.round(at.height) === 40 && Math.abs(at.right - next.left) < 1 && at.top === next.top
        && Math.round(cloud.width) === 16 && Math.round(cloud.height) === 16,
      `over a picture ${overPicture ? 'shown' : 'not shown'}; over a recording ${Math.round(at.width)}x${Math.round(at.height)}, its right edge ${at.right} where Settings begins at ${next.left}, its icon ${Math.round(cloud.width)}x${Math.round(cloud.height)}`);
    button.click();
    const opened = menu.classList.contains('open') && menu.firstElementChild.textContent === 'Export to Google Drive';
    const under = menu.getBoundingClientRect();
    key('Escape');
    check('a press opens a dropdown under the button, Export to Google Drive its first item, and Escape closes it and goes no further',
      opened && !menu.classList.contains('open') && onRecording(sent) && Math.abs(under.top - (at.bottom + 4)) < 1 && Math.abs(under.right - at.right) < 1,
      `open ${opened}, its top ${under.top} for the button's foot ${at.bottom}, closed ${!menu.classList.contains('open')}, the recording still on screen ${onRecording(sent)}`);
    button.click();
    menu.firstElementChild.click();
    const loading = button.classList.contains('busy') && drawn(button.querySelector('.turning')) && !drawn(button.querySelector('svg'));
    const ended = await until(() => !button.classList.contains('busy') && /is in Google Drive/.test(hud.textContent), 30000);
    const link = await invoke('editor_clipboard_text').catch(() => '');
    const holds = await invoke('editor_check_drive', { registered: true });
    check('a press on the item uploads the recording: the button shows loading until the end, the link is on the clipboard, and the line says who can open it',
      loading && !!ended && /^https:\/\/drive\.google\.com\/file\/d\/file-\d+\/view\?usp=sharing$/.test(link)
        && !!holds && holds[0] === 1 && /^Recon \d{4}-\d\d-\d\d \d\d\.\d\d\.mp4$/.test(holds[1]) && holds[2] === true
        && hud.textContent.includes('anyone with the link can watch'),
      `loading ${loading}; the stand-in holds ${JSON.stringify(holds)}; the clipboard ${link}; "${hud.textContent.split('\n').pop()}"`);
    // The history of exports (Rotem, 2026-12-31): every export, the newest on top, under the
    // menu's two lines; a press copies that export's link; over a picture it is the whole menu.
    const past = document.getElementById('export-past');
    const rule = menu.querySelector('.rule');
    const lines = () => [...past.querySelectorAll('button[data-key]')];
    const nameOf = (line) => line.querySelector('.name').textContent;
    const onClipboard = (text) => until(async () => (await invoke('editor_clipboard_text').catch(() => '')) === text, 5000);
    button.click();
    const listed = await until(() => (lines().length === 1 ? lines()[0] : null), 5000);
    const firstName = listed ? nameOf(listed) : '';
    check('the export is in the menu from then on, under the two lines and a rule: its name, and when it went',
      !!listed && firstName === holds[1] && drawn(rule) && drawn(menu.children[0]) && drawn(menu.children[1])
        && listed.getBoundingClientRect().top >= rule.getBoundingClientRect().bottom && /^\d{1,2} \w{3}, \d\d:\d\d$/.test(listed.querySelector('.when').textContent),
      `${lines().length} line: "${listed ? `${firstName} | ${listed.querySelector('.when').textContent}` : ''}"`);
    key('Escape');
    editor.exportRecording();
    const twice = await until(async () => { const h = await invoke('editor_check_drive', { registered: true }); return h && h[0] === 2 && !button.classList.contains('busy') && /is in Google Drive/.test(hud.textContent) ? h : null; }, 30000);
    const second = await invoke('editor_clipboard_text').catch(() => '');
    await invoke('editor_copy_color', { r: 1, g: 2, b: 3 });
    button.click();
    const two = await until(() => lines().length === 2, 5000);
    const newestFirst = !!two && Number(lines()[0].dataset.key) > Number(lines()[1].dataset.key);
    if (two) lines()[1].click();
    const shut = !menu.classList.contains('open');
    const back = await onClipboard(link);
    const said = await until(() => hud.textContent.includes(`the link of ${firstName} is copied: anyone with the link can watch`), 3000);
    check('a second export goes on top of the first, and a press on the older line closes the menu, copies that export\'s link again and says who can open it',
      !!twice && newestFirst && shut && !!back && !!said && second !== link && /^https:\/\/drive\.google\.com\/file\/d\/file-\d+\/view\?usp=sharing$/.test(second),
      `the newest on top ${newestFirst}, the menu shut ${shut}, the first link back on the clipboard ${!!back} (the second was ${second}); "${hud.textContent.split('\n').pop()}"`);
    (await until(() => cellOf(shot.document_id))).click();
    await until(() => onPicture(shot.document_id));
    await invoke('editor_copy_color', { r: 1, g: 2, b: 3 });
    button.click();
    const bare = await until(() => menu.classList.contains('open') && lines().length === 2, 5000);
    const alone = !drawn(menu.children[0]) && !drawn(menu.children[1]) && !drawn(rule);
    if (bare) lines()[0].click();
    const newest = await onClipboard(second);
    check('over a picture the menu is the history alone, and a press on its top line copies the newest export\'s link',
      drawn(button) && !!bare && alone && !!newest, `opened with two lines ${!!bare}, the two lines above and the rule away ${alone}, the second link on the clipboard ${!!newest}`);
    const planted = await invoke('editor_check_drive_history', { clear: false, plant: 25 });
    button.click();
    const many = await until(() => lines().length === 27, 5000);
    const tall = past.clientHeight;
    const whole = past.scrollHeight;
    const room = Math.floor((window.innerHeight - past.getBoundingClientRect().top - 12) / 32) * 32;
    const foot = menu.getBoundingClientRect().bottom;
    past.scrollTop = whole;
    const lowest = many ? lines()[26] : null;
    const reached = !!lowest && lowest.getBoundingClientRect().bottom <= past.getBoundingClientRect().bottom + 1 && nameOf(lowest) === firstName;
    key('Escape');
    check('with twenty-seven exports twenty lines show and the rest scroll inside the menu, down to the first one made',
      !!many && tall === Math.min(640, room) && room >= 640 && whole === 27 * 32 && foot <= window.innerHeight && reached,
      `${tall} px of ${whole} show, twenty lines being 640; the menu ends at ${Math.round(foot)} in a window of ${window.innerHeight}; scrolled to its end the lowest line is the first export ${reached}`);
    check('the history lies on this computer in a file that does not hold a link as itself', planted[0] === 27 && planted[1] === false, `${planted[0]} exports kept, a link readable in the file ${planted[1]}`);
    await invoke('editor_check_drive_history', { clear: true, plant: 0 });
    button.click();
    const none = await until(() => past.querySelector('.none'), 5000);
    const empty = !!none && none.textContent === 'No exports yet' && lines().length === 0 && menu.classList.contains('open');
    key('Escape');
    cellOf(sent).click();
    await until(() => onRecording(sent));
    await showsFilm();
    button.click();
    const asBefore = menu.classList.contains('open') && drawn(menu.children[0]) && drawn(menu.children[1]) && !drawn(rule);
    await sleep(300);
    const still = lines().length === 0 && !past.querySelector('.none') && !drawn(rule);
    key('Escape');
    check('with no export made yet the menu over a picture says so, and over a recording it is its two lines alone, as before',
      empty && asBefore && still, `over a picture "${none ? none.textContent : ''}"; over a recording the two lines with no rule ${asBefore && still}`);
    beside.click();
    const row = document.querySelector('.setting[data-drive]');
    const out = row.querySelector('.key');
    const offered = await until(() => document.body.classList.contains('settings') && row.classList.contains('shown') && out.textContent === 'Sign out' && !out.disabled, 5000);
    out.click();
    const signedOut = await until(() => out.textContent === 'Not signed in' && out.disabled, 8000);
    const state = await invoke('editor_drive_state');
    document.getElementById('settings-close').click();
    await until(() => !document.body.classList.contains('settings'), 3000);
    check('Settings offers Sign out while a sign-in is kept; pressed, the sign-in is gone and the row says so',
      !!offered && !!signedOut && state.signed_in === false, `offered ${!!offered}, then "${out.textContent}", signed in ${state.signed_in}`);
    await invoke('editor_check_drive', { registered: false });
    editor.exportRecording();
    const refused = await until(() => /NOT EXPORTED: Recon is not registered with Google yet/.test(hud.textContent) && !button.classList.contains('busy'), 8000);
    check('with no registration an export says so in words, and the button is back as it was', !!refused, `"${hud.textContent.split('\n').pop()}"`);
  }

  // ---------------------------------------------------------------- S5.13: trim
  say('');
  say('=== S5.13: a recording trimmed ===');
  {
    await invoke('editor_show');
    editor.selectTab(MAIN);
    const cut = await record({ seconds: 12 });
    await until(() => onRecording(cut));
    await showsFilm();
    const line = document.getElementById('film-line');
    const frame = document.getElementById('film-trim');
    const [left, right] = frame.children;
    const gone = document.getElementById('film-at');
    const runs = document.getElementById('film-length');
    const rail = () => line.getBoundingClientRect();
    const box = () => frame.getBoundingClientRect();
    const near = (seconds, by = 0.05) => Math.abs(film.currentTime - seconds) <= by && !film.seeking;
    const grab = (handle, type, part) => handle.dispatchEvent(new PointerEvent(type, { bubbles: true, pointerId: 9, button: 0, clientX: rail().left + rail().width * part, clientY: rail().top + rail().height / 2 }));
    const kept = async () => JSON.parse(await invoke('editor_store_read', { id: cut })).source.trim || null;
    const picture = async () => invoke('editor_check_recording_picture', { id: cut, ...(await editor.settledMoment()) });
    const label = () => (cellOf(cut) && cellOf(cut).querySelector('.length') ? cellOf(cut).querySelector('.length').textContent : '');
    const address = film.currentSrc;
    // Pictures 97 to 282 of 360, thirty a second: neither end is one a player can start from.
    const [FROM, TO] = [97 / 30, 283 / 30];
    const same = (trim, from, to) => !!trim && Math.abs(trim[0] - from) < 1e-6 && Math.abs(trim[1] - to) < 1e-6;

    // The trim's switch (Rotem, 2026-12-31): the frame is there only while trim is switched on.
    const trimButton = document.getElementById('film-trim-button');
    const save = document.getElementById('film-save');
    const shown = (el) => getComputedStyle(el).display !== 'none';
    const lit = () => trimButton.classList.contains('on') && trimButton.getAttribute('aria-pressed') === 'true';
    const lastOnBar = bar.lastElementChild === trimButton;
    check('with trim switched off there is no frame and no Save: the trim button stands at the bar\'s right end, not lit',
      !shown(frame) && !shown(save) && shown(trimButton) && lastOnBar && !lit() && editor.trimming() == null && (await kept()) == null,
      `the frame ${shown(frame) ? 'shown' : 'not shown'}, Save ${shown(save) ? 'shown' : 'not shown'}, the button the bar's last ${lastOnBar}, lit ${lit()}`);
    // The bar's icons (Rotem, 2026-12-31): 24 by 24 in a 2 px line, each in its 32 by 32 button.
    const icons = [...bar.querySelectorAll('button svg')].filter((svg) => svg.getBoundingClientRect().width > 0).map((svg) => {
      const at = svg.getBoundingClientRect();
      const button = svg.parentElement.getBoundingClientRect();
      return { w: at.width, h: at.height, line: parseFloat(getComputedStyle(svg).strokeWidth) * at.width / 20, bw: button.width, bh: button.height };
    });
    check('the bar\'s three icons are 24 by 24 in a 2 px line, each in a button of 32 by 32',
      icons.length === 3 && icons.every((i) => i.w === 24 && i.h === 24 && Math.abs(i.line - 2) < 0.01 && i.bw === 32 && i.bh === 32),
      JSON.stringify(icons.map((i) => `${i.w}x${i.h}, a ${i.line.toFixed(2)} px line, in ${i.bw}x${i.bh}`)));
    // The player's line (Rotem, 2026-12-31): 6 px tall, its ends fully round, track and fill alike,
    // in the middle of the 16 px that take the press.
    const track = getComputedStyle(line, '::before');
    const gonePart = getComputedStyle(line.firstElementChild);
    const px = (value) => parseFloat(value);
    check('the player\'s line is 6 px tall with fully round ends, the track and the part gone by alike, in the middle of its 16 px band',
      [track, gonePart].every((look) => px(look.height) === 6 && px(look.top) === 5 && px(look.borderTopLeftRadius) === 3 && px(look.borderBottomRightRadius) === 3) && rail().height === 16,
      `the track ${track.height} from ${track.top}, ends ${track.borderTopLeftRadius}; the part gone by ${gonePart.height} from ${gonePart.top}, ends ${gonePart.borderTopLeftRadius}; the band ${rail().height} px`);
    trimButton.click();
    const edge = getComputedStyle(frame);
    const saveAt = save.getBoundingClientRect();
    check('switched on, the frame stands around the whole line in the brand\'s blue, its two sides the handles, the button lit, and Save at the line\'s right end',
      shown(frame) && Math.abs(box().left - rail().left) < 1 && Math.abs(box().right - rail().right) < 1 && edge.borderLeftColor === 'rgb(45, 65, 215)' && edge.borderTopColor === 'rgb(45, 65, 215)'
        && getComputedStyle(left).cursor === 'ew-resize' && getComputedStyle(right).cursor === 'ew-resize' && lit() && shown(save) && save.textContent === 'Save'
        && saveAt.left >= rail().right && saveAt.left - rail().right <= 13 && model.image.recording.trim == null && (await kept()) == null,
      `the frame ${box().left.toFixed(1)} to ${box().right.toFixed(1)} on a line ${rail().left.toFixed(1)} to ${rail().right.toFixed(1)}, ${edge.borderLeftColor}; Save ${(saveAt.left - rail().right).toFixed(0)} px after the line; the document says ${JSON.stringify(await kept())}`);

    say('a side of the frame dragged');
    // The line is as long as the player says the recording is, a hair over its pictures' twelve seconds.
    const D = film.duration;
    const before13 = Math.max(0, ...editor.actsOf().map((a) => a.seq));
    // Both sides carried, by the hands: the left to 3.24 s and the right to 9.42 s.
    const carry = async () => {
      grab(left, 'pointerdown', (box().left - rail().left) / rail().width);
      grab(left, 'pointermove', 3.24 / D);
      grab(left, 'pointerup', 3.24 / D);
      grab(right, 'pointerdown', (box().right - rail().left) / rail().width);
      grab(right, 'pointermove', 9.42 / D);
      grab(right, 'pointerup', 9.42 / D);
    };
    grab(left, 'pointerdown', 0);
    grab(left, 'pointermove', 0.2);
    grab(left, 'pointermove', 3.24 / D);
    const follows = await until(() => near(3.24));
    const during = (box().left - rail().left) / rail().width;
    check('the kept part follows the hand, and the picture the side stands on shows while it is dragged',
      !!follows && Math.abs(during - 3.24 / D) < 0.005 && film.paused, `the side at ${(during * 100).toFixed(1)}% of the line, the player at ${film.currentTime.toFixed(3)} s`);
    grab(left, 'pointerup', 3.24 / D);
    grab(right, 'pointerdown', 1);
    grab(right, 'pointermove', 9.42 / D);
    grab(right, 'pointerup', 9.42 / D);
    await sleep(200);
    const inHand = editor.trimming();
    check('let go, the sides stay where the hands left them, and nothing is the recording\'s yet: its document has no trim before Save',
      !!inHand && !!inHand.span && Math.abs(inHand.span[0] - 3.24) < 0.02 && Math.abs(inHand.span[1] - 9.42) < 0.02 && model.image.recording.trim == null && (await kept()) == null
        && Math.abs((box().left - rail().left) / rail().width - 3.24 / D) < 0.005 && Math.abs((box().right - rail().left) / rail().width - 9.42 / D) < 0.005,
      `the hands have ${JSON.stringify(inHand && inHand.span)}, the page ${JSON.stringify(model.image.recording.trim)}, the document ${JSON.stringify(await kept())}`);
    trimButton.click();
    await sleep(200);
    check('the button pressed again drops it: no frame, no Save, the button not lit, the document as it was, and the two times the whole recording\'s',
      !shown(frame) && !shown(save) && !lit() && editor.trimming() == null && model.image.recording.trim == null && (await kept()) == null && runs.textContent === '0:12'
        && editor.actsOf().filter((a) => a.seq > before13).length === 0,
      `the frame ${shown(frame) ? 'shown' : 'not shown'}, the document ${JSON.stringify(await kept())}, the length ${runs.textContent}`);
    trimButton.click();
    await carry();
    save.click();
    await until(async () => same(await kept(), FROM, TO), 5000);
    await editor.trimSettled();
    const onDisk = await kept();
    check('Save keeps it: each side at a picture\'s own edge, the two numbers in the recording\'s document, and trim switched off',
      same(model.image.recording.trim, FROM, TO) && same(onDisk, FROM, TO) && editor.trimming() == null && !shown(frame) && !shown(save) && !lit(),
      `the page has ${JSON.stringify(model.image.recording.trim)}, the document ${JSON.stringify(onDisk)}, for ${FROM.toFixed(6)} and ${TO.toFixed(6)}; the frame ${shown(frame) ? 'shown' : 'not shown'}`);
    editor.seekFilm(TO);
    await until(() => near(TO - 0.001, 0.01));
    const fill = line.firstElementChild.getBoundingClientRect();
    check('switched off, the line is the kept part alone: at the kept part\'s last picture its fill runs the line\'s whole width',
      Math.abs(fill.left - rail().left) < 1 && Math.abs(fill.right - rail().right) < 2,
      `the fill ${fill.left.toFixed(1)} to ${fill.right.toFixed(1)} on a line ${rail().left.toFixed(1)} to ${rail().right.toFixed(1)}`);
    trimButton.click();
    check('switched on again, the frame is around the kept part of the whole line',
      shown(frame) && Math.abs((box().left - rail().left) / rail().width - FROM / D) < 0.005 && Math.abs((box().right - rail().left) / rail().width - TO / D) < 0.005,
      `${(((box().left - rail().left) / rail().width) * 100).toFixed(1)}% to ${(((box().right - rail().left) / rail().width) * 100).toFixed(1)}% of the line`);
    trimButton.click();
    editor.seekFilm(0);
    await until(() => near(FROM + 0.001, 0.01));
    await editor.refreshStrip();
    check('the two times, the timeline\'s label and the status line count the kept part: 0:00 of 0:06',
      gone.textContent === '0:00 / 0:06' && runs.textContent === '0:06' && label() === '0:06' && hud.textContent.split('\n')[0].includes('recording  0:06'),
      `the bar "${gone.textContent}" and ${runs.textContent}, the label ${label()}, "${hud.textContent.split('\n')[0]}"`);
    check('the recording\'s file is what it was: the same address, which names its file\'s version, and still twelve seconds to the player',
      film.currentSrc === address && Math.abs(film.duration - 12) < 0.05, `${film.currentSrc === address ? 'the same address' : 'ANOTHER address'}, ${film.duration.toFixed(3)} s`);

    say('the player stays inside the kept part');
    const first = await picture();
    editor.seekFilm(11.5);
    await until(() => near(TO - 0.001, 0.01));
    const last = await picture();
    check('a move before the kept part lands on its first picture, and one past it on its last',
      first === 97 && last === 282, `pictures ${first} and ${last}, for 97 and 282`);
    key(']', { code: 'BracketRight' });
    await sleep(300);
    const stays = await picture();
    key('ArrowLeft');
    key('ArrowLeft');
    await until(() => near(FROM + 0.001, 0.01));
    key('[', { code: 'BracketLeft' });
    await sleep(300);
    const back = await picture();
    const hand = (type, part) => line.dispatchEvent(new PointerEvent(type, { bubbles: true, pointerId: 7, button: 0, clientX: rail().left + rail().width * part, clientY: rail().top + rail().height / 2 }));
    hand('pointerdown', 1);
    hand('pointerup', 1);
    await until(() => near(TO - 0.001, 0.01));
    const pressed = await picture();
    check('a step, the arrows and a press at the line\'s end all stop at the kept part\'s ends',
      stays === 282 && back === 97 && pressed === 282, `] at the end shows ${stays}, [ at the start ${back}, a press at the line's end ${pressed}`);
    // A quarter of the way along the line is a quarter of the way into the kept part: picture 143.
    hand('pointerdown', 0.25);
    hand('pointerup', 0.25);
    await until(() => near(FROM + 0.25 * (TO - FROM), 0.02));
    const quarter = await picture();
    check('a press on the line goes to that share of the kept part, not of the whole recording', quarter === 143, `picture ${quarter}, for 143`);
    // Played to its end: no picture past the last kept one is ever shown.
    let furthest = 0;
    let watching = true;
    const watch = (now, shown) => { furthest = Math.max(furthest, shown.mediaTime); if (watching) film.requestVideoFrameCallback(watch); };
    editor.seekFilm(TO - 1);
    await until(() => near(TO - 1, 0.01));
    film.requestVideoFrameCallback(watch);
    key(' ', { code: 'Space' });
    const began = await until(() => !film.paused, 5000);
    const ended = await until(() => film.paused && film.currentTime > TO - 0.2, 8000);
    await sleep(200);
    watching = false;
    const resting = await picture();
    check('played, it stops on the last kept picture, and no picture past it is shown on the way',
      !!began && !!ended && resting === 282 && furthest < TO - 0.001 && furthest > TO - 0.1,
      `stopped on picture ${resting}; the furthest picture shown began at ${furthest.toFixed(4)} s, the kept part ends at ${TO.toFixed(4)}`);
    key(' ', { code: 'Space' });
    const again = await until(() => !film.paused && film.currentTime < FROM + 2, 5000);
    const startedAt = film.currentTime;
    key(' ', { code: 'Space' });
    await until(() => film.paused);
    check('play at its end starts the kept part again from its first picture', !!again && startedAt >= FROM, `playing from ${startedAt.toFixed(3)} s`);

    say('undo and redo (rule 23)');
    const made2 = editor.actsOf().filter((a) => a.seq > before13).length;
    editor.undo();
    await editor.trimSettled();
    const none = [model.image.recording.trim, await kept()];
    await editor.refreshStrip();
    const wholeLabel = label();
    editor.redo();
    await editor.trimSettled();
    const both = [model.image.recording.trim, await kept()];
    await editor.refreshStrip();
    check('a Save is one act, whatever the hands did before it: Ctrl+Z takes the trim back and Ctrl+Shift+Z applies it again, in the document too',
      made2 === 1 && none[0] == null && none[1] == null && wholeLabel === '0:12' && same(both[0], FROM, TO) && same(both[1], FROM, TO) && label() === '0:06',
      `${made2} acts; after the undo ${JSON.stringify(none[1])} and the label ${wholeLabel}, after the redo ${JSON.stringify(both[1])} and the label ${label()}`);

    say('what leaves is the exact cut');
    const NAME = /^Recon \d{4}-\d\d-\d\d \d\d\.\d\d( \(\d+\))?\.mp4$/;
    const fileOf = async (notThese) => until(async () => { const f = await invoke('editor_check_clipboard_files'); return f && f.paths.length === 1 && !notThese.includes(f.paths[0]) ? f.paths[0] : null; }, 20000);
    const before = ((await invoke('editor_check_clipboard_files')) || { paths: [] }).paths;
    key('c', { code: 'KeyC', ctrlKey: true });
    const copy = await fileOf(before);
    const holds = copy ? await invoke('editor_check_film', { path: copy }) : null;
    check('Ctrl+C copies a file that holds the kept pictures and no other: 186 of them, the first saying 97 and the last 282',
      !!holds && holds[0] === 186 && Math.abs(holds[1] - 6.2) < 0.001 && holds[2] === 97 && holds[3] === 282 && NAME.test(copy.slice(copy.lastIndexOf('\\') + 1)),
      `${JSON.stringify(holds)} in ${copy}`);
    const [folder] = await invoke('editor_check_outbox', { sweep: false });
    const target = `${folder}\\..\\saved\\trimmed ${Date.now()}.mp4`;
    const saved = await invoke('editor_check_recording_save', { id: cut, path: target });
    const savedHolds = saved[0] === 'saved' ? await invoke('editor_check_film', { path: saved[1] }) : null;
    const left2 = (await invoke('editor_check_outbox', { sweep: false }))[1].filter((n) => !NAME.test(n));
    check('Save As writes the same cut, and nothing it was written through is left in the outbox',
      !!savedHolds && savedHolds[0] === 186 && savedHolds[2] === 97 && savedHolds[3] === 282 && left2.length === 0,
      `${saved[0]}: ${JSON.stringify(savedHolds)}; left in the outbox beside the copies: ${JSON.stringify(left2)}`);
    await invoke('editor_check_drive', { registered: true });
    const inDrive = await invoke('editor_check_drive', { registered: true });
    editor.exportRecording();
    const sent = await until(async () => { const h = await invoke('editor_check_drive', { registered: true }); return h && (!inDrive || h[0] > inDrive[0]) ? h : null; }, 40000);
    await until(() => /is in Google Drive/.test(hud.textContent), 10000);
    check('an export sends that cut too: the file Drive holds is as large as the cut, not as the recording',
      !!sent && !!holds && sent[3] > 0 && Math.abs(sent[3] - holds[4]) < holds[4] * 0.05,
      `Drive's stand-in holds ${JSON.stringify(sent)}; the copy of the cut is ${holds && holds[4]} bytes`);
    await invoke('editor_check_drive', { registered: false });

    say('through a restart, and untrimmed again');
    (await until(() => cellOf(shot.document_id))).click();
    await until(() => onPicture(shot.document_id));
    await invoke('editor_store_reload');
    await editor.refreshStrip();
    (await until(() => cellOf(cut))).click();
    await until(() => onRecording(cut));
    await showsFilm();
    await until(() => near(FROM + 0.001, 0.01), 5000);
    const waits = await picture();
    check('started again, the trim is still there, and the recording waits on its first kept picture',
      same(model.image.recording.trim, FROM, TO) && waits === 97 && film.paused && runs.textContent === '0:06' && label() === '0:06',
      `${JSON.stringify(model.image.recording.trim)}, waiting on picture ${waits}, ${gone.textContent} of ${runs.textContent}`);
    check('it opens with trim switched off', !shown(frame) && !shown(save) && !lit() && editor.trimming() == null, `the frame ${shown(frame) ? 'shown' : 'not shown'}`);
    trimButton.click();
    grab(left, 'pointerdown', FROM / D);
    grab(left, 'pointermove', 0);
    grab(left, 'pointerup', 0);
    grab(right, 'pointerdown', TO / D);
    grab(right, 'pointermove', 1);
    grab(right, 'pointerup', 1);
    save.click();
    await until(async () => (await kept()) == null, 5000);
    await editor.trimSettled();
    const wholeAgain = [model.image.recording.trim, await kept()];
    const text = await invoke('editor_store_read', { id: cut });
    key('c', { code: 'KeyC', ctrlKey: true });
    const wholeCopy = await fileOf([...before, copy]);
    const wholeHolds = wholeCopy ? await invoke('editor_check_film', { path: wholeCopy }) : null;
    check('both sides dragged back to the ends and saved, no trim is left in the document, and a copy holds all 360 pictures: the recording itself was never cut',
      wholeAgain[0] == null && wholeAgain[1] == null && !text.includes('trim') && !!wholeHolds && wholeHolds[0] === 360 && wholeHolds[2] === 0 && wholeHolds[3] === 359
        && !!holds && wholeHolds[4] > holds[4] && runs.textContent === '0:12',
      `the document says ${JSON.stringify(wholeAgain[1])}; the copy holds ${JSON.stringify(wholeHolds)}, the cut was ${holds && holds[4]} bytes`);
  }

  say('=== S5.14: a smaller copy ===');
  {
    await invoke('editor_show');
    editor.selectTab(MAIN);
    // Six seconds with a band of noise in every picture, so that it has weight to lose.
    const heavy = await record({ seconds: 6, noisy: true });
    await until(() => onRecording(heavy));
    await showsFilm();
    const button = document.getElementById('win-export');
    const menu = document.getElementById('export-menu');
    const item = menu.querySelector('[data-smaller]');
    const NAME = /^Recon \d{4}-\d\d-\d\d \d\d\.\d\d( \(\d+\))?\.mp4$/;
    const named = async () => ((await invoke('editor_check_clipboard_files')) || { paths: [] }).paths;
    const fileOf = async (notThese) => until(async () => { const f = await invoke('editor_check_clipboard_files'); return f && f.paths.length === 1 && !notThese.includes(f.paths[0]) ? f.paths[0] : null; }, 30000);
    const strays = async () => (await invoke('editor_check_outbox', { sweep: false }))[1].filter((n) => !NAME.test(n));
    // The line on screen that says so, among the lines the corner holds.
    const lineOf = (what) => hud.textContent.split('\n').find((line) => what.test(line)) || null;
    const seen = [];
    // The menu opened and its line pressed, as a person does; what the line on screen said at once.
    const ask = () => { button.click(); const open = menu.classList.contains('open'); item.click(); return open && !menu.classList.contains('open') ? hud.textContent : ''; };

    button.click();
    const look = getComputedStyle(item);
    check('the Export menu has a second line under Export to Google Drive, Copy under 25 MB, drawn as the first is',
      menu.classList.contains('open') && menu.querySelectorAll(':scope > button').length === 2 && menu.children[1] === item && item.textContent === 'Copy under 25 MB'
        && look.height === getComputedStyle(menu.children[0]).height && look.font === getComputedStyle(menu.children[0]).font && item.getAttribute('role') === 'menuitem',
      `${menu.querySelectorAll(':scope > button').length} lines, the second "${item.textContent}", ${look.height} tall`);
    button.click();

    say('under the size as it is');
    seen.push(...(await named()));
    const said1 = ask();
    const whole = await fileOf(seen);
    const wholeHolds = whole ? await invoke('editor_check_film', { path: whole }) : null;
    const line1 = await until(() => lineOf(/it was under 25 MB as it is/), 5000);
    check('a recording that is under 25 MB as it stands goes onto the clipboard whole, and the line says so',
      /making a smaller copy/.test(said1) && !!wholeHolds && wholeHolds[0] === 180 && wholeHolds[2] === 0 && wholeHolds[3] === 179 && !!line1 && line1.includes(whole.slice(whole.lastIndexOf('\\') + 1)),
      `${JSON.stringify(wholeHolds)}; "${line1}"`);
    seen.push(whole);

    say('made to fit');
    const limit = await invoke('editor_check_smaller_limit', { id: heavy, hundredths: 75 });
    ask();
    const small = await fileOf(seen);
    const smallHolds = small ? await invoke('editor_check_film', { path: small }) : null;
    const line2 = await until(() => lineOf(/made smaller to fit 25 MB/), 5000);
    const files2 = await invoke('editor_check_clipboard_files');
    check('with the size set to three quarters of its weight, the copy is under the size, holds every picture, and the line says it was made smaller',
      !!smallHolds && !!wholeHolds && smallHolds[4] <= limit && smallHolds[4] < wholeHolds[4] && smallHolds[0] === 180 && smallHolds[2] === 0 && smallHolds[3] === 179 && !!line2
        && NAME.test(small.slice(small.lastIndexOf('\\') + 1)) && files2.effect === 1,
      `${smallHolds && smallHolds[4]} bytes for a size of ${limit}, the recording ${wholeHolds && wholeHolds[4]}; ${JSON.stringify(smallHolds)}; "${line2}"`);
    check('nothing it was written through is left in the outbox', (await strays()).length === 0, JSON.stringify(await strays()));
    seen.push(small);

    say('trimmed, and made to fit');
    // Seconds one to four are kept: pictures 30 to 119. Three tenths of the whole is six tenths of that.
    await invoke('editor_recording_trim', { id: heavy, from: 1, to: 4 });
    const limit3 = await invoke('editor_check_smaller_limit', { id: heavy, hundredths: 30 });
    ask();
    const cutSmall = await fileOf(seen);
    const cutHolds = cutSmall ? await invoke('editor_check_film', { path: cutSmall }) : null;
    check('trimmed, the smaller copy holds the kept pictures and no other, under the size',
      !!cutHolds && cutHolds[4] <= limit3 && cutHolds[0] === 90 && cutHolds[2] === 30 && cutHolds[3] === 119,
      `${JSON.stringify(cutHolds)} for a size of ${limit3}`);
    seen.push(cutSmall);
    await invoke('editor_recording_trim', { id: heavy, from: null, to: null });

    say('too long to fit');
    await invoke('editor_check_smaller_limit', { id: heavy, hundredths: 5 });
    ask();
    const refused = await until(() => lineOf(/NOT COPIED: it is too long to fit/), 20000);
    await sleep(300);
    const after = await named();
    check('with the size set to a twentieth of its weight nothing is copied: the line says the smallest it can be made and stays, the clipboard holds what it held, and no file is left',
      !!refused && /at its smallest it (is|would be about) [\d.]+ MB/.test(refused) && after.length === 1 && after[0] === cutSmall && (await strays()).length === 0,
      `"${refused}"; the clipboard names ${JSON.stringify(after)}; strays ${JSON.stringify(await strays())}`);
    const back = await invoke('editor_check_smaller_limit', {});
    check('the size is 25 MB again', back === 25000000, `${back}`);
  }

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
