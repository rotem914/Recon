# QA

This file is the standing checklist: what must be true before any change is called
done, and how to report what you checked.

It holds only checks that future tasks will reuse. A check that only one task needs
goes in that task's History row, never here, so this file stays worth reading at
every pickup.

## QA ownership

You check everything you can check yourself.

Never hand Rotem a check a tool could have run. If you have a terminal, run the
build. If you have a browser tool, open the page.

If a check genuinely could not run, say so in the reply, in plain words, with the reason.

## 1. Match QA to change type

| Change type | Required checks |
|---|---|
| Docs only | Read the file back. Confirm every cross-link resolves. |
| App code | Run the project check command. It must pass, not "mostly pass". |
| Server route / API | Call the route on the running app, then call its error path. If the app is down, `CLAUDE.md` rule 16 says who starts it. |
| Data / storage | Write, read back, reload, confirm it still validates. |
| UI / layout | Browser QA (§2) plus the narrow-width check (§9). |
| Client state / cache | Reload. Mutate, then confirm fresh data arrives. |
| Refactor | Re-check the old behavior. Prove nothing moved. |
| Process / rules | Cross-links resolve, and the change is recorded in `project-os/History.md`. |
| Start with Windows | `cargo test --all-features startup -- --ignored` in `host/` writes, reads back and removes a value of its own name under the real Run key; `reg query` of the key before and after shows no `Recon` value unless the tick is on. The tick, the logon start and its hidden window are Rotem's hand. The re-point by the copy in `app\`: with no Recon running, start `app\recon-host.exe` once; `reg query` of the value then names `app\`, and the log says what it was. |
| The capture overlay | Build with `--features stage0-checks` and run `--selftest`: C drags, D escapes, H clicks a window near its corner for the whole window, clicks its one child for the part, drags from the same point, all through the real overlay, and writes the lit part beside the executable to be looked at. C and H also copy the screen below and right of the pointer, mid-drag and while hovering the stand-in's part, to `s02-magnifier-dragging.png` and `s02-magnifier-hovering.png` beside the executable and read them: the panel's ground in the app background 2 px in from its left edge on the circle's centre row, the ring's white 9 px in (8 px of padding since 2026-09-19), the nine cells around the centre equal to the frozen pixels around the pointer, and the light pixels of the size text above the circle, the centre row found by the blue line through it; the pointer's guide lines, one pixel on its row just right of the panel and one on its column 100 px down, each #2554FB at 48% over the frozen pixel there, lit or dimmed, within 3 a channel, against the frozen pixel alone that a screen with no line shows, inconclusive where the two cannot be told apart; the numbers, the grid, the blue lines through the centre and the corners are looked at in the files. H also looks at the lit area on its way from the part to the whole window: 80 ms after the pointer moves, the frame's left band sits between the part's edge and the window's in a strip of the screen, and at 300 ms on the window's edge; with Windows' animation effects off, only the arrival; a look that came past 140 ms is inconclusive, not a failure. A real hotkey drag by hand is Rotem's hand. |
| The scrolling capture | Build with `--features stage0-checks` and run `--selftest`, section I, or `--selftest --only-scroll` for it alone: a stand-in window scrolls a 2400 row page made from a formula; the round button's #2554FB is looked for on the screen at the lit window's bottom middle, 24 px up, and its lighter blue under the pointer; a click on it hands back the lit frame whole, the stand-in's visible bounds read from the window manager, never the smaller part of it that scrolls (Rotem's bug of 2026-09-22); the bar's window is visible, 24 px up from the frame's bottom and in its middle, and a copy of the screen where it lies is the page alone; Escape ends it with nothing; then the wheel scrolls the page to its end and Enter ends it, and the tall picture is 2400 rows and the frame's own taller, the title bar once at its top, every pixel of the page equal to the formula's but the two bottom corners Windows rounds. It would turn red on a row joined twice or left out, on the overlay or the bar in the picture, on a scrollbar cut where there is none. The bar's and the button's looks are written to `s02-scrolling-looks.png` to be looked at, since Windows keeps the bar out of every screen copy. `cargo test -p recon-pixels stitch`: steps of every size, a jump too far lost and found again, a scroll back up, bars stuck top and bottom with a side menu and a scrollbar, round corners, the longest picture, a frame that did not move but whose edge columns changed read as unchanged, a scroll beside a still part three fifths wide read as the scroll, a jump too far beside that still part lost, and rows repeating at a pitch never making a still frame a move; a page drawn between whole pixels, as a browser's smooth scroll draws it, on its way and never lost, the frame it rests on placed, and a jump too far lost only once it rests there. `cargo test --all-features scrolling::detect`: sections that follow each other past a panel are one run, the design system page scrolls at 100 to 400%, a skip link parked above a page that fits is no scroll, a child far off on its own is left out. `--selftest --scroll-trial <title>` tries it on a real window and writes the picture to be looked at. It takes the real mouse and wheel, and another check running beside it breaks both. A real browser page scrolled by hand, fast and slow, and the picture in the editor are Rotem's hand. |
| The timeline's tabs | `--editor-check` section 40: the plus 32 by 32 at the band's left with a 20 by 20 icon, the first press making Main and New tab, a probe capture on a tab landing in its feed and in Main, the list read back from `tabs.json` as saved, a pointer drag putting the last tab right after Main and Main refusing a drag, two new tabs 8 px apart as Main and the first, a right press on a tab opening a menu with Delete alone above the bar, a press elsewhere and Escape closing it, Delete in it deleting the selected tab, a right press on Main opening nothing, Main refusing, a click on the selected tab's name editing it and Enter keeping it, the done mark on a thumbnail in a tab shown on hover and kept once pressed, Ctrl+Z and Ctrl+Shift+Z over a tab added, deleted or renamed and over the mark, with a note's step in between, fullscreen away and back with the timeline. Remove from tab: in a tab a right press on a thumbnail opens the menu with Remove from tab above Delete, the first focused, Remove from tab on one line after a last opening at the window's right edge, #323A43 under the pointer and focused and Delete still red, the item under the pointer taking the focus, the arrows moving between the two, round at either end; Escape closes it with Delete alone left in it; Remove from tab takes the picture out of the tab's feed with its done mark, on disk, the picture still in the library, in Main and out of the trash; in Main a thumbnail's menu is Delete alone; Ctrl+Z puts it back before the capture after it, marked, and Ctrl+Shift+Z takes it out again. The reorder: in a tab a press on a thumbnail and a move under 4 px drags nothing; past it the picture follows the hand along its row, above the others, and takes the place under the hand, the other making room; released, it holds the place with its done mark, the click that ends the drag shows nothing, and the order is on disk; Ctrl+Z puts it back and Ctrl+Shift+Z moves it again; once the rows wrap it follows the hand down too; in Main a drag moves nothing. S2.8: a press on a thumbnail and a move sideways scrolls the strip by nothing. A real capture on a tab, a drag by hand, a real right press and a real Ctrl+Z are Rotem's hand. |
| The hour on a tab | `--editor-check` section 40c: the plus enters New tab and its hour starts at the press, on disk with the selection; 60 min shown 6 px after the name and 10 px before the tab's end, 14 px #8b9098, Main showing none; a capture on the tab joins its feed with the hour unmoved; 2 min a minute and a millisecond before the hour, 1 min a millisecond before it, the tab kept; at the hour Main selected by itself, the whole library shown, Main on disk with no hour; Ctrl+Z after it takes the note made just before and leaves Main; a click enters the tab again at 60 min; a clock set back while it runs starts the hour again; a start inside the hour keeps the file's moment, and the page's own clock selects Main past the hour, never before it, 1.3 s allowed; a start past the hour opens on Main with the tab kept; a file from before the hour and a moment ahead of the clock start it at the start; past the hour the return waits, showing 0 min, while the menu is open, a picture is dragged, a name edited or a thumbnail marked by Ctrl, a capture meanwhile landing in Main alone, and the next tick after each ends selects Main; a tab dragged holds nothing; Ctrl+Z of a tab just added enters the tab before it with a new hour. A real hour on a tab in Rotem's own Recon is his hand. |
| A capture with Ctrl held | `--editor-check`, its last section: with the window hidden, a probe announced as a Ctrl capture is loaded by the page and copied, the clipboard's PNG equal to that probe's composition at its 330 by 210, the window still hidden, the capture in the timeline; with the clipboard held, the window comes up on that capture saying NOT COPIED, and hidden again it returns the focus to the stand-in the capture began in, where nothing would be returned to without the set-aside target; a probe without Ctrl brings it up as before. `--selftest`, section J: through the real overlay, a drag released without Ctrl is recorded without it, a drag and a click on the stand-in's part released with Ctrl down are recorded with it, and the record is gone once taken. A real Ctrl capture by the shortcut, with the editor hidden, minimized and open behind, then a paste, is Rotem's hand. |
| A capture's automatic copy | In the `--editor-check` log, every `editor_capture_probe` announcement is followed by the host's `copied WxH to the clipboard` line at the probe's size, and no `copied` line follows a fixture or a frame opened; the S1.10 held-clipboard check still passes. A real hotkey capture followed by a paste is Rotem's hand. |
| The thumbnail carries the notes | `--editor-check` section 42: a 320 by 200 capture's thumbnail read back through the region scheme is the picture at its size; a note typed and saved is followed by a thumbnail refresh the host accepted, the pixel inside the bubble dark where the picture's own was not, a pixel away from it unchanged, and the strip's cell holding a new picture; the note deleted and saved puts the pixel back; a note that grows the margin makes the thumbnail the whole composition fitted into the box. A real note on a real capture and a look at the strip are Rotem's hand. |
| The callout's two clicks | `--editor-check` section 41: with the callout tool a first click on the reference scene makes one note anchored there, nothing typed, its bubble at the automatic place; a pointer move carries the bubble by the same distance and the line still starts at the anchor; the second click locks the bubble where it is and the typing has the focus; a move after it moves nothing; the committed note is one undo step, taken by Ctrl+Z and back by Ctrl+Shift+Z where it was locked; Escape, Ctrl+Z and a change of tool between the clicks each drop the unplaced bubble with its number given back and no step added; the text tool still types at one click; a second click landing on the bubble itself locks it. Sections 20 and 32 make their notes with two clicks. Two real clicks by hand are Rotem's hand. |
| The ruler | `--editor-check` section 43: M lights the ruler button, after Blur; a drag makes a box over the area crossed with its size written 8 px right of and below the pointer, following it, the × hidden meanwhile; released, the size stays beside the corner the drag ended at and the ruler is one step of history; the × is a round 16 by 16 button with a 12 by 12 X at the top right corner, hidden until hover, 16 screen pixels centred on the corner at zoom 1 and 2 alike; the export carries the box and its size and no button; a drag on the ruler moves it whole and Ctrl+Z puts it back; a click makes nothing; it is back from the disk after a restart; a press on the × deletes it, Ctrl+Z brings it back, Ctrl+Shift+Z deletes it again. The magnifier: gone with the pointer off the stage; with the ruler in hand a 128 by 128 panel 8 px right of and below the pointer, the host's own drawing (`host/src/magnifier.rs`), which names its circle, cell and label on the panel's element for the checks; the middle cell and two neighbours equal to the host's 1:1 pixels there, which an offset of one pixel would turn red on the probe's checkerboard; the blue on the middle pixel's left edge; the size above the circle during the drag with the ruler's own label hidden; the label back and the circle gone at the release. A real hover and a real × press are Rotem's hand. |
| The crop | `--editor-check` section 44: K lights the crop button, after Ruler; with it in hand a frame with eight handles sits on the picture's edges, the handles 10 screen pixels at zoom 1 and 2 alike; a handle dragged inward moves the frame and dims the outside while the drag lasts and cuts the picture at the release, the size band, the composition, the canvas painted and the view's origin all the crop's; a corner moves two edges; a note keeps its image coordinates and the margin stays; an outward drag moves nothing and a side stops at 8 px; the export layer is shifted by the crop's origin with the frame left out, the export check is the crop's size with zero source mismatches and its top left the source's pixel at the crop's origin; the thumbnail after the save is the crop fitted into the box; Ctrl+Z and Ctrl+Shift+Z walk the crops with the size band; the crop is back from the disk after a restart; the frame goes with another tool and returns with the crop tool. A real drag of a handle by hand, and a paste of the cropped copy, are Rotem's hand. |
| The colour picker | `--editor-check` section 45: I lights the picker's button, after Crop; with it in hand the zoom circle is up with the HEX above it equal to the picture's own pixel under the pointer, asked of the host; a click puts that HEX on the clipboard as text, read back the way a paste would, says so, and puts the tool down; the pick is no step of history and makes nothing; a second click on a pixel of another colour copies that one, so the clipboard follows the click; a click off the picture copies nothing, says nothing and keeps the tool; over a file only viewed the button puts the picker in hand, the file stays viewed, the click copies the HEX the circle showed and the store gains no document. `cargo test`: a colour is written as six upper case digits. Section 28 counts eight sidebar buttons. A real click and a real paste, and a look at the eyedropper's drawing, are Rotem's hand. |
| The line | `--editor-check` section 46: the Line button 8 px under the arrow and before Rectangle, its icon the arrow's line without the head; a click on it and N put the line in hand, a click on the lit button puts it down; a drag draws one stroke from where it began to where it ended, following the pointer meanwhile, one step of history, the tool put down; in the copy's own pixels the middle and the far end are the line's red and the place an arrow's head would cover is empty, the same place painted when the same shape is drawn as an arrow; a click makes nothing; a click selects it with a handle at each end, a drag moves both ends, Ctrl+Z and Ctrl+Shift+Z walk the draw and the move; each end is dragged alone, by a press on the line near it and by the hold under a selected line's handle, ten screen pixels at any zoom and taking no pointer where the scene takes none, the middle still moving it whole, a press with no move no step, an end stopping 4 px from the other, each drag one step of Ctrl+Z, an arrow's ends not moving alone; it is back from the disk after a restart; Delete removes it, Ctrl+Z brings it back. Section 28 counts nine sidebar buttons. A real drag by hand and a paste of the copy are Rotem's hand. |
| The review 4 fixes | `--editor-check`: section 23, a save refused before a switch of picture comes back as NOT SAVED and lands by the timer once the store is back; section 29, the last document deleted leaves no shape on the empty stage, and a delete whose neighbour cannot be shown still deletes, into the trash, the editor empty; section 39, a capture deleted and undone inside its own encode comes back whole, record and image in one folder; section 41, Escape after the second click with nothing typed gives the number back. `cargo test`: a write beside a folder that is not there is refused and makes no folder. |
| The editor brought up after a capture | In the `--editor-check` log, section 36's "a minimized window comes back when the host shows it" passes: the window minimized by its own button, then not minimized and visible after the host's show. A real hotkey capture with the editor minimized, and one with it open behind another window, is Rotem's hand. |
| The mode follows what is done | `--editor-check` section 20: the C key over a viewed file ends in annotation with the callout in hand and one document made; a finished note leaves no tool in hand and the stage unarmed; a press on that note's text edits it again; a press that draws nothing keeps the rectangle tool, a drawn rectangle puts it down, and Ctrl+Z takes the rectangle back with the tool still down; a tool picked over a file annotated before resumes its one document; no `#mode` button exists and the A key changes no mode. Section 28 counts seven sidebar buttons, with no Copy or Save As among them; section 33 has no highlight button, H picking nothing, and a highlight drawn before shown nowhere. A real note typed and a real click back on it are Rotem's hand. |
| Settings' second capture shortcut | `--editor-check`, the Settings section: a Capture 2 row under Capture, the same size, showing None with no ×; Ctrl+Alt+P picked there is kept beside the first and written to the file as `second_hotkey`; the first capture's shortcut refused there, and Capture 2's refused for Open Recon, in words; its × clears it, in the file too, and the first stays. `cargo test settings::` proves either capture shortcut starts a capture. A real press of the second shortcut is Rotem's hand. |
| The wheel in a fast spin | `--editor-check`, after the wheel's own checks: five notches sent in one turn leave the canvas as wide as its held region is at the new zoom, read before a region can land, with `body.zooming` on and the scene at the new scale; at rest neither `zooming` nor `panning` is on, the region is at the last zoom and the canvas at its own size; the picture's info carries `opaque` as a boolean. `cargo test`: one pixel at alpha 254 is not opaque. A real fast spin on a large picture is Rotem's hand. |
| An extension in the demo editor | Build with `--features stage0-checks`, set `RECON_EXTENSIONS` to a folder holding an unpacked extension and run `--editor-demo`: the log names the folder and the profile `s-webview-ext` beside the executable, the WebView2 process runs on that profile and never on `com.rotem.recon`, the window stays open after the demo's verdict, and the extension answers on the page. Without the variable the demo closes itself as before. A real key held and a real click are Rotem's hand. |
| Rotem's inspector in his own build | The four checks pass, `--all-features` compiling the switch and the plain `cargo build` compiling without it. A build with `--features own-extensions`, started with `RECON_PRODUCT_EXTENSIONS` naming the extensions folder, logs `extensions from ... in the profile ...webview-ext`, its WebView2 process runs on that profile, and the extension answers on the editor's page; without the variable, or in a build without the switch, the log has no such line and the profile is `com.rotem.recon`. It cannot run beside a Recon already open, which answers a second start itself, so the start is Rotem's hand. |
| The timeline's ground | `--editor-check`, S2.8: the strip's background equal to the page's own, a 0 px top line, the first thumbnail 16 px under the tabs' bottom edge; the default 124 tall with 112 px thumbnails ending at 112, the second row entering at 424. S2.1: the band between the stage and the strip 64 tall, the size 24 px and the tabs 16 px from both of its edges. A taller strip still covers the sidebar's buttons and the size. A look at the real timeline is Rotem's hand. |
| The thumbnail's delete | `--editor-check`, the timeline's delete section: no × on a thumbnail; a right press on one opens the tabs' menu with Delete alone and deletes nothing, and the system menu stays shut; a press elsewhere closes it; Delete in it sends the document to the trash, the one on screen unchanged; on an opened file it takes the pointer off, the file byte for byte as it was, and Ctrl+Z puts it back. A real right press is Rotem's hand. |
| Several thumbnails at once, by Ctrl | `--editor-check` section 40b: every thumbnail's line 3 px, blue on the picture on screen alone, the grey hover rule for those without the blue line; Ctrl+click puts the blue line on a thumbnail and the picture on screen stays, a second one takes it off; with three marked a right press on one opens Delete alone in Main, and Delete sends all three to the trash under one number, the notice saying 3, the one left on screen; one Ctrl+Z brings all three back with the picture that was on screen, one Ctrl+Shift+Z deletes them again; a right press on a thumbnail without the line deletes it alone and the marks stay; the trash opened and left by Back ends the marking; Ctrl+click on the picture on screen takes it out of the batch and it stays on screen; a plain click ends the marking, on the picture already on screen too; a batch of a capture and an opened file sends the capture to the trash, takes the file off the timeline byte for byte as it was, says each apart, and one Ctrl+Z brings both back; in a tab Remove from tab takes every one with the line out, on disk, one Ctrl+Z puts them back in their places; another tab, and a tab with no picture, end the marking. A real Ctrl+click and a real right press in Rotem's own Recon are his hand. |
| Undo of deletions, the three older faults | `--editor-check` section 40b, its last checks: a single deletion and a batch after it, then two Ctrl+Z pressed at once, bring the batch back, let the second press go with the single deletion still in the trash and no NOT RESTORED, and a press after the pictures land brings that one back; the same two presses after deleting a picture with a note, its neighbour on screen with a note of its own, bring the picture back with its note and leave the neighbour's note on disk; Ctrl+Z and Ctrl+Shift+Z pressed at once over a batch bring it back and let the redo go, and a redo pressed after deletes it again, one live record each; a deletion and a tab added, both undone and both done again, and Ctrl+Z takes the tab first with the deletion kept; two Ctrl+Shift+Z pressed at once let the second go, and pressed again it adds the tab, which Ctrl+Z takes first; the same order with a note in place of the tab; with the editor empty after a delete whose neighbour cannot show, a thumbnail's delete is in the trash with its undo recorded and no NOT DELETED, and Ctrl+Z brings it back; a Ctrl+Z pressed while a delete is on its way is let go, the picture goes, and the next Ctrl+Z brings it back with its note. The page logs every press let go. Section 39 and section 29 still pass. Real fast Ctrl+Z presses by hand are Rotem's. |
| The mouse pointer in a capture | `cargo test`: a 2 by 2 pointer drawn into a 3 by 3 frame left of the primary display lands pixel by pixel where it stood, blended by its alpha, the frame solid throughout, cut at the corner, and nothing drawn when it is outside; the alpha from two drawings; a box landing in a frame; the switch kept across a shortcut save. `cargo test --all-features pointer -- --ignored`, on a desktop with a pointer showing: the real pointer read and written to `pointer-grab.png`, and the real screen frozen with the pointer drawn in, no pixel outside its box changed, the 160 px around it written to `pointer-in-frame.png`, both beside the test executable, to be looked at. `--selftest`: after the drag the spot recorded for the pointer is the corner the mouse was released on, and after the click on the stand-in the spot it clicked, each against the coordinates the test sent. `--editor-check`, Settings: the switch on with no key in the file, off and on again written as `capture_pointer`. A real capture with the pointer in it, with the switch off, over a text field and on a scaled display, is Rotem's hand. |
| Show Recon after a screenshot | `cargo test config`: the checkbox is on when the file says nothing, and kept across a shortcut save and the pointer switch. `--editor-check`, Settings: a row under Mouse pointer in captures with an 18 by 18 checkbox on the switch's right edge, checked with its tick shown and no key in the file; a click unchecks it, the tick gone and `show_after_capture` false in the file with the switch and the shortcuts kept; a second click checks it again. The last section: with it unchecked, a probe capture without Ctrl is loaded and copied, the clipboard's PNG equal to its 360 by 210 composition, the window still hidden; checked again, the window comes up. A real capture by the shortcut with it unchecked, the editor hidden, minimized and open behind, and a scrolling capture with it unchecked, are Rotem's hand. |
| The picture's sharpness after a minimize | `--editor-check` section 36: with the window minimized by its own button, a measurement keeps the physical-to-css ratio and owes one; after the host's show the owed measurement has run and the ratio equals the window's physical width over the page's. On the code before 2026-09-30 a measurement while minimized gave 0.5, which turns the first red. A display scale change while Recon is minimized, then a look at a picture, is Rotem's hand. |
| A note's lines in two languages | `--editor-check` section 4: a bubble of a Hebrew line and an English line, left automatic, has the Hebrew line's right edge on the text box's right and the English line's left edge on its left; the same bubble with the override set to right to left has the English line on the right. S0.6 check 3, the case `lines`: the two lines typed with a Ctrl+Enter between, the same wrap on screen and in the output and the text box within tolerance. S0.6 check 2's six references stay identical. A real note typed in Rotem's own Recon is his hand. |
| The timing log | `cargo test logfile`: lines appended and kept across a reopen, a line break folded to a space; past the cap the file becomes the older one, a second time replacing it; a file already past the cap is renamed at open; a rename refused by a program holding the file keeps the older file and is tried again a sixteenth of the cap later. A checks demo run says `timing log:` with `s-timing.log` beside the executable, and every probe capture leaves its lines there stamped in milliseconds since 1970: the image preserved, `page[timing]` capture shown, the host's copied line and the `page[timing]` copied line with the layer's export and the host's answer; no `page[log]` line and no error line is in the file. The product's `%LOCALAPPDATA%\Recon\timing.log` after a real capture is Rotem's hand: a second Recon hands itself to the one running. |
| The window in front | The probe under `.tmp/fg-probe/` (scratch; rebuilt from this row when gone): a copy of `host/` and `editor/` under `.tmp/fg-build/` with its own identifier, `com.rotem.recon-fgprobe`, in its `tauri.conf.json` and in `main.rs`'s hand-off lookup, `windows_subsystem` on in every profile, and `log` appending to `probe.log` beside the executable; built into `.tmp/fg-build/target`, never `host/target`. `launcher-taskbar.ps1` points `LOCALAPPDATA` and `APPDATA` into the scratch folder, starts that copy with `--startup`, clicks a no-activate stand-in so the launcher counts as the process that received the last input, as the taskbar does, opens the Start menu with Ctrl+Esc when asked, launches a second copy through ShellExecute and samples `GetForegroundWindow` for 2.5 s. `probe.log` says whether the right was handed over, whether the show was refused and how many more asks it took. On 2026-10-15: with the Start menu in front the old code stays behind and the fix asks 15 times; with Settings or Chrome in front both come up. The first open of the day from the Start menu, the Recon started by Windows in the tray, is Rotem's hand. |
| Screen recording's ground | Build with the checks, run `--video-ground`, the same with `--media-missing`, then `--video-make` and `--video-read` at 1920x1080, 4096x1152 and with `--fragmented`; every line says pass. `cargo test video::`. What each proves is in the plan's S5.1. A real N edition is unverified. |
| The screen's frames | Build with the checks and run `--video-frames`; every line says pass. What each line proves is in the plan's S5.2. The screen's edge by eye, `--video-look`, is Rotem's hand. |
| A recording's file | Build the checks in release and run `--video-sizes`, then `--video-screen <file>`. Every line says pass. `--video-screen` puts a window on the real screen, so run it with the screen unlocked. `--video-record <folder> --area WxH+X+Y` records a part of the screen and says what it cost. What each proves is in the plan's S5.3. The picture by eye is Rotem's hand. |
| A recording that survives | Build the checks in release and run `--video-survive <folder>`, 25 GB free. Every line says pass, in about a quarter of an hour. `--only kill`, `keep`, `big` or `torn` runs one part. Then `--only torn --unproved` must turn red. `cargo test --all-features video::kept`. What each proves is in the plan's S5.4. A real power cut is unverified. |
| Playing a recording | Build the checks in release and run `--video-play <folder>` on a desktop nobody sees, through `host/checks/hidden.ps1` with `-Done "S5.5:"`, 2 GB free. Every line says pass, in about a quarter of an hour; `--minutes 3` shortens the moving about and `--only` runs some sections. Then `--broken index`, `--broken colour` and `--broken slice` must each turn red. `cargo test --all-features -- video::serve video::still`. What each proves is in the plan's S5.5. A drag by hand along a real recording is Rotem's hand. |

