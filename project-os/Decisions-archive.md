# Decisions.md - Archive

NOT read by default - consult only when digging into an old entry.
Moved here verbatim by project-os/rotate.ps1. Movement only: nothing is rewritten, compressed, or deleted.

## Archived decisions
## 2026-09-18 · The capture drag's size bubble is built pixel by pixel and blended on whole, not a GDI round rectangle

### Context

Rotem asked for the dragged area's size beside the crosshair while a capture drag lasts:
14 px text in a bubble of the app's background with 8 px corners. The overlay is plain
Win32 painting, whose own rounded rectangle has stepped corners, and whose text call clears
the alpha of every pixel it touches, on a window whose pixels the compositor shows by their
alpha (the dim's note in `host/src/overlay.rs`).

### Options

1. GDI's own round rectangle and text call, straight onto the window: two calls, stepped
   corners, and the text's pixels left with no alpha.
2. The bubble in a bitmap of its own: the fill written pixel by pixel, each corner pixel
   covered by the fraction of it inside the arc, the text drawn into that, its alpha put
   back, and one blend onto the window.
3. A layered window of the bubble's own, moved with the pointer.

### Decision

Option 2, mine. The corners come out as smooth as the page's, the window never holds a
pixel without its full alpha, and the cost is a bitmap of a few thousand pixels per paint,
on the drag's own moves. A third window would be one more thing to place, focus and tear
down on the latency path.

### Consequences

The bubble is the paint's fourth step, drawn wherever the dirty region touches it, so a
tick's strip through it redraws that strip; a move invalidates its old and new places.
Every number scales with the display's own scale, as the cursor does: 14 px text is 14 on
Rotem's display and 32 on one at 225%. Cost: the app background is now written in the host
too, beside the page's `--paper`, the second home Backlog F68 already names for the margin
colour; a change to the token has to reach both until the page hands the host its value.
Revisit if the text should be the page's Google Sans, which the host would have to load
from the page's own file, or when the gap from the pointer or the text's colour is stated.

---

## 2026-09-18 · The magnifier is the frozen slice stretched pixel for pixel, up from the first pointer, the size under it: the picture's reading, not the words'

### Context

Rotem asked for a small zoom window like the one in a picture of another tool: a 112 px
circle in which single pixels can be told apart. His words said the circle; the picture
said more. It shows the tool while a window is lit under the pointer, not mid-drag, with
the circle in a dark panel below and left of the pointer and the lit window's size written
under the circle, where the day before the size had been asked for beside the crosshair
during a drag. `CLAUDE.md` rule 1 says that where the words and a picture differ, the
picture is built or the question asked first, never the words alone.

### Options

1. The picture's reading: the panel up the whole time the overlay is, hovering and
   dragging, below and left of the pointer, with the selection's size moved under the
   circle; the pixels stretched straight from the display's frozen bitmap with no
   smoothing, drawn into the panel and blended on as the size bubble was.
2. The words' reading: the circle during a drag only, the size bubble left where it was
   beside the pointer, the circle placed clear of it.
3. A layered window of the magnifier's own, moved with the pointer.

### Decision

Option 1, mine, on the picture. A magnifier earns its place before the press, placing the
drag's first corner, and the picture shows it there; a size beside the pointer and a circle
under it would have fought for the same 8 px. The stretch reads the surface's own bitmap,
so the circle shows exactly the frozen picture the selection is made on, and a third window
would be one more thing on the latency path.

### Consequences

Every move repaints a panel of about 120 by 143 px at 100%, hovering included, where before
a hover repainted only a changed lit window; a stretch and two small bitmaps per move. The
count of pixels across the circle is odd so the pointer's own sits in the middle, and past
the display's edge the panel's fill shows. Everything read from the picture is provisional
in `project-os/Design.md`: the side of the pointer, the gap, the hover, the zoom, the grid,
the ring and the lines through the centre are each one number or one flag, and his word
moves any of them. Revisit if the hover's constant repaint is ever felt, or if the size
should not be shown while hovering after all.

---

## 2026-09-18 · The lit window glides to the next one edge by edge on the frame's own clock, inside one display, and jumps when Windows does not animate

### Context

Rotem asked for the lit area of the capture overlay, the dashed frame and the undimmed
window inside it, to move from one window to the next instead of jumping there when the
pointer crosses. The overlay is plain Win32 painting with no animation of its own; the
marching frame already ticks about sixty times a second and reads its walk off the clock.

### Options

1. Glide the rectangle: each of its four edges moves from the old window's to the new
   one's over a fixed time, eased, the dim and the frame following it, on the frame's own
   ticks; a pointer that moves on mid-glide sets out again from wherever the area is.
2. Cross-fade: the old area dims out while the new one lights, both rectangles fixed.
3. Glide across displays too, painting the in-between rectangles on both surfaces.
4. For the timing: a token of the overlay's own, or the design system's A1.

### Decision

Option 1, mine, on Rotem's ask: an animation of the area's movement is a move, and a
move is what a picker of windows does. The glide is kept to one display, since a selection
never spans two (§3.2) and each surface would otherwise have to paint a rectangle that is
not its own; a move to a window on another display jumps as before. The timing is A1's,
144 ms and ease-out, the design system's one motion token, provisional until Rotem states
a move token. A click mid-glide picks the window under the pointer, never the rectangle
on its way. With Windows' "Animation effects" off, the glide is off and the area jumps,
which is QA §7's reduced-motion gate at this surface; a setting that cannot be read counts
as on.

### Consequences

Each tick that moves the area repaints the union of where it was and where it is, the
whole area and not only the frame's strips, for the 144 ms a glide lasts; at rest the
cost is what it was. The self test reads the frame's band mid-glide and after it, so a
jump or a glide that never arrives turns the overlay row red. Cost: the duration and the
easing are guesses until Rotem has seen them. Revisit them by eye, and revisit the
one-display rule if a glide between displays is ever wanted.

Later the same night, Rotem's values: 256 ms and ease-in, cubic, slow to set out and quick
to arrive, in place of A1's 144 ms and ease-out. The self test's looks moved to 200 and 450
ms after the move to suit them.

Then again, the same night: 164 ms and ease-out, cubic, quick to set out and slow to
arrive; the looks at 80 and 300 ms after the move.

Then 192 ms, the ease-out kept; the look past 140 ms inconclusive.

## 2026-09-18 · Settings changes a global shortcut by trying the new one first

### Context
Rotem asked for a Settings modal, opened from three dots left of minimize, where the
shortcut that opens Recon and the shortcut that starts a capture are chosen. Until now the
capture shortcut was read from `%APPDATA%\Recon\recon.json` at startup and nothing wrote
that file. The plan's §3.1 already binds the behaviour: a taken shortcut is explained and
another allowed, and Recon never takes a shortcut over silently.

### Options
1. Drop the old shortcut, then register the new one, and put the old one back on failure.
2. Register the new one first, and let the old one go only once Windows has given the new.
3. Save the choice and apply it at the next start.

### Decision
Option 2, the assistant's, Rotem's to veto. With option 1 a failure to put the old one back
leaves Recon with no capture shortcut at all; with option 3 a taken shortcut is only found
out after a restart. Three more choices ride with it. The shortcut that opens Recon is
NONE until Rotem picks one: a second global shortcut is a second thing that can collide
with another application, so it is never taken by default, and it is the only one that can
be cleared. While a field waits for a shortcut, both global shortcuts are let go, so
pressing the current one picks it instead of firing a capture under the modal; they come
back the moment the waiting ends, by a key, by Escape, by closing, or by the window losing
focus. And the two can never be the same shortcut, however it is spelled. The file is
written after Windows agrees and flushed before its rename; if the write fails the change
is put back and the field says NOT SAVED.

### Consequences
A shortcut is a string as Rotem sees it, "Ctrl+Shift+4", built from the physical key so it
is the same under a Hebrew layout; "Win" is translated for the parser. A check run has no
shortcut plugin and a settings file of its own beside its executable, so a check never
takes a global shortcut and never touches Rotem's file; the real swap against Windows is
therefore proven by hand on the release, not by the checks. The lock on the two shortcuts
is never held across a registration, since the plugin finishes one on the main thread,
where a fired shortcut asks for the same lock. Open: whether a settings change joins
Ctrl+Z (`CLAUDE.md` rule 23); it does not yet, asked of Rotem on 2026-09-18.

## 2026-09-18 · A change made in Settings stays outside Ctrl+Z

### Context
`CLAUDE.md` rule 23 puts every action that changes something a person sees or keeps into
undo and redo. Settings landed the same day with two shortcuts a person picks and keeps, so
the rule as written reached it, and the entry above left the question open.

### Options
1. Ctrl+Z in the editor also takes back a shortcut change.
2. Settings stays outside undo, as in most applications.

### Decision
Option 2, Rotem's, on 2026-09-18.

### Consequences
Rule 23 carries the exception in its own text. The undo list stays a list of acts on
pictures, notes, tabs and the timeline; a Ctrl+Z pressed after closing Settings undoes the
last of those, never a shortcut. A later setting follows this entry unless Rotem says
otherwise for it. This closes the open question in the entry above.

## 2026-09-17 · A restore waits for an image still being encoded

### Context

A capture's record is written at once and its PNG on a thread a moment later. Review 3's
T2 sent the PNG of a capture deleted in that moment into its trash folder. Review 4's T2:
Ctrl+Z inside the same moment moved the folder back before the PNG existed, found no image,
refused, and left the folder among the documents unlisted; the thread then found the id
nowhere and dropped the PNG, the capture's only copy.

### Options

1. Refuse the restore at once and let the thread follow the folder, so a second Restore
   from the trash view works a moment later.
2. Let the restore wait up to a second and a half for the image, the thread writing it
   wherever the folder is now, and put the folder back into the trash when it cannot rejoin.
3. Make the delete itself wait for the encode before moving the folder.

### Decision

Option 2, by the assistant under Rotem's FIX ALL. Ctrl+Delete then Ctrl+Z is one gesture,
and the picture coming back is what the gesture means; option 1 makes it a NOT RESTORED and
a trip to the trash view. Option 3 makes every delete of a fresh capture wait, and the
delete is the common case.

### Consequences

`trash_rejoin` polls for `source.png` up to `REJOIN_WAIT`, 1.5 s, on the thread the command
runs on, only when the image is missing; a trashed folder with no image at all costs that
wait once and then says NOT RESTORED, with the folder back in the trash under a fresh stamp,
so its thirty days start again. The image thread writes beside the folder's files wherever
the folder is, never into a folder made for it. Revisit if a capture's encode ever takes
longer than the wait on a slow machine: the check in section 39 is the one that will say so.

## 2026-09-17 · The one row's scroller band replaces the 8 px under the thumbnails

### Context

Rotem's timeline was 128 tall: 112 px thumbnails, 8 px above and below. His sideways
scroller is a 12 px band under the row: 4 px clear, a 4 px thumb, 4 px clear of the
window's bottom. The band takes its 12 px out of the strip's height, and the cells were laid
out from the strip's full height, so every thumbnail's bottom 4 px sat under the band; the
selected thumbnail's blue border showed it. The three numbers cannot all hold in 128.

### Options

1. The timeline grows and the thumbnails keep their 112: the band below the cells.
2. The timeline stays 128 and the thumbnails shrink to 100.
3. Both stay and the band shrinks to 8 px, the thumb 2 px clear instead of 4.

### Decision

Option 1, Rotem's pick on 2026-09-17. The band replaces the 8 px below the cells rather
than adding to them: its own 4 px clear above the thumb is the gap under the thumbnail,
which is his scroller spec word for word, and the timeline is 133 tall: the 1 px top line,
8 px, 112 px, and the band. The reply offered 132, having left the line out; 133 keeps the
112 and the 8 whole, and the line is the one pixel nobody measures.

### Consequences

In one row a cell's height is the strip's less 21 px at every height, the 96 floor included
(120 by 75 cells there, from 128 by 80). The rows the strip wraps into keep their 8 px
below, since their scroller stands at the side. A height remembered on a machine from
before stays until the strip's edge is double-clicked. Revisit if Rotem wants the 8 px
below back as well, which makes the default 141.

---

## 2026-09-17 · The crop is one rect beside the notes, cut by the host on a copy at every output, and the notes keep their image coordinates

### Context

Rotem asked for a crop in the editor: a crop button in the sidebar, and with it in hand
handles on the picture's edges that are dragged inward, and the picture is cut. The plan's
v1 scope line kept crop out, so his word overrides it. Three things had to be placed: what
a crop does to the pixels the document keeps, what it does to the coordinates every note
already holds, and how the on-screen picture, the copy and the thumbnail agree.

### Options

1. The crop rewrites the document: the preserved image is cut on disk and every note is
   shifted by the crop's origin; undo keeps a copy of the pixels.
2. The crop is one rect in image pixels saved with the notes; the page shows, sizes and
   pans the picture as that rect, the notes keep their coordinates, and the host cuts a
   copy of the source at every output, as the blur is applied, the source never touched.
3. The crop is a negative margin, so the composer and the page's margin arithmetic carry it.

### Decision

Option 2, by the assistant. It keeps rule 11's shape for the document as well as for the
file: the preserved image is written once and never rewritten, so Ctrl+Z gives every pixel
back by dropping the rect, and a document saved before this change is unchanged. The notes
never move, so the crop is a cut and not a change to what the notes are placed on, and the
export shifts the layer by the crop's origin in one place. Option 3 was rejected because
the margin is recomputed from the notes at rest, and a crop folded into it would grow back
around a note outside the crop. Inward only, a side no smaller than 8 px, the release as
the moment of the cut, the dimmed outside and the key K are the assistant's provisional
calls, Rotem's to change.

### Consequences

Every output path takes one more header, `crop`, and the composer cuts a copy: a copy of a
large capture costs one more copy of its pixels. A note placed outside the crop takes
margin around the crop, as one past the picture's edge does, so a cropped picture can grow
a margin where the cut pixels were. The pan's centred value is the crop's origin rather
than zero, so every place that reads the picture's edges reads `pictureRect()` and never
the image's size. A saved crop that does not fit its picture is dropped at load. A crop in
a saved document is ignored by a page before this one. Revisit if Rotem wants a crop
dragged outward to bring pixels back, a crop at any size, or a look of his own.

## 2026-09-17 · An empty bubble gives its number back

### Context

Numbers never change and gaps stay (2026-09-10): a deleted note leaves its number unused
so every output agrees with every other. The callout in two clicks gives the number back
when the bubble is dropped between the clicks. After the second click, Escape with nothing
typed discarded the bubble through the commit, which kept the number, so the next note was
2 with no 1 on the picture (review 4, T5).

### Options

1. Keep the gap: an empty bubble counts as a note that was deleted.
2. Give the number back when the discarded bubble is the newest, as between the clicks.
3. Give it back always, renumbering the notes above it.

### Decision

Option 2, at Rotem's FIX ALL on review 4. An empty bubble was never a note: nothing was
typed, nothing was copied, nothing was saved with it, so there is no output for a gap to
agree with. Option 3 would renumber real notes, which the 2026-09-10 decision forbids.

### Consequences

`commitEditing` gives the number back only when the bubble's number is the newest one; a
bubble emptied later, after other notes were made, keeps its gap, since a note may have
been copied with it. A text note has no number and gives nothing back. The discard adds no
undo step either way.

## 2026-09-16 · Google Sans is bundled with the page, the medium Latin subset, for the image size only

### Context

Rotem asked for the image size's text in Google Sans, medium, from Google Fonts. The web view's
security policy in `host/tauri.conf.json` takes stylesheets and fonts from the page's own origin
only (`style-src 'self' 'unsafe-inline'`, `font-src 'self'`), and Recon has to work without a
network. Google Fonts serves the weight as 25 files, one per script; the family is under the SIL
Open Font License, whose text Google Fonts' own file list for the family carries.

### Options

1. Link Google Fonts' stylesheet from the page at runtime: the policy refuses it, and it needs a
   network.
2. Bundle every file Google Fonts serves for the weight, all 25 scripts.
3. Bundle only the file for the script the text is written in, Latin, which holds the digits
   and the x.
4. Inline the font in the page as base64: the policy allows no data: fonts.

### Decision

Option 3, with the family's `OFL.txt`, in `editor/fonts/`, 23 KB. The subset is the assistant's
call, Rotem's to veto.

### Consequences

A character outside Latin in that container falls back to the system font, character by
character. Another weight or script is one more file from the same stylesheet. The notes keep
the system font, so the export needs no inlined font; putting Google Sans on the notes would
bring part 5's inlining back, and whether the policy lets the serialized layer load it is not
established here. Revisit when the font is wanted on the notes or on text in another script.

---

## 2026-09-16 · A new capture is copied by the page's own copy, after it loads, not by the host at present

### Context

Rotem asked on 2026-09-16 for every capture to land on the clipboard by itself, with no key
pressed. The clipboard is the host's (part 5), and the host holds the captured pixels before
the page hears of them, so the copy could be made in either place.

### Options

1. The host publishes the raw frame at `present`, before the window shows: no page involved,
   but no notice on screen, and a failure only in the log.
2. The host publishes the frame and tells the page in an event, which shows the notice: a
   second copy path beside `editor_copy`, and a new event.
3. The page calls its own `copyComposed` once the capture has loaded, the same call as
   `Ctrl+C`: one copy path, the notice and the NOT COPIED line for free.

### Decision

Option 3, by the assistant, Rotem's to veto: a gate in the page's `capture-ready` listener on
`source === 'capture'` and no file, so a file opened or a frame stepped is never copied unasked.

### Consequences

Every copy goes through one path, so a change to the copy reaches the automatic one. The cost
is an empty layer export before the copy, and the copy lands after the window shows rather
than before; a check's capture probe copies too, since it announces itself as a capture. Revisit
if the copy ever shows on the capture-to-usable marks, or if the pixels are wanted on the
clipboard before the window is up.

---

## 2026-09-16 · The timeline's tabs are the page's own file beside the documents, Main implicit, a feed a list of ids

### Context

Rotem asked on 2026-09-16 for tabs on the timeline: a plus makes Main and New tab, a capture
taken on a tab lands in Main and in that tab, a tab can be deleted but never Main, and the
tabs after Main can be reordered. A tab is a list of tasks from a client, so it has to
survive a restart, and the host owns every file Recon keeps.

### Options

1. A tab recorded on each document: a `tab` field in `document.json`, the strip grouping
   by it.
2. One list the page owns, `tabs.json` beside the documents, each tab naming the ids of its
   captures, the host writing it whole and never reading it, like a document's notes.
3. The page's own browser storage, like the timeline's remembered height.

### Decision

Option 2, by the assistant. Main is not stored: it is the whole library, as the timeline
always was, so no document changes when a tab is made, deleted or reordered, and the
document format stays at schema 1. Option 1 would rewrite a document's record for a tab
change and could put a capture in one tab only, where Rotem's feeds are lists a capture may
join. Option 3 is cleared with the web view's data and cannot be backed up with the store.
The plus and the tabs sit in the picture's size band, at its left, where Rotem placed the
plus; the tabs' look is provisional until he states one (`project-os/Design.md`).

### Consequences

A feed is a list of document ids, so a document deleted to the trash leaves its tab when the
library does and returns with a restore or Ctrl+Z; a document swept from the trash leaves a
dangling id that lists nothing. The file is written through a temporary file and a rename
like every record, one write at a time from the page, and a file that does not parse is set
aside under a dated name rather than written over. The plus lives in the band, so no tab can
be made before the first picture is on screen. Revisit if a tab needs a name of its own, a
place for a file opened rather than captured, or more tabs than the band's left half holds.

---

## 2026-09-16 · Between a callout's two clicks the bubble keeps its automatic offset from the pointer, and a drop gives its number back

### Context

Rotem asked on 2026-09-16 for the callout in two clicks: the first marks the end of the
line, the bubble moves with the mouse, the second locks it and starts the typing. He did
not say where the pointer sits in the bubble while it follows, nor what happens to a bubble
abandoned between the clicks.

### Options

1. The pointer at the bubble's centre: the bubble jumps under the pointer at the first
   move, covering the point just clicked, and the second click lands on the bubble.
2. The bubble keeps the offset it started with, from its automatic place to the anchor:
   no jump, the anchor stays visible beside the pointer, the second click lands on the
   picture.
3. A drag from the anchor to the bubble, as Snagit draws a callout: one press, not two
   clicks, which is not what was asked.

For the abandoned bubble: keep its number as a gap, as an empty bubble discarded at
commit does; or give the number back, as a drawn shape shorter than four pixels does.

### Decision

Option 2, by the assistant, provisional and Rotem's to change (`project-os/Plan.md` §3.5
says so). The number goes back: nothing of the bubble was ever shown as a note, so there
is no gap for the numbering rule to keep, and the next callout takes the number the
abandoned one would have. Escape, Ctrl+Z, a change of tool, leaving annotation and another
picture arriving each drop it.

