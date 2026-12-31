# Recon — Decisions

Why non-obvious choices were made.

`project-os/History.md` records **what** changed. This file records **why** a direction was
chosen, so nobody re-argues it in six months and nobody quietly undoes it.

## How you maintain this file

- Add an entry when a choice was non-obvious and a reasonable person would have
  picked differently. Routine work needs no entry.
- **Append only.** Never rewrite or delete a past entry, even a wrong one. The
  wrong ones are the record of what this project already tried.
- **A changed decision is superseded, not edited.** Write a new entry naming the
  one it replaces, and italicize the old line in the Index so nobody follows a
  rule that has moved.
- **This file rotates, the way History does.** `project-os/Archive-old-rows.mjs` (or its `.ps1` twin)
  keeps the newest 25 entries live at `Go commit` and moves older ones into
  `Decisions-archive.md`, under its own `## Archived decisions` heading. Never
  move an entry there by hand: the script creates the archive the first time
  it is needed. Those entries still BIND the project; they only aged out of the
  live read, so treat one exactly as if it were still here. The Index keeps its
  line for every one of them, so nothing becomes invisible. An archived entry
  still binds; if its Index line is in italics, only the part that line names
  as replaced no longer holds. The `## Archived decisions` heading in the
  archive says so.
- Every new entry also gets a line in the Index, in the same change. The Index is
  the part people read; an entry missing from it is an entry nobody opens.
- Use the required format below. All four parts, every time — an entry without
  Consequences is a note, not a decision.
- Write it so a stranger can follow it without the conversation that produced it.

## Required format

```md
## YYYY-MM-DD · Decision title

### Context
What problem or constraint forced a choice.

### Options
1. Option one.
2. Option two.
3. Option three.

### Decision
What was chosen, and by whom.

### Consequences
What this enables, what it costs, what future work must not break, and what
would make it worth revisiting.
```

## Index

_Older entries archived -> see `Decisions-archive.md` (moved by project-os/rotate.ps1, not rewritten)._

Every decision below, oldest first. Read this list; open only the entries your
task touches. A line in _italics_ means part of that entry no longer holds.