If a change spans rows, run every row it spans.

## 2. Browser QA for anything visible

Any change a person can see or operate is verified in a running browser, at its local address once one exists.
A passing build proves the code compiles. It proves nothing about what the screen does.

- Open the changed screen in a fresh tab, and confirm the page loads.
- Confirm the changed element is actually there.
- Do the real interaction: click it, type in it, submit it.
- Check hover, focus, active, disabled, loading, empty, and error states where they exist.
- Check the console (§3).
- Check that network responses are what the UI expects.
- Read the DOM or the computed style when the change is about state or styling.
- Look at the neighbours for regressions.
- Reload if anything was saved.

If you have no browser tool, first prove it (§11), then give a manual check list instead:
numbered, specific, one action per line.

## 3. Console check

A visible change is not verified until you have read the console.

Four allowed outcomes. Write one of them, verbatim shape:

- `Passed: no new console errors`
- `Passed: known existing error only`, and name it
- `Failed: <the error>`, then fix and re-check
- `Not run: <why>`

There is no fifth outcome. "Console looked fine" is not one of these.

## 4. Persistence and reload

When a change writes anything that outlives the page, prove the write reached the store.

- Inspect the stored data after the write.
- Confirm it reads back intact and passes its own validation.
- Reload, and confirm the state survived, or reset on purpose, if that was the point.
- Never delete or rewrite the owner's content to make a check pass.