### Consequences

The first move never jumps the bubble, and the automatic place is a starting position as
§3.5 promises. The pointer is beside the bubble, not inside it, so locking it exactly on a
spot means aiming its corner, which is the cost. Ctrl+Z between the clicks takes back the
first click and leaves nothing to redo. Revisit if Rotem wants the pointer inside the
bubble, or a drag instead of the second click.

---

## 2026-09-16 · The thumbnail with the notes is composed by the host from a layer the page draws at thumbnail scale, at every save

### Context

Rotem asked on 2026-09-16 that the notes on a picture show on its thumbnail in the timeline
too. The thumbnail was made once by the host from the document's own image and kept as
`thumb.png`; the notes live in the page's scene, and only the page can draw them, since the
host never renders an annotation (`project-os/Map.md`).

### Options

1. The page draws the notes over the thumbnail in the strip itself, from its scene: works
   for the picture on screen only, and after a restart every other thumbnail loses its notes,
   unless the page rebuilds a scene for each document from the saved notes.
2. The page sends its full-size layer to the host at every save, as a copy does, and the
   host composes and resamples it into `thumb.png`: a full-size rasterize and PNG encode on
   the page's thread after every pause in typing, a few hundred milliseconds on a 4K capture.
3. The page draws the layer at the thumbnail's own scale, the composition fitted into the
   box, and the host resamples the picture to that scale, composes the small layer over it
   with the margin around, and writes `thumb.png` anew. Chosen.

### Decision

Option 3, by the assistant. The cost on the page is a thumbnail-sized canvas and PNG, the
host's work is one resample and a small compose, and the result is on disk, so a restart and
every other picture in the strip keep their notes. The blur rects are applied to a copy at
full size before the resample, exactly as a copy applies them. The refresh runs after each
save of the notes, not awaited by the save, one at a time with the newest scene queued.

### Consequences

`thumb.png` is no longer made once: it follows the notes, so the timeline shows what an
export would, margin and all, and a thumbnail of a composition with a margin is the whole
composition fitted into the box. Only the picture on screen is thumbnailed this way; a
document's notes changed while it is not on screen do not happen today. The page's box
size, 320 by 200, is repeated in the page (`THUMB_BOX`) and must match the host's. Revisit
if the notes should also show on a picture's thumbnail before its first save, or if the
store gains a way to render notes without the page.

---

## 2026-09-16 · The ruler is a box in the scene with its size in image pixels beside the corner the drag ended at, and its × is counter-scaled

### Context

Rotem asked for a ruler: mark an area, and its size in pixels, width and height, shows the
whole time in a bubble beside the pointer; he chose the reading where the box and its size
stay on the picture and in every copy, and asked for a round 16 px × with a 12 px X on hover
to delete it. Three things had to be placed: where the size goes once the pointer is gone,
what scale the label and the × live at, and how the ruler is drawn.

### Options

1. The size in screen pixels, always readable, and some other size in the copy.
2. The size in image pixels like a note, beside the corner the drag ended at; the × alone
   counter-scaled to 16 screen pixels.
3. The ruler drawn in the shapes' SVG with a `<text>` label, measured for its bubble.

### Decision

Option 2, by the assistant. The label goes into the copy, and the copy has one scale, so
the label is laid out in image pixels like every note (the 2026-09-11 decision: no minimum
on-screen size). It sits beside b, the corner the drag ends at, which is where the pointer
is while the drag lasts, so "beside the pointer" and "stays where it was" are the same
place. The × is editing UI, never in a copy, so it is the one part sized in screen pixels:
the scene's scale is undone on it through a CSS variable the scene's transform sets. The
ruler is an HTML box in the scene like the blur, not SVG, so the label's bubble sizes
itself and the hover × is plain CSS; the export takes the × out by its `data-ui` mark.

### Consequences

At a fit view of a wide capture the size reads small, as a note does; the note's size
ladder does not reach it. The × stays 16 px at every zoom, so it can cover a ruler smaller
than 16 screen pixels. A shape with `kind: "ruler"` in a saved document is ignored by a
page before this one, which draws nothing for a kind it does not know. Revisit if Rotem
states a look for the label, or wants the size readable at every zoom on screen.

## 2026-09-16 · The focus return target is used once: a hide with no capture since activates nothing

### Context

Review 3 (T4) found that the application remembered at the hotkey was never forgotten, so
every later hide of the editor, opened from the tray or for a file from Explorer, brought
that application to the front. §3.1 wants the focus back where the capture began and never
on an unrelated window; hours later, the last capture's application is that window.

### Options

1. Take the target on use: one return per capture, then nothing until the next hotkey.
2. Clear the target on every route that shows the editor without a capture: the tray, a
   file opened, a second instance.
3. Leave it, and call the jump the chain-of-captures behaviour.

### Decision

Option 1, by the assistant under Rotem's FIX ALL, his to change: one line, and it keeps
"a chain of captures still returns", since each capture remembers afresh. Option 2 does the
same in three places and misses the next route that shows the window. A hide with nothing
remembered lets Windows pick, which is what §3.1 asks for a closed application too.

### Consequences

The first Escape or close after a capture returns the focus; a second hide of the same
editor, with no capture between, activates nothing. Copy and Return behaves the same. The
self test's section G and the S1.10 checks assert it. Revisit if Rotem wants a tray-opened
editor to return anywhere in particular.

---

---

## 2026-09-15 · Zooming out stops at the whole picture as the space is now, and a whole view follows the space

### Context

Rotem asked that zooming out stop at the picture's original size. A picture opens at the
fit view, capped at actual size: a picture that fits the window opens at its actual size, a
larger one opens whole. Until then the wheel and the - key went down to a quarter of the
fit. The review found that the space a picture has changes after it opens: the window is
maximized or restored, full screen comes and goes, the timeline appears, hides or is
dragged. The page kept the fit measured at opening, did not refresh it when the timeline
appeared, and moved no zoom when the space changed.

### Options

1. The floor is the size the picture opened at; when the space grows, the picture stays that
   size.
2. The floor is the whole picture as the space is now, capped at actual size; when the space
   changes, a picture shown whole, or smaller than whole, takes the new whole view.
3. The floor is actual size for every picture.

### Decision

Option 2, Rotem's call on 2026-09-15 between the first two. Option 1 was built first, and
its review found a zoom that could not be zoomed back out after the window shrank and grew
again. Option 3 puts a large capture's opening view below the floor.

### Consequences

The wheel and the - key stop at the whole picture, read from the stage at each zoom, and
never enlarge a picture that is below it for the moment the page takes to measure a new
space. The kept fit is measured again, and a view at it or below it follows, when the
timeline refreshes, the trash shows, the window resizes, full screen changes, or the margin
changes, so 0, the HUD's "fit" and the zoom-out stop are one number. A zoomed-in view keeps
its zoom, unless the whole picture grows past it while the space changes, when it is a whole
view from then on. A stage with no area, a timeline dragged to the top of a short window,
moves nothing, and zooming out there stops at the fit kept from before. Side effect: a picture that opens just as the timeline first appears fits above it
now, where it used to open with its bottom under the timeline. Revisit if a large capture
should open at actual size.

## 2026-09-16 · A deleted document is undone by the same Ctrl+Z as a note, the last thing done first

### Context

Undo (S1.7) walked one picture's notes; a picture deleted from the timeline could only come
back through the Trash chip. Rotem asked for Ctrl+Z to bring it back. A deletion is an
action across pictures, the notes' undo is per picture, and one key has to serve both.

### Options

1. One order across both: every note step and every deletion takes a number from one
   counter, and Ctrl+Z takes whichever is newest.
2. Notes first: Ctrl+Z walks the picture's notes to their start, and only then reaches a
   deletion.
3. A separate key or button for undoing a deletion.

### Decision

Option 1, Rotem's on 2026-09-16 when the two were put to him as scenes ("A"). Redo is
Ctrl+Shift+Z alone and deletes the picture again, no Ctrl+Y named for it; nothing is said
on screen when the picture comes back. Redo takes the most recently undone thing first,
and a step of a picture no longer on screen is passed over, since redoing it would change a
picture the user is not looking at.

### Consequences

Ctrl+Z after a delete always brings the picture back, whatever the picture on screen holds.
The deletion list and the counter live in the page's memory, like the notes' undo, so a
quit ends them and the Trash chip is the way back after one. A picture's own note history
keeps its per-picture redo tail, reachable when the global list has nothing newer. A refused
restore leaves the undo path rather than blocking it. Revisit if undo ever persists across
a restart, or if a second cross-picture action joins the history.

---

## 2026-09-15 · Under a pan drag lies a small copy of the whole picture, taken whenever the whole picture is painted

### Context

With the drag sliding what is already painted, Rotem found the edges it uncovers empty for
a moment, filling in as each region came back from the host. A region holds only what was
on screen, and on his wide display each one is large, so the empty strip was plain to see.

### Options

1. Ask for a sharp margin around the view, so a slide uncovers pixels already held.
2. Keep a small copy of the whole picture under the sharp one, shown while a drag lasts, so
   an uncovered edge shows the picture softly at once and sharpens when its region lands.
3. Paint only the strips a drag uncovers, as small regions of their own, into a larger
   canvas.

### Decision

Option 2, mine, on Rotem's report. Option 1 multiplies every region on a wide display and
slows each one, and a fast drag still outruns it. Option 3 is a tile system in all but
name. The copy is taken from the canvas itself whenever the whole picture is painted,
which every picture's first view is, and kept at two megapixels at most, so it costs the
host nothing and the page a few megabytes.

### Consequences

A drag never shows an empty edge; for a moment the edge is softer, then sharp. The copy
shows only while a pan drag lasts and hides when an ordinary paint lands, so the view at
rest and every screen comparison are untouched. Cost: a picture shown already zoomed in,
such as another frame of a file stepped at a high zoom, has no fresh copy until its whole
picture is next painted, and its drag shows the old empty edge until then. Revisit if that
case is met in use, or if the softness itself is noticed.

## 2026-09-15 · The design system lives in `project-os/Design.md`, read before a visible change

### Context

Rotem asked for the hover fade of the new sidebar to be saved in a design system file,
`Design.md`, as the token A1. `CLAUDE.md` rule 13 sends a free-standing document with no
home to `notes/`; `project-os/` holds the docs a session reads at pickup.

### Options

1. `notes/Design.md`, by rule 13's letter: a free-standing document.
2. `project-os/Design.md`, beside the calibration files, with a line in the pickup reading
   list that loads it for any visible change.
3. Tokens as comments in `editor/index.html` only.

### Decision

Option 2, mine, Rotem's to veto. A token nobody reads is a value the next session guesses
from a neighbour, which is what the file exists to stop; `notes/` is read once and never
again. Option 3 has no place for a value the page does not use yet.

### Consequences

Every value Rotem states lands in `project-os/Design.md` in the change that first uses it,
and a visible change looks values up there first. Cost: one more file on the pickup list,
loaded only for visible work. Revisit if the file grows past what a session can read at
pickup, when it would split into tokens and components.

---

## 2026-09-14 · The store: one folder per document in local application data, the image once, the record whole, the number its creation time

### Context

Part 5 fixed the shape, one folder per document with the image as a PNG never rewritten
and a JSON record with a schema version, atomic writes, no index. S1.8 had to choose
where the folders live, what a document's number is once numbers must survive a restart,
what the record holds, and when the page's notes reach the disk.

### Options

1. Roaming application data, beside the hotkey setting, so the documents follow the user's
   profile between machines.
2. Local application data, `%LOCALAPPDATA%\Recon\documents`, machine-local.
3. A folder the user picks, or the Pictures folder.
4. For the number: keep the per-session counter and renumber on load; or a random id; or
   the creation time in milliseconds, monotonic within a session.
5. For the notes: a host-side schema of callouts, or the page's object carried whole.

### Decision

Option 2 for the place, by the assistant: a day is tens to hundreds of megabytes (§3.8),
which a roaming profile would sync at every logon, and nothing in a document is
machine-specific, so a later move to a chosen folder is a path change. The number is the
creation time in milliseconds, bumped past the last issued when two fall in one, so the
page's stash and the disk agree on one key before and after a restart and numbers never
collide. The notes are the page's own object, carried whole and never read by the host,
which is part 5's rule that the format is not coupled to a renderer; the host adds the
schema version, the size and the source around it. Saves: debounced 800 ms while typing,
at once on blur, before navigation, before another document, before a hide, and when the
host asks at close or quit and waits up to a second for the page's answer.

### Consequences

Every capture is on disk from its first moment and a note typed is on disk within a
second of the last keystroke; a crash loses at most that. The record is rewritten whole
through a temporary file, so a document on disk is always the old one or the new one.
Cost: the image is encoded and written for every capture, on a thread, about 40 ms and
3.5 MB for a full screen; retention is the user's until Stage 2 adds deletion (§3.8). A
document read back has no file behind it (F82). Revisit the place if a user wants the
documents on another drive, and the number if two machines ever merge a store.

---

## 2026-09-14 · A deleted document goes to Recon's own trash for thirty days, by a thumbnail's × or Ctrl+Delete

### Context

§3.8 asks for one unambiguous delete and no silent deletion, and Stage 2 had to say what
happens to a deleted document and where the control sits, the first thing in Recon that
removes work.

### Options

1. Gone at once, with a confirmation dialog.
2. The system's recycle bin, which the user empties.
3. Recon's own trash beside the documents, swept after a fixed number of days.
4. The control on the thumbnail only, on a key only, or both.

### Decision

Option 3 with a thirty-day sweep and both controls, by Rotem on 2026-09-14. The key is
Ctrl+Delete, chosen by the assistant so plain Delete stays the selected note's; provisional.
The trash is Recon's rather than the recycle bin because the bin's emptying is the
system's and the user's to time, and thirty days is a promise Recon can keep itself. No
dialog: the trash is the safety net, and a dialog on every delete is what §3.8 rules out.

### Consequences

A delete is one click or one key and reversible for thirty days by the folder in the
trash, in Recon once S2.7 lands. The sweep runs at startup only, so a machine never
restarted keeps its trash longer, which errs on the safe side. Cost: the trash takes disk
until the sweep. Revisit the key if Ctrl+Delete collides with a habit, and the days if
thirty proves too many or too few.

---

## 2026-09-14 · The window under the pointer is the selection until a drag begins, listed once with the overlay, told from a drag by the system's threshold

### Context

Rotem asked for the selection to follow the window under the pointer during a capture,
the way a browser or an Explorer window is picked whole. The overlay until now knew only
a drag, and a click with no drag cancelled. Three things had to be chosen: what a click
means, where the window bounds come from, and when a press stops being a click.

### Options

1. Hover lights the window under the pointer; a click captures it; a drag draws a free
   rectangle as before.
2. A mode key to switch between window picking and free selection.
3. Window picking only, with the drag removed.

For the bounds: the window rectangle as Win32 reports it, which on Windows 10 and 11
includes an invisible resize border around every framed window; or the frame the desktop
compositor draws, which is what the eye sees. For the window list: read at every pointer
move, or once when the overlay comes up.

### Decision

Option 1, mine, on Rotem's ask. The bounds are the compositor's frame, so a picked window
does not carry a strip of its neighbour; the list is taken once, when the overlay comes up,
because the picture under the overlay is frozen at that moment and a window that moves
afterwards is not in that picture anyway. A press becomes a drag when the pointer leaves
the system's own drag threshold, so a click here means what a click means everywhere on the
machine and no number of Recon's own is invented. Cloaked windows, click-through windows,
minimised ones and Recon's own are left out of the list: none of them is a thing the user
could click on the real desktop. A window's bounds are cut to the display the pointer is
on, which is §3.2's rule for a selection.

### Consequences