- 2026-09-10 · Callout numbers never change, gaps included.
- 2026-09-10 · The capture API minimum is not the product support baseline.
- 2026-09-10 · Image viewing is a core capability, not a later addition.
- 2026-09-10 · One document per source, resumed rather than duplicated.
- 2026-09-10 · Save As never overwrites anything.
- 2026-09-10 · An SVG raster size is fixed when annotation begins.
- 2026-09-10 · sRGB is the working color space for v1.
- 2026-09-10 · _The minimum format set for the daily-use release._ (membership stands, its stated reason is superseded)
- 2026-09-10 · _The stack: a Rust host owning the pixels, a web view laying out the text._ (recorded as decided; superseded below, it is a candidate)
- 2026-09-10 · One native decode route, and the original never enters the web view.
- 2026-09-10 · The annotation text layer is DOM, and the export is that same DOM.
- 2026-09-10 · _Why the required format set is affordable, superseding one paragraph._ (the libavif clause is superseded below; the membership stands)
- 2026-09-10 · _The stack is a recommended candidate, not a settled decision._ (superseded by the Stage 0 verdict below)
- 2026-09-11 · A note's text size is the user's, with no minimum on-screen size.
- 2026-09-13 · The display proxy is served from a pyramid of halves, by one worker.
- 2026-09-13 · AVIF decodes through the Windows imaging stack, not a bundled libavif.
- 2026-09-13 · The clipboard is published by the host in three formats, PNG first.
- 2026-09-13 · Stage 0 verdict: the candidate stack is adopted, every component kept.
- 2026-09-13 · A capture stays sRGB on a wide-gamut display; the trigger moves to a managed desktop.
- 2026-09-14 · The web view's security posture: a strict policy, and the region scheme answers the page's origin only.
- 2026-09-14 · Previous captures are kept in memory, encoded and capped, until the store exists.
- 2026-09-14 · A bubble is placed from a fixed list of candidates, and the margin is what the notes need, recomputed at rest.
- 2026-09-14 · _Previous captures are kept in memory, encoded and capped, until the store exists._ (superseded by the store below)
- 2026-09-14 · The store: one folder per document in local application data, the image once, the record whole, the number its creation time.
- 2026-09-14 · A deleted document goes to Recon's own trash for thirty days, by a thumbnail's × or Ctrl+Delete.
- 2026-09-14 · _The window under the pointer is the selection until a drag begins, listed once with the overlay, told from a drag by the system's threshold._ (its clause leaving Recon's own windows out is superseded on 2026-09-19; the rest stands)
- 2026-09-14 · The selection is the smallest part of the window under the pointer, the way Snagit picks a page.
- 2026-09-14 · The frame's dashes are light on dark, not light on nothing, drawn by hand so they can walk.
- _2026-09-14 · No tool is in hand when a picture opens, and a chosen one stays until the next picture._ The tool staying is superseded on 2026-09-18.
- 2026-09-14 · The wheel zooms around the pointer, with Ctrl or without, and a sideways wheel still pans.
- 2026-09-14 · The window's top bar is Recon's own, not Windows' frame recoloured.
- 2026-09-14 · _The timeline is a window onto the list, with no View More, and its thumbnail file is 320 wide._ (its startup clause is superseded below; the rest stands)
- 2026-09-15 · Start with Windows is one value under the user's Run key, and a logon start shows no window.
- 2026-09-14 · With no tool in hand a drag pans the picture, and Space held pans it whatever tool is in hand.
- 2026-09-15 · A pan drag slides the picture already painted and asks for one region at a time.
- 2026-09-15 · The store is read on a thread at startup, newest first, not by month.
- 2026-09-15 · Under a pan drag lies a small copy of the whole picture, taken whenever the whole picture is painted.
- 2026-09-15 · The design system lives in project-os/Design.md, read before a visible change.
- 2026-09-15 · Zooming out stops at the whole picture as the space is now, and a whole view follows the space.
- 2026-09-16 · The focus return target is used once: a hide with no capture since activates nothing.
- 2026-09-16 · A deleted document is undone by the same Ctrl+Z as a note, the last thing done first.
- 2026-09-16 · Google Sans is bundled with the page, the medium Latin subset, for the image size only.
- 2026-09-16 · A new capture is copied by the page's own copy, after it loads, not by the host at present.
- 2026-09-16 · The timeline's tabs are the page's own file beside the documents, Main implicit, a feed a list of ids.
- 2026-09-16 · Between a callout's two clicks the bubble keeps its automatic offset from the pointer, and a drop gives its number back.
- 2026-09-16 · The ruler is a box in the scene with its size in image pixels beside the corner the drag ended at, and its × is counter-scaled.
- 2026-09-16 · The thumbnail with the notes is composed by the host from a layer the page draws at thumbnail scale, at every save.
- 2026-09-17 · The crop is one rect beside the notes, cut by the host on a copy at every output, and the notes keep their image coordinates.
- 2026-09-17 · An empty bubble gives its number back.
- 2026-09-17 · A restore waits for an image still being encoded.
- 2026-09-17 · The one row's scroller band replaces the 8 px under the thumbnails.
- 2026-09-18 · The capture drag's size bubble is built pixel by pixel and blended on whole, not a GDI round rectangle.
- 2026-09-18 · The magnifier is the frozen slice stretched pixel for pixel, up from the first pointer, the size under it: the picture's reading, not the words'.
- 2026-09-18 · The lit window glides to the next one edge by edge on the frame's own clock, inside one display, and jumps when Windows does not animate.
- 2026-09-18 · Settings changes a global shortcut by trying the new one first; the shortcut that opens Recon is none until picked; the two are let go while one is being pressed.
- 2026-09-18 · A change made in Settings stays outside Ctrl+Z, Rotem's call.
- 2026-09-19 · A second capture shortcut sits in its own row, Capture 2, empty until picked and cleared by its ×.
- 2026-09-18 · The Open Recon shortcut, pressed again, minimizes the window only when it is the one in front.
- 2026-09-18 · Save As on an annotated PNG or JPEG opens on the file itself and writes over it, Rotem's exception to rule 11; every other existing name is still never written over.
- 2026-09-18 · A file opened by name sits in the timeline as a pointer to where it lives, in a list of its own beside the tabs, never in the store; Rotem's call over a kept copy.
- 2026-09-18 · The mode follows what is done: a tool picked starts the annotation, a finished element puts the tool down, and the Annotate button and the A key are gone.
- 2026-09-18 · The colour picker's HEX is put on the clipboard by the host from a colour the page names, never a text; the picker starts no annotation.
- 2026-09-19 · A capture can pick Recon's own editor window like any other; only the capture overlay itself is left out, Rotem's call.
- 2026-09-19 · The wheel stretches the picture already painted and asks for one region at a time; the host says once whether a picture has a see-through pixel.
- 2026-09-19 · The magnifier is one unit in the host: the page asks for the finished panel and paints it, Rotem's choice of two.
- 2026-09-19 · Rotem's inspector is in his own builds of Recon only, behind a build switch, never in the public release.
- _2026-09-22 · The captured pointer is an element in the notes carrying its own picture, never pixels of the capture; Rotem's choice over a pointer burned in._ (superseded the same day, below)
- _2026-09-22 · The pointer is drawn into the frozen pixels after all, before the overlay, so the area is chosen on the picture that is kept; Rotem's word._ (where and when is superseded the same day, below; embedded stands)
- 2026-09-22 · The embedded pointer is the ordinary arrow, drawn where the mouse was at the selection, not where it stood at the shortcut; Rotem's word.
- 2026-09-22 · A scrolling capture is the person's own scroll, joined by numbers of rows in strips that vote; Rotem's pick over Recon scrolling by itself.
- _2026-09-22 · Whether an area scrolls is asked off the overlay's thread, by its scrollbar, by what it says, or by content taller than it; and Recon's own windows stay out of the copies by Windows' exclusion._ (its clause handing the capture the area the application names is superseded the same day, below; the rest stands)
- 2026-09-22 · A scrolling capture's area is the lit frame, whole; what the application says scrolls only decides whether the button shows.
- _2026-09-22 · Only a row that appears once is evidence of a move, standing still is a move of its own, and a panel scrolls when its children run past it together._ (its consequence that a video says "Too fast" while nobody scrolls is superseded on 2026-10-14, below; the rest stands)
- 2026-09-22 · A capture taken with Ctrl held reaches the page as any capture does, with the window left down; a copy that fails brings it up.
- 2026-09-27 · Show Recon after a screenshot, unchecked, is the Ctrl capture's path for every capture, the scrolling one included.
- 2026-09-30 · The pixel ratio is never measured from a minimized window; the one owed is taken at the window's next resize.
- 2026-09-30 · A tab's order is its own list's, and a drag moves one picture to the place under the hand.
- 2026-09-30 · Everything with the blue line is one batch, the picture on screen included; a batch deleted is one deletion of undo, its pictures under one number.
- 2026-09-30 · A Ctrl+Z or Ctrl+Shift+Z pressed while pictures come back, or are deleted again, is let go; a thing done again takes a new number, and undo picks the newest by number.
- 2026-10-01 · A Ctrl+Z pressed while a delete is on its way is let go too; the delete holds the same count the undo and redo of a deletion hold.
- 2026-10-01 · Each line of a bubble left automatic takes its own direction, by `unicode-bidi: plaintext`; an override still sets the whole bubble. (Supersedes §3.5's "applies to the whole bubble" for automatic.)
- 2026-10-06 · The commit waits for `Go commit`, the kit's new rule 22 adopted; the release build follows that commit.
- 2026-10-07 · _A capture's timing lines are kept in `%LOCALAPPDATA%\Recon\timing.log`, capped at 4 MB with one older file; never the window or the files opened._ (the file also holds the two first-open outcome lines since 2026-10-26, below, counts only; the rest stands)
- 2026-10-14 · A scrolling capture calls a page lost only once it rests out of reach; a page drawn between whole pixels is on its way, never placed and never lost.
- 2026-10-15 · _The Recon Rotem runs lives in `app/`, outside the build folder, with the release before it kept in `app/previous/`._ (its clause re-ticking Start with Windows by hand is superseded on 2026-10-19, below; the rest stands)
- 2026-10-15 · _A show refused the foreground asks again for a second and a half, never takes it by force._ (the right handed over to the Recon in the tray is superseded on 2026-10-26, below; the asks and the refusal to take it by force stand)
- 2026-10-19 · The everyday copy re-points Start with Windows to itself at every start, told by its folder's name, `app`.
- 2026-10-20 · The kit's reply rules take the numbers after Recon's own, 20 on; their numbers are mapped at every update.
- 2026-10-26 · The second instance raises the editor window itself, with the right the click gave it, and the hand-off message is Recon's own; both outcomes go to the timing log.
- 2026-11-29 · A line's end is taken by a press near it and by an unpainted hold under its handle, ten screen pixels at any zoom; the drawn handles stay a mark.
- 2026-12-14 · A tab's hour counts from entering it, on the clock and kept in the tabs' file; the return to Main waits for what is in hand, never for a tab dragged, and a capture past the hour is Main's alone.
- 2026-12-27 · Windows' media libraries are linked to be found late and reached only through one door, which everything made through it borrows; a table of Recon's own was set aside.
- 2026-12-27 · A recording's frames come through Windows.Graphics.Capture, one display at a time; the border's state is read from Windows' answer and the screen's edge, never from the session's own word.
- 2026-12-27 · A recorded picture under 256 px on a side goes through Windows' own encoder in software, and one taller than 2160 states its level; neither is left to the card's encoder.
- 2026-12-27 · A note from Lasso is whole on disk before it is anywhere in Recon: the page lays the bubble out first, the host writes picture, bubble and id in one step, and only that record removes the note's folder; a bubble left open is weighed against the note by time, and a note takes the screen two seconds after his last press, no step of undo.
- 2026-12-27 · A recording's key frames are drawn at H.264's step 15, the last one the format leaves alone, so a still page no longer flickers; how finely is said in steps and never in Windows' quality of 1 to 100.
- 2026-12-27 · An area too large for a file is shrunk by Recon's own shader before the card converts it; the card's own shrinking made small letters uneven and tinted.
- 2026-12-27 · A recording is made light while it is recorded and never passed over again after Stop; its key frames are five seconds apart, in place of two, and its sound 96 kbit/s.
- 2026-12-28 · A recording's kept file is written by Recon's own rewriter and, after a crash, proved sample by sample first; its working file is one Recon opens itself, so that it can be put on the disk every two seconds. Windows' own rewriting was set aside.
- 2026-12-28 · A recording plays from an address that names its file's version, under one line the content policy gains at S5.10; its still is the host's, for the time the page reads, its colour weighed as a player weighs it.
- 2026-12-28 · A recording thrown away from the bar is gone for good, and Recon asks once first: the one act of the recorder outside Ctrl+Z, by Rotem's answer to C7.
- 2026-12-29 · The recorder hears Windows through a window of its own, Stop is answered by whoever asked at a limit of five seconds, and the file is kept on a thread of its own; a lock takes half a second off, and a folder takes one recording.
- 2026-12-29 · While a recording runs the screen saver is switched off for the sign-in and back on after, by Rotem's answer to C30; a note beside the file puts it back at the next start after a crash.
- 2026-12-29 · A recording is a document of a kind of its own, in the store's folders and in a list of its own; its index is the file's own, and a Recon from before it skips it. Amends the store of 2026-09-14.
- 2026-12-30 · With a recording on screen the window holds no picture, its first picture standing in until the player; a finished recording announces itself by an event of its own and joins the selected tab.
- 2026-12-30 · A recording plays in the editor under Recon's own bar, the content policy has its one line, and a tool picked over it makes the picture on screen a document, by Rotem's answer to C31.
- 2026-12-30 · Ctrl in the capture overlay records the area, and counts only once it was let go after the shortcut and pressed again; its copy with Recon left down is out of every build. Supersedes the entry of 2026-09-22 on a capture taken with Ctrl held.
- 2026-12-30 · A recording's outline and bar are the host's own windows, asked once to be kept out of screen copies; the two sound switches are on the bar and thrown while it runs, by Rotem's answer to C9; X asks on the bar itself and pauses meanwhile.
- 2026-12-30 · A copied recording is a file on the clipboard, a plain copy in an outbox under a name a person can read; the outbox is swept by reading the clipboard itself. The clipboard's contract gains its third kind of publish.
- 2026-12-30 · The export to Google Drive speaks through Windows' own HTTP to Google's two hosts and no other, keeps its sign-in in a file Windows encrypts for the user, makes the file under its id before a byte is sent, and follows no redirect. The first network call Recon makes.
- 2026-12-31 · A trim is two numbers in a recording's document and never a cut of its file. What leaves by Copy, Save As and the export is the exact cut, decoded and written fresh the way a recording goes, on a thread of its own.
- 2026-12-31 · Recording is in every build, the Drive export with it, its button showing before Google is connected; only the checks' commands, plants and stand-ins stay behind their feature.
- 2026-12-31 · A smaller copy is drawn with coarser steps and never by a rate, never coarser than a floor looked at by eye, and found in two passes at the most; one that does not fit at the floor is refused, by Rotem's answer.

---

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

## 2026-12-27 · A recording's frames come through Windows.Graphics.Capture, one display at a time; the border's state is read from Windows' answer and the screen's edge

### Context
The recording plan's 3.2 chose Windows.Graphics.Capture for a recording's frames, with Desktop
Duplication as the route if gate S5.2 refused it. The gate asked whether it runs from a program
with no package, whether Windows leaves its border off when asked, whether the border is ever
in the frames, whether the pointer's switch and the windows kept out work, how many frames a
second arrive, and whose clock a frame's time is on. Run on 2026-12-27 on Rotem's machine:
Windows 11 build 26200, an RTX 4090, one display at 5120x1440 and 240 Hz, HDR off.

### Options
1. Windows.Graphics.Capture, one display at a time, the area copied out of every frame.
2. Desktop Duplication: the pointer drawn by hand, lost access handled, four clients at most.

### Decision
Option 1, on the gate's evidence, by the assistant, Rotem's to veto. Nineteen checks pass, four
faults put in on purpose each turn their check red, and his eye found the screen's edge clean
with the border asked off. Three things the gate found go with it:

- The session's own word on the border is not trusted. With Windows' setting "Let desktop apps
  turn off the screenshot border" switched off, the request is answered "denied by the user",
  the switch is taken all the same, the session says the border is not required, and the
  border stays. Recon reads the request's answer, and the screen's edge in a GDI copy, which
  is black where a border lies.
- A frame's time is the moment the display shows it, on Windows' clock in ten-millionths of a
  second, and can lie up to one picture of the display ahead of the handler's call.
- The request for a capture with no border is made though this machine does not need it. It
  costs under 20 ms, and its answer is what tells a border that will stay.

### Consequences
The pointer comes from Windows' switch and is never drawn by Recon. Recon's own windows stay
out by Windows' flag, the painted kind and the kind with its own transparency alike, on this
build. A moving screen sends 60 frames a second with the update interval left alone, twice
what a file takes. Getting ready costs about 130 ms for the card and 60 to 80 ms for each
capture; once it took two seconds, for a reason not established, so the preparing of the
plan's 3.4 and S5.7's wait for the first frame allow for that. A still capture taken while a
bordered recording runs would carry a black edge. HDR is not judged: Rotem never has it on
(the plan's D11). Not tried: a company's policy, a second display, a display turned on its
side, Windows 10. Revisit if the route misbehaves on one of those, or if S5.7's thirty
recordings in one process do not hold.

## 2026-12-27 · A recorded picture under 256 px on a side goes through Windows' own encoder in software, and one taller than 2160 states its level

### Context
S5.1 found that NVIDIA's encoder refuses a picture narrower than 146 px, and that what
Windows then picks by itself fails on the first picture. The recording plan's Part 1 lets an
area be as small as 64 by 64. S5.3's run of sizes on 2026-12-27 added that the same encoder
marks a tall picture as H.264 level 5.2 however narrow it is, where Recon promises players no
more than 5.1.

### Options
1. Raise the floor: an area under about 146 px is refused, as one under 64 is.
2. Start with the card's encoder, and begin again in software when the first picture fails.
3. Send small pictures to Windows' own encoder from the start, by size alone.

For the level: leave the encoder's own pick, or state 5.1.

### Decision
Option 3, and the level stated, both by the assistant, Rotem's to veto. The line is drawn at
256 px, well above NVIDIA's 146, since other cards have floors of their own that nobody here
has measured. A picture that small costs the processor next to nothing: over 600 a second
where thirty are needed. Option 1 would refuse a button or an icon being recorded for a
reason nobody could guess. Option 2 loses the start of a recording. The level is stated only
past 2160 rows; below that the encoder's own pick is right, and a lower one plays on more.

### Consequences
`Encoder::of` and `encoded_kind` in `host/src/video/path.rs` hold the two rules, and
`--video-sizes` turns red when either is lost. The software encoder takes its pictures from
memory, so those few are read back from the card, which a recording otherwise never does.
Verified on one card, NVIDIA's RTX 4090. Revisit when another maker's card is tried, or when
S5.7 needs a second try in software for other reasons.

## 2026-12-27 · A note from Lasso is whole on disk before it is anywhere in Recon, and only the record there removes its folder; an open bubble is weighed against it by time

### Context
Rotem's other program, Lasso, leaves each remark of a client's meeting in `from-lasso`, beside
the documents: a picture, the point he clicked, his words (2026-12-26). The agreement between
the two is fixed on both sides: a note's folder goes only once its picture and its bubble are
on disk, an id a document already holds makes no second one, a note that cannot be read is
never deleted. The bubble has to be measured with its real text, which only the page can do;
only the host writes; and a capture is in the list at once, its image reaching the disk behind
it. A note also comes from outside, at any moment, onto the picture he may be working on, and
his clicks on the site are Lasso's while he holds its key, so Recon keeps the keyboard and a
bubble he left long ago still stands open for writing.

### Options
1. The capture's way: the document at once, its image encoded behind it, the bubble made by the
   page once the picture is shown and saved as an edit. A crash in between leaves a picture
   without his words, under an id that says the note was taken in.
2. The host lays the bubble out by an estimate and the page corrects it. The host would have to
   know the page's notes, which it has never read.
3. The page measures the bubble before there is a document and hands the host the notes whole.
   The host writes picture, thumbnail and record into a folder under a dot name, which no start
   reads, and renames it to the document's number in one step; only then is the document in the
   list. The note's folder is removed by a look that reads the record back from the disk.

For a bubble left open: wait until it is closed, which in a meeting is never; go by which window
has the keyboard, which says nothing here; or go by time.

### Decision
Option 3, the assistant's, Rotem's to veto. The open bubble by time, set with Lasso's half: a
note made after the last thing he did in the bubble, a key, a press or a paste, says he has moved
on, so the bubble is closed as a click beside it closes it, saved, and the notes go in, the
oldest first; one made before that waits for the bubble to close or for a newer one. Words said
with his pointer resting on Recon go into the open bubble at its caret, one space on either side;
all others are a note like any other. What comes with it:

- The host says four times a second that notes wait, and the page asks for one when nothing is
  in his hand. A page that is busy says nothing, so nothing has to be cancelled.
- The moment of a key is the event's own, not when the page heard it, and a key held to talk to
  Lasso, a modifier or a function key, is nothing he did in the bubble.
- Words said over Recon before the bubble was opened are not for it.
- A note takes the screen two seconds after the last thing he did in Recon, a press, a capture,
  a dialog closed, and at once when he did nothing. Coming the instant a bubble closes, it took the next
  Ctrl+C and Ctrl+Z, which were for his own picture (review). For the same reason a press made
  while one takes the screen, and for 0.4 s after, is let go: a Backspace meant for a letter
  would delete the bubble just closed. Three seconds at the most, should the host not answer: a
  Recon that takes no key in a meeting is worse than any note.
- A tool in hand and marked thumbnails hold a note while Recon has the keyboard and his pointer
  is over it, or was in the last two seconds, and a drag while his button is down: left so as
  he went back to the client's site, they would hold every note after that.
- A copy or a save refused of the picture a note takes the place of is said as that picture's:
  under the note, "try again" would copy the wrong one (review).
- On a screen Windows enlarges, the bubble's text is at least the default as that screen
  enlarges it. A text that finds no room beside the point is tried up to three sizes smaller
  before the picture gets a margin.
- An unreadable note stays in its folder, passed over until the next start, and one whose file
  another program holds is tried again: the folder still being there is how Lasso, which waits
  three seconds, knows to tell him. Moved aside it read as taken, and the remark was lost
  without a word (Lasso's half, 2026-12-27). A folder to be deleted is first renamed to a dot
  name of our own, `.<id>.taken`: Windows refuses to rename or delete while any program reads a
  file in it, and a deletion that stops half way would look like a broken note.
- A note's arrival is no step of undo, as a capture's is not: a Ctrl+Z pressed as one lands
  would take his words.

### Consequences
A crash at any moment leaves the note in its folder or the document whole, seen at twelve
moments (`host/checks/lasso-start.mjs`), and what it cut off is cleared at the next start.
A broken note lies in the folder, read once at every start, until someone takes it away. The
record gains `lasso`, a
list of ids, at schema 1: a Recon from before it reads the document and drops the ids at its
next save, which matters only if the same id came again. Whatever new thing can be in his hand
has to join `midway` or `inHand` in `editor/index.html`, or a note takes the screen from under
it. The weighing rests on the two programs reading one clock. Revisit if two seconds is too long
or too short for his hand (`HANDS_REST`): Lasso waits three before it says the note was not
taken.

## 2026-12-27 · A recording's key frames are drawn at H.264's step 15, and how finely is said in steps, never in Windows' quality of 1 to 100

### Context
A page that stood still flickered faintly in every recording: at each key frame, every two
seconds, about a thousand of the sharpest pixels of 1920x1080 jumped by up to a quarter of
their contrast and were back one picture later, at every quality tried, 70, 90 and 100, and
through NVIDIA's encoder and Windows' own alike. S5.3 (d) found why. H.264 smooths the edges of its
blocks in a key frame whenever its step is sixteen or more, and the numbers that came back are
that smoothing's to the last digit: 228 beside 36 became 180. A "quality" of 100 is still step
16 in Windows' own encoder, and in NVIDIA's it jumped at 100 too, so no quality is free of it.

### Options
1. Leave it, and call it what every recorder has.
2. Put the key frames further apart: the same flicker, seldomer, and slower seeking.
3. Draw the key frames at step 15, and only them, by the setting that takes a step for each
   kind of picture, `AVEncVideoEncodeFrameTypeQP`.
4. Draw everything at step 15.

### Decision
Option 3, by the assistant, Rotem's to veto. At 15 a still stretch is one picture to the last
bit from its first key frame on, through both encoders; at 16 the jump is there. What has only
just changed is drawn at the step between, and settles once, at the next key frame. A still page takes 6.7 MB a minute
instead of 3.9, and text that stands is then nearly the screen's own, so the pictures between
may be drawn more coarsely than before: 26 there, until Rotem picks from the samples. Option 4
costs 22.9 MB for the busy minute that takes 13.0 this way, all of it spent on what moves.

### Consequences
`STEPS` in `host/src/video/path.rs` holds the two numbers, and the settings are read back from
the encoder. The still stretch of `--video-read --still` and `--video-screen` is now judged with
no allowance at all after its first key frame, and turns red at 16. Fifteen is the format's own limit and no taste: a
finer key frame is only larger. An encoder that has one step for every picture has to be given
`AVEncVideoEncodeQP` instead, which S5.7 handles when it meets one. Verified on one card,
NVIDIA's RTX 4090, and on Windows' own encoder. Since key frames are now nearly the whole of a
still minute, S5.5 weighs four seconds between them against seeking.

## 2026-12-27 · An area too large for a file is shrunk by Recon's own shader before the card converts it

### Context
A file is at most 4096 pixels across (the recording plan's D3), and Rotem's screen is 5120, so
his whole screen is recorded at four fifths. The card's video processor can shrink on its way,
with the driver's own filter and no setting for it. S5.3 (d) found which: the still capture
shrunk ten ways and each held against the card's gave the plainest, two neighbours weighed at
each place, and its colours come from single pixels. Text of 12 px came out uneven, one letter
darker than the next, and tinted red, green and blue.

### Options
1. Leave it to the card.
2. Windows' Direct2D, which has a scaling effect of high quality built in.
3. A shader of Recon's own, across and then down, with the video processor converting one to one.

### Decision
Option 3, the one the plan had named for this case, by the assistant, Rotem's to veto once he
has seen both. Every pixel of the file weighs all that lie under it, five or six each way, by
Catmull and Rom's curve made as much wider as the picture gets smaller. Letters come out even
and grey, and what moves takes a quarter less of the file. Option 2 is as small to write, but
what it does with a pixel is Microsoft's to say, and nothing could hold it against a formula;
Recon's own is worked out again by the processor and compared, to 1.3 of 255 on noise.

### Consequences
`host/src/video/shrink.rs` and `shrink.hlsl`, and beside it the compiled form the program
carries, so nothing is compiled on the person's machine and no library is added to the start.
A change of the `.hlsl` needs the two commands at its top; a forgotten one is caught by the
gate, which holds the card's picture against the formula in `shrink.rs` at every shrunk size.
It costs half a percent of this card's drawing. Used only when an area does not fit: up to 4096
across nothing is shrunk. Revisit on a weak card, where 320 million pixels to weigh a second
are not nothing [inference].

## 2026-12-27 · A recording is made light while it is recorded and never passed over again after Stop; its key frames are five seconds apart

### Context
Rotem picked step 26 from S5.3's samples, and said the same day what the recordings are for:
critique, comments and notes, talking to people, not videos of high quality for the web. So
what they weigh comes first, and he would wait a minute or two after Stop for a lighter file.
He asked which ways there are. As picked, an hour of a 1920x1080 area took 0.5 GB standing still
and 0.9 busy throughout, and half to nearly all of it was the key frames.

### Options
1. A second pass over the finished file: on the card, or by FFmpeg.
2. A newer format, HEVC or AV1.
3. Fewer pictures a second, fifteen in place of thirty.
4. The same format squeezed harder while it is recorded: key frames further apart, the encoder
   left to take its time, the sound at half the rate.

### Decision
Option 4, by the assistant, Rotem's to veto, all of it measured on the same pictures. Key frames
go from two seconds apart to five, the encoder's pace to its slowest, the sound from 192 kbit/s
to 96. An hour is then 0.2 GB standing still and 0.55 busy, and nobody waits for it. Option 1 on
the card takes six minutes for that hour and twelve for his whole screen, and comes out no
lighter, since it draws the first loss a second time; FFmpeg stays the named exit it was
(C23) and was not tried. Option 2: HEVC gained a twentieth; AV1 a third on a busy 1920x1080, but it
does not open for everyone, and D3 says one kind of file that plays everywhere. Option 3 made
the file heavier. Ten seconds between key frames would take another seventh off a busy minute,
and half off a still one; a click on the timeline would then take up to half a second on his whole screen, where
five keeps it to a quarter.

### Consequences
This replaces what the entry on step 15 left to S5.5: the spacing is settled, and S5.5 times
clicking and dragging in the web view itself. `KEY_FRAME_EVERY`, `UNHURRIED` and `SOUND_BITS` in
`host/src/video/path.rs` hold the three, each read back or read from the file by the gates.
Text that has just stopped scrolling now waits up to five seconds for its finest look, in place
of two; the difference is one a magnifier shows. "Annotate this frame" decodes up to a hundred
and fifty pictures to reach its own. The card's encoder is a quarter busy on his whole screen,
where it was an eighth. Rotem's ear on 96 kbit/s is owed when there is sound to hear, at S5.8.
AV1 is the exit if a lighter file is ever worth some people not opening it.

## 2026-12-28 · A recording's kept file is written by Recon's own rewriter, and proved sample by sample after a crash; its working file is one Recon opens itself

### Context
A recording is written in fragments, so that a crash leaves all but its last moments on disk,
and written again at Stop as an ordinary file, which is what plays and seeks everywhere. The
recording plan's 3.6 left four ways of doing the second writing to gate S5.4, and several
things nobody had a source for. The gate ran on 2026-12-28. What it found:

- Ended by force 2, 10 and 60 s into a recording, the file on disk holds all but the last 0.1
  to 0.3 s, and it describes both of its streams from the start.
- Windows' own rewriting, reader to writer with nothing decoded, the way Microsoft's sample
  does it, moves the pictures in time: of an hour's 108,000, 107,980 begin at another moment
  than the encoder gave them, up to 0.23 ms off as Windows' reader hands them over, seven
  last another time, and the two files disagree on one place to start. Its index is at the
  end of the file.
- Handed a file with zeros where a power cut left them, Windows' reader either refuses it or
  takes the zeros for pictures.
- The file Windows' writer opens by itself cannot be opened a second time for writing, so
  nothing outside the writer can have Windows put it on the disk.

### Options
For the kept file, the four of 3.6: Windows' rewriting; a rewriter of Recon's own; a file
object of Recon's own under the writer; a sidecar with the streams' descriptions.
For the working file: Windows' own file under the writer; or a file Recon opens, under a sink
Recon makes, with the writer put around it.

### Decision
Recon's own rewriter, by the assistant on the gate's evidence, Rotem's to veto:
`host/src/video/kept.rs`, written from the file format's specification and from no other
project's code. It reads the fragments' indexes from the file's own bytes, writes one index
at the front, and copies every sample byte for byte at the time the encoder gave it: an hour
in 0.4 s, five gigabytes in 3.6 s. A file found at a start is proved first, sample by sample,
whether the writer closed it or not, and kept up to the first sample that cannot be what its
index says: the writer's last box says the file was closed, not that it reached the disk.
Only at Stop, where this very run closed the file, is it kept as it is.

The working file is Recon's own: the shell's file stream, under a fragmented sink Recon makes
itself. That file can be opened a second time, and through the second handle Windows puts it
on the disk every two seconds, in about 10 ms. It costs a fragment more at a kill, 0.4 to 0.6 s in
place of 0.1 to 0.3, and three duties at Stop that the writer does not take: the file's last
bytes written, the sink shut down, the file closed. Left undone, the last few thousand bytes
of the file never reached it, which the gate caught.

Windows' rewriting is set aside: it moves the times, leaves the index at the file's end, and
rests on a reader that refuses a torn file or takes its zeros for pictures. A file object of
Recon's own was not needed, the shell's doing what was wanted of it. The sidecar is not
needed, a killed file describing its streams.

### Consequences
What "kept" means: the file under the lasting name is whole, on the disk before it got that
name, and holds exactly the working file's samples. S5.7 builds the engine on
`Container::Direct`, with the flush, and S5.9 does the naming and the deleting in 3.6's order.
After a crash a recording comes back up to its last half second. After a power cut it should
be the last two or three seconds; that was not tried, it needs the power cut, and it rests on
Windows' word that what it was told to put on the disk is there. The proving rests on a
recording having no gap in its times, which holds while a pause is taken out of the clocks
(3.4); a pause that leaves a gap would end a recovered recording at its first pause. It cannot
see a gap inside one piece of sound with whole samples after it. Recon now carries a writer
of MP4 files of its own, some five hundred lines, which every later change to the file's
shape has to keep: two tracks that start at zero and no pictures out of order are what it
takes, and it refuses anything else in words. Verified on one disk and one card.

## 2026-12-28 · A recording plays from an address that names its file's version, under one line added to the content policy; its still is the host's, for the time the page reads

### Context
The recording plan's 3.8 has a recording played by the page's own video element, from an
address the host serves a slice at a time, and "annotate this frame" made by the host from
the file. Gate S5.5 ran on 2026-12-28, in the checks build: a throwaway page played made
films in the web view itself. Three things had no source, and one the plan had wrong.

- Whether the content policy needs more than one line. It does not: without
  `media-src http://video.localhost` the page is refused the address, with it the film loads.
- Whether the time the page reads for the picture it shows names that picture in the file. It
  does, to a third of a millionth of a second, and a place moved to shows the picture whose
  time it lies in.
- How a still's colour is read between the two-by-two blocks a file keeps it in.
- The plan had a tag and a time on every answer guard the moments a stored recording's bytes
  change. They do not. The web view keeps what it fetched from an address for five minutes,
  and a film it holds whole it asks for no more: with another film renamed over the first,
  the page went on showing the first.

### Options
For bytes that change: the tag alone, as the plan had it; an address that changes with the
file; answers marked not to be kept, which was not tried, since an address does not rest on
how a player reads a header.
For the still's colour: each block's own; or weighed between the blocks, as a player weighs.
For the policy: the one address; or anything wider.

### Decision
By the assistant on the gate's evidence, Rotem's to veto.

The address names the file's version: `http://video.localhost/<number>?<length>-<when it was
written>`, handed out by the host alone (`serve::address`). Other bytes are another address.
A request whose version is not the file's, or that names none, is refused, and so is one that
names no range. The tag and the time stay on every answer, for where the web view does ask.

The policy gains exactly `media-src http://video.localhost`, and gains it when a recording is
played in the product, at S5.10. Until then `tauri.conf.json` is as it was and no build has
the line: the gate added it for its own run only.

The still is the host's, for the time the page reads. The index of a kept file's pictures is
read from the file's own bytes; the picture that begins nearest the page's time is decoded by
Windows, on from the last picture a player can start from; and Recon's own arithmetic makes
its colours, weighed between the blocks. Held against the paused player where four colours
meet, that lies 1.7 of 255 away on average and each block's own 3.7; on flat colour the still
is the player's picture to 0.03.

A place in a film is asked for a millisecond past a picture's own time. At the time itself
the player shows the picture before it in one case of four.

### Consequences
S5.10 builds on `serve.rs` and `still.rs` as they are, writes the policy's line, and marks the
Index lines of the two decisions this amends: "The web view's security posture" (2026-09-14)
and "One native decode route, and the original never enters the web view" (2026-09-10), whose
one exception is the playing of Recon's own finished file. A page never makes an address:
when a recording's file changes, at the rewrite's rename or at a recovery, the page is told
and asks for the new one. A page that kept the old one goes on seeing the old film, whole,
for up to five minutes, or is refused. No offset between the two decoders is stored, there
being none. With places to start from five seconds apart a click shows its picture within
122 ms at 1920x1080 and 272 ms for the whole 5120x1440 screen, as it did in Edge, and a hand
dragged along the line is shown about eighteen and seven pictures a second; what a drag shows
meanwhile is S5.10's to design, and the five seconds are Rotem's to weigh again if it reads
badly. Verified on a desktop nobody sees, on one machine and one web view; no person has
looked at it. What would reopen it: a recording whose bytes change while it plays.

## 2026-12-28 · A recording thrown away from the bar is gone for good, and Recon asks once first

### Context
X on the recording bar throws away the recording being made. The recording plan put it to
Rotem as call C7, wanted before the engine, S5.7. Rule 23 has every act joined to undo, and
deleting a capture asks nothing and goes to the trash.

### Options
1. To Recon's trash with no question, brought back by Ctrl+Z or from the trash. The plan's
   recommendation.
2. Gone for good, with one question first.

### Decision
The second, by Rotem on 2026-12-28. He gave no reason, and none is written for him.

### Consequences
It is the one act of the recorder that Ctrl+Z does not take back, and the one place the
recorder asks before it acts. Rule 23 has no line for it yet: that line is written at his
`Go rule` when the bar is built, S5.11, which also settles what the recording does while the
question stands and keeps the question out of the picture. Deleting a finished recording
from the timeline is another act: it still goes to the trash and Ctrl+Z still brings it
back. Worth revisiting if he throws one away by mistake and wants it back.

## 2026-12-29 · The recorder hears Windows through a window of its own, Stop is answered by whoever asked at a limit, and the file is kept on a thread of its own

### Context
S5.7 built the recorder (`host/src/video/engine.rs`, `watch.rs`). The plan's 3.6 left two
things to it: where the message that Windows is shutting down is caught, since the request
that Windows wait has to come from the thread that owns the window it names and the editor's
window is on a thread Tauri owns; and how Stop "always answers" when the writer hangs. It
also had to say how much of a recording's end a lock takes off, what the disk's floor is, and
what a recorder does that finds it was not running for a while. None of these shows in a
recording that goes well.

### Options
1. **The shutdown message:** caught in the editor's window, through Tauri; or in a window of
   the recorder's own, never shown, on a thread of its own.
2. **Stop's limit:** the writer made with its callback for being closed, and a watchdog
   beside it, as 3.6 first had it; or the file closed on the recorder's own thread, with
   whoever asked waiting five seconds at the most.
3. **A file whose close failed:** proved and kept at once, in the same run; or left for the
   next start, as 3.6 says.

### Decision
The assistant's, at S5.7, Rotem's to veto:

- **A window of the recorder's own** hears everything Windows tells windows and not
  programs: a lock or a session taken off the screen, a changed display, sleep, the display
  switched off, a shutdown. Asked whether Windows may shut down, it asks Windows to wait,
  has the recording closed, and only then says yes. Tauri's thread is never held, and the
  product's window code is not touched.
- **Whoever asks Stop waits at most five seconds,** three when Windows is shutting down.
  The file is closed on the recorder's thread. The two agree under one lock on who had the
  last word, so a file that closed in the very instant the wait ran out is not also given
  up. Given up, the working file is left, nothing more is taken from the screen, and no new
  recording begins until the hanging one lets go. No callback object of Recon's own is
  needed for it.
- **The answer and the keeping come before the capture is let go.** The file is closed,
  whoever asked is answered, the copying into the kept file starts on a thread of its own,
  and only then are the capture and the card let go: a hang there costs nothing.
- **A file whose close failed is left for the next start,** as 3.6 says, and not proved in
  the same run.
- **A lock takes the last half second off,** to the picture: fifteen pictures. Where it is
  cut is written beside the working file before the file is closed, `recording.cut`, so a
  recovery at a later start cuts there too.
- **The disk's floor is the recording's own length and 512 MB more,** looked at once a
  second: keeping a recording takes a second copy of it. Under 512 MB free, none begins.
- **A recorder that finds its clock five seconds past the picture it owes ends the
  recording there,** and does not fill the stretch with one picture: the computer slept
  with no notice, or the program was held.
- **A folder takes one recording.** One that holds a kept recording, or a working file left
  unfinished, is refused: a recording is never written over.

### Consequences
The recorder has three threads that live as long as the process, the recorder, the window
and, per recording, the disk's, and one more for each file being kept. A hang in the writer
costs that process its recorder until Recon is started again, and never the recording.
S5.9 gives every recording a folder of its own and reads the one list of ends the recorder
keeps, `next_end`; S5.11 shows the words of `Why` and `Refused`, which are provisional.
Held against a real lock, a real sleep and a real change of the display only as far as the
plan's S5.7 says. Worth revisiting: the half second, if a real lock shows a lock screen
further back than that; the five seconds of standing still, if a busy machine is seen to
hold the recorder that long while it is awake.

## 2026-12-29 · While a recording runs the screen saver is switched off for the sign-in, and a note beside the file puts it back after a crash

### Context
Rotem's screen saver starts after two minutes without a touch. On 2026-12-29 it came on
forty seconds into a recording that was asking Windows to keep the display on, and the
recorder went on and recorded the screen saver. Anyone who talks over a still screen for
two minutes meets it. What a recording does then was his call, C30, and he chose: held
off. How it is held off was left to the build.

### Options
1. **Asking Windows to keep the display on,** which the recorder does from the release:
   measured not to hold a screen saver back.
2. **A touch pretended every minute,** a mouse move of nothing. It ends with the program,
   so nothing is ever left changed; but it puts input into the person's session, and every
   other program then takes him to be at the computer.
3. **Windows' own switch for the screen saver, off from the release to the end** and back
   on after, for the sign-in only. Nothing is written to what the person chose; a program
   that dies in the middle leaves it off.

### Decision
Held off: Rotem's, C30, 2026-12-29. The third way: the assistant's, his to veto
(`host/src/video/saver.rs`).

- **From the release to the end, pauses included,** as the display is kept on.
- **For the sign-in only.** What the person chose in Windows is never written to. It is
  read again before the screen saver is switched back on, so one he turned off in the
  meantime stays off; a rule set for the computer wins over his own choice, as it does in
  Windows; with nothing written either way it is switched back on, since it was on.
- **A note beside the working file, `recording.saver`, written before the switch.** A
  recording that dies between the two leaves a note and nothing switched, never the other
  way round. `recover` puts the screen saver back at the next start, once it finds nobody
  holds the working file, and never while a recording is being made there.
- **Where no screen saver would start anyway, nothing is switched** and no note is
  written.

### Consequences
A computer whose Recon died while recording starts no screen saver until Recon is started
again or the person signs in again: the price of the third way, and what other recorders
pay. A screen saver that locks the computer is held off with the rest, as the display kept
on already keeps a session from locking by itself. S5.9 has to run `recover` on every
recording's folder at the start, or a note is never read. Held by the check's part
`saver`, three lines; and the switch itself was seen to hold on his computer: with it off,
1,008 s passed without a touch and no screen saver started, where his starts at 120. Not
yet seen: a recording under its own hold through more than two minutes without a touch,
which rides on the long run S5.7 still owes; and a screen saver set by a rule for the
computer, which Windows may not let a program switch off at all. Worth revisiting if
Windows gains a request that holds a screen saver back and ends with the program.

## 2026-12-29 · A recording is a document of a kind of its own, in the store's folders and in a list of its own

### Context
S5.9 (a), the store's side of a recording. It amends "The store: one folder per document in
local application data, the image once, the record whole, the number its creation time"
(2026-09-14): until now a document was one still picture with a `source.png`, the store
refused a folder without it, and every write took the whole file in memory. The plan's 3.7
fixed the shape, a new kind of source with `recording.mp4` in the folder, and left three
things to the build: how the host holds a recording beside its picture documents, where the
index of its pictures lives, and which picture is its thumbnail.

### Options
1. **How the host holds it:** as one more picture document, with a third kind of source in
   the list every picture path reads; or in a list of its own, as an opened file's pointer
   is held.
2. **The index of its pictures:** a file in the folder, written at Stop, as 3.7 first had
   it; or the recording's own, read out of the closed file when it is asked for.
3. **The thumbnail:** the first picture; or one from further in.
4. **Where a recording is while it is being made:** a folder apart, moved among the
   documents at Stop; or its own document's folder from the start, with no record yet.

### Decision
The assistant's, at S5.9 (a), Rotem's to veto:

- **A list of its own** (`host/src/video/recorded.rs`). A recording has no preserved
  picture and no notes. Kept out of the picture documents, nothing that composes, copies,
  saves or annotates a picture can reach it by mistake, and the places that ask what kind
  a picture document is are not touched. The timeline's list, the thumbnail, the
  delete, the way back from the trash and the startup read each send a recording to its
  list, the way they already send an opened file's pointer to its own.
- **The index is the file's own** (S5.5's `Index`), read when asked for. A second copy is a
  second truth, and the file's is the one a player goes by.
- **The first picture** is the thumbnail: what a player shows before it plays, so the
  timeline and the window agree.
- **Its own document's folder from the start.** The recorder writes its working file
  there and keeps `recording.mp4` there, so a kept file is never moved; the thumbnail and
  then the record are written once it is kept, the record beside the file and never into
  a folder made for it. A folder with a record always has its file. A folder with a
  recording and no record is one left unfinished: the startup read notes it in passing,
  and it is proved, kept and listed, marked as recovered (C8), on a thread once the list
  is whole.
- **The kind exists only in a build that has the recorder.** Every other build, the
  product's until S5.12 and every Recon before it, fails to read that one record, says so
  on its log and leaves the folder alone.

### Consequences
A recording's bytes are never held whole in memory and never copied by the store. The
trash moves its folder as it moves a picture's. Held by `node
host/checks/recording-store.mjs`, in both directions against the release from before
recordings. Costs: an earlier Recon's thirty-day sweep removes a recording that was already
in the trash; an earlier Recon counts a skipped recording's bytes in its storage figure;
and until S5.9 (b) the window cannot show a recording, so stepping onto one in a checks
build is an error. S5.10 serves `Recorded::file`, and must let go of the file before a
delete, since Windows will not move a folder with an open file in it. S5.12 takes the gate
off the kind. Worth revisiting: the list of its own, if a recording ever takes notes, for
then it is a document in every sense and belongs with them.

## 2026-12-30 · With a recording on screen the window holds no picture, and a finished recording announces itself by an event of its own

### Context
S5.9 (b), the page's side of a recording. The plan's 3.7 says a recording is shown in a new
mode of the window, a `<video>` where the canvases are, tools off, always fitted, and that
walking the timeline has to step onto one and off it; the player itself is S5.10's. So the
mode had to exist before anything plays in it. The plan also asks for an event of its own
and for the selected tab.

### Options
1. **The mode:** the recording's first picture put on screen as a picture is, through the
   picture's own pipeline, with every tool, key and save switched off one by one; or no
   picture held at all, in the page or in the host, the page showing the recording itself
   where the picture would be.
2. **A finished recording's announcement:** the capture's event with a mark on it; or an
   event of its own.
3. **One that a start kept:** shown and added to the selected tab as a new one is; or only
   listed.

### Decision
Rotem's, by the question panel on 2026-12-29: the length at the thumbnail's bottom right,
and the word Recovered at its bottom left. The rest the assistant's, his to veto:

- **No picture is held.** The page's model has no picture while a recording is on screen,
  and the host's has none either, so everything that asks "is there a picture" answers as
  it does in the empty editor: no tool, no copy, no save, no zoom, no notes. Nothing had
  to be switched off, and nothing can be forgotten. A recording is not "managed" in the
  page's sense, the word that opens the saving of notes.
- **The first picture stands in until the player.** Decoded by the host and sent as a
  picture of its own, fitted in the stage and never enlarged. S5.10 puts the `<video>` in
  its place and changes nothing around it.
- **An event of its own, `recording-ready`.** The host puts the recording on screen and
  says so; the page adds it to the selected tab exactly as it adds a capture. The
  capture's event also copies a composed picture, and a recording has none.
- **One that a start kept is only listed** (`recording-recovered`): it appears on the
  timeline, in Main, marked, and nothing on screen changes and no tab takes it (C8: Recon
  asks nothing).
- **Ctrl+C, Ctrl+Enter and Ctrl+S are taken and do nothing** over a recording until
  S5.12, as Rogers' key is, where the picture's own would have said NOT COPIED.
- **The band under the stage shows the recording's size,** so the tabs in it stay where
  they are when the timeline is walked onto one.

### Consequences
S5.10 has a mode to play in and one element to replace. The page's checks for it are
`editor/recording-checks.js`, run last in the editor's own run, and they take their
recordings out of the checks' store again, since every other section knows pictures only.
The labels' own look is provisional until Rotem states it. In the trash's own view a
recording has no length on it. Worth revisiting: the first picture as the stand-in, if the
player of S5.10 shows something else before it plays.

## 2026-12-30 · A recording plays in the editor under Recon's own bar, the content policy has its one line, and a tool picked over it makes the picture on screen a document

### Context
S5.10, the player. S5.5 had proved the way: a `<video>` fed from `http://video.localhost`
a slice at a time, at an address that names the file's version, and the still for "this
frame" decoded by the host. It left the policy's line for this step (the entry of
2026-12-28, which amended "The web view's security posture" of 2026-09-14 and "One native
decode route, and the original never enters the web view" of 2026-09-10). Four things were
Rotem's and he answered them on 2026-12-30: the controls built plain and provisional
(C32), a recording waits at Stop (C17), the keys as the plan wrote them (C15), and
"annotate this frame" by picking a tool, where the plan had recommended a button (C31).

### Options
1. **How the page tells the host which picture is on screen:** the player's own word for
   the picture it shows, always; or the place the player stands at, always; or the first
   where it has come and the second where it has not, saying which.
2. **The same recording told again,** as by a click on its own thumbnail: loaded anew; or
   left where it is.
3. **What the frame becomes:** a document of a kind of its own that names the recording
   and the moment; or a picture of Recon's own, as a capture is.
4. **Which keys hold the player's back:** everything that holds the page's other keys
   back, Windows' own dialogs among them; or only what is the page's own.

### Decision
His four as above. The rest the assistant's, his to veto:

- **`media-src http://video.localhost` is in `tauri.conf.json`,** and nothing else was
  added. Every build has the line; only a build with the recorder answers at the address.
  S5.5's gate now takes the line out for the run that has to be refused.
- **The page says whose number it sends.** Just after a move the player's last word is
  still of the picture before, so the page waits a moment for it. With the player's own
  word the host takes the nearest picture; with the place the player stands at, which lies
  inside its picture, the last one begun. Either names the picture on screen, and a step
  starts from it.
- **Told again, it stays where it is,** playing or not, as the same picture keeps its
  view. Another file behind the same number has another address and is loaded.
- **The frame is a capture.** It is a picture of Recon's own from then on: it joins the
  selected tab, takes notes, is copied, saved and deleted as one, and is not copied by
  itself when it is made. Nothing in it says which recording it came from. The recording
  is not touched.
- **Over a recording M mutes** (C15), so the ruler has no key there; its button stands.
  The colour picker makes no document, as over a file.
- **Only the page's own menus and Settings hold the player's keys back.** One of Windows'
  dialogs holds the keyboard itself.
- **The volume and the mute are in the settings file,** as `player_volume` and
  `player_muted`, written a moment after a change. They are settings, outside undo.

### Consequences
Nothing here is an act of undo: playing, moving, the volume, and making a frame's
document, which is deleted like any other. S5.12 gives Ctrl+C, Ctrl+Enter and Ctrl+S over
a recording their work. S5.11 calls `recorded::prepare`, which pauses a playing recording.
The bar's look waits for Rotem; its values are not in `project-os/Design.md` until his
`Go rule`. Worth revisiting: a kind of its own for a frame's document, if he wants to find
the recording a picture came from; and the first choice of M, if he misses the ruler's
key there.

## 2026-12-30 · Ctrl in the capture overlay records the area, and counts only once it was let go after the shortcut and pressed again

### Context
The screen recording plan's D4 gives recording no shortcut of its own: in capture mode a
click or a drag with Ctrl held records the area. Since 2026-09-22 Ctrl held there meant
something else, a copy with the editor left where it was, which Rotem took out of Recon on
2026-12-26 (D8). The capture shortcut is Ctrl+4, so Ctrl is down when the overlay comes up.

### Options
- **Ctrl as it stands at the release.** One read, as before. A quick click after Ctrl+4
  would start a recording nobody asked for.
- **Ctrl counts only once it was let go and pressed again,** his own words. The overlay has
  to see Ctrl up, and it may not have the keyboard.
- **A key of its own in the overlay.** Refused by D4.

### Decision
- **Ctrl counts only once it has been seen up since the overlay came up, and is down
  again.** The overlay looks at the key itself, whoever has the keyboard, on every tick of
  its frame's clock and at every move, press and release (`CtrlRule` in
  `host/src/overlay.rs`). At the release the key is read in step with the message, as it
  was, and counted only if it was let go first.
- **The capture says whether Ctrl records at all,** before it opens the overlay. It does in
  a build made with the checks, until the plan's S5.12 closes, and not while a recording
  runs. Where it does not, Ctrl means nothing and the overlay says nothing of it.
- **While it counts, the size above the zoom circle says so:** a red dot and REC before
  the size. Provisional until Rotem states its look.
- **With Ctrl counting no picture is made.** The rectangle goes to the recorder, and the
  application that was in front at the shortcut gets the front back, since the overlay
  took it and a recording brings no editor up.
- **The copy with Recon left down is out of every build.** Its path stays for the checkbox
  Show Recon after a screenshot, unchecked, exactly as it was.
- **A capture during a recording is a picture** (C13), and takes that same path, so Recon
  does not come up over what is being recorded, by his answer to C35.

### Consequences
A product build reads Ctrl at a capture and does nothing with it, until S5.12. The
selftest's section J holds the overlay to the rule on a real screen. A scrolling capture
still ignores Ctrl. Supersedes the entry of 2026-09-22, "A capture taken with Ctrl held
reaches the page as any capture does, with the window left down", for Ctrl; what it says
of the page's quiet path stands for the checkbox. Worth revisiting: the read at the
release, if the overlay is ever found without the keyboard and the word on screen and the
release disagree.

## 2026-12-30 · A recording's outline and bar are the host's own windows, the sound switches are on the bar, and X asks on the bar itself

### Context
S5.11 builds what a person sees while recording. The plan's 3.10 left one choice open:
draw the bar as the scrolling capture's is drawn, with its own transparency, which Windows
before 24H2 does not keep out of screen copies, or as a plain window. Rotem's answers of
2026-12-30: the sound switches on the bar with a live level (C9), Recon's window stays and
comes forward at Stop (C10), the outline a solid border in the capture's light blue (C33),
the bar a pill in the brand's blue with white icons (C34).

### Options
- **The bar as a plain window.** Kept out on every Windows that has the flag, and square.
- **The bar as the scrolling capture's kind of window.** A pill with smooth edges; S5.4
  found such a window absent from the frames and from a screen copy on this build.
- **The outline as one window with a hole.** One window, and large: a window kept out of
  the capture still counts as covering what is under it, and a browser stops painting a
  page it believes covered.
- **The outline as four thin windows.** Nothing large lies over the area.
- **The question of X in a dialog of Windows'.** It takes the focus from what is recorded.
- **The question on the bar itself.** No focus moves.

### Decision
- **The bar is the scrolling capture's kind of window, the outline four thin ones,** on a
  thread of their own, on top, taking no focus. Each is asked once to be kept out of
  screen copies and the answer is read. A bar Windows will not keep out goes to the top
  middle if it would lie over the area; a side of the outline that has to lie on the
  area's own edge is shown only where Windows keeps it out.
- **The bar shows what the session says and nothing of its own,** fifteen times a second:
  the recording's own pictures as its time, so it stands still through a pause.
- **The switches are thrown while a recording runs.** The recorder's listening threads are
  always there; a source switched off opens nothing, so Windows shows nobody listening,
  and lies in the file as silence; switched on, it is opened and joins from that moment.
  The file has its sound track either way, as before.
- **X asks on the bar and pauses the recording while the question stands,** so nothing of
  the asking is in a recording he keeps. Keep stands where X stood. Throw away ends it and
  removes its files and its folder, which was never a document (C7).
- **The microphone gone in the middle is said by a notice of Recon's own** (C36): a third
  window of the bar's kind at the bottom right, up until the microphone is back or it is
  pressed away. Rotem asked for a Windows notification first; Windows' own would be in the
  video where the area covers that corner, and Do Not Disturb, which the plan tells him
  to switch on while recording, would hide it.
- **One thread waits for the end, however it comes,** and then lets the bar go, keeps the
  recording or throws it away, and brings Recon forward. The recorder's own sentence for
  an end that was not his Stop is said in Recon's line, which stays.
- **The tray's menu gains Pause and Stop while a recording runs,** changed off the
  window's thread; Quit there ends and keeps the recording first.

### Consequences
On a Windows before 24H2 the bar may be in a recording it lies over, and the log says so;
a plain bar for those is a later step's. The bar's place is not remembered from one
recording to the next. Its sizes, the outline's width and the REC word are provisional and
not in `project-os/Design.md` until Rotem's `Go rule`. Nothing here is an act of undo. A
recording with both switches off now has two idle threads and ends 40 ms later than it
did. Worth revisiting: the second icon for the tray (C37), and the bar's place if he
wants it kept.

## 2026-12-30 · A copied recording is a file on the clipboard, a plain copy in an outbox, swept by reading the clipboard itself

### Context
S5.12 gets a recording out of Recon. The clipboard has carried two things until now, a
picture in three formats and one line of text, each published whole in one transaction,
and the product never read the clipboard. A recording cannot go up as bytes: programs
take a video from the clipboard as a file, and a file on the clipboard is only its path.

### Options
- **The store's own file on the clipboard.** No copy and no wait. The path shows the
  store to whatever is pasted into, every pasted file is called `recording.mp4`, and a cut
  and paste would move the recording out of the store.
- **A hard link in an outbox.** No bytes copied. A link is the same file to Windows'
  sharing rules, so an uploader holding it open could block deleting the document.
- **A plain copy in an outbox.** A second copy on the disk until it is swept; a gigabyte
  takes a second and a half here.
- **Sweeping by counting clipboard changes.** The count dies with the process and the
  clipboard's content does not.
- **Sweeping by reading the clipboard.** The product reads the clipboard for the first
  time, for names only.

### Decision
- **A third kind of publish,** `clipboard::publish_file`: the path as Explorer writes it,
  the hint that a paste copies, and, by default, Windows' three documented marks that
  keep it out of the clipboard's history and the synced clipboard (C19, the plan's
  recommendation until Rotem answers). Built before the clipboard is touched, in the same
  single transaction as the other two.
- **The path is a plain copy in `outbox\` beside the documents,** created new, flushed,
  under `Recon`, the day and the minute the recording was made (C18, likewise). A name
  that is there gets a number. A path of 260 characters or more is refused.
- **The sweep reads the clipboard itself:** at every copy and every start, a copy the
  clipboard names stays and any other older than ten minutes goes. A clipboard that
  cannot be opened is not one that names nothing, and sweeps nothing.
- **Save As is the picture's,** with MP4 its one type: a new file only, never over a name
  that exists.
- **The page names the document and never a path.**
- **At his own Stop the recording is copied by itself** (C16, Rotem's `At Stop` of
  2026-12-30), by the host, after Recon has come forward, since the copy of a long
  recording takes a second or more. Only his own Stop: an end by itself, a recording
  thrown away, and one a start kept leave the clipboard as it was. The host does it and
  not the page, which is told of every finished recording alike and cannot tell a Stop.
- **One thread of the program at the clipboard at a time,** by a gate around every
  opening of it. Windows lets a second thread of one program open a clipboard the first
  holds with no window of its own; one's emptying then frees what the other reads, and
  the program ends with its memory corrupted. Found when a copy met a read.

### Consequences
The outbox is a new place Recon writes; only Recon's own files are ever there, so rule 11
is untouched, and it counts toward the disk figure. Copying and saving are no acts of
undo, as a picture's are not. A recording deleted for good leaves its copies to the
sweep. All of it is in the checks build until Rotem moves recording into the product.
Every Stop now writes a copy into the outbox, which the sweep takes ten minutes after
the clipboard names something else. Worth revisiting: the ten minutes, if an uploader is
found reading longer.

## 2026-12-30 · The export to Google Drive: Windows' own HTTP to two hosts, a sign-in kept by Windows, the id first, and nothing followed

### Context
S5.16 is the first time Recon speaks to the network: one recording, at one press, into the
user's own Drive, with a link on the clipboard (D7, D10). The plan's 3.14 left three picks
to this step, the network code, where the sign-in is kept, and how Windows' notification
is shown, and two calls to Rotem: who can open the link (C24), and the button's look (C38).

### Options
- **The network.** `reqwest`, in the tree already through Tauri, given a TLS library; or
  Windows' own HTTP through the `windows` crate, which adds one feature and no crate.
- **The sign-in for later.** Windows' Credential Manager, a line among the user's saved
  passwords; or a file Windows encrypts for the user, beside the documents.
- **The link before the end.** Add the link's permission when the upload ends; or make
  the file empty under its id first, add the permission, copy the link, then send.
- **The notification.** Tauri's plugin, a new crate; or Windows' own call, with Recon's
  name registered for it.

### Decision
- **Windows' own HTTP,** in one file, `host/src/video/net.rs`. It refuses every host but
  `oauth2.googleapis.com` and `www.googleapis.com` before a socket is opened, and its log
  names the host and the answer's number and nothing else, since a token is in the rest.
  Size was not measured against `reqwest`: the choice adds no crate at all.
- **Nothing is followed.** Windows took Drive's 308, its word for "go on", for a move to
  another address and failed on it; with following switched off a token can also never be
  carried to an address Recon was not given.
- **The sign-in is Google's flow for a desktop program:** the system's browser, the answer
  back on `127.0.0.1`, PKCE and a state checked, one permission, `drive.file`. The page
  the browser lands on is fixed words and echoes nothing it was sent.
- **What Google hands out for later is kept by Windows for this user** (`secret.rs`), in
  `drive.token` beside the documents; an upload's address is kept the same way, since
  whoever holds it can send bytes into that file for a week. Neither is in the settings
  file or in a log.
- **The id first:** the file is made empty under an id Drive hands out, opened to anyone
  with the link (C24, Rotem), the link copied, and then the bytes sent in pieces of two
  megabytes, read from the recording a piece at a time with the file never held open.
- **An upload that was left carries on;** one that cannot is let go, and its part taken
  out of Drive, so no half-made file stays behind an open link.
- **The registration is the user's own** (C25): its id and key are written into the
  settings file by a command, never by hand and never into the repository.
- **Windows' notification by Windows' own call,** under a name written once into the
  user's own part of the registry, taken away with Recon's other entries there.
- **Export is a window button of Recon's own, provisional** (C38, Rotem), in a holder of
  its own beside the window's four, shown only while a recording is on screen (C28).

### Consequences
Nothing of this has met Google: every proof is against a stand-in on this machine that
answers as Google's pages say Google does. The first real export is Rotem's, with his own
registration. A recording larger than 1920 by 1080 is said, once in a run, to play
smaller in Drive. An export is no act of undo. The checks show no notification and write
nothing into the registry. All of it is in the checks build until recording moves into
the product. Worth revisiting: the Credential Manager, if a second secret ever joins; a
measure of what `reqwest` would add, if Windows' HTTP is found wanting on a network that
needs more; and the stand-in's answers, the day Google's real ones differ.

## 2026-12-31 · A trim is two numbers in the recording's document, and what leaves is the exact cut, written fresh the way a recording goes

### Context
S5.13, at Rotem's word to carry on to the next step. The plan's 3.9 had settled the shape:
the stored recording is never cut, the trim is two numbers, and Copy and Save As always
write the exact cut. It left the making of that cut, where its files stand while it is
made, and two calls of Rotem's: the handles' look (C39) and which length a trimmed
recording shows (C40).

### Options
- **What the two numbers are.** Pictures' numbers; or seconds, each put at a picture's own
  edge by the host.
- **How the cut is fed to the encoder.** Decoded on the card and handed on as the card's
  own pictures; decoded in memory and handed to the card's encoder from memory; or turned
  to colours and back through the converter a recording goes through.
- **The file's layout.** Windows' ordinary MP4, its index at the end; or the way a
  recording goes, a working file in fragments and Recon's own kept file of it.
- **Where a cut stands while it is written.** Beside the name it will have, in whatever
  folder that is; or always in the outbox.
- **Which thread.** The one that reads recordings back; or one of its own.

### Decision
- **Seconds, at pictures' own edges,** in the record's `trim`, absent until there is one:
  the page works in seconds and the list needs no index to say the kept length, and the
  same two numbers always read back as the same pictures. One picture is kept at the least,
  and both sides at the ends is no trim.
- **Decoded in memory, encoded on the card from memory.** The card's encoder takes a
  picture from memory as it is (`--video-trim` proves it), so nothing is turned to colours
  and back and no rounding is added. Windows' own encoder writes the cut where the card's
  will not.
- **The way a recording goes:** the same writer and settings, a working file and Recon's
  own kept file of it, so a cut is laid out as every other recording is, one index at its
  front and both tracks from zero.
- **Each kept picture at the tick it stood at,** counted from the first, and the sound of
  exactly that stretch, sample for sample: a recording that lost pictures to a crash stays
  in step with its sound.
- **Always in the outbox,** under a name of the process's own that the sweep leaves, and
  given its readable name once it is whole. Save As copies it from there, so no working
  file stands in a folder of the user's; a cut on its way to Drive stays until it is sent.
- **A thread of its own for cuts:** one takes 14 seconds for a minute of recording at
  3840x1080, and a recording that ends meanwhile must not wait behind it.
- **The handles are a frame** in the brand's blue around the kept part (C39, Rotem), and
  **the kept length is what is shown** (C40, Rotem). The player never leaves the kept part.
- **One drag of a side is one act of undo** (rule 23).

### Consequences
A copy, a save and an export of a trimmed recording each wait on a fresh encode, and each
makes its own: nothing is kept between them. A recording cannot be deleted while it is
being cut. The whole recording that went onto the clipboard at Stop is still there after a
trim until he copies again, which is C41, open. The trim has no keys. The frame stands
around the whole line of every recording, trimmed or not. All of it is in the checks
build. Worth revisiting: decoding on the card, if a cut's seconds come to matter; one cut
kept for a copy, a save and an export that follow each other; and a cut that can be
stopped once it has begun.

## 2026-12-31 · Recording is in every build of Recon, and only what proves it stays behind the checks' feature

### Context
Everything of Stage 5 was built behind `stage0-checks`, so that nothing of it could reach
the Recon Rotem runs before it was proved. The week of real recordings (S5.15) needs it
there. The plan's S5.12 named the move as his word, and on 2026-12-31 he gave it, asking to
carry on to the next task.

### Options
- **A feature of its own,** on by default, so a build without recording could still be made.
- **No feature:** recording is part of Recon, and the checks' feature goes back to holding
  the checks alone.
- **The export to Drive:** in with the rest; left out until it was tried at Google; or in,
  with its button hidden until Google is connected.

### Decision
No feature. Nobody asked for a Recon without recording, and a second build is a second thing
to prove. The parts of the `windows` crate it needs are ordinary dependencies now.
The export goes in, its button showing from the first day: Rotem's answer (C42), over the
recommendation to hide it until it can work. Until the registration it says that Recon is not
registered with Google and calls nothing.
Behind the checks' feature stay the gates themselves and every door a check has into the
product's parts: the stand-in for Google and the one address on this machine it opens, the
bar left in the recording on purpose, the microphone made to seem gone, notifications held
back. What a check only reads of those parts stays beside them, unused by the product, under
one allowance at the top of `video/mod.rs`; something no build uses is still an error, since
clippy runs with the checks in.

### Consequences
The program is 1.2 MB heavier and wants nine more of Windows' libraries at its start, each
in every Windows 10; Media Foundation's three are still found late, so an N edition starts.
A start takes as long as before and it holds 0.2 MB more at rest. A recording in the user's
own store is skipped and left alone by a release from before it, so going back a release
loses none. `cargo build` with no feature is now the recording Recon: a probe that starts it
by mistake runs on the user's library, as before. Worth revisiting: the log the product
keeps holds nothing of a recording, so one that fails there leaves only the line on screen.

## 2026-12-31 · A smaller copy is drawn with coarser steps, never past a floor looked at by eye, and found in two passes at the most

### Context
Rotem picked the smaller copy as the next task (S5.14's first): a recording made light
enough for a place with a size limit. His three answers: it is asked for in the Export menu,
the one size is 25 MB, and a recording that cannot fit and stay readable is refused, with
the smallest it can be made, never made smaller and blurrier.

### Options
- **What makes it lighter.** Asking the encoder for a rate, which names the size ahead; or
  coarser steps, the way a recording is already drawn; or a smaller picture, which his third
  answer rules out.
- **How the copy that fits is found.** One pass at steps guessed from the recording's
  weight; passes until one fits; or the floor first and then one finer.
- **Where the floor lies,** and how "the smallest" is said for a recording far too long.

### Decision
By the assistant, inside his three answers, each on a measurement of 2026-12-31 over five
recordings of real pages.
- **Steps.** Asked for a rate, the card's encoder gave the same file for 700 and 500 kbit/s
  and the same again for 300 and 150, up to four fifths over what it was told; and at one
  weight its worst pictures were 5 dB further from the recording's than the steps'. Steps
  come out the same on every run and lighter with every step.
- **The floor is 28 for the key frames and 38 between,** where a recording has 15 and 26.
  Looked at, a window of 1920x1080 and a whole screen of 4096x1040, each a real page
  scrolled: text of twelve pixels reads while the page moves and when it rests. Six steps
  coarser between, it is ragged while it moves. At the floor a window came to half its
  weight and a whole screen to a quarter.
- **Two passes at the most.** The floor first: it says whether the recording fits at all,
  to the byte, and its copy is kept if nothing finer fits. Every step takes about the same
  share off, so what the floor came to says which finer steps should fit, and a second pass
  writes those; over the size, the floor's copy goes out. Guessed from the weight alone, a
  first pass missed too often to be the only one.
- **Far too long is said before anything is written:** a recording whose pictures would have
  to come under 15 hundredths of their weight, where the lightest of the five came to 22,
  is refused at once, with the two sizes its smallest lies between.
- **25 MB is 25 million bytes,** the smaller of the two things the words are taken to mean.

### Consequences
A copy is at best about half as heavy as a window's recording and a quarter of a whole
screen's, so 25 MB holds some six busy minutes of a window and under three of a whole
screen; the recordings Rotem makes, half an hour and more, are refused, and trimming or the
export to Drive is their way out. A pass takes 8 seconds for a minute of a window and 16
for a whole screen, and there are two. It cannot be stopped once begun, as a cut cannot.
The floor is one person's eye on two recordings, Rotem's still owed. While an upload runs
the Export menu does not open, so no smaller copy then. Worth revisiting: more sizes, which
are one constant and one menu line each; a lighter sound, 96 kbit/s being 0.7 MB of every
minute; and a recording made before 2026-12-27, whose key frames stand closer, which comes
out lighter than the rule expects and so a little coarser than it had to be.