## 5. Atomic write guard

This applies where the app writes files itself. A transactional database gives you
the same guarantee already. There, this section asks nothing.

Every write to the data store writes to a temp target first, then swaps it into place.

If a new code path writes directly over live data, that is a bug in the change, not a style
preference.

## 6. Accessibility basics

For anything interactive:

- **Keyboard reachable.** Every control can be reached and operated without a pointer.
- **Focus is visible.** A focused control shows a ring you can see against its own
  background, not just against white.
- **Test focus with a real keypress.** Focusing an element from the console does not
  always trigger the same focus styling a keyboard does, so a healthy ring can measure as
  absent. Send an actual key.
- **Accessible names.** Inputs have labels. Icon-only buttons have names. Images have an
  alt decision: authored text, or an empty alt on purpose for decoration.
- **No pointer-only path to a critical action.** If the only way to submit, confirm, or
  dismiss is a hover or a drag, the action is unreachable for some people.
- **Headings stay in order**, and new content sits inside the page's main landmark.
- **Contrast is measured, not eyeballed.** Over a photo or a gradient, sample the real
  pixels behind the text and judge the worst one, not the average.

## 7. Reduced motion

Animation respects the reduced-motion preference. The final state stays reachable with no
animation at all, because motion is how content arrives, never the content itself, and
for some people large motion is physically unpleasant.