A click with no drag now captures rather than cancels; the bare desktop is a window too,
so a click there captures the display. Cost: one listing of the top-level windows on the
hotkey path, a few milliseconds, not yet measured against S0.7's interval. Revisit if a
class of window is picked that should not be, or if child controls inside a window are ever
wanted, which this list does not see.

Revisited the same day: the parts are wanted, and the entry below says how.

---

## 2026-09-14 · The selection is the smallest part of the window under the pointer, the way Snagit picks a page

### Context

Rotem showed Snagit lighting a browser's page area alone, tabs and address bar left out,
and asked for that. The window pick decided that morning lit whole windows only.

### Options

1. The smallest visible child window under the pointer wins; a window with no child under
   the pointer is lit whole. Snagit's own behaviour, and what a probe of the running
   Chrome makes possible: its page area is a child window whose rectangle matched Snagit's
   marquee to the pixel.
2. A key held to switch between the whole window and its part.
3. The accessibility tree, which would also reach a browser that draws its page without
   child windows.

### Decision

Option 1, mine, on Rotem's ask and on his daily use of Snagit. The whole window is one
move away, to a spot with no part under it, a browser's tab strip for instance, so no key
is needed. The parts of a window are listed the first time the pointer rests on it, not
when the overlay comes up, because listing every child of every window would sit on the
hotkey path for windows the pointer never visits. Parts are not filtered on being
click-through, unlike top-level windows: a browser's page area is click-through by design
and is exactly the part wanted.

### Consequences

A browser's page, a folder window's file list and a chat's message pane are each one
click. Cost: a window whose page has no child window, Firefox is the known case, lights
whole; the accessibility route stays open for it. Revisit if a part that is not what the
eye sees keeps winning, or if the key of option 2 turns out to be missed.

Rotem, the same evening: Firefox needs no support. The whole browser lit there is the
final behaviour, and the accessibility route is not planned.

---

## 2026-09-14 · The frame's dashes are light on dark, not light on nothing, drawn by hand so they can walk

### Context

Rotem asked for the white frame around the lit area to be dashed and to move, very
slowly. Two choices hid in that: what sits between the dashes, and how a moving dash is
drawn on this surface, which is plain Win32 painting with no animation of its own.

### Options

1. Light dashes with dark gaps, the classic marching frame, drawn as one-pixel runs by
   hand, with a timer stepping a phase and repainting only the frame's strips.
2. Light dashes with nothing between them, the picture showing through.
3. A dashed pen from the system, which draws dashes but has no phase, so it cannot walk.

### Decision

Option 1, mine, on Rotem's ask. A gap that shows the picture disappears on a light
picture exactly where a white dash disappears on a dark one; light on dark reads on any
background. The runs are laid along one path around the frame so a dash turns a corner
rather than restarting at each edge. Six pixels a dash and a gap, one pixel every 120 ms,
are starting values for Rotem's eye.

### Consequences

A timer ticks on each display's overlay for the length of a selection, doing nothing
unless that display has something lit, and then repainting four one-pixel strips. Cost:
the three values above are guesses until Rotem has seen them; the reply names them.
Revisit the speed and the dash length by eye, and the colours if the frame ever hides on
a mid-grey picture.

The same evening, after Rotem saw the pixel steps at 8 a second: the walk is read off the
clock at about sixty frames a second, and the one pixel at each dash edge is blended by
the fraction of a pixel walked, so the dashes glide. Two extra brushes per frame is the
whole cost. The tuned values stand at 2 pixels thick, #00B9F7 on near black, 12 on and 8
off, 12 pixels a second.

---

## 2026-09-14 · No tool is in hand when a picture opens, and a chosen one stays until the next picture

### Context

Since S3.1 a tool was always in hand, the callout by default, so a capture opened with a
crosshair over the whole window and a click on the picture started a note (§3.3). Rotem
asked for the opposite: the ordinary pointer everywhere and a click that does nothing. Two
things had to be read into that: when the default comes back, and what happens once a
tool is chosen.

### Options

1. No tool at launch only; a chosen tool stays in hand for every later picture.
2. No tool whenever a picture is shown: a capture, an opened file, a document from the
   timeline, history or the trash, a document resumed by Annotate.
3. No tool after every use: the tool drops back once its note or shape is made.

### Decision

Option 2. The default is Rotem's call; when it comes back is mine. The editor page lives
for the whole session, hidden between captures, so option 1 would bring the crosshair back
from the second capture on, which is what Rotem asked to cancel. Option 3 changes what a
chosen tool does, which was not asked. A chosen tool works as before, crosshair included,
until another picture is shown. Viewing shows the ordinary pointer as well.

### Consequences

A stray click on a capture creates nothing, the promise viewing already made for files.
Cost: a key or a button before the first note of every capture. Inside one picture, only
leaving annotation and coming back puts a tool down; whether Escape or a second click on
the lit button should do it is Rotem's to say. Revisit if daily use picks the same tool on
nearly every capture, which would argue for remembering the last one.

---

## 2026-09-14 · The wheel zooms around the pointer, with Ctrl or without, and a sideways wheel still pans

### Context

S1.3 made the wheel pan and Ctrl with the wheel zoom around the pointer. Rotem asked for
the wheel alone to zoom in and out, centred on the pointer.

### Options

1. The wheel zooms, Ctrl or not, and a sideways wheel does nothing.
2. The wheel zooms, Ctrl or not, and a sideways wheel, with no up or down in it, still pans.
3. The wheel zooms, and Shift with the wheel pans.

### Decision

Option 2. The wheel is Rotem's call; the sideways wheel is mine, since he did not mention
it and it keeps what it did. The step is the one Ctrl with the wheel already had, 25% a
notch, and the point under the pointer stays put. Option 3 adds a gesture nobody asked for.

### Consequences

The wheel no longer pans up and down. In viewing a drag still pans; in annotation the arrow
keys are what is left to pan with, since a drag on the picture belongs to the tool in hand
and does nothing with none. A touchpad's two-finger scroll up or down zooms as well, because
the page cannot tell it from a wheel. Revisit if panning a zoomed capture in annotation
proves slow; a drag with no tool in hand could pan, as it does in viewing.

The same evening, at Rotem's word: a drag with no tool in hand pans in annotation too, and
Space held pans with any tool, so the arrow keys are no longer the only pan there. The
entry on the drag and Space says how.

---

## 2026-09-14 · The window's top bar is Recon's own, not Windows' frame recoloured

### Context

Rotem said the editor had Windows' generic top bar, the plain white caption every
application gets. Two ways to make it Recon's: keep the frame and colour it, or drop the
frame and draw the bar in the page like the rest of the editor.

### Options

1. Keep Windows' frame, coloured dark through the desktop window manager: the buttons,
   the snap-layout flyout on the maximize button and the edge resizing all stay the
   system's; the bar holds nothing of Recon's.
2. No frame; the page draws a 32-pixel bar with the title, the tool buttons, and minimize,
   maximize and close on the right at the size Windows draws them. Dragging and the
   double-click are the runtime's, from one attribute; the three buttons call the runtime's
   window API, and close reaches the host's close handler like the frame's X did.

### Decision

Option 2, by Rotem on 2026-09-14, with the three window buttons named as the thing not to
forget. The tool buttons moved into the bar, which is the room option 2 promised.

### Consequences

The bar is styled like the rest of the editor and can hold what the editor needs. Cost: the
page gains four window permissions (drag, minimize, toggle maximize, close), and the
snap-layout flyout Windows 11 shows on hover over the maximize button is gone, since only
a frame of the system's own can offer it; Win+Z and dragging to an edge still snap. Edge
resizing of an undecorated window is the runtime's documented behaviour and is Rotem's
hand to confirm. Revisit if the flyout is missed, or if a caption-height change on some
Windows makes 32 look wrong.

---

## 2026-09-14 · With no tool in hand a drag pans the picture, and Space held pans it whatever tool is in hand

### Context

Once the wheel zoomed instead of panning, a capture in annotation could be panned only with
the arrow keys. Rotem said yes to a drag that pans when no tool is in hand, as viewing
already does, and asked for Space to give the ordinary pointer and the same drag while a
tool is in hand.

### Options

1. Space toggles the pan on and off with each press.
2. Space pans while it is held, and letting go gives the tool back.
3. Space held pans only from the empty picture, leaving notes and shapes to their own drags.

### Decision

Option 2, my reading of Rotem's ask, and his to change. While Space is held the notes take
no pointer, as in viewing, so a drag pans whatever it starts on; option 3 would make the
pan fail on a crowded picture. With no tool in hand a drag from the empty picture pans,
committing a note being typed and clearing a selection on the way, while a drag that starts
on a note or a shape still moves it. Space is never taken while a note is typed, where it
is a space, and the window losing the keyboard lets go of it, so a Space released in
another window cannot leave the editor panning.

### Consequences

A zoomed capture pans by hand in both modes and with any tool. Cost: one more key in the
contract, and a hold that a user expecting a toggle will not find at first. Revisit if a
toggle is wanted, or if Space is wanted for something else.

## 2026-09-14 · The timeline is a window onto the list, with no View More, and its thumbnail file is 320 wide

### Context

Rotem asked how many thumbnails the strip should show at once, when it gets heavy, whether
a View More button is wanted, and for a drag on the strip's top edge that grows the
thumbnails to 320 wide. He expects thousands of captures a month. The strip as built by
S2.1 listed every document, fetched every thumbnail at startup and kept every one, so
memory grew with the library, which §3.8 forbids.

### Options

1. A View More button, or a fold by date, that keeps the tail of the list off the page.
2. A window onto the whole list: cells placed by arithmetic, only the ones near the screen
   made, their pictures dropped when they scroll away.
3. Both: the window for load, the fold for the eye.

### Decision

Option 2, proposed by the assistant and taken by Rotem on 2026-09-14. A View More pages a
list read top to bottom; the strip is scrolled and the keys walk the same list as history,
so a hidden tail would be one the keys reach and the eye cannot. The load is solved out of
sight, and a fold by date stays available as a product choice if old work is wanted out of
the way on purpose. With it: the thumbnail file is made at 320 by 200 rather than 160 by
100, since a grown strip would otherwise show a blurred picture, and a smaller one found on
disk is remade once; the file is served as kept and scaled by the page, not resampled to
steps, because a screenful of 320 by 200 pictures is a few megabytes and a fetch burst on
each step crossed was not worth it. The list of records is still read whole at startup,
measured at 1.9 to 2.2 seconds for thirty thousand documents on a warm disk; a lazy read
by month waits on Rotem's word with that number.

### Consequences

The page holds a screenful of pictures whatever the library holds, and a startup asks for
a screenful. The thumbnail file is about four times its old size, a few percent of the
document's own image. Cost: a cell that scrolls two screens away and back is fetched
again, from a small file. Revisit the startup read when a year's library is real and its
two seconds are felt, and revisit the fold by date if Rotem wants old work out of sight.

---

## 2026-09-15 · Start with Windows is one value under the user's Run key, and a logon start shows no window

### Context

Rotem asked for a way to have Recon start with Windows. Two choices sit inside that: how
Windows is told, and what Recon shows when Windows starts it, given that a start by hand
opens the window (S2.2, 2026-09-14).

### Options

1. A value under the user's Run key, `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
2. A shortcut in the user's Startup folder.
3. A scheduled task at logon, or Tauri's autostart plugin, which writes the same Run value
   through a dependency of its own.
4. At a logon start: open the window as a start by hand does, or wait in the tray.

### Decision

Option 1, and the tray for option 4; mine, on Rotem's ask, his to veto. The Run value is
under the same hive as the type registration, written and removed by the same two helpers,
so it is exactly one value that can be removed exactly; it shows in Task Manager's Startup
apps, where Windows lets the user turn it off too. A shortcut file is a second artefact
to keep true when the executable moves; a scheduled task needs the task service and a
plugin adds a dependency for one registry value. At logon the start is Windows' act, not the
user's, and a window at every boot is the kind of thing that gets the option turned off;
the tray, with the hotkey armed, is the point of starting early. The value passes
`--startup` so the host can tell the two starts apart.

### Consequences

The tick reads the registry, so it is true after a restart and after Windows' own
removal of the value. What it cannot see: Task Manager disables a startup app by a
separate approval key and leaves the value in place, so a tick turned off there still
shows on in the tray; revisit if that confuses. The value names the executable that
wrote it, so a moved or rebuilt-elsewhere Recon needs the tick off and on again. A second
instance started with `--startup` while one runs hands over to the running one, which
shows its window, the same as any second start.

---

## 2026-09-15 · A pan drag slides the picture already painted and asks for one region at a time

### Context

Rotem found that a drag moved the picture only when the mouse was released. The page asked
the host for a region on every move, and part 5's display policy drops an answer that a
newer request has overtaken; moves come faster than a region comes back, so every answer
was dropped until the pointer stopped.

### Options

1. Stop dropping late answers during a drag.
2. Ask for a region at most once a frame.
3. Slide what is already painted with the pointer, placed by its region's own origin, and
   ask for one region at a time, the newest pan as each one lands.

### Decision

Option 3, mine, on Rotem's report. Option 1 paints a region under a pan it was not asked
for, so the picture sits away from the notes by however far the pointer moved meanwhile.
Option 2 still stalls whenever a round trip takes longer than a frame, which a large capture
does. The drop stays, and within a drag it never fires, since no newer request is made
while one is on its way.

### Consequences

The picture and the notes follow the pointer at once, and the leading edge fills in as each
region lands. While the drag lasts the canvas is placed by its region's origin rather than
snapped to a physical pixel; the drag's end paints the ordinary way, so the view at rest is
the one F74 asks for. Other input that keeps coming, a fast spin of the wheel, still asks on
every step; revisit if that shows the same stall.

## 2026-09-15 · The store is read on a thread at startup, newest first, not by month

### Context

Rotem said BUILD on the read-by-month startup list proposed under S2.8, so a year of
thousands of captures a month would not cost two seconds at every boot. Building it found
that a list read by month cannot serve the one lookup that must see every document:
Annotate on a file resumes that file's one document (§3.3), and would have to read every
month to know there is none. The storage figure in the HUD turned out to walk every folder
on every timeline refresh as well, a larger cost at that size than the startup read.

### Options

1. A lazy list read by month, with Annotate's lookup reading the rest on demand.
2. The whole list read at startup, the newest fifty records first so the latest document
   reopens at once, and the rest on a thread, newest first; the page told when it is whole.
3. An index file beside the folders, maintained on every write.

### Decision

Option 2, by the assistant, delivering what was asked for, a startup that costs the same
at thirty thousand documents as at fifty, without a list that can be partial in every path
that walks it. Only Annotate's resume waits for the thread; the timeline and the history
keys show what has arrived and refresh when the rest lands. With it, the storage figure
comes from a ledger in the store, one entry per folder, filled as folders are read and
corrected by whatever writes, moves or removes one. Option 3 was not taken because an index
can disagree with the folders, and the folders are the index (S1.8). This supersedes the
startup clause of "The timeline is a window onto the list"; the rest of that entry stands.

### Consequences

The window shows at once at any library size, and the list is whole a second or two later
on a warm disk. Cost: for those seconds the history keys stop at the loaded end, and "the
latest reopens" is the last-modified of the fifty newest by creation, so an old document
annotated last with more than fifty newer ones is not the one reopened; Rotem's to veto.
Revisit if the thread's seconds are ever felt, or if a lookup other than Annotate's turns
out to need the whole list.

---

## 2026-09-14 · A bubble is placed from a fixed list of candidates, and the margin is what the notes need, recomputed at rest

### Context

§3.5 asks for a small deterministic set of candidate positions near the anchor, avoiding
the anchor and existing bubbles where possible, and for the canvas to grow with a neutral
margin when a bubble cannot fit, never shrinking the picture. It does not say what wins when
no candidate is both inside and clear, when the margin is recomputed, or whether it ever
shrinks. Each of those changes what a user sees under their hands.

### Options

1. One fixed offset, as the first version had, and a margin set by hand.
2. Candidates in a fixed order; a clear candidate in the margin beats an overlapping one
   inside; the margin is recomputed whenever the notes come to rest, and shrinks back.
3. The same, but the margin only ever grows.
4. Content-aware placement that looks at the pixels.

### Decision

Option 2, by the assistant at S1.6. The order is below right, below left, above right,
above left, right, left, below, above, with gaps proportional to the text size, so the
first candidate is exactly the first version's one place and the S0.6 references stand.
Recomputing only at rest, never during a drag or a keystroke's layout, keeps the picture
from shifting under a bubble being moved; recomputing on every input keystroke is
allowed because typing only grows the bubble downward. Shrinking back means a note dragged
back onto the picture leaves no blank band in the output. Option 4 is what §3.5 rules
out as a prerequisite.

### Consequences

The same clicks on the same picture always give the same layout, which the checks assert
by running them twice. A crowded corner grows the canvas rather than stacking bubbles;
that half of the order is F81 and one line to reverse. The margin is never the user's
to set in v1; the checks set a floor under it. Revisit if daily use shows the canvas
growing when a user would rather have had the bubbles overlap, or if a margin that
appears and disappears as notes move reads as jumpy.

---

## 2026-09-13 · The clipboard is published by the host in three formats, PNG first

### Context

S0.6 delivers the clipboard operation, and part 6a makes acceptance the paste actually
working in Claude and ChatGPT. Tauri ships a clipboard plugin, and the web view has a
clipboard API of its own; either would have been less code than talking to Win32.

### Options

1. The web view's clipboard API: the page writes an image blob.
2. Tauri's clipboard plugin: one bitmap format, written from the host.
3. Win32 from the host: several formats in one transaction, chosen here.

### Decision

Option 3, by the assistant at S0.6. Part 5 keeps the web view off the clipboard, which
rules out option 1 on its own; and a web view can only put a canvas-encoded image on the
clipboard, which is the premultiplied round trip the preserved source must never take.
Option 2 publishes one bitmap; a Chromium page reads the registered `PNG` format first
and losslessly, and older Windows applications read `CF_DIB` only, so one format serves
one kind of destination. Three formats built before the clipboard is touched serve all of
them from the same composite.

### Consequences