Gate each animation at its own surface. Never add one blanket rule that zeroes every
duration everywhere.

## 8. Cold-asset check for entrance animations

When an animation reveals something (an image, text measured off a loaded font, an
element whose geometry a script reads), run that entrance once with the thing genuinely not
cached.

- Force the asset to be cold (a unique query string, a cleared cache, a throttled network)
  and confirm the animation holds at its start until the asset lands, then plays.
- Confirm the gate releases on **both** success and failure. A failed load must not leave
  the gate stuck.
- Confirm it fails open: if the gate never resolves at all, or scripting is off, the
  element ends **visible**. An entrance may degrade to no animation. It may never degrade
  to permanently hidden.
- Confirm the reduced-motion path still lands on the final state (§7).

## 9. Narrow-width check for any layout change

Any change to layout, type, or spacing is checked at your smallest supported width before
it is called done.

**Resize first, then load.** Set the viewport, then navigate or reload. A measurement taken
without that reload is unproven.

**Check both sides of every breakpoint.** One pixel below it and one pixel above.

What to check:

- **No horizontal overflow.** The document's scroll width must not exceed the viewport
  width. Probe several widths, not one.
- **Wide content stays inside its box.** A no-wrap heading inside a clipped parent fails
  silently. Measure the element against its container.
- **Wide layouts are untouched.** Re-measure anything the narrow rule could have moved: a
  shared token, a base rule you overrode. A narrow fix that shifts the wide layout is a
  regression.