`PNG` carries the exact composite, alpha included; `CF_DIBV5` carries it with alpha for
system readers; `CF_DIB` is flattened over white for readers that ignore alpha. Both
destinations took the paste as a PNG on 2026-09-13. The cost is one PNG encode plus two
bitmap copies per copy, 51 plus 22 ms in release for a 5120x1440 capture, and a Win32
module the product owns. Revisit if a destination turns out to need a fourth format, or if
the encode time ever shows on the copy path in S1.12.

---

## 2026-09-13 · Stage 0 verdict: the candidate stack is adopted, every component kept

### Context

The stack was recorded on 2026-09-10 as a recommended candidate, not a decision, with Stage 0
holding permission to reject it (part 8 of the plan). Eight steps ran, and S0.8 read every
part 8 row against their evidence.

### Options

1. Adopt the candidate as measured.
2. Replace one component the evidence accuses.
3. Reopen the stack against part 5's comparison table.

### Decision

Option 1, recommended by the assistant at S0.8 and adopted by Rotem's word to start Stage 1.
No part 8 row fired: the freeze is exact and 41 to 50 ms; the overlay is usable within 87 ms
of the hotkey and the editor within 134 ms of the selection; the export is pixel-identical to
the live editor mid-typing; twenty-eight real files decode; both paste destinations take the
clipboard. Nothing accuses a component.

### Consequences

The 2026-09-10 entry that called the stack a candidate is superseded by this one; the
architecture entries it pointed at stand. Three calls were open when this was written, none of
them a stack question: the 170 MB tray floor (F59), the wide-gamut main display against
the sRGB decision (F60, decided the same day: sRGB stays), and the hotkey against an
elevated application, which only a key press could measure (F62, measured the same day:
it fires). Replacing Tauri later would mean re-implementing the tray, the
global shortcut, the file activation and the updater, as part 8 says; that is the cost
this entry accepts. Revisit if Stage 1 use finds a cost the measurements did not.

---

## 2026-09-13 · A capture stays sRGB on a wide-gamut display; the trigger moves to a managed desktop

### Context

The sRGB decision of 2026-09-10 named one trigger for revisiting it: the record of what this
machine's displays are. S0.8 made that record, and the main display is wide gamut, 132% of
sRGB's area by its own EDID primaries. Rotem was asked whether a capture should stay sRGB or
be tagged with its display's profile, and delegated the call.

### Options

1. Keep treating a capture as sRGB, untagged, as every other screenshot tool does.
2. Tag each capture with the profile of the display it was taken on.
3. Convert each capture from the display's profile to sRGB at freeze.

### Decision

Option 1, by the assistant at Rotem's delegation. On a Windows desktop that is not colour
managed, an application draws sRGB numbers and a wide-gamut panel shows them more saturated
than meant; the freeze copies those numbers. Treating them as sRGB keeps the application's
intent, which is what a designer annotating a UI is judging, and what the people who receive
the paste see on their own screens. Option 2 would make the paste reproduce the panel's
exaggeration everywhere else. Option 3 would change the very numbers the application drew,
which is the rule 11 discipline broken at the freeze.

### Consequences

Nothing changes in the pipeline. The revisit trigger changes: a desktop that Windows colour
manages, with automatic colour management or HDR on, stops handing plain sRGB numbers to
GDI, and `host/src/platform.rs` reads that state per display. When that state is seen on
the machine, or a client's colours are questioned, this entry is the one to supersede.

---

## 2026-09-14 · The web view's security posture: a strict policy, and the region scheme answers the page's origin only

### Context

Stage 0 ran with no content security policy and with the region scheme, which serves the
screen's pixels, answering any origin (review T12). Fine while the only page is Recon's own
and nothing remote loads; not the setting an open-source release ships with. S1.1 is where
the product path first builds the window, so the plan put the decision here.

### Options

1. Leave both open and rely on the page never loading anything remote.
2. A policy that names what the page uses and nothing else, and a region scheme that
   answers the page's own origin only.
3. A policy plus a nonce per load and a token on every region request.

### Decision

Option 2, by the assistant at S1.1. The policy allows the page's own origin for scripts
and styles, inline styles (the export writes computed styles inline), images from data and
blob URLs (the export layer travels as a data URL), and connections to the region scheme
and Tauri's IPC origin; objects, frames, form posts and other bases are refused. The region
scheme's CORS header names the page's origin. Option 3 buys nothing while the page is the
only code in the web view and costs a token on the hot path.

### Consequences

Every editor check passes under the policy, on a 100% and a 225% display. The S0.3 bench's
local socket route is refused by it (F76); that step is closed and the bench runs with the
policy off if it is ever needed. Anything the page loads in future, a web font or a remote
resource, must be added to the policy deliberately, which is the point. Revisit if a second
page or remote content ever enters the web view.

---

## 2026-09-14 · Previous captures are kept in memory, encoded and capped, until the store exists

_Superseded on 2026-09-14 by the store entry below: the cap and the in-memory list are gone._

### Context

§3.3 says a new capture never overwrites the previous one, and the store that keeps
documents on disk is S1.8. Stage 0 simply dropped the previous capture. S1.1 had to keep it
somewhere, and thirty raw captures a day would be a gigabyte of memory, which §3.8 forbids.

### Options

1. Keep dropping the previous capture until S1.8.
2. Keep every previous capture raw in memory.
3. Keep previous captures PNG-encoded, on a thread off the capture path, capped in number.
4. Bring S1.8's disk store forward.

### Decision

Option 3, by the assistant at S1.1, as a stopgap this entry names as one. A full-screen
capture encodes to about 3.5 MB in 50 ms in release, on its own thread; fifty of them is
under 200 MB, and the fifty-first drops the oldest with a log line. The page keeps each
document's notes by the host's document number. Option 4 would have pulled the schema and
the save discipline of S1.8 into a step about the lifecycle.

### Consequences

Nothing captured in a session is overwritten by the next capture, and S1.9's navigation has
something to navigate. What is lost: a capture past the cap, and everything at quit, until
S1.8. That entry supersedes this one when the store lands; the cap and the in-memory list go
with it. An opened file is never retained here, because an external file is never taken.

---

## 2026-09-10 · Why the required format set is affordable, superseding one paragraph

### Context

The entry above that names the required format set justified it with "all seven decode in the
web view, so requiring them costs little". The decode route then changed to one native path,
which makes that reason false while leaving the set itself right.

### Options

1. Leave the reason standing, since the membership did not change.
2. Supersede the reason explicitly, so nobody later defends the set with an argument that no
   longer holds.

### Decision

Option 2. The membership of the required set is unchanged: PNG, JPG, GIF, WebP, BMP, AVIF and
SVG required, HEIC and HEIF required to attempt, TIFF deferrable.

### Consequences

The set is affordable because `image` covers five of the seven and `resvg` and libavif cover
the other two, all inside the host's own toolchain, not because a browser was going to do it
for free. The price is four decode dependencies and their security watch, which part 11 of
the plan now records as a standing cost rather than an absence. Nothing about the membership
moves, and dropping a required format is still a scope decision that comes back to Rotem.

---

## 2026-09-10 · The stack is a recommended candidate, not a settled decision

Supersedes the stack entry above, on its status and on part of its argument. The
recommendation itself is unchanged.

### Context

The earlier entry recorded the stack as chosen. Its argument contained three claims that
were not established: that the alternatives would need a bidirectional editing model written
from scratch, that a native UI leaves this project on manual verification forever, and that
the SVG renderer follows from the host language. Qt's own documentation shows an editable
text item inside its graphics scene. WPF and Qt both expose automation interfaces for their
standard controls. `resvg` ships a C interface, so any host can use it. And the third
argument, this project's browser-driven QA gate, is a tooling habit to price and adapt, not
a product requirement.

### Options

1. Keep it recorded as decided, and let Stage 0 confirm it.
2. Record it as a recommended candidate pending validation, correct the comparison, and give
   Stage 0 explicit permission to reject it.

### Decision

Option 2, on Rotem's direction.

### Consequences

The recommendation does not move, and the reasons that survive are real: the decode surface
belongs to the host, the engine supplies the editing model rather than the plan having to,
and the existing verification tooling runs on a document tree. What changes is their weight,
and the plan's honesty about them. Part 5 now names what is not established and carries a
comparison of concrete implementations, documentation first, prototyping only the
consequential uncertainties in the strongest alternative. Part 8 gains a row that reopens the
editor architecture or the stack on combined implementation and maintenance cost, whether or
not any single gate failed, and notes that replacing Tauri means re-implementing the tray,
the global shortcut, the Explorer argument forwarding, the association bundle and the
updater.

One more correction rides along: the cost of one decode route against two was recorded as an
answered fact and is not one. One route stays, because exact equality requires it, and that
reason needs no cost claim.

Revisit at the S0.8 report, which is now allowed to recommend against this stack.

---

## 2026-09-11 · A note's text size is the user's, with no minimum on-screen size

### Context

Looking at the editor for the first time found a note that cannot be read at a
fit-to-window view of a wide capture (F46). Annotations are laid out in image pixels and
one transform scales them, which is exactly what keeps zoom from re-wrapping a line, and
the same property shrinks a note along with the image. The editor had one hard-coded size
of 15 pixels and no way to change it.

### Options

1. Leave it: one fixed size, scaling with the image.
2. Give a note a minimum on-screen size, so it stops shrinking past a floor.
3. Give the size to the user: a default of 20 image pixels, adjustable per note.

### Decision

Option 3, Rotem's call on 2026-09-11. The default is 20 image pixels and the size steps
along a fixed ladder with `Ctrl +` and `Ctrl -`, on the note being edited or the selected
one. The size last used becomes the next note's default.

### Consequences

The architecture keeps the property it depends on: layout is computed in image pixels
before the transform exists, so zoom still cannot re-wrap a line, and the export is that
same layer at that same size. Option 2 was the one to reject for a reason beyond taste:
an on-screen floor applies at a display zoom, the export has one scale, so the two would
disagree about what a note looks like, and a note would cover more of the picture at one
zoom than at another.

The cost is state. A note's size has to survive an internal save, a reopen and an export,
so the S1.8 schema carries it per note, and the export takes the size from the note rather
than from a stylesheet. Everything about the bubble that used to be a fixed pixel value,
its padding, its number badge and its corner radius, is now a proportion of the text size;
at 20 those proportions are the values the first version hard-coded, so nothing moved at
the default.

What this does not solve: at a fit view of a 5120-pixel-wide capture, 20 image pixels is
five pixels on screen, so the default alone does not make a note readable there. The
answer today is the size control and the zoom. Revisit if real use in S1.12 shows the size
being raised on nearly every note, which would argue for a default derived from the
image's own dimensions rather than an absolute one.

---

## 2026-09-13 · The display proxy is served from a pyramid of halves, by one worker

### Context

Part 5 leaves the display representation to measurement, with one policy: the visible
region always carries the detail its zoom implies, and a stale answer is dropped. S0.4
served every request by resampling the full image, and a fit view of a 4K image cost 1.1 s
(F43). The review also found that every request spawned its own thread, so a held key did
the work ten times over (T8).

### Options

1. Keep resampling the full image per request, and only fix the build profile.
2. Tiles: cut the image into fixed tiles per zoom level and serve the visible ones.
3. A pyramid of halves, built on demand, with one region worker that serves only the
   newest request from the nearest level at or above the requested scale.

### Decision

Option 3. Chosen here, as the smallest change that meets the policy, and open to revisiting
at S0.7. The profile fix rode along because it was the real cause of the second: a generic
resample is compiled in the calling crate, so the per-pixel work moved to `host/pixels`,
a crate optimised in every profile.

### Consequences

A fit view is 47 ms and a level is built once per image, 67 to 82 ms for level 1 of a 4K
image, on the worker rather than on the capture path. Nothing is ever enlarged: the level
chosen is always at or above the requested scale, and the 1:1 path is a plain crop, so the
checkerboard check still holds. One worker means one resample in flight and no pile-up;
a replaced request is answered as superseded and the page already drops it by ticket.
Cost: memory for the levels, a third of the image again at most, held for the life of the
image; and a first fit view that pays for level 1. Tiles would cap memory per view and
allow partial repaints, which is what would make them worth it: revisit if S0.7's memory
slope or a very large image (S0.5's stall test) argues for them.

---

## 2026-09-13 · AVIF decodes through the Windows imaging stack, not a bundled libavif

### Context

The plan named libavif with a dav1d backend for AVIF, so that a required format would not
depend on a codec installed on the machine (part 6c). S0.5 could not build that chain: it
needs a C toolchain (cmake, nasm, meson) this machine does not have, and the three pure-Rust
AV1 decoders on crates.io do not compile on Rust 1.98. AVIF was wired through the Windows
imaging stack instead, which needs the AV1 Video Extension, and on real files it decoded
every still, 4K, 10-bit and alpha included, but returned one frame of an animated AVIF
(F51, F53). Rotem was asked on 2026-09-13 and delegated the call.

### Options

1. Accept the Windows imaging stack for AVIF: no build dependency, an installed codec at
   run time, stills complete, animation as a first frame, the named-codec message when the
   codec is missing.
2. Install the C toolchain and build libavif with dav1d: the format decodes with nothing
   installed, animation included, and every contributor of the open-source release needs the
   same toolchain to build the host.
3. Wait for a pure-Rust AV1 decoder that compiles here, and ship without AVIF until then.

### Decision

Option 1, by the assistant at Rotem's delegation. HEIC already takes exactly this route with
the same degraded state, and part 6c already counts the named-codec message as a pass for
it; AVIF joins that clause rather than opening a new one. The AV1 Video Extension ships with
current Windows 11, and this machine had it without anyone installing it. An animated AVIF
has not been seen in the daily use the product is for: screenshots, client material and
phone photos. Option 2 buys that rare case at the price of a C toolchain on every machine
that builds Recon, forever. Option 3 drops a required format for an unknown wait.

### Consequences

AVIF stays required; its degraded state is the message that names the codec and the store,
and an animated AVIF shows its first frame, said in §3.7 and part 6c. The build stays pure
Rust, with three decode dependencies instead of four. The provider sits behind the one image
source interface, so moving AVIF to another decoder later touches one file and no caller.
Revisit when a pure-Rust AV1 decoder compiles on the project's toolchain, or when daily use
(S1.12) meets an AVIF this route cannot open; either one reopens F51 and F53 together.

---

## 2026-09-10 · The minimum format set for the daily-use release

### Context

Stage 0 is allowed to come back with a shorter format list than the target. As written, that
let one experiment quietly drop any format, including one the daily viewer cannot do
without, and call it evidence.

### Options

1. Leave the list open and judge each gap when it appears.
2. Name the formats the release requires, so a gap in one of them is a blocked stage rather
   than a shorter list.

### Decision

Option 2, on Rotem's direction. The set: PNG, JPG, GIF, WebP, BMP, AVIF and SVG are
required; HEIC and HEIF are required to attempt and allowed to degrade with a named missing
codec; TIFF, with its pages, is the one row a Stage 0 result may defer.

### Consequences

S0.4 can report that a format is expensive or unavailable, and it cannot decide to ship
without a required one; that comes back to Rotem as a scope decision and lands here. The
seven required formats were chosen because the web view decodes all of them, so requiring
them costs little beyond the decoded-image contract. TIFF is deferrable not because it is the only
host-provider format, since HEIC is one too, but because it is the only one with no
degraded pass: a missing HEIC codec has a defined message, and TIFF has nothing partial to
ship. Cost: if the web view turns out to decode less than
expected on this machine, the blocked-stage path is more expensive than a shorter list would
have been, which is the point.
Revisit when S0.4 reports, or when real use shows a format nobody opens.

---

## 2026-09-10 · The stack: a Rust host owning the pixels, a web view laying out the text

### Context

The plan named Tauri, React and Rust and justified them with the owner having used that
stack on another project. That is not a reason, and rule 21 of CLAUDE.md forbids treating
another project as evidence about this one. What the choice has to answer is fit for this
product and years of maintenance by one person.

### Options

Five were evaluated against the plan's twelve requirements, each one attacked afterwards by
a second reviewer:

1. A Rust host with windows-rs plus a WebView2 editor, packaged with Tauri v2.
2. C# on .NET with WinUI 3. WPF was struck: no text-layout surface of the kind needed, no
   SVG.
3. C++ with Direct2D and DirectWrite.
4. Qt 6, standing for the cross-platform toolkits. Avalonia and Flutter were excluded on
   format coverage and on per-display window support.
5. Electron with native addons.

### Decision

Option 1. Chosen here, on the argument in part 5 of the plan, and open to Rotem's veto.

### Consequences

Three requirements decided it. Decoding nine formats with orientation and color applied once
is the second-largest surface in the product and it is a host problem: Rust answers it in one
toolchain with most of the parse path memory-safe, while every alternative writes interop for
four native libraries, and two of them render SVG wrongly and silently, which matters because
annotating diagrams is a core case. Mixed Hebrew and English needs an editing model, not just
a layout engine, and only a browser gives the caret, the selection geometry and the direction
handling without hand-writing them. And this project's own QA doctrine, the browser-driven
gate in Workflow.md step 9 and the accessibility checks in QA.md section 6, only functions on
a document tree; on a canvas toolkit every visible change would fall to a manual checklist
forever.

Costs, all real: a web view memory floor before the image is even loaded; a runtime that
updates fortnightly, so reference images need re-baselining and re-baselining is where
tolerances get quietly widened; the packaging layer's own taxes, including file associations
that need hand-written installer hooks rather than a config key; and four decode dependencies
to watch for security fixes.

Tauri is the least load-bearing part: replacing it later with a direct web view host is a
packaging decision, not a stack decision. The alternative, and the exact trigger that
switches to it, is one row in part 8 of the plan: move the composer in-process to Direct2D
and DirectWrite inside the same Rust host, keeping every other component. Revisit at the S0.6
result, or if the boundary measurement in S0.3 accuses the crossing.

---

## 2026-09-10 · One native decode route, and the original never enters the web view

### Context

The plan's first answer was to let the web view decode the seven formats it can and give the
host only TIFF and HEIC. That cannot coexist with the rest of the plan: the store is native,
the document keeps the decoded frame, and an export has to carry the original pixels with
exact equality rather than a tolerance.

### Options

1. Two providers: the web view decodes what it can, the host decodes the rest.
2. One native route for all nine formats, with the web view decoding nothing.

### Decision

Option 2, which flips the plan's earlier recommendation.

### Consequences

A canvas is premultiplied. A straight-alpha pixel at low alpha does not survive the round
trip, so a preserved image created inside the renderer cannot be byte-identical for any image
with transparency. An opaque capture round-trips perfectly, which is exactly why the check
written against a capture could not have caught it; a semi-transparent case is now part of
S0.6. Beyond correctness: orientation-once and sRGB-once get exactly one place they can be
wrong, S0.5's matrix narrows to one route, and exact equality becomes structural, because the
host copies the untouched source and blends the annotation layer over it.

The rule this pins, from day one and before any editor code exists: the decoded original
never enters the web view at full resolution and never round-trips a canvas. The web view
gets a display-resolution proxy; the export emits only the annotation layer; the host
composites. Retrofitting that would rewrite the composer's relationship to the image.
Cost: four decode dependencies in the host and their security watch, forever, which is the
cheapest available version of that cost rather than its absence.
Revisit only if the boundary measurement in S0.3 shows the proxy path cannot serve accurate
annotation.

---

## 2026-09-10 · The annotation text layer is DOM, and the export is that same DOM

### Context

The requirement that the editor and the exported image agree exactly on wrapping, alignment
and geometry, in mixed Hebrew and English, is the plan's hardest. Two render paths for the
same text is how that requirement fails, and the usual shortcut, a text input floating over a
canvas that draws the text separately, is exactly the failure.

### Options

1. Draw the text into the canvas and implement the caret, selection and direction handling.
2. Keep the text as DOM for editing, and serialize that same DOM for the export.

### Decision

Option 2. Bubbles are absolutely positioned in image-space pixels, base direction comes from
`unicode-bidi: plaintext` with a per-bubble override, display zoom is a CSS transform on the
container, and the export serializes the subtree into an SVG `foreignObject` at the original
dimensions.

### Consequences

Layout is computed before the zoom transform exists, so zoom cannot re-wrap text: the worst
version of the failure is removed by construction rather than by discipline. The editing
model, caret placement, selection rectangles, movement across a direction boundary and the
platform's editing keys, comes from the engine instead of being written by hand, which is the
largest single work item in every alternative.

Three things become mandatory, and each is a silent failure if skipped: fonts inlined as
base64 in the serialization, because an SVG loaded as an image fetches nothing external and
substitutes silently; every bubble style inlined rather than inherited; and caret and
selection decorations that cannot affect layout. The bubble style vocabulary stays small,
because rasterizing embedded HTML has a long tail. This path deliberately avoids the newer
canvas text-metrics APIs, which are not settled across engines.
Revisit at the trigger in part 8, or if the export route stops being origin-clean and no
same-engine replacement works.

---


## 2026-09-10 · Callout numbers never change, gaps included

### Context

Callouts are numbered by creation order, and deleting one leaves a gap, so a feedback
list can read 1, 2, 4, 7. The plan review proposed renumbering at export or at send so
the client would see a clean sequence.

### Options

1. Renumber automatically at export or at send.
2. An explicit Renumber action, triggered by the user.
3. Keep stable numbers, gaps included, in every output.

### Decision

Option 3, chosen by Rotem.

### Consequences

A number, once shown, means the same thing in the editor, in the clipboard, in an
exported file and in a Rogers task, so a reference made in a chat message or a task
comment stays valid for good.
Cost: a list can look untidy after deletions, and that is accepted.
Future work must never derive a displayed number from a position in a list, and must
never renumber on any output path.
Option 2 stays a backlog idea if real use asks for it.
Revisit only if a client actually misreads a gap.

---

## 2026-09-10 · The capture API minimum is not the product support baseline

### Context

The per-display capture call documents Windows 10 version 1903 as its own minimum, and
the first build plan treated that one number as the versions Recon supports, the
versions it tests, and the installer strategy all at once.

### Options

1. Adopt the API minimum as the product baseline and let it settle packaging too.
2. Keep three separate answers: the API constraint, the supported and tested versions,
   and how the web view runtime reaches a user.

### Decision

Option 2, chosen by Rotem.

### Consequences

The API minimum is stated where that API is chosen and constrains that component only.
The supported and tested versions become a product decision made with Stage 0 evidence,
and runtime packaging is a distribution decision that cannot block the experiment.
Cost: three answers to track instead of one.
Future work must not quote an API requirement as a support promise.
Revisit when the capture path is chosen for good.

---

## 2026-09-10 · Image viewing is a core capability, not a later addition

### Context

The product plan deferred opening existing images, listing it among the things to
evaluate from observed use. Rotem then clarified that Recon is his primary everyday image
viewer as well as his capture and annotation tool, and has to open common formats
straight from disk.

### Options

1. Keep viewing out of v1 and revisit once the capture loop is in daily use.
2. Ship a separate viewer application beside Recon.
3. One window with two entry behaviors: a capture opens ready to annotate, a file opens
   in viewing mode behind an explicit Annotate action.

### Decision

Option 3, chosen by Rotem.

### Consequences

Format support becomes a product surface. Each format is stated per row, and one that
cannot make the first release is named as a gap with its impact instead of being covered
by a claim about common images. Two of the target formats have no browser decoder, so
decoding needs two providers behind one interface and three decisions are open in
`project-os/Plan.md` part 6b, items D to F.

External files gain the invariant in CLAUDE.md rule 11: viewing never modifies and never
imports, so a folder of originals is safe to point Recon at.

Stage 0 gains a decoding experiment, and Stage 1 grows from seven items to twelve,
including PNG Save As, because an annotated external image has to be saveable on day one.

Cost: the first daily-use release is larger than it was, and the viewer has to be good
enough to replace an existing one rather than merely present.

Revisit only if the decoding evidence in S0.4 shows the viewer is impractical on this
stack.

---

## 2026-09-10 · One document per source, resumed rather than duplicated

### Context

Open `a.png`, annotate it, open `b.png`, come back to `a.png`. The plan did not say whether
that shows the original file, the saved edit, or starts a second edit. All three were
reachable readings, and two of them lose work or hide it.

### Options

1. Reopening the file shows the saved edit, since that is the newer work.
2. Reopening shows the original, and annotating it starts a second document.
3. Reopening shows the original, with a route to the saved edit, and annotating resumes the
   one document that already exists for that path.

### Decision

Option 3, on Rotem's direction that history holds every managed document and that an
external open shows the original with a clear route to its saved edit. The
no-second-document half is the reading taken here; say so if a second edit of one file
should be possible.

### Consequences

Recon never holds two managed documents for one source path, so there is never a question
about which edit is the truth. A document stands on its own preserved decoded image and
never re-reads the source, so a file that changes or disappears on disk cannot alter or
break the saved work; the document says the source has moved on and changes nothing.
Cost: a user who wants two different annotated versions of one file has to export the
first, and v1 gives them no other route. Future work must not add a second document for
the same path without revisiting this.
Revisit if a real workload wants two edits of one original.

---

## 2026-09-10 · Save As never overwrites anything

### Context

The keyboard and output contract promised that Save As always writes a new file, and in the
same section allowed overwriting a file the user picked by name in the dialog. Those cannot
both hold, and the second one is a path to writing over an external original, which rule 11
forbids.

### Options

1. Keep the exception: the user chose that name, so honor it.
2. Keep the exception but block it when the chosen name is the source file.
3. Remove the exception. Save As writes a new file, and an existing name gets an available
   one offered instead.

### Decision

Option 3, on Rotem's direction, for the current v1 scope.

### Consequences

The product contract and the acceptance tests agree, and there is no code path that can
write over a file Recon did not create. Option 2 was rejected because a rule with one
exception needs the exception tested, and "is this the source file" is exactly the check
that gets subtly wrong. Cost: a user who genuinely wants to replace an earlier export does
it in Explorer. Future work must not reintroduce a confirm-and-overwrite dialog.
Revisit only if replacing an export becomes a real friction in daily use.

---

## 2026-09-10 · An SVG raster size is fixed when annotation begins

### Context

Annotating a vector file has to produce pixels, and the plan said "at the displayed size".
That made the annotation resolution depend on the window size and the zoom at that instant,
which contradicts the rule that display zoom never changes export resolution.

### Options

1. Rasterize at a fixed nominal size, ignoring the view.
2. Rasterize at the displayed size, recomputed whenever the view changes.
3. Rasterize once, at the displayed size in physical device pixels at the moment Annotate is
   pressed, then show and store those dimensions and never change them.

### Decision

Option 3, on Rotem's direction to define the dimensions at annotation time, expose them and
persist them.

### Consequences

What the user was looking at is what they get, and a later zoom, window resize or reopen
cannot change the export. Physical device pixels rather than CSS pixels, so a 150% display
gives the pixels that display was actually showing. This is the one place where an export
resolution comes from the view instead of the source, and it is documented as an exception
because a vector has no pixel size of its own. Cost: annotating the same SVG twice at
different window sizes gives two different resolutions, which is honest but has to be
visible, hence showing the dimensions at that moment. Future work must not recompute a
document's raster size after it was stored.
Revisit if a chosen output size is wanted instead.

---

## 2026-09-10 · sRGB is the working color space for v1

### Context

Images arrive carrying embedded profiles, and captures arrive carrying whatever the display
was. Without one working space named, color shifts silently between viewing, annotation and
export, and the same file looks different after a reopen.

### Options

1. Carry each image's own profile through the viewer, the composer, the clipboard and the
   export, converting only at the very end.
2. Convert everything to sRGB once, at decode, and work in sRGB everywhere after that.

Option 1 is the correct answer for a color-managed image editor. It also needs color
management in the canvas, in the clipboard formats and in every export path, and most
destinations Recon feeds, including a browser-based chat, will treat what they receive as
sRGB regardless.

### Decision

Option 2, sRGB, converted once at decode. Chosen here, not by Rotem, as the ordinary
implementation reading of his instruction to name an explicit working color space.

### Consequences

Color is predictable and identical in the viewer, in an annotated export and after a
restart, which is what the S0.4 cycle test checks. Cost: a wide-gamut source is flattened
to sRGB, and a capture taken on a wide-gamut display is treated as sRGB when it is not,
which can shift the very UI colors a designer is reviewing. S0.7 records what this
machine's displays are, and that record is the trigger for revisiting this.
Revisit if the test machine turns out to be wide gamut and the shift is visible.

---

## 2026-09-18 · The Open Recon shortcut minimizes only the window in front

### Context
Rotem asked that a second press of the Open Recon shortcut minimize the window: press, it
opens; press again, it minimizes. A press can also arrive while Recon's window is open
behind another application, where "again" is not what the person means.

### Options
1. Minimize whenever the window is open, wherever it sits.
2. Minimize only when Recon is the window in front; in every other state bring it forward.

### Decision
Option 2, the assistant's, Rotem's to veto. With option 1 a press meant to reach Recon from
another application would make it vanish instead of arrive, and a second press would be
needed every time. In the tray, minimized, or behind another window, the press shows it.

### Consequences
It minimizes to the taskbar, as the minimize button does, never hides to the tray: Rotem's
word was minimize. The rule is one pure function, `settings::open_press`, under a unit
test. The tray icon's click and a capture still only ever show the window.

## 2026-09-18 · A file opened by name sits in the timeline as a pointer, in a list of its own, never in the store

### Context
Rotem asked that an opened file, an SVG or any other picture, join the timeline "as if it
were a screenshot". A screenshot is there because Recon keeps its own copy, and rule 11
says an external file is never copied into Recon's storage, so the ask and the invariant
met head on.

### Options
1. A pointer: the thumbnail names the file where it lives, nothing is copied, and it leaves
   the timeline when the file is moved or deleted.
2. A kept copy like a capture's, which stays after the original is gone and lifts rule 11.
3. For either: every file stepped onto in a folder joins, or only the file opened by name.

### Decision
Option 1, and only the file opened by name: Rotem's, on 2026-09-18. "If we update it, it
saves the original" is read as what Annotate already does, the image preserved once a note
is wanted. Built as a list of its own, `opened.json` beside `tabs.json`, rather than as a
kind of record in the document store: the store's every path assumes a `source.png`, and
its trash, restore and ledger are the project's most bitten code.

### Consequences
A pointer holds a path, a size and a number, never pixels; its thumbnail is made from the
file when asked for and lives in memory only. It shares the documents' numbers, so tabs,
done marks, the keys and Ctrl+Z treat it as any thumbnail, and Annotate turns it into the
file's document under the same number. Its x takes it off the list and keeps nothing in the
trash; Ctrl+Z puts it back within the session only. The picker, "Open with" and the command
line join; previous and next in a folder never do. The storage figure does not count it.
Every timeline refresh asks whether each pointed file is still there, which a dead network
path could make slow: worth a cap or a lazy test if it ever bites.

## 2026-09-18 · Save As on an annotated PNG or JPEG writes over the file it came from

### Context
Rotem annotated a picture he had opened and pressed Save As: Recon offered a new name
beside the original, "img annotated.png", as rule 11 and S1.11 had it, and he wanted the
file he opened saved, not a second version of it. Rule 11 is his own invariant, so the ask
was put back to him as the scene it is: the clean original gone from disk.

### Options
1. Save As writes over the opened file, for the types that can be written back as
   themselves, PNG and JPEG.
2. Keep a new file every time, as built.
3. For the other types under option 1: refuse, or keep the new annotated PNG.

### Decision
Option 1, and the new annotated PNG for the other types: Rotem's, on 2026-09-18. Built as
the narrowest door: only a managed document's own source file, only when that path is the
one chosen in the dialog, which opens on it; the write goes through a temporary file, a
flush and a rename, so a failure leaves the original whole. The Windows overwrite prompt
stays off, since pressing Save on the file's own name is the answer to its question.

### Consequences
`CLAUDE.md` rule 11 carries the exception in its own text. A file only viewed, any other
existing name, and an SVG, GIF, WebP, BMP, TIFF, HEIC or AVIF keep the never-overwrite
path. The document keeps its clean preserved picture and its notes, so a second Save As
composes from the clean picture and never burns notes in twice, and the clean picture can
still be had from Recon while the document lives. A note in the margin makes the saved
file larger than the original was. The document's record of its file's size and time
follows the save, so it does not report its own save as a change on disk.

---

## 2026-09-18 · The mode follows what is done: a tool picked starts the annotation, a finished element puts the tool down, and the Annotate button and the A key are gone

### Context

A file opened in viewing, and nothing could be added to it until the Annotate button or
the A key was pressed; a tool picked there lit up and did nothing. Rotem said on
2026-09-18 that jumping between the two modes by hand is the problem and the switch has to
happen by itself: a callout made and its text finished, and the picture is back to viewing;
a click on that callout, and it is edited. He chose, of the scenes put to him, a tool
picked again for every note, and the button and the key removed rather than kept as an
override. This replaces the second half of 2026-09-14, "a chosen one stays until the next
picture".

### Options

1. Flip the page's mode to viewing after every element, and back at a click on one. Viewing
   takes the pointer off the notes, so the click would have to be hit-tested by hand, and
   entering annotation reloads the picture from the host, in the middle of a click.
2. Leave the mode to mean only "this picture has a document", and make the state Rotem calls
   viewing the one that already exists inside annotation: no tool in hand, the ordinary
   pointer, a drag pans, a click on a note edits it.

### Decision

Option 2. A finished note (`commitEditing`) and a drawn shape (the release of a draw that
made one) put the tool down; a press that draws nothing keeps it, and the crop tool, which
makes no element, stays in hand. A tool picked over a file only viewed asks the host for
the document first (`pickTool`), once however many picks arrive, and arms the tool only if
that picture is still the one shown. The tool keys work in viewing for that reason.

### Consequences

One key or button before every element, which is what Rotem chose. Any of the eight tool
keys pressed over a viewed file now makes its managed document, where only A did; the file
itself is never touched (rule 11), and nothing is made until a tool is picked. A file
annotated before still opens as the plain file, and its notes appear when a tool is
picked, since the route the A key gave is the tool's now. `setMode('view')` is left in the
page for the checks only; nothing in the product calls it. The tool in hand was never part
of undo, so Ctrl+Z is unchanged: it takes back the note or the shape, not the tool.

## 2026-09-18 · The colour picker's HEX is put on the clipboard by the host from a colour the page names, and the picker starts no annotation

### Context
Rotem asked for a colour picker in the left sidebar: a click on the picture copies the HEX
under it. The page may not touch the clipboard (part 5, and the capability file says so),
and since the same day a tool picked over a file only viewed starts its annotation.

### Options
1. The page writes the text itself through the browser's clipboard.
2. A host command that publishes any text the page sends.
3. A host command that takes three numbers, a colour, and writes the HEX itself.

### Decision
Option 3, the assistant's, Rotem's to veto. The page reads the pixel through the magnifier's
own route, so the HEX copied is the HEX its circle shows, and sends red, green and blue;
the host formats `#RRGGBB` and publishes it as text. The picker is the one tool that starts
no annotation: it changes nothing, so a file only viewed stays viewed and no document is
made for it (rule 11 untouched). Put down after the click and the zoom circle are Rotem's
two calls.

### Consequences
The page still cannot publish anything of its choosing: seven characters of a colour is all
this adds. The pick is no act, so Ctrl+Z has nothing to take back (rule 23), as with Copy.
Over an SVG being viewed the colour comes from the fixed raster the magnifier reads, not the
sharp redraw on screen, so on an edge zoomed far in the two can differ by a shade. A second
text the host should publish would want its own narrow command, not a widening of this one.

## 2026-09-19 · A second capture shortcut sits in its own row, Capture 2, empty until picked and cleared by its ×

### Context
Rotem asked for two capture shortcuts in Settings instead of one, after pointing Print Screen
at Recon by hand in its settings file.

### Options
1. A second row under Capture, the same size as the others.
2. Two narrower fields side by side on the Capture row.

### Decision
Option 1, Rotem's, on 2026-09-19. Three more choices ride with it, the assistant's, Rotem's to
veto: the row is named Capture 2; it is empty until a shortcut is picked, as Open Recon is,
since a global shortcut never taken by default cannot collide with another application; and
only it can be cleared, while the first capture shortcut still always holds one.

### Consequences
The file keeps it as `second_hotkey`, beside `hotkey` and `open_hotkey`. No two of the three
may be the same shortcut, however spelled; a file edited by hand that names one twice leaves
the later one empty at startup. The tray's item and the empty editor's words still name the
first capture shortcut only.

## 2026-09-19 · A capture can pick Recon's own editor window like any other; only the capture overlay itself is left out, Rotem's call

### Context
Rotem asked on 2026-09-19, in a fast-mode burst of the Zoom circle session, that a capture be
able to pick Recon's own editor window. The entry of 2026-09-14 on the window under the
pointer left every window of Recon's process out of the list the capture picks from, saying
none of them is a thing the user could click on the real desktop; the editor is one.

### Options
1. Keep leaving out every window of Recon's process.
2. Leave out only the capture overlay's own windows, known by their class, `ReconOverlay`, so
   the editor is lit and picked as any other window is.

### Decision
Option 2, Rotem's, on 2026-09-19. It supersedes that one clause of the 2026-09-14 entry; the
rest of it stands. Written at `Go commit` from another session, since the burst's own session
wrote none.

### Consequences
With the editor on screen when a capture starts, it can be lit and captured, and its parts
too, as the parts of any window are. Hidden and minimised windows stay out by the same tests
as before, so Recon's hidden windows are never picked. Revisit if a window of Recon's that is
not the editor, a menu or a dialog of its own, turns out to be picked where it should not be.

## 2026-09-19 · The wheel stretches the picture already painted and asks for one region at a time; the host says once whether a picture has a see-through pixel

### Context
Rotem found the zoom on an opened picture stuck in a fast spin of the wheel. Every notch asked
the host for a region and made the one on its way stale, so nothing was painted until the wheel
rested: the stall the pan drag had on 2026-09-15, whose entry named the wheel as the next place
to look. Beside it, every paint of an opened file looked through each pixel for a see-through
one to lay over the background, in the page, whether the file had any or not.

### Options
1. Ask for a region at most once a frame.
2. Stop dropping late answers while the wheel turns.
3. Stretch what is already painted to the new zoom at once, the copy of the whole picture under
   it, the notes with it, and ask for one region at a time, the newest zoom as each lands.

For the see-through check: the page remembers a region that had none, or the host reads the
whole frame once and says so with the picture.

### Decision
Option 3, mine, on Rotem's GO for both. Option 1 still stalls when a region takes longer than a
frame; option 2 paints a region at a zoom it was not made for, at its natural size, so the
picture would jump between sizes. The stretch is smoothed, as the host's own resample is. The
host reads the frame, since a region without a see-through pixel says nothing of the next one;
a vector is never called solid, its regions being drawn from the file again at each zoom.

### Consequences
Mid-spin the picture is a stretched copy, soft when zooming in, and turns sharp when a region
lands; at rest the view is the ordinary paint, placed as F74 asks. The keys' zoom and
`setZoomAround` still paint the direct way. The first info of a picture costs one pass over its
pixels in the host, not measured here. Revisit if the soft moment reads as a fault, or if Rotem
wants a glide between notches, which was offered and left for after this.

## 2026-09-19 · The magnifier is one unit in the host: the page asks for the finished panel and paints it, Rotem's choice of two

### Context
The zoom circle with the text above it stood in three places, the capture overlay, the Ruler and the Color picker, drawn by two pieces of code: the overlay's in Rust and a copy of it in the page's JavaScript. Every value Rotem tuned had to be changed twice, and the two had already drifted in their comments. He asked for one unit, updated in one place.

### Options
1. One drawing: the host draws the whole panel for all three, and the page shows the picture.
2. One list of values handed to the page, the circle still drawn twice.

### Decision
Option 1, Rotem's, of the two put to him. `host/src/magnifier.rs` holds every number, the layout, the text and the drawing. The overlay hands it the frozen pixels around the pointer and blends the panel onto its window; the page asks `region://?panel&...` with the picture's pixel, the part that may show, its scale and what stands above the circle, and paints the bytes. The answer carries the panel's size, the gap to the pointer and where the circle is, so the page places it and the checks read it without a number of their own. The text is drawn by Windows' text drawing in both, so the bundled Google Sans is unpacked to a .ttf and given to the process alone from memory; its spacing is measured from a digit's own top and the line it stands on, because this face's line is more than twice as tall as its digits.

### Consequences
A value changes once. In the editor the panel arrives with the host's answer, so it shows a moment after the pointer enters the picture, and a change of its text lands with the next answer. The placing rule, below and right by the gap and flipped at an edge, is still written twice, in `place_panel` and in the page's `placeMag`, since the page must move the panel with every pointer move without waiting; the gap itself comes from the host. The page's own colour picker click still reads its pixel by the older `mag&` request. Revisit if the moment's wait is seen, or if the placing rule ever changes.

## 2026-09-19 · Rotem's inspector is in his own builds of Recon only, behind a build switch, never in the public release

### Context
Rotem wanted his Rocket Inspector extension in his everyday Recon, not only in the demo window of the check build (`f1e3cbf`). A browser extension runs with full reach into the editor's page, and Recon is meant for a public release.

### Options
1. The product loads whatever folder an environment variable names, in every build. Anyone who can set that variable makes every copy of Recon load their code.
2. A build switch, `own-extensions`, off by default: only a build made with it has the code at all, and it still needs `RECON_PRODUCT_EXTENSIONS` to name the folder.
3. The demo window only, as landed.

### Decision
Option 2, Rotem's GO after the costs were put to him. The variable has a name of its own, not the demo's `RECON_EXTENSIONS`, so setting it for the whole user never keeps a session's demo run open. The window gets a profile of its own, `%LOCALAPPDATA%\Recon\webview-ext`: WebView2 refuses a second process on one profile whose options differ (documented, not measured here), and the check runs use the default profile while his Recon is open.

### Consequences
The release Rotem runs is built with `--features own-extensions` (`project-os/Workflow.md` step 16); a public release is built without it. With the extension loaded, the key left of 1 belongs to the inspector, so it types nothing in a note, and in Hebrew that key is the semicolon. The height of the timeline, which the page keeps in the browser's storage, starts over once in the new profile.

## 2026-09-22 · The captured pointer is an element in the notes carrying its own picture, never pixels of the capture

### Context
Rotem asked that a capture include the mouse pointer. A screen copy never holds it, and
Recon freezes the screen at the shortcut, so the pointer's place is where it stood then,
often inside the area unasked. The capture's pixels are the thing Recon promises to keep.

### Options
1. Draw the pointer into the frozen pixels: a small build, and it can never be taken off.
2. An element on top that can be moved and deleted, as Snagit does.
3. For either: in every capture, or behind a switch in Settings.

### Decision
Option 2 with the switch, Rotem's, on 2026-09-21. The rest is the assistant's, his to veto.
The element is a shape of kind `pointer` in the document's notes, its picture a PNG inside
them, so saving, the copy, the thumbnail, the crop and undo reach it with no path of their
own, and the document format stays at schema 1. The host hands the picture over once,
through the region scheme, so a return to the capture never adds a second one. The arrival
is part of the capture: the history starts with it, so Ctrl+Z never takes it off, while a
move or a delete is a step. It comes along when any part of it is inside the selection. The
switch is on by default. Its alpha comes from drawing it on black and on white, since
Windows hands a pointer over as something to draw; a pixel that inverts what is under it,
the text pointer's, is kept as solid black.

### Consequences
The overlay does not show where the pointer will land, since the frozen picture has none.
A blur drawn over the pointer blurs the capture under it and leaves the pointer sharp, as
the blur works on the source. A pointer hanging over the capture's edge is cut at the edge
in a copy, as a ruler is. Every undo step of such a document carries the picture, a few
kilobytes. Revisit if the pointer should show during the selection, if a pointer should be
addable by hand to a capture that has none, or when the size on a scaled display and an
enlarged pointer have been seen by eye.

## 2026-09-22 · The pointer is drawn into the frozen pixels after all, before the overlay

### Context
The entry above landed the pointer as an element on top of the capture, Rotem's choice of
two. Having it in hand, he said the element is not needed: a plain capture with the ordinary
pointer in it, embedded. This supersedes that entry; its reading of the pointer from
Windows, and the Settings switch, stand.

### Options
1. Draw the pointer into the capture after the area is chosen: the frozen screen shown
   while choosing has no pointer, and the capture then has one.
2. Draw it into the frozen screen at once, before the overlay goes up: the pointer is seen
   while choosing, where it will be in the capture.

### Decision
Embedded: Rotem's, on 2026-09-22. Option 2 is the assistant's, his to veto: what is seen
while choosing is what is kept, and the magnifier shows the same pixels the capture holds.
The element's code is taken out whole, page, host and checks, rather than left unused.

### Consequences
The pointer cannot be moved or taken off a capture; the switch in Settings is the only way
to a capture without one, and it holds from the next capture. The preserved image of such a
capture is the screen with the pointer, by design, and nothing of the screen under the
pointer is kept. A capture made while the element existed keeps a `pointer` shape in its
notes, which the page no longer draws, as it draws nothing for a kind it does not know; its
pixels never held the pointer, so it now shows none. The scrolling capture another session
is building reads the screen again after the area is chosen, so it holds no pointer.
Revisit if a pointer is ever wanted off one capture after the fact.

## 2026-09-22 · A scrolling capture is the person's own scroll, joined by numbers of rows in strips that vote

### Context
Rotem asked for a capture of a whole long page. A capture here was one frozen copy of the
screen, and the plan kept scrolling capture out of v1 (§3.10). Two questions had to be
settled: who scrolls the page, and how the copies are joined so that pages as they really
are, with a bar stuck to the top, a side menu, a scrollbar, a video, come out as one picture.

### Options
1. Recon scrolls the page itself, sending the wheel until the bottom. Hands free, and it
   breaks on bars that stay, pages that load as they scroll and applications that ignore a
   sent wheel.
2. The person scrolls, and Recon joins what passes. Works in anything that scrolls, and
   the person does the scrolling.
3. For the joining: compare whole frames pixel by pixel at every possible distance. Exact,
   and far too slow thirty times a second on a large area, and one moving column ruins it.
4. For the joining: reduce every row of a frame to a number, in upright strips, let each
   strip say how far the page moved, and take what most strips say.

### Decision
Rotem picked option 2 on 2026-09-22. The assistant picked option 4 for the joining, in
`host/pixels/src/stitch.rs`, where the per-pixel work is compiled fast in every profile.
Rows that stand still while the rest moves are left out of the count; the still rows at
the bottom are kept out of the middle of the picture and end it once; a column at the edge
whose pixels neither stay nor move with the page, in two placed copies or more, is a
scrollbar and is cut off with its flat track; the lowest 12 px of a copy are never kept
from any copy but the last, since Windows blends a window's round corners with what
scrolls under them. A copy that cannot be placed changes nothing, and the last placed one
stays the one to match, so scrolling back up finds the picture again.

### Consequences
A page scrolled faster than two copies share is lost until the person scrolls back, and the
bar says so. A side menu that stays shows as each copy's lower part had it, not once. A
page whose content repeats exactly, a table of identical lines, can be joined at the wrong
distance; the distance closest to the last one wins a tie. Only downward growth is kept: a
page scrolled above where the capture began adds nothing. The picture stops at 30,000 rows
or 80 million pixels, by itself. Revisit option 1 as an addition, never a replacement, if
Rotem wants hands-free capture of plain pages.

## 2026-09-22 · Whether an area scrolls is asked off the overlay's thread; Recon's own windows stay out of the copies by Windows' exclusion

### Context
Rotem's button shows only over an area that scrolls, and the overlay's thread is the one
surface that must never wait (part 5). The answer lives in another application. And once
the capture is live, Recon's dim and its bar are on the very screen being copied.

### Options
1. Show the button on every area, scrolling or not. No question to ask, and a button that
   mostly does nothing.
2. Ask on the overlay's thread as the pointer moves. Simple, and one slow application
   freezes the capture.
3. Ask on a thread of its own, once per window or part, and let the answer arrive as a
   message: the button shows a moment after the area is lit.
4. For the live part: keep every Recon window outside the copied area. Always possible
   only when the area leaves room, and a page area often reaches the screen's edges.
5. For the live part: mark Recon's windows excluded from capture, which Windows 10 2004 and
   later honours in a GDI copy of the screen.

### Decision
Options 3 and 5, the assistant's, on 2026-09-22. Three signs say an area scrolls, tried in
this order: a classic scrollbar whose range is longer than its page; an element on the way
down to the pointer that says it scrolls up and down; an element holding something taller
than itself that reaches more than 48 px past its top or bottom. Measured here: Edge 153
never says an ordinary page scrolls, and reports the content's whole height, which is why
the third sign exists; a Chromium page answers with an empty tree the first time it is
asked, so an empty answer is asked again, four times, 300 ms apart. Measured here too: a
window excluded from capture is absent from `BitBlt` with `CAPTUREBLT`, layered or not. The
area handed to the capture is what the application says scrolls, inside the lit area, and
the lit area whole when that is under 100 px either way.

### Consequences
An application that answers none of the three signs gets no button, and the ordinary
capture is what there is; which applications those are is not established. Content clipped
without being scrollable reads as scrolling, and the button there starts a capture that
never grows, which costs a press. Being asked makes a Chromium application turn its
accessibility tree on until it restarts. On a Windows older than 2004 the exclusion is
refused: the bar then goes outside the area, and the capture is refused in words when
nothing outside has room. Enter and Escape are taken as global keys while it lasts, so
the page under it cannot be sent an Enter meanwhile.

## 2026-09-22 · A scrolling capture's area is the lit frame, whole

### Context
The first build handed the capture the area its application said scrolls, cut to the lit
frame. Rotem pressed the button on a window in the right part of his screen and the live
area came up exactly half as tall as the frame he had pressed it on: the application named
a panel inside the page, and the frame on screen had promised the whole page.

### Options
1. Keep the application's area, and move the lit frame to it before the press, so the
   frame never lies. The picture holds only what scrolls, and the frame jumps about as
   answers arrive, a moment after each area is lit.
2. The lit frame, whole, always. What is framed is what is captured, and whatever stands
   still inside it, a title bar, a side panel, is left to the stitcher.

### Decision
Option 2, the assistant's, as the fix of Rotem's bug on 2026-09-22. The application's
answer now only decides whether the button shows.

### Consequences
A capture of a frame in which only a panel scrolls holds the still parts too: what is above
the panel once at the top, what is below it once at the end, and what is beside it as each
copy's lower part had it. A classic scrollbar that stands inside the frame behind a window
border is cut off only in part; measured on the check's stand-in, 10 px of 18. Revisit
option 1 if Rotem wants the picture to hold the scrolling part alone.

## 2026-09-22 · The embedded pointer is the ordinary arrow, drawn where the mouse was at the selection

### Context
The entry above drew the pointer into the frozen screen where it stood when the shortcut
was pressed. In use Rotem read it as the pointer freezing in place: he wants it where the
mouse is when the area is confirmed, the moment he named the selection, the release that
ends a drag or the click on a lit area. He was told first that after a drag that spot is
the area's corner.

### Options
1. Where the mouse was at the shortcut, as built.
2. Where the mouse is at the selection.
3. A new right click in capture mode that plants the pointer, the area chosen after it.

### Decision
Option 2, Rotem's, on 2026-09-22. Two calls ride with it, the assistant's, his to veto. The
picture is the ordinary arrow of his pointer scheme, since the pointer on screen at the
selection is the overlay's crosshair, which is Recon's and not the screen's. And the spot
travels beside the overlay's outcome, not inside it, so a selection stays a rectangle for
the self test and the scrolling capture, which read one.

### Consequences
A selection's rectangle ends one pixel before the corner a drag was released on, so after a
drag down and to the right the arrow's tip is just outside and none of it is in the
capture; after a drag up and to the left all of it is; a click on a lit window has it
whole. The frozen screen no longer shows a pointer while the area is chosen. The pointer as
Windows showed it at the shortcut is no longer read in the product; the read stays for the
tests. Revisit if the arrow should be pulled inside the area after a drag, or if option 3
is wanted after all.

## 2026-09-22 · Only a row that appears once is evidence of a move, standing still is a move of its own, and a panel scrolls when its children run past it together

### Context
Two bugs on the same evening. Rotem's design system page showed no round button: its middle
panel scrolls, and holds six sections each shorter than the panel, while the detection only
looked for one child taller than its holder. And the check's stand-in page, captured as the
whole lit frame since the morning's fix, came out too tall or too short three runs in three:
recorded copy by copy, every copy was clean, and the stitcher had taken frames that had not
moved, with only the scrollbar fading and the title bar shimmering, for scrolls of 3, 4 or
23 rows. The rows that stood still had been skipped as a stuck bar, and all that was left
to count were the page's blank rows, which line up at many distances.

### Options
1. Loosen the "same frame" threshold. Hides this case and breaks the next one: a page that
   really scrolls beside a still part wider than itself would pass for the same frame.
2. Count only rows whose number appears once in their strip, and try standing still as a
   distance of its own when no move has the strips behind it.
3. For detection: the extent of all children in the holder's width, from the highest top to
   the lowest bottom. One visually hidden link at -9999 px would make anything scroll.
4. For detection: the run of children that follows on from the ones in view, each within
   48 px of the next and reaching 64 px past the holder, both at 100% and grown with the
   display's scale.

### Decision
Options 2 and 4, the assistant's, on 2026-09-22, with three changes the review of that
evening made. Standing still is accepted only when one strip in four at most, and never
more than two, says otherwise: a scrollbar, a border, a caret; more is a page that jumped
too far beside a still part, which is lost and says so. After a stood-still the last placed
frame stays the one to match. And the two distances were first fixed physical pixels, 96
and 48, which a page's spacing outgrows on a scaled display, and 48 let a "skip to content"
link parked 40 px above a page that fits pass for scrolled content at 225%.

### Consequences
A page of identical rows, a table of the same line, gives fewer rows to vote with, and a
strip with fewer than 8 is not heard. A page standing still with a video or an animation
wider than two strips says "Too fast" while nobody scrolls. Sections more than 48 px apart
do not join a run, and a page that overflows by less than 64 px gets no button. A browser's
own zoom grows a page's spacing past both, and is not known to Recon. Revisit the gap if a
page with wide gaps between its sections shows no button.

## 2026-09-22 · A capture taken with Ctrl held reaches the page as any capture does, with the window left down

### Context
Rotem asked on 2026-09-22 that Ctrl held while clicking in capture mode copy the capture
without Recon coming up. Every capture is copied today by the editor page's own copy, after
the page has loaded it (the entry of 2026-09-16), and the host then shows the window. The
selection is either the click on a lit area or the release that ends a drag, and the focus
return target is remembered at the shortcut, before either is known.

### Options
1. The host publishes the captured pixels itself, with no page involved: the editor keeps
   what it showed, but a second copy path beside the page's, and a failure only in the log.
2. The page is told as for any capture, loads it and copies it with its own copy, and the
   host only leaves out the show; a copy that fails brings the window up with NOT COPIED.
3. Ctrl read at the button's press, or at the release that makes the selection.

### Decision
Option 2, and Ctrl read at the release, by the assistant, Rotem's to veto: `GetKeyState` in
the overlay's `WM_LBUTTONUP`, for the click and the drag alike, recorded beside the outcome
as the mouse's spot is. The capture joins the store and the timeline as every capture does.
The return target is put back as it was before the shortcut, since no editor came up to be
hidden again; left set, a later close of an editor opened from the tray would bring the
capture's application forward, which review T4 ruled out. The capture's own target is set
aside, and taken back when the editor comes up after all: a failed copy, or a capture made
before the page listens, which is brought up as any capture since only the page copies. A
target a hide spent while the overlay was up is not put back.

### Consequences
One copy path still: a change to the copy reaches this one. The page runs in a window that
is hidden, minimized or behind, as it already does at startup and in the checks; a visible
editor switches to the new capture without coming forward. A copy that fails is seen, at
the price of the window taking the focus then. The round button's scrolling capture ignores
Ctrl. Revisit if a hidden page is ever throttled into a late copy, or if Ctrl is wanted for
something else at the selection.

## 2026-09-27 · Show Recon after a screenshot, unchecked, is the Ctrl capture's path for every capture, the scrolling one included

### Context
Rotem asked on 2026-09-27 for an option in Settings, "Show Recon after a screenshot", with
a checkbox. Since 2026-09-22 a capture taken with Ctrl held is copied and the editor is left
where it was, through the page's own copy, and the round button's scrolling capture ignores
Ctrl. The checkbox names every screenshot, so the question was which captures it reaches
and what Ctrl means while it is unchecked.

### Options
1. Unchecked, every capture takes the Ctrl capture's path, the scrolling one included:
   copied, the editor left where it was; Ctrl then changes nothing.
2. Unchecked, only the click and the drag stay down, as Ctrl does; a scrolling capture
   still brings the editor up.
3. Unchecked, Ctrl held inverts it and brings the editor up for that one capture.

### Decision
Option 1, the assistant's, Rotem's to veto. The label reads as every screenshot, and a
person who unchecked it would read an editor coming up after a scrolling capture as a bug.
One path still: the page is told, loads and copies, and a copy that fails brings the editor
up with NOT COPIED, exactly as with Ctrl. The value is `show_after_capture` in the settings
file, absent meaning checked, read at every capture so it holds from the next one; Settings
stays outside Ctrl+Z, as the entry of 2026-09-18 has it.

### Consequences
Unchecking it is the way to work with Recon out of sight: every capture lands on the
clipboard and in the timeline, and the window comes up only when the copy fails or through
its own shortcut and the tray. Ctrl is a no-op while it is unchecked. The check-only probe
follows the setting, so the checks prove the path without a screen. Revisit if Ctrl should
invert the checkbox, or if a scrolling capture should be the exception after all.

## 2026-09-30 · The pixel ratio is never measured from a minimized window; the one owed is taken at the window's next resize

### Context
Rotem reported on 2026-09-30 that every picture suddenly looked pixelated. His screenshot
held each pixel of the picture twice across and down: the page's physical-to-css ratio was
0.5, the floor it is clamped to. The ratio is measured, not believed (the entry on the page's
`devicePixelRatio` in `project-os/Code_review.md`), as the window's physical width over the
page's css width, at startup, at every page resize and at fullscreen. Measured while the
window is minimized, the physical width is the taskbar stub's, 144, against a page still
1280 or 1800 wide. A restore sends the page no resize, since its own size never changed, so
nothing measured again. What sends a resize while Recon is minimized was not reproduced; a
change of the display's scale is the likely one, inferred: his machine moves between a 100%
and a 225% display, and did during this session.

### Options
1. Keep the ratio when the window is minimized and owe a
   measurement, taken when the host window next reports a size, which a restore does.
2. Take the ratio from the host's scale factor instead of measuring it.
3. Measure again on every focus of the window.
4. Refuse only an implausible measurement, a ratio far from the scale factor.

### Decision
Option 1, the assistant's, Rotem's to veto. The host adds `minimized` to the window metrics,
read in the same call as the size, so the page decides from one answer. The page keeps its
ratio and marks it owed; the host window's `onResized`, which fires on the restore, measures
it again. While it is owed, nothing is fitted or painted against the kept ratio, which may be
the old display's. Option 2 would drop the reason the ratio is measured at all; option 3 misses a restore that does not activate the window;
option 4 guesses at a threshold where the real condition can be asked.

### Consequences
A picture keeps its sharpness through a minimize, and a scale that changed while Recon was
down is taken at its return. The measurement stays the only source of the ratio. A
measurement from a window that is not minimized but still has no real size, if one ever
exists, is not covered. Revisit if a resize while minimized is ever seen to leave the ratio
from the old display after the return.

## 2026-09-30 · A tab's order is its own list's, and a drag moves one picture to the place under the hand

### Context
Rotem asked to reorder the pictures in a tab he made, by pressing one and dragging it, and
to drop the timeline's scroll by a press and a drag. A tab already saved its pictures' ids in
`tabs.json`, in the order they joined, but the strip ignored that order: it showed the
library's order, newest first, keeping the ids the tab held. A tab had no order of its own.

### Options
1. The tab's own list is its order: the strip shows it from its end, the last to join first,
   and a drag moves an id inside it.
2. A separate order field in each tab, used only once that tab has been dragged.
3. The picture dropped trades places with the one under the hand, rather than moving there
   with the ones between shifting over.

### Decision
Option 1, with the picture moving to the place under the hand, as a tab is dragged in the
bar above it. The assistant's calls, Rotem's to change. Option 2 keeps two orders for one
feed; option 3 is not what the tabs do, and a long move would scramble two places.

### Consequences
`tabs.json` keeps its shape and the host never reads it. Before any drag a tab shows its
pictures in the order they joined it, which is the library's order except in two cases: a
file opened by name again that joined the tab later now sits first, and an annotated file
whose place in the library moved keeps its place in the tab. A new capture joins a tab
first, as before. Main never reorders. The drag is one act of Ctrl+Z. The strip does not
scroll by itself when a dragged picture reaches its end; the wheel turned during the drag
scrolls under the hand. Revisit if a far move proves awkward.

## 2026-09-30 · Everything with the blue line is one batch, the picture on screen included; a batch deleted is one deletion of undo

### Context
Rotem asked for multi-selection with Ctrl in the timeline, to delete or remove from a tab
several pictures at once. His calls: a Ctrl+click only marks, the picture on screen stays;
a marked thumbnail wears the picture on screen's own blue line; and, asked what Delete takes
with a picture on screen and two marked, all three. Until now the blue line meant only the
picture on screen, and undo knew one deletion per number.

### Options
1. The batch is what wears the blue line: the picture on screen from the start, the marked
   ones with it; a Ctrl+click on the picture on screen takes it out, its line going while it
   stays on screen.
2. The batch is the Ctrl+clicked ones alone, the picture on screen never in it though it
   wears the same line.
3. For the undo: each picture of a batch a deletion of its own, one Ctrl+Z each; or the batch
   one act beside the deletions, with its own restore; or the deletions of a batch sharing
   one number, gathered by undo and put back together.

### Decision
Option 1, Rotem's, as Windows Explorer does, since option 2 deletes fewer than the screen
shows. For the undo, the deletions sharing one number, the assistant's call: the restore,
the notes kept in the stash and the refusal that says NOT RESTORED stay one path for one
picture or ten, where a separate act would be a second copy of it. The one on screen is
deleted last, so the neighbour Recon shows in its place is one that stays. The marking lives
in the page only and ends at a plain click, another picture on screen, another tab or the
trash, so no mark is ever acted on unseen.

### Consequences
A single deletion is a batch of one and behaves as before. A delete refused partway keeps
what went before it as one step of undo and says NOT DELETED for the rest. Remove from tab
takes a batch as one act, each picture put back at its old place. The blue line moved from
the picture on screen's class to a class of its own, `picked`, which the picture on screen
has until it is Ctrl+clicked; `current` still says which picture is on screen. Revisit if
Shift+click for a range is asked for, or a keyboard way to mark.

## 2026-09-30 · A Ctrl+Z pressed while pictures are on their way is let go, and a thing done again takes a new number

### Context
A review of the multi-selection found three older faults, and Rotem said fix all. Two are in
the one list of numbered acts that Ctrl+Z walks (`CLAUDE.md` rule 23). A deletion's undo waits
on the host, one call per picture, and was marked undone only when every call came back, so
a second Ctrl+Z meanwhile took the same batch again and said NOT RESTORED. And a deletion done
again by Ctrl+Shift+Z took a new number while an act or a note step done again kept its old
one, so after several redos Ctrl+Z could take the older thing first.

### Options
1. Ignore Ctrl+Z and Ctrl+Shift+Z while a deletion or its undo is on its way.
2. Claim at once: undo marks the batch undone and puts it on the redo list before the host is
   asked, and the next press is judged at once.
3. The keys in the order pressed: a press while a deletion comes back, or is deleted again,
   waits for it, and is then judged against the picture on screen.
4. For the order: a redone deletion keeps its old number; or everything done again takes a new
   one, and undo picks the newest by number rather than by its place in the list.

### Decision
Option 1, with the claim of option 2 kept, and the new numbers, the assistant's calls under
Rotem's fix all. Option 2 alone was built first, and its review found the second press judged
against the neighbour still on screen, taking back that picture's note, which the restore
then saved without it. Option 3 was built next, and its review found the held press landing
after the person had started typing, wiping the note being typed, or after another picture
was opened. Both are the worst class. A press let go loses nothing: the pictures landing are
the sign to press again. A new number for everything done again keeps the rule the list
already had for a deletion, the last thing done first. The host's delete with the editor
empty now answers that nothing is on screen, rather than failing on the missing picture after
the delete was done.

### Consequences
Two Ctrl+Z pressed within the moment pictures take to come back take one thing, and the page
logs the other as let go. A press with nothing on its way runs at once, as before, so holding
Ctrl+Z still walks back step by step. The delete itself, by the menu or Ctrl+Delete, is not
yet covered: a Ctrl+Z pressed before the host answers it is judged at once, a fault older than
this and put to Rotem. Picking by number costs a pass over the list per Ctrl+Z, which holds a
few hundred things at most. Revisit if the list ever holds thousands.

## 2026-10-01 · A Ctrl+Z pressed while a delete is on its way is let go too

### Context
The entry of 2026-09-30 left one case open: a Ctrl+Z pressed while a delete by the thumbnail's
menu or Ctrl+Delete is still on its way was judged at once. It took back a note of the picture
being deleted, and the delete, landing, dropped that note's redo, so the note was lost. A
review found it, older than the let-go rule, and Rotem said fix.

### Options
1. The delete raises the same count the undo and redo of a deletion raise, so the press is
   let go, as theirs are.
2. The press waits for the delete and is judged after it, which the review of 2026-09-30
   found unsafe for a press held back.

### Decision
Option 1, the assistant's call under Rotem's fix: one rule for every press made while pictures
are on their way. `undoBusy` became a count, raised by `deleteDocuments` for its whole run.

### Consequences
A Ctrl+Z pressed in the moment a delete takes does nothing, and the next one brings the picture
back with its notes. The 2026-09-30 entry's sentence that the delete is not yet covered no
longer holds; the rest of it stands.

## 2026-10-01 · Each line of a bubble left automatic takes its own direction, by `unicode-bidi: plaintext`; an override still sets the whole bubble

### Context
§3.5 resolved a bubble's direction once, from its first strong character, and applied it to the
whole bubble (F36). Rotem's note began in Hebrew and held English lines below it, and every
English line sat on the right. He asked that each line take the alignment of its own language.

### Options
1. `unicode-bidi: plaintext` with `text-align: start` on the text box and on the blocks the engine
   makes while a note is typed, for a bubble left automatic: the engine resolves each line, on
   screen and in the export, which inlines the computed styles.
2. Each line made an element of its own with a direction set by the page, so a line with no
   letter could follow the bubble: a second shape of the text beside the engine's editing one.
3. Keep one direction per bubble.

### Decision
Option 1, the assistant's call under Rotem's ask. F36's reason for leaving plaintext still holds
for the override, which plaintext ignores, so plaintext is applied to automatic only and the
override keeps setting the whole bubble. The text tool's notes keep one direction until Rotem
says otherwise, since he asked about the bubble.

### Consequences
A line is one broken by Ctrl+Enter; a long line that wraps keeps one direction. A line with no
letter, an empty one or one of numbers only, resolves left to right by the Unicode rule, so in a
Hebrew bubble it sits on the left, and a new empty line's caret starts there until a Hebrew
letter is typed; option 2, or a style for an empty block, would change that, and both wait for
Rotem. The stored resolved value is still the bubble's first strong character. A single-line
bubble lays out exactly as before: the six S0.6 references are identical.

## 2026-10-06 · The commit waits for Go commit, the kit's new rule 22 adopted

### Context
The ProjectOS kit update of 2026-10-06 brought a rewritten rule 22: the assistant never
commits on its own, the report's Next line says the work is uncommitted, and `Go commit`
commits everything since the last one. This project had run the kit's older rule since
2026-09-10, where the commit was the assistant's, unasked, after every task, and Rotem had
corrected a hesitation about it then (`project-os/Mistakes.md`, now Retired). The two could
not both stand.

### Options
1. Keep the per-task commit as this project's own wording, against the kit.
2. Adopt the kit's flow: tasks leave uncommitted work, `Go commit` lands it.

### Decision
Option 2, Rotem's, on 2026-10-06, in two words. The merge had already brought the kit's
text in, since the old rule was the kit's own and not this project's wording.

### Consequences
A task ends with its History row and a Next line saying the work is uncommitted; the
History row's Commit before carries `(uncommitted)`. The release build of
`project-os/Workflow.md` step 16, which is made from a commit alone, now follows the commit
`Go commit` makes, so Rotem's Recon gets a new build at `Go commit` rather than after each
task; he can call for `Go commit` whenever a build is wanted. Worth revisiting if a task's
release is wanted sooner than the next commit.

## 2026-10-07 · A capture's timing lines are kept in a file of their own, `%LOCALAPPDATA%\Recon\timing.log`, capped at 4 MB with one older file

### Context
On 2026-10-07 a capture reached the clipboard about 1.2 s after it was made, in a Recon that
had run six days, and a restart cleared it. The host prints the copy's split, and the page
its load, paint and copy, but a product run's standard output goes nowhere, so the slow
days left no record of which step was slow. The Copy Ninja session asked for a file; Rotem
said to continue.

### Options
1. The standard output only, as before: nothing is kept.
2. The whole host log in a file.
3. Only the lines that time a capture in a file, always on.
4. A file only while a setting turns it on.

### Decision
Option 3, by the assistant, Rotem's to veto. The whole log names the window a capture began
in and the files opened, which a file would keep for weeks, and the timing needs neither.
Always on, since a slow day cannot be foreseen. The lines: the S0.7 marks and the startup
marks, each image's encode, the page's two lines that time a capture, its showing and its
copy with the layer's export and the host's answer, and the host's copy split, each
stamped in milliseconds since 1970, the clock a document's number is read on, so a line
sits beside the document it times. The page's other lines and its errors stay on the
standard output, since an error can carry an opened file's path. One writer thread of the
log's own does the writing, so no capture thread and not the main one waits on the disk.
Past 4 MB the file becomes `timing.old.log`, replacing the one before; a checks build
writes `s-timing.log` beside its executable.

### Consequences
A slow day is split by reading one file: created, encoded, shown, exported, answered,
copied. Two files at most, about 8 MB. A line still waiting for the writer when Recon
quits is lost, and a line that cannot be written is dropped and counted, the file saying
how many when writing resumes. Worth revisiting before the public release, whether the
file stays on by default, and if a line ever carries what the user would not want kept.

## 2026-10-14 · A scrolling capture calls a page lost only once it rests out of reach; a page drawn between whole pixels is on its way, never placed and never lost

### Context
Rotem reported on 2026-10-14 that one notch of the wheel made the bar say "Too fast. Scroll
back up a little" at once. Recorded on his Chrome at the session's pace, on a Facebook post
dialog: every notch is drawn over about six frames in which the page sits between whole
pixels, each row a blend of two, and no row of those frames is a row of the last placed
frame; the stitcher matches rows exactly, so it called every one of them lost, and a steady
scroll keeps the page moving past the 350 ms the bar waits. The frame the page rests on
matched exactly. The same browser's main page scroll landed on whole pixels and joined live.
The self test's stand-in scrolls in whole rows and never showed it.

### Options
1. Match rows with a tolerance, and place the blended frames.
2. Track the blended frames approximately, to know how far the page went, and place only
   exact ones.
3. Keep exact matching, call a frame that cannot be placed while the page still moves "on
   its way", and wait for the frame it rests on.

### Decision
Option 3, by the assistant, inside Rotem's report. A blended frame placed into the picture
is a blurred strip in a screenshot, so option 1 trades the warning for a worse picture.
Option 2 adds a second matcher only to say "too fast" sooner. The page is at rest when a
frame is the frame before it again, by the same 97% the stitcher already uses for an
unchanged frame, so a caret or a fading scrollbar does not keep it moving. The bar's wait
starts again with every frame on its way, and only a placed or unchanged frame counts as
the page being back.

### Consequences
A slow scroll joins at every pause, however the browser draws the way there. A long flick
that never pauses joins nothing until the page rests, and is told "Too fast" only when it
rests further than a frame from the last placed one, a frame later than before. A video or
an animation wider than two strips keeps every frame different, so the bar now says nothing
there where it said "Too fast" while nobody scrolled (the 2026-09-22 entry's consequence);
nothing joins there either way. Revisit if a page is found that never rests between the
notches of a slow scroll.

## 2026-10-15 · The Recon Rotem runs lives in `app/`, outside the build folder, with the release before it kept in `app/previous/`

### Context
Every release was copied over `host/target/release/recon-host.exe`, inside cargo's build
folder, and Windows' Run value, the image types' "Open with" and Rotem's taskbar pin pointed
into that folder. On 2026-10-15 the investigation of `host\` offered for deletion found that
the assistant had then twice called `host\target\` safe to delete: it held the Recon Rotem
runs every day, and the only copy of the release, since each release overwrote the last.
Rotem approved moving it.

### Options
1. Keep it in the build folder and say so wherever the folder is described.
2. A folder of its own inside the project, `app/`, out of git, the release before it kept.
3. A folder outside the project, such as the user's programs folder.

### Decision
Option 2, Rotem's approval of the assistant's proposal. Option 1 leaves the next cleanup of
the build folder one sentence away from removing his Recon. Option 3 is outside the project,
where nothing the assistant writes may go (`CLAUDE.md` rule 12). The product keeps nothing
beside its own executable: its settings, store, trash and logs are under the user's folders,
and only check builds write beside themselves, so the move changes no data.

### Consequences
`host/target/` is a build cache again, which a clean rebuilds whole. A bad release goes back
by one copy, `app/previous/recon-host.exe`. Windows' Run value and "Open with" are written
from the executable that writes them, and the tick reads only whether a Run value exists,
whatever path it holds; so they move only in this order: every Recon quit, then
`app\recon-host.exe` started (a copy started while another Recon runs hands itself to that
one and exits, and a tick made there writes the OLD path again), then Start with Windows
unticked and ticked again, then `app\recon-host.exe --register-types`, then the taskbar pin
and any other shortcut made anew. `reg query` of the Run value and of
`HKCU\Software\Classes\Recon.Image\shell\open\command` proves it. Running a check build's
`--register-types` points "Open with" at that build, as had already happened before this
move (it pointed at `host/target/debug/`). A Go backup now carries the two executables,
about 30 MB. Revisit if Recon gets an installer of its own, or if one copy back proves too
few.

## 2026-10-15 · A show refused the foreground asks again for a second and a half, never takes it by force

### Context
The first open of the day, from the Start menu while the Recon started by Windows sits in the
tray, showed the editor behind the other windows with its taskbar button flashing (Rotem,
2026-10-15). Measured with a probe copy of the host: the launching Recon does hand its right
to the foreground over (the 2026-10-10 fix), and the Recon in the tray shows its window at
once, while the Start menu, or Search, is still the window in front; Windows refuses the
foreground to a desktop window then, whatever right the process holds, and Tauri's focus
call asks once, with its ALT-key trick, and gives up. The menu closes by itself a moment
later, and nothing asked again. A Store app in front, Settings, does not refuse.

### Options
1. After a show that was refused, ask for the foreground again on a timer, every 100 ms for
   up to 1.5 s, while the window is visible and not in front; a refused ask changes nothing.
2. Take the foreground by force: attach the window's thread to the input of the one in front
   (`AttachThreadInput`) and set the foreground through it, which the rule does not stop.
3. Create the hidden window unfocused (`focused(false)`), so the web view's focus at build
   time does not activate the hidden window; tried first, then measured not to matter: the
   hand-off comes up fine with the old window, Chrome in front.
4. Have the launching Recon, which holds the right, wait for the window and bring it forward
   itself, instead of handing the right over.

### Decision
Option 1, the assistant's, Rotem's to veto. The rule Windows applies is the one that stops a
background program stealing the window a person is typing in, and option 2 defeats it for
every show, the tray click and the capture included; it also fails against the Start menu
itself, a process its thread cannot attach to. Option 1 takes nothing a person did not ask
for: the ask succeeds only with the right the launch handed over, and that right is gone the
moment the person clicks or types elsewhere, so the window never comes forward over work that
moved on. Option 4 leaves the launching Recon alive for a second with a window to find by
title. Option 3 is reverted, and offered to Rotem apart: a Recon started by Windows takes the
foreground invisibly at logon through that focus, which is a defect of its own.

### Consequences
`editor::show` ends in `bring_forward_again`: nothing when the window is in front already,
otherwise a thread that asks on the window's own thread up to fifteen times and logs the
count, or that the window is still behind and who is in front. Every caller of `show` gets
it: the tray, the Open shortcut, the second launch, a capture, the page's own bring-up. A
process with no right to the foreground, such as a check build started from a shell, makes
fifteen refused asks and nothing else. Not measured here: that the handed-over right outlives
the Start menu's own closing, which the probe could not close without a keystroke that would
take the right away; Rotem's first open from the Start menu after the release is the proof.
Revisit if that proof fails, which would mean the shell revokes the right as the menu closes,
and option 4 or the shell's own activation becomes the route; or if a second and a half shows
as a window arriving late.

## 2026-10-19 · The everyday copy re-points Start with Windows to itself at every start, told by its folder's name, `app`

### Context
The move of the everyday Recon into `app/` (2026-10-15) left Windows' Run value on the old
path, `host\target\release\`: the value is written only at the tray's tick, and the tick was
never made again from the new copy. So every logon started the old release, the one before
the first-open fix, and the taskbar pin, re-made to name `app\`, never lit for it: Windows
lights a pin only for the window of the very program it names, and the running window got a
button of its own at the end of the bar. The 2026-10-15 entry had left the re-tick to
Rotem's hand, and a hand step after every move is the step that gets missed.

### Options
1. Rotem's hand after every move: quit, start from the pin, untick and tick.
2. Every product build re-points the value to itself at its start, when it names another copy.
3. Only a copy whose folder is named `app` re-points it; every other copy leaves it alone.

### Decision
Option 3, Rotem's pick of the code route on 2026-10-19, in his words "whenever the copy in
app\ starts"; the folder's name as the test is the assistant's. Option 1 is what failed.
Option 2 lets a release built for a check, or the copy kept in `app/previous/`, steal the
logon start by being run once. The folder's name is the one fact that tells the everyday
copy from every other: a check build's is `debug`, a release build's `release`, the kept
copy's `previous`.

### Consequences
`startup::repoint`, called in the setup of the Recon that stays, after the single-instance
hand-off, so a copy started while another runs never reaches it. It writes only when a
value exists, so the tick off stays off; only when the value names another command, so a
logon start from `app\` writes nothing; and never from a folder of another name. The first
start of a new `app\` copy after a move is still by hand, from the pin, since the logon
start names the old path until then; from that start on, logon and the pin name the same
copy and the pin lights. "Open with" is not covered: it stays `--register-types`, run by
Rotem from `app\`. Supersedes, in the 2026-10-15 entry, the clause "then Start with Windows
unticked and ticked again". Revisit if the everyday copy ever lives in a folder of another
name, an installer's for one; the test is then that installer's to carry.

## 2026-10-20 · The kit's reply rules take the numbers after Recon's own, 20 on; their numbers are mapped at every update

### Context
The kit's reply rules, `project-os/Conversations.md`, number 1 to 19 at kit commit `748f930`,
and a second file, `Conversations-2.md`, carries 20 to 25. Recon's copy already carries two
rules of its own after the kit's 18: "The plan travels with its change" and "The next step
names its model", numbered 18 and 19, both Rotem's; `CLAUDE.md` rule 13, `Workflow.md` step 16
and `Mistakes.md` point at that 19 by number. The kit's new rule 19, the wrap-up box, lands on
the same number.

### Options
1. Recon's two rules move to the end, after the kit's, and every reference to them follows.
2. The kit's rules take the numbers after Recon's: its 19 becomes 20, its second file 21 to 26,
   and every cross-reference inside the kit's text follows, at each update.
3. The kit's numbers stay, and Recon's model rule takes a letter, 19b.

### Decision
Option 2, proposed in the update report and taken with Rotem's GO on 2026-10-20. The merge
law of `Go update kit` keeps this project's own wording and numbers on every clash, and a rule
Rotem set is his; the kit's text is what bends. The unfinished run of 2026-10-16 had made the
same call.

### Consequences
Every kit update that adds a reply rule, or cites one by number, is mapped by hand: the kit's
N is Recon's N+1 from 19 on, in the headings, in "rules 21 on" in `CLAUDE.md`, and in every
"(rule N)" the kit's text carries; the compare tool shows these as clashes and never copies
them. The kit's mods plugin reads the wrap-up rule by its words, not its number, so the
renumber costs it nothing (`mods/hooks/Reply-check.ts` at `748f930`). Recon's two rules
numbered 18 stay as they are; nothing points at the second by number. Revisit if the kit ever
numbers its rules in a way that cannot be mapped, or if Rotem renumbers his own two.

## 2026-10-26 · The second instance raises the editor window itself, with the right the click gave it, and the hand-off message is Recon's own

### Context
The first open of the day still came up behind every window after the 2026-10-15 fix (Rotem,
2026-10-26). That fix handed the launching Recon's right to the foreground to the Recon in the
tray, which then asked for a second and a half; it was measured with the Start menu held open
and with a stand-in launcher, never with the real click, whose proof it left to Rotem's hand.
The product keeps no record of those lines: they go to the standard output, which a launch
from the pin has none of, so which half failed, the right revoked as the shell finished the
launch or never granted, is unknown. The only Recon shortcut on this computer is the taskbar
pin, where no Start menu is in front at all, so the refusal measured on 2026-10-15 does not
even cover it. A window hidden since logon sits under everything opened since, which is why a
refused show puts it beneath all the windows, not behind one.

### Options
1. Option 4 of the 2026-10-15 decision: the launching Recon, which holds the right Windows
   gives the program a click starts, raises the window itself and quits only then. Recon then
   sends the hand-off message in the plugin's place, since the plugin quits the moment the
   message is delivered.
2. Log first: write the two outcomes into the timing log, read the next first open, then
   choose a route on evidence.
3. Force, through `AttachThreadInput`: rejected on 2026-10-15, and still rejected.

### Decision
Option 1 with the two log lines of option 2 riding along, Rotem's `Fix` on 2026-10-26.
`handoff.rs` finds the running Recon by the plugin's own window, sends the plugin's message
(the format of version 2.4.4, tested against its receiver's reading), waits up to three
seconds for the editor window to be on screen, since a file is decoded on a thread before its
show, then asks for the front from the launching process every 100 ms up to fifteen times,
and quits. The grant through `AllowSetForegroundWindow` is gone: a launcher that can grant can
raise, and one that cannot raise could not grant. The running Recon's own asks in
`editor::show` stay. Both outcomes go into the timing log as counts, never a window's name
(the 2026-10-07 rule); the second instance writes its line straight into the file, having no
writer thread. A second instance started with `--startup` is left to the plugin: no click is
behind it.

### Consequences
Every start while Recon sits in the tray, the pin, the Start menu and a file from Explorer
alike, is raised by the process the click started. That process lives up to a second and a
half longer, without a window, and up to three seconds more while a file decodes; a file slower
than that comes up behind as before, and the log says so. The plugin's wire format is now read
in two places, its receiver and `handoff::payload`, so a plugin update is checked against the
test that pins it. The 2026-10-15 probe measurements describe the old code. NOT measured here:
the real click, the probe having run while the screen saver held the input desktop; Rotem's
first open after the release is the proof, and the two lines in the timing log say which half
failed if it fails again. Revisit then: it would mean the launching process's own right does
not survive the shell finishing the launch either, and the routes left are the shell's own
activation of the window, or force.

## 2026-11-29 · A line's end is taken by a press near it and by an unpainted hold under its handle, ten screen pixels at any zoom; the drawn handles stay a mark

### Context
Rotem asked on 2026-11-29 that each end of a line can be dragged to another place, and that a
press on the line itself moves it whole. The two handles of a selected shape are drawn in image
pixels, 5 in radius, so on a large capture shown whole they are about two screen pixels wide,
2.4 measured at zoom 0.24: too small to press. They are also the handles of every shape, and
only the line was asked about.

### Options
1. The drawn handles take the pointer: nothing new in the page, and an end that cannot be hit
   at a small zoom.
2. The drawn handles sized in screen pixels, as the crop's are: easy to hit, and a new look for
   every shape's handles, which nobody asked for.
3. An unpainted hold under each handle of a selected line, ten screen pixels around its end at
   any zoom, and a press on the line's own stroke within the same reach of an end, selected or
   not; the drawn handles untouched.

### Decision
Option 3, the assistant's, Rotem's to veto. The reach is ten screen pixels, never less than the
handle drawn there, 6 image pixels, and never more than a third of the line, so the middle of a
short line still moves it whole. An end never comes within 4 px of the other, the least a drawn
shape may be. The line only: an arrow's handles are a mark, as before.

### Consequences
An end is taken at any zoom with no new look to state, and the handles stay one look for every
shape. The cost: a press within ten screen pixels of a selected line's end takes the end even
where nothing is painted, so with a tool in hand a new shape cannot start there until the line
is no longer selected. A line shorter than three times the reach is split in thirds: an end, the
move, the other end. Revisit when Rotem states the handles' size or look, or asks the same of
the arrow: `endReach` and the holds in `drawArrows`, in `editor/index.html`, are the two places.

---

## 2026-12-14 · A tab's hour counts from entering it, on the clock and kept in the tabs' file; the return to Main waits for what is in hand, never for a tab dragged, and a capture past the hour is Main's alone

### Context
Rotem asked on 2026-12-14 that a tab after Main, once opened or entered, goes back to Main by
itself after one hour, so captures stop being filed under it. Asked, he chose the hour from
entering the tab over the hour from the last capture, and the time left shown on the tab. Left
to the assistant: what the hour is when Recon is closed or the computer sleeps, what happens
when it ends in the middle of a drag or a rename, and whether the return is a step of undo.

### Options
1. A timer in the page from the moment of entering, in memory only: a restart or a sleep starts
   the hour over, so a Recon started in the morning on yesterday's tab files into it for another
   hour.
2. The moment of entering on the clock, kept in `tabs.json` beside the selection, and counted
   against the clock every second while the tab is selected, at every capture and at every
   start: time with Recon closed or the computer asleep counts too.
3. As 2, with the return held while a picture is dragged, a name edited, thumbnails are marked by
   Ctrl or the menu is open, and a capture past the hour kept out of the tab meanwhile.

### Decision
Option 3, the assistant's, Rotem's to veto. The return is a change of the tab shown, as a click
on Main is, so it is no step of undo. A tab being dragged does not hold it: a change of the
selection leaves that drag whole, and the tab drag has no way to end when its release is never
heard, which would hold the return for good (review). A file from before the hour, with no
moment in it, starts the hour at the first start; so does a moment ahead of the clock, a clock
set back, at a start or while the tab is selected. The file stays the page's own object, which
the host keeps whole: `since` joins it at schema 1, and a Recon from before this change ignores
it and drops it at its next write, which only starts the hour over.

### Consequences
A Recon started past the hour opens on Main, and a capture taken the moment a computer wakes
lands in Main alone even before the clock's next second. A marking left alone holds the return
until the next capture or click, either of which ends it. The costs: a timer every second while
a tab after Main is selected, none on Main; and the selected tab is wider by its time, about
50 px, so the plus leaves the bar one tab sooner while a tab after Main is selected, and a tab
picked to the right of the selected one moves left under the pointer by that width (review);
whether the time keeps its room in the row is Rotem's call. Revisit if Rotem wants the hour to
start again with each capture after all (`captureIntoTab` would set the moment), or another
length (`TAB_HOUR` in `editor/index.html`, and check section 40c, which states it).

## 2026-12-27 · Windows' media libraries are linked to be found late, and reached only through one door

### Context
Screen recording compresses with Windows' own encoders (D9 of
`plans/2026-09-21-screen-recording-plan.md`), which live in Media Foundation. Windows' N and
KN editions ship without it. A program that names those libraries the ordinary way does not
start there at all, so the still capture and the viewer would go with recording. Measured at
S5.1 on 2026-12-26, with a broken `mfplat.dll` beside the program standing in for a Windows
that has none: exit 0xC000012F and nothing printed, for a flag that has nothing to do with
video. The plan asked for this choice before any gate's code, since every later step is
written on it.

### Options
1. Delay loading: the linker is told, by `/DELAYLOAD` in `host/build.rs`, that `mfplat.dll`,
   `mfreadwrite.dll` and `mf.dll` are looked for at the first call into each, and the code
   calls them through the `windows` crate like any other function.
2. A table of Recon's own: each function looked up by name while the program runs and called
   through a pointer whose shape is typed by hand.
3. The recorder as a program of its own, started for a recording, which may import what it
   likes.

### Decision
Option 1, by the assistant at S5.1, checked on a second model at Rotem's `Check it` on
2026-12-27, his to veto. Three things come with it and close its trap:

- One door. Nothing calls Media Foundation without a `Media` (`host/src/video/media.rs`),
  which exists only once all three libraries were found in Windows' own folder and started.
  A missing one is said in words that name the Media Feature Pack.
- Everything made through the door borrows it, so the compiler refuses a `Media` let go
  while a card, a converter, a writer or a reader lives.
- `--video-ground` holds the program's late list against the twelve functions the checks
  call, both ways.

Option 2 was set aside for its cost: twelve shapes typed by hand today and one more with
every new call, where a wrong one corrupts memory in silence. Option 3 is neither ruled out
nor an answer to this: the same program started as a worker names the same libraries, so it
needs option 1 anyway. Whether recording gets a process of its own is S5.7's question.

### Consequences
A Recon with video starts on a Windows without Media Foundation, captures and views as
before, and says what recording needs. The product build is untouched until its first such
call: the same size and the same libraries with the linker's lines and without (measured).
It holds in a release build (measured: the late list, the words for a missing library, files
of up to 1.24 GB read back whole).

The traps that remain, each with what catches it. A bare call made without the door, on a
Windows without the libraries, ends the program: the types prevent it for everything built
on `Card`, and review holds it for the rest. A function newer than the oldest Windows Recon
supports would end the program at its call there, so such a function is looked up before it
is used. Microsoft's linker leaves functions out of the late list without a word when a
second library names the same DLL in another spelling (windows-rs issue 5442, open since
2026-11-19): the late-list check fails before a call does.

`d3d11.dll` stays an ordinary import: every Windows has it, and wanting it at the start costs
0.4 ms of a start of about 10 ms (measured, 300 starts each way, release). Not verified: a
real N edition. Revisit with a linker other than Microsoft's, or if a real N edition behaves
otherwise than the stand-in.