- **Specificity first, then source order.** A media query adds no specificity of its
  own. A narrow-width rule must out-rank the rule it overrides, or repeat the same
  selector after it in the same stylesheet.
- **Tap targets** stay large enough to hit after any shrink.

Measure, do not eyeball. Read the numbers out of the page; a screenshot at the wrong scale
will agree with whatever you already believe.

## 10. No vague QA

Never write `manual QA passed`, `looks good`, `verified`, or `tested`. Name the screen,
the input, the expected result.

| Bad | Good |
|---|---|
| `Manual QA passed` | `Opened the settings screen, changed the name field, confirmed the save indicator fired and the stored record updated.` |
| `Looks good` | `Changed list-row padding, opened the screen, checked alignment, hover, and that nothing clipped at the narrow width.` |
| `Tested` | `Ran the project check; passed. Loaded the page; no console errors.` |

Two lines, always, in the History row: what you ran, and what it returned.

```md
**Verification run**
Ran the project checks, then opened the changed screen, made an edit, reloaded.

**Verification result**
Passed: checks green, the edit rendered, the record updated, the change survived the
reload. Console: no new errors.
```

## 11. Prove a tool is missing before you claim it is

`CLAUDE.md` rule 6 holds this rule in full: search before you claim a browser tool is
missing, what an empty search means here, and what a refused or blocked tool is.

## 12. A check must be able to fail

Name the two things a check compares, and the defect it would reveal. If you cannot say
what failure would turn it red, it is not a check.

Two ways a comparison lies, and both have already happened here:

- **It compares two outputs of the same code.** That proves the code is deterministic,
  not that either output is correct. Whatever you actually doubt has to sit on one side
  of the comparison.
- **It compares things that were never meant to match.** A check that fails by design
  gets muted, and a muted check protects nothing.

State the tolerance and the environment wherever either one matters. An exact
comparison and a tolerant one answer different questions, and neither answers both.

## 13. A claim carries its evidence class

Every claim in a project document is one of three things, and it says which: **measured
here**, **documented with a citation**, or **inferred**. The third one is written as
inferred, in the sentence, not left for the reader to work out.

This bites hardest on a claim about what some other technology cannot do. "That framework
has no editing model", "that platform cannot be made accessible", "this API is the only one
that can do X": those are the shape that gets believed and then decides an architecture.
Cite it, or write what is actually known, which is usually "not established here".

Why this is a rule: two plan revisions on one day argued from claims that were not
established, one about a platform behavior and one about competing technologies. Both
survived a review because they read like facts. A wrong fact in a plan is more expensive
than a missing one, because nobody goes looking for it.

## Checklist before delivery

- [ ] Task type identified, risk level stated.
- [ ] Context files read.
- [ ] Scope boundaries named, including what you did not touch.
- [ ] Smallest safe change used.
- [ ] The project checks run and passing.
- [ ] Browser QA run for anything visible.
- [ ] Layout, type, or spacing touched → narrow-width check run, both sides of each
      breakpoint, wide layout re-measured (§9).
- [ ] Entrance animation touched → cold-asset check run (§8).
- [ ] Storage touched → persistence and reload check run (§4).
- [ ] Medium or high risk → code review run (`project-os/Code_review.md`), result named
      in the History row.
- [ ] Something shared touched, at any risk → blast-radius trace run
      (`project-os/Code_review.md`), impact class named in the History row.
- [ ] QA wording is concrete, not vague (§10).
- [ ] `project-os/History.md` row added.
- [ ] `project-os/Decisions.md` updated if a non-obvious choice was made.
- [ ] Every check names what it compares and what failure would turn it red (§12).
- [ ] Every claim about a platform or another technology is measured, cited, or written as inferred (§13).
- [ ] Reply reports checks as `project-os/Conversations.md` says (Report-back sections).
