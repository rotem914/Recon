# Screen recording in Recon: the complete plan

Plan, version 3, 2026-12-26. Asked for by Rotem on 2026-09-20; version 2 was of 2026-09-21.
**Since 2026-12-31 recording is in every build of Recon,** at Rotem's word to go on to the
next task; the release of `fb3f0be` is the first that has it. The same day the first of
S5.14's items was built at his word: a smaller copy, under 25 MB, from the Export menu.
All six of its gates, S5.1 to S5.6, are built and closed, and their checks stay in the
checks build. The recorder (S5.7) and its sound (S5.8) are built and not ticked, the
recording as a document (S5.9) and its player (S5.10) are built and ticked, and choosing and
controlling (S5.11), getting it out (S5.12), the export to Google Drive (S5.16) and trim
(S5.13) are built and not ticked. What the six still owe is at their steps in Part 6.
**On 2027-01-01 Rotem let go of what the six still owed:** no more proofs of the
assistant's, the long run and the sound's among them; he runs Recon every day, and a bug he
finds is fixed when he finds it. The six are ticked at that word, and each step still lists
what was never proved. What is left to build is S5.14's list, each item at his word. The
README's known limits (S5.15) are written; its week of real recordings starts with that
release. Where a step below says "in the checks build", that is how it stood on its date.

**What version 3 changes, all of it from Rotem's words on 2026-12-26.**

- **The way in.** No shortcut of its own: in capture mode, after Ctrl+4, a plain click or drag
  takes a picture as today, and the same click or drag with Ctrl held records the area as
  video (D4, 3.13). Ctrl held there has had another job since 2026-09-22, so C22 is wanted
  first.
- **The bar.** Small, at the bottom of the screen, with the time counting up from 00:00,
  Pause, Stop and X (D5). That answers C11 and re-puts C9, C12 and C13.
- **Playing.** In the editor: play, moving along the timeline, volume. No notes and no
  elements on the video (D6), which re-puts trim and "annotate this frame" as C27.
- **Getting it out.** An easy export to Google Drive that gives back a share link (D7, 3.14,
  step S5.16), over the line that refused cloud upload and share links.
- **The engine, asked again.** Another assistant suggested FFmpeg. 3.12 is the check and its
  verdict: keep Windows' own encoders, with FFmpeg as the named exit. The call is C23.
- **Ideas around the feature,** asked for by him: Part 8.
- **Answered by him the same day, after reading it:** Ctrl's copy with Recon left down goes
  from Recon altogether (D8); Windows' own encoders (D9); and how the export looks and
  behaves (D10).

**Where this file stands.** It is a file of its own in `plans/` because Rotem asked for one.
It is Stage 5 of `project-os/Plan.md`: §3.10 there keeps video and GIF capture out of v1 and
that stands, and when Stage 5 starts relative to the daily-use release is his word. Part 14
of `project-os/Plan.md` was this plan's first draft, written before the research below. It is
superseded as a whole, not only where the two differ, and it says so in its first line. Its
calls R1 to R7 are retired: here a decided call is a D, an open call is a C, and a step is
S5.n, as every step in the main plan is named.

## How this plan was made, and how to read its claims

Eight readers worked in parallel: six on the technical ground (getting the frames, encoding,
surviving a crash, sound, playing the file, getting it out), one on Recon's own code, one on
how seven other recorders behave. Each of the six technical readers was then re-checked by a
separate skeptic who opened the documentation and the source code again and tried to refute
the claims; about forty corrections came back. The survey of other recorders and the map of
Recon's code were not re-checked that way. The finished draft was then read by four
reviewers, against the research, against the project's rules, as the engineer who must build
from it, and as Rotem; their seventy-nine findings are folded into this version.

**How version 3 was made, and what that is worth.** Eleven readers were started on
2026-12-26 for the engine, the licences, Google Drive, playing, other recorders and ideas.
Rotem stopped them before any had finished, to save their cost. What they had already
fetched was read back from their logs: a claim below marked [source] names its page in
Part 7, and one marked [source, by search] was found by a search and its page was not
opened. None of version 3 was re-checked by a skeptic, and no reviewer read it. The ideas in
Part 8 are the plan's own. Version 2's claims stand as they were and were not checked again,
except where this version says so.

Every technical claim carries one of three marks:

- **[source]** read in Microsoft's documentation or in the named project's source code.
- **[inference]** engineering reasoning, not confirmed by a source.
- **[untested]** needs a prototype on this machine to settle. The gates in part 6 exist for these.

The machine everything is judged on: Windows 11 Home 25H2, build 26200.9457, an NVIDIA
RTX 4090, an Intel i9-13900K, one Samsung display at 5120x1440 and 100%, HDR supported and
off, WebView2 153. Several checks cannot run on it, a Windows N edition, a remote desktop
host, a tall display; part 6 says for each what stands in.

---

# Part 1: what it is, as Rotem would use it

1. He presses the capture shortcut, Ctrl+4 today, as for any capture. Recording has no
   shortcut of its own (D4).
2. Choosing the area works exactly as a capture does today, his call: the screen freezes and
   dims, the window or the part of a window under the pointer is lit and a click takes it, a
   drag draws a free area, the zoom circle and the guide lines are there, Escape cancels, and
   an area stays inside one display. With nothing held, the click or the drag takes a picture,
   as today. With Ctrl held, pressed again after the shortcut, the same click or drag starts a
   recording of that area, and the overlay says so while Ctrl is down (D4, 3.13). The freeze
   is only for choosing and lifts when he lets go.
3. A thin outline stays around the area. A small bar appears at the bottom of the screen
   (D5) with the time at 00:00, Pause, Stop and X. Whether anything about the sound shows
   before the recording starts is C9. There is no count of three: it records at once (C12).
4. It records: the picture, the pointer, his voice and the computer's sound. The time on the
   bar counts up, and stands still while paused. The outline and the bar are never in the
   recording. The area cannot be moved or resized while recording, as in every recorder
   surveyed.
5. Stop on the bar ends it, and so does the capture shortcut pressed again, if C13 says so.
   Escape belongs to the application being recorded the whole time: Recon never listens for
   it once the area is chosen, because a walkthrough of an interface presses Escape to close
   that interface's menus. X on the bar throws the recording away for good, after one
   question (C7).
6. Recon comes forward with the recording on the timeline like a capture, its thumbnail
   carrying its length. After a short "finishing" state it is ready to play in the window
   where a picture would be: play and pause, a line of its whole length to move along, and
   the volume (D6). Nothing is drawn on it and nothing in it is edited.
7. Copy puts the recording on the clipboard as a file with a readable name. A paste into a
   folder attaches it. Slack, a chat and a mail are each tested by pasting, in step S5.12, and
   are not promised before that; each also has a size limit. Copy and Return works as it does
   on a capture. Save As writes a new MP4 and never writes over anything. Export to Drive
   uploads the recording to his own Google Drive and puts its share link on the clipboard
   (D7, 3.14).
8. "Annotate this frame" takes the picture on screen as a still and makes an ordinary
   document of it, with callouts, as Plan.md §3.5 already does for an animation. That the
   still is the exact frame he was looking at is what gate S5.5 proves. It is in the
   first version (C27).

## Nine things he should know before anything else

- **Claude does not take video at all.** Its upload list is documents and still pictures, and
  of an animated GIF it reads the first frame only [source]. So for Claude the useful output
  of a recording is stills: "annotate this frame" first, "copy the key frames" later (step
  S5.14). Searched again on 2026-12-26: Claude's documentation still has a page for pictures
  and none for video input [source, by search]; ChatGPT now lists video understanding on some
  of its plans [source]; Gemini takes video uploads [source, by search]. Each is still tested
  by pasting.
- **A clicked window is an area, not a window.** The recording takes the rectangle the window
  had at the click. If the window moves afterwards, the recording does not follow it. The
  Snipping Tool's window mode behaves the same way [source]. The Game Bar and OBS do follow a
  window, by recording the window itself and not an area of the screen; that is a different
  route from D2's and is not in this plan.
- **Anything wider than 4096 px is scaled down to 4096 across,** his call. On this screen that
  is the whole display and any window maximized on it: 5120x1440 becomes 4096x1152. An area up
  to 4096 across is recorded pixel for pixel. Shrinking to four fifths is the worst case for
  small text, so text in a scaled recording may be softer than on screen; gate S5.3 ends with
  him looking at a sample before the method is fixed. "Annotate this frame" gives the
  recording's pixels, so a still from a scaled recording is the scaled size, not the screen's.
- **Windows may draw its own yellow border** around the whole display while a recording runs.
  Recon asks for it to be left off. Whether Windows agrees on this machine is [untested] and
  is the first thing gate S5.2 reports, with whether the border is ever inside the file. A
  Windows setting or a company policy can force it on, and then no code removes it. On any
  Windows 10 it cannot be removed at all [source]. While any recording runs the pointer can
  also feel slightly heavier under load; that is Windows' doing [source].
- **Both sounds means one mixed track, and speakers mean echo.** His voice and the computer's
  sound are mixed as they are recorded and cannot be separated or rebalanced later; separate
  tracks would mean replacing the part that writes the file. With speakers playing, the
  microphone hears them and the file echoes; headphones avoid it, and the first version does
  not remove echo. A Bluetooth headset used as the microphone drops everything he hears to
  telephone quality while a recording runs; that is Bluetooth [source].
- **Locking the computer ends the recording at once,** on purpose, so the lock screen never
  lands in a client's file [source for the leak]. Recon keeps the display awake while a
  recording runs, so idle time cannot lock the session and end it by itself. A screen
  saver is held off as well, by a switch of its own (C30).
- **A recording that dies with the machine is recovered at the next start,** up to its last
  half second when Recon or a program under it crashes (S5.4, measured). After a power cut
  it is the last two or three seconds by design, and that one was not tried.
- **A Drive link needs Google's sign-in once, and a registration only he can make.** The
  first export opens his browser on Google's own page; after that it is one press. Before
  any of it, Google wants Recon registered in its console under his account, about ten
  minutes, once (C25, 3.14).
- **A link opened right after the upload may say the video is still processing,** and Drive
  plays at most 1920x1080 in the browser, whatever was uploaded [source]. The whole
  recording is what a visitor downloads.

## What the first version must have

Taken from what Snagit, the Snipping Tool, ShareX, ScreenToGif, Loom, CleanShot and the Game
Bar share, cut down to a designer recording interface walkthroughs with his voice:

1. The area chosen as a capture is, with Ctrl held (D4), its size beside the pointer as
   today, and a word on the overlay while Ctrl is down. An area smaller than 64 by 64 is
   refused with a word.
2. A recording that is never silent by surprise. The top complaint in every recorder's
   support forum is a walkthrough that turned out silent, or on the wrong microphone, found
   only afterwards. His bar has four things and none is about sound, so how Recon says it
   before the first frame is C9.
3. No count of three (C12), and his first words in the file, spoken the moment he lets go.
4. The outline, and the bar at the bottom of the screen (D5), never in the file; the tray
   icon showing that a recording runs.
5. Pause and resume, in one file, on the bar and on a key of its own if C1 keeps one. Six of
   the seven tools surveyed have pause, and ShareX's users asked for about five years before
   they got it. It changes how the recorder keeps time, so adding it later means rebuilding
   that part.
6. Stop on the bar, and on the capture shortcut if C13 says so, and Stop always works, even
   when the part that writes the video has failed.
7. Throwing a recording away, with X on the bar.
8. The pointer in the recording.
9. Thirty pictures a second, in an MP4 of the kind every browser and chat plays, one sound
   track.
10. At Stop, Recon opens with the recording kept and ready to play, with a line to move
    along and the volume (D6). Nothing needs saving.
11. "Annotate this frame", at the recording's full size (C27). Trim, built on 2026-12-31
    (S5.13): after a trim, Copy, Save As and an export take a moment, because the kept part
    is written fresh: 14 seconds for a minute of recording at 3840x1080 and 7.5 at
    1920x1080, on Rotem's card [measured, release build, made pictures].
12. Copy as a file, Copy and Return, and Save As with a date and time in the name.
13. Export to Google Drive, with the share link on the clipboard (D7).

And one rule over all of them: a failure in the middle, a full disk, a display unplugged, a
lock, ends the recording cleanly with what it has and says so. After sleep or a crash, at
worst it is recovered at the next start.

## What waits, in the order daily use is likely to ask for it

1. A smaller copy for places with a size limit. It is first because the limits bite early:
   GitHub's free plan stops at 10 MB, which is one busy minute or three still ones.
   **Built on 2026-12-31, for one size, 25 MB** (S5.14, C43 to C45). It holds some six busy
   minutes of a window and under three of a whole screen; a longer recording is refused.
2. Choosing a microphone other than Windows' default. Until then a wrong microphone means
   Cancel, changing Windows' default, and starting again.
3. The key frames copied as stills for Claude.
4. Rings on clicks or a highlight on the pointer, and a switch to keep the pointer out.
   **The rings were built on 2027-01-01** (S5.14, C21 and C54 to C57): a blue ring at
   every left click inside the area, on his screen and so in the recording. The switch
   that keeps the pointer out is not built.
5. A 16:9 lock with 1920x1080 and 1280x720 sizes. "The same area again". Restart.
6. A key that mutes the microphone mid-recording. A soft warning at one hour.
7. GIF export. Sixty pictures a second. Shown keystrokes. Sound as separate tracks.
8. Following a window that moves, by recording the window itself.

Part 8 holds the ideas Rotem asked for on 2026-12-26. None of them is in scope until he
picks it.

## What Recon refuses, each for a reason

- A webcam picture, a server of Recon's own, an account of Recon's own: Recon is local. One
  thing leaves the machine since 2026-12-26, at his press and never by itself: a recording
  exported to his own Google Drive, with its share link (D7).
- Drawing on the screen while recording, automatic zoom, backgrounds, a multi-track editor,
  cutting a piece out of the middle, joining recordings, noise removal, captions, summaries:
  that is a video editor, which this plan rules out here. Trimming the two ends is the only
  edit a recording gets.
- Streaming, background "record what just happened", scheduled recordings.
- Panels of video options: one quality that is right, picked by him once in gate S5.3.
- Switching Windows' notifications off while recording: there is no public way for a program
  like Recon to do it [source]. The README says to turn on Do Not Disturb by hand.
- Recording a protected film: Windows hands such content over as black, silently [source].
- Playing video files from outside Recon, unless C26 says otherwise. His rule that viewing a
  file never changes it is not touched by this feature at all: a recording is Recon's own
  file from its first byte, and no outside file is opened.

---

# Part 2: the calls

## Decided by Rotem, 2026-09-20

| # | The call | His answer |
|---|---|---|
| D1 | Sound | Both: his voice from the microphone and the computer's own sound. |
| D2 | Choosing what to record | Exactly as the regular capture works today. |
| D3 | An area wider than 4096 px | Scaled down to 4096 across, one file type that plays everywhere. |

## Decided by Rotem, 2026-12-26

| # | The call | His answer |
|---|---|---|
| D4 | The way in | In capture mode, after Ctrl+4: a plain click and drag exports the area as a picture, and the same with Ctrl held, pressed again after the shortcut, starts a video recording of the area. No shortcut of its own. |
| D5 | The bar | A small bar at the bottom of the screen: the time counting up from 00:00, a Pause button, a Stop button and an X. |
| D6 | Playing | In Recon's editor: play, move along the timeline, volume. No notes, no elements, nothing done to the video itself. |
| D7 | Google Drive | An easy export of the recording into Google Drive that gives back a share link. |
| D8 | Ctrl held today | He does not use the copy with Recon left down, so it is taken out of Recon and Ctrl is free. Answers C22. |
| D9 | The engine | Windows' own encoders, as 3.12 recommends. Answers C23. |
| D10 | The export, as he sees it | A button, Export, at the top right corner of Recon. A press opens a dropdown with Export to Google Drive. A press on that starts the upload, and the button shows loading until the upload ends. The link to the file in Drive goes to the clipboard by itself as soon as it can. When the upload ends, a Windows notification says so. |
| D11 | HDR | Not used and never switched on, his word on 2026-12-27: it does not look good on his screen. No clip is made for it at S5.2, nothing is built for it, and how a recording looks with it on stays unjudged. |
| D12 | Light before polished | His word on 2026-12-27: the recordings are for critique, comments and notes, for talking to people, and not to be videos of high quality. So what they weigh comes before how finely they are drawn. He would wait a minute or two after Stop for a lighter file; S5.3 found no use for it, since the card squeezes as well while it records (Part 5). |

## Open, each put as what he would see

The recommendation is the plan's. The answer is his. The first group changes how the
recorder is built and is wanted before any step; each later group is wanted before the step
named over it.

**Wanted first, before S5.1**

| # | The call | Recommended |
|---|---|---|
| C1 | **A key for Pause.** Answered by Rotem on 2026-12-26: no key. Pause is the button on his bar (D5), and reaching it with the mouse is fine. | Decided: the button alone. |
| C2 | **How long, and how much disk.** Answered by Rotem on 2026-12-26: no longest recording. His recordings run half an hour to an hour, two hours at the most, and he stops one himself or makes room first; the low-disk warning stays. Measured at S5.3 with the settings as they now are, sound included: an hour of a 1920x1080 area takes 0.2 GB standing still and 0.55 when it is busy throughout, and an hour of his whole screen 0.5 to 0.6 GB standing still and 1.8 with four columns of text scrolling at once for half of it. So two hours of his whole screen take 1 to 4 GB, and only the busiest come near the size Microsoft does not promise for the working file [source]. Gate S5.4 wrote, read and rewrote a working file of 5 GB, so nothing ends a recording at 4. | Decided: no limit, a low-disk warning. |
| C3 | **An area taller than 2304 px,** a display turned on its side. Not relevant to him, his word on 2026-12-26: his screen is 1440 tall. For other screens the plan keeps its recommendation: scaled down to fit, keeping its shape, until gate S5.3 shows a taller file plays. The 2304 comes from Microsoft's documentation of its player [source]. | Stands as recommended; nothing for him to see. |
| C4 | **Other people's code.** Answered by Rotem on 2026-12-26: everything is written anew and is Recon's own. Nothing is built on what other people wrote for their recorders, since bugs or something malicious can hide there; those projects are read for the idea only (3.11). The libraries Recon already stands on were not what he was asked about. | Decided: written anew. |
| C22 | **What Ctrl held does in capture mode.** Answered by D8: the copy with Recon left down by Ctrl held, his ask of 2026-09-22, is taken out, and Ctrl held records. The checkbox Show Recon after a screenshot, in Settings since 2026-09-27, stays exactly as it is: he wants it, his word on 2026-12-26. | Decided. |
| C23 | **The engine.** Answered by D9: Windows' own encoders. FFmpeg stays the named exit of 3.12, taken only at his word. | Decided. |

**Wanted before the engine, S5.7**

| # | The call | Recommended |
|---|---|---|
| C5 | **The microphone is pulled out mid-recording.** Answered by Rotem on 2026-12-28, in his words "carry on and notify": the picture and the computer's sound carry on, he is told the microphone is gone, and his voice rejoins if it comes back. The bar says so. Whether he is told in a second way as well, one he cannot miss, is put to him when the bar is built, S5.11. | Decided: it carries on, and he is told. |
| C6 | **A lock, or the display arrangement changing, mid-recording.** Answered by Rotem on 2026-12-28: the recording ends at once, with what it has. Both are moments when the wrong picture can land in the file [source], so carrying on was not offered. | Decided: it ends. |
| C7 | **Throwing a recording away.** A button on the bar. Answered by Rotem on 2026-12-28, the other way from the plan's recommendation: the recording is gone for good, and that is why Recon asks once first. So it is the one act of the recorder that Ctrl+Z does not take back (3.7). What the recording does while the question stands, and the question kept out of the picture as the bar is, are S5.11's to settle. | Decided: gone for good, asked once. The plan had recommended the trash. |
| C8 | **A recording recovered after a crash.** Answered by Rotem on 2026-12-28: it simply appears on the timeline at the next start, marked as recovered, and Recon asks nothing. | Decided: it appears, marked. |

**Wanted before the sound, S5.8**

| # | The call | Recommended |
|---|---|---|
| C29 | **The computer's sound and the speakers' volume.** Found at S5.6: what Recon records of the computer's sound is as loud as Windows' volume lets it be. With his speakers at 22%, as he had them on 2026-12-28, a video's sound or a notification lands in the recording about a fourteenth as loud as it was made, beside his voice at full. Answered by Rotem on 2026-12-29: as it was made. Recon undoes the volume, so the computer's sound is recorded as loud as it was made, wherever the speakers stand. | Decided: as it was made. |
| C30 | **A screen saver while a recording runs.** Found on 2026-12-29: his screen saver starts after two minutes without a touch, asking Windows to keep the display on does not hold it back, and a recording went on and recorded the screen saver. Answered by Rotem on 2026-12-29: held off. From the release to the end Recon switches Windows' screen saver off, and back on when the recording ends. Set aside: the recording ending there, as a lock ends it; and the recording going on with the screen saver in the file. | Decided: held off. |

**Wanted before the interface, S5.11**

| # | The call | Recommended |
|---|---|---|
| C9 | **How Recon says the sound is on.** Answered by Rotem on 2026-12-30, the other way from the plan's recommendation: two small switches and a live level on the bar, as version 2 had them. Each switch remembers how he left it and is thrown while a recording runs. A sound that is switched on and cannot be had, and a microphone that is on and gives nothing at all for three seconds, are said for a moment where the time is. The recommendation was two switches in Settings and a word on the bar only when something is wrong. | Decided: switches on the bar. Settings gains no row. |
| C10 | **Recon's own window.** Answered by Rotem on 2026-12-30: it stays where it is, as after a capture, and comes forward at Stop. The other was that Recon steps out of the way when the recording starts and returns at Stop. | Decided: it stays, and comes forward at Stop. |
| C11 | **Where the bar sits.** Answered by D5: at the bottom of the screen. The plan adds only what he did not say: the bottom middle of the display the area is on, above the taskbar, and it can be dragged aside when it covers something he needs to see. It is never in the file, wherever it is. | Decided. The dragging is the plan's and his to veto; its look is his, from the design system or a spec. |
| C12 | **The count of three.** Answered by Rotem on 2026-12-26: no count, and no switch for one. He turned Snagit's off because it annoyed him: he presses record and starts talking at once. So the first words must be in the file (3.4). | Decided: no count. |
| C13 | **The capture shortcut pressed during a recording.** Answered by Rotem on 2026-12-30, the other way from the plan's recommendation: it takes a still capture in the middle of the recording, whose freeze and dimming are then in the video. Ctrl means nothing in that capture, since a recording never starts while one runs. The recommendation was that it stops the recording. The picture is copied and Recon is left where it was, the path of Show Recon after a screenshot unchecked, so that Recon does not come up over what is being recorded (C35). | Decided: a picture. |
| C14 | **The record shortcut at first.** Retired by D4: recording has no shortcut of its own, and the tray needs no Record item. | Retired. |
| C15 | **The keys while a recording is shown.** Space plays and pauses; the left and right arrows move along the line by five seconds; the up and down arrows change the volume and M mutes; `[` and `]` step one frame, as they do for an animation today; Ctrl+C copies the file; Ctrl+Enter copies and returns; Ctrl+S is Save As; Page Up and Page Down walk the timeline as today. The recording is always fitted to the window, with no zoom or pan in the first version. | Decided: as written, by Rotem on 2026-12-30. Built at S5.10, but for the three that copy and save, which are S5.12's. Over a recording M mutes, so the ruler has no key there. |
| C33 | **The outline's look.** Answered by Rotem on 2026-12-30: the capture's light blue, the one its dashed line has, around the area being recorded, as one even border and not a dashed one. Built in `#00B9F7`, solid. Its width is not stated: 2 px, the scrolling capture's frame's, until he says. | Decided: light blue, solid. The width is provisional. |
| C34 | **The bar's look.** Answered by Rotem on 2026-12-30: a pill, elegant and clean, in the brand's blue, its icons white. Built in the logo's blue, `#2D41D7`, with the design system's white, `#F2F2F2`. Everything else is the scrolling capture's bar's and provisional until he says: 56 px tall, 40 px buttons, its text in the magnifier's face, 24 px over the taskbar. | Decided: a blue pill, white icons. The sizes are provisional. |
| C35 | **A picture taken while a recording runs (C13): where it goes.** Answered by Rotem on 2026-12-30: copied to the clipboard, in the timeline, and Recon left where it was. The other was that Recon comes up on the picture as after any capture, over what is being recorded, and is in the video. | Decided: copied, Recon stays down. |
| C36 | **A second way to be told the microphone was pulled (C5).** Answered by Rotem on 2026-12-30, in two steps. First a Windows notification; then, told that Windows' own would be in the video where the area covers the screen's bottom right corner and is hidden by Do Not Disturb, Recon's own notice: a small blue pill like the bar, at the bottom right, never in the video. It stays until the microphone is back or it is pressed away. Its words and sizes are provisional. | Decided: Recon's own notice. |
| C37 | **The tray while a recording runs.** Its menu opens on Pause and Stop. 3.10 also names a second icon for the recording state, which is a drawing only he can give. | Open. The usual icon for now. |
| C31 | **How "annotate this frame" is started.** Answered by Rotem on 2026-12-30, the other way from the plan's recommendation: by picking a tool. The tools' sidebar stays beside a recording, and a pick makes the picture the player shows an ordinary document with that tool in hand, as a pick over an opened file starts its annotation. The recommendation was a button on the player's bar. | Decided: by picking a tool. |
| C32 | **The look of the player's controls.** Answered by Rotem on 2026-12-30: built from Recon's own parts, as plain as it can be made, and his to restyle once he sees it. | Decided: provisional, his to restyle. |
| C39 | **The trim's handles.** Answered by Rotem on 2026-12-31: a frame. The kept part of the player's line stands in a thin frame in the brand's blue, as on a phone, and its two sides are the handles. The others were two thin bars, the plan's recommendation, and two dots. Built in `#2D41D7`. Everything past that word is provisional: 2 px above and below, 4 px sides, 4 px corners, the cut ends of the line dimmed, the frame around the whole line until it is trimmed. | Decided: a frame, the rest provisional. |
| C40 | **Which length a trimmed recording shows.** Answered by Rotem on 2026-12-31: the kept length, in the player's two times and on the timeline's label; the status line follows them. The line itself stays the whole recording, so a trim can be widened again. The other was the whole length. | Decided: the kept length. |
| C41 | **The clipboard after a trim.** Found on 2026-12-31, building S5.13. At his own Stop the whole recording goes onto the clipboard by itself (C16). Trimmed after that, the clipboard still holds the whole one until he copies again, so a paste sends what he cut away. (a) Recon copies the cut by itself after every trim, which costs the cut's seconds each time. (b) A trim takes the whole copy off the clipboard and says so. (c) A line says the clipboard still holds the whole recording. | (b): nothing he cut away leaves by a paste, and no wait he did not ask for. Open. |

**Wanted before getting it out, S5.12**

| # | The call | Recommended |
|---|---|---|
| C16 | **After Stop.** Answered by Rotem on 2026-12-30, `At Stop`: the recording is on the clipboard at once, as a capture is today. It costs a copy written to the disk at every Stop until it is swept, and whatever was on the clipboard is replaced. Only his own Stop copies: a recording that ended by itself, or was thrown away, leaves the clipboard as it was. The other was to copy only when he presses Copy. | Decided: at Stop. |
| C17 | **It plays by itself at Stop, or waits for Space.** | Decided: it waits, by Rotem on 2026-12-30. A recording that starts talking the moment it opens is a surprise. |
| C18 | **The name of a copied or saved file.** `Recon 2026-09-21 14.32.mp4`; or with the recorded window's title in it. | The date and time only. A window's title can carry a client's name into a file he forgot he sent. |
| C19 | **A copied recording in Windows' clipboard history (Win+V) and its synced clipboard.** Kept out; or allowed, as his captures are today. | Kept out, since a client's screen is on it. The same question for still captures is not changed here; it goes to the Backlog at his word. |
| C20 | **How long a deleted recording stays in Recon's trash.** Thirty days like captures; or a shorter stay, since a recording of a client's screen is heavier to keep than a picture. | The same thirty days. |

**Wanted before the Drive export, S5.16**

| # | The call | Recommended |
|---|---|---|
| C24 | **Who can open a Drive link.** Answered by Rotem on 2026-12-30: anyone who has the link can watch, with no sign-in, and Recon says "anyone with the link" at every export. On an account that forbids such links the recording still goes up, and Recon says its link opens only for people he adds. The other was a link that opens for nobody until he adds people in Drive. | Decided: anyone with the link. |
| C25 | **Whose registration at Google.** Google lets an app into Drive only under a registration in its console. For now it can only be his: his Google account, a project, the Drive switch on, a client of the kind "Desktop app", about ten minutes, once; the steps come with S5.16. At the public release, every user brings their own the same way; or Recon ships his, which puts his quota and Google's review of the app behind every stranger's upload. | His own now; at the release, everyone their own, with the steps in the README. The largest open tool of this kind is retiring its shared registration during 2026 [source]. |
| C28 | **Where Export shows.** Answered by Rotem on 2026-12-26: only while a video is on screen. He does not share pictures through Drive, and for now Recon is built around his own needs. For a picture the button is not there. **Changed by Rotem on 2026-12-31** (C50): the button is there always, over a picture too, since its menu now holds the history of exports. A picture still cannot be exported. | Changed: always there (C50). |
| C38 | **The Export button's look.** Answered by Rotem on 2026-12-30: built from Recon's own parts for now, a window button like Settings and beside it, with a plain dropdown; he restyles it later. The other was to wait for his spec before drawing it. | Decided: Recon's own button, provisional. |
| C42 | **The Export button before Google is connected.** Asked on 2026-12-31, when recording went into his everyday Recon: nothing can be sent until he makes the registration (C25). Answered by Rotem the same day, the other way from the recommendation: he sees the button already, and a press says that Recon is not registered with Google yet. The other was no button until the day it is connected. | Decided: the button, already. |
| C43 | **Where the smaller copy is asked for.** Answered by Rotem on 2026-12-31: in the Export menu, a line under Export to Google Drive. The other was a key, Ctrl+Shift+C, with the size picked once in Settings. | Decided: the Export menu. |
| C44 | **Which sizes.** Answered by Rotem on 2026-12-31: one, 25 MB, the limit of a mail in Gmail. Offered beside it and not taken: 10 MB (GitHub), 100 MB (Teams), 5 MB (Notion's free plan). | Decided: 25 MB alone. |
| C45 | **A recording too long to fit the size and stay readable.** Answered by Rotem on 2026-12-31: Recon says so. Nothing is copied, and a line says the smallest the recording can be made. The other was a picture made smaller and blurrier until the file fits. | Decided: it is refused, with the smallest it can be made. |
| C46 | **The trim's frame, always there or switched on.** Asked by Rotem on 2026-12-31, after his first days with it: the sides that trim are not to be lit all the time. A trim button stands at the bar's right end, after the sound button, and the frame is there only while it is switched on. | Decided: a button at the bar's right end. Its icon is provisional. |
| C47 | **A trimmed recording's line with trim switched off.** Answered by Rotem on 2026-12-31: the line is the kept part alone, as if the recording were that long; the cut ends show again when trim is switched on. The other was the whole line with its ends dimmed and no frame. | Decided: the kept part alone. |
| C48 | **When a trim is kept.** Answered by Rotem on 2026-12-31, in his own words in place of the options: a small button named Save comes in at the right of the player's line. Asked then what becomes of a change he did not save, when he presses the trim button again or goes to another recording: it is dropped. So a side carried is nobody's until Save, where S5.13 kept every drag at once. | Decided: Save keeps, leaving drops. |
| C49 | **The volume.** Asked by Rotem on 2026-12-31, with C46: the volume's line is not to stand open on the bar. It opens upward from the sound button, as a tooltip does, while the pointer is over the button or the line; a press on the button still mutes. The other was to open it by a press, with muting left to the M key. | Decided: it opens upward, on hover. |
| C50 | **A history of exports.** Asked by Rotem on 2026-12-31, the evening of his first export: a press on the Export button also shows the exports made, and their links can be copied again. Asked where it is reached: always. So the button stays over a picture too, where its menu is the history alone (C28 changed). The other was only over a video. | Decided: always. |
| C51 | **How many it lists.** Answered by Rotem on 2026-12-31: all of them, twenty showing and the rest scrolling inside the menu. The other was the last ten. | Decided: all, twenty showing. |
| C52 | **The Export button's icon.** Asked by Rotem on 2026-12-31: a cloud. Built as a cloud with an arrow going up into it, 16 px where the window's own icons are 10, so that it reads as a cloud. | Decided: a cloud. |
| C53 | **Sign out and the history.** Answered by Rotem on 2026-12-31: after Sign out the history is still in the menu and its links still copy, since the files stay in his Drive. The other was to empty it. | Decided: it stays. |
| C54 | **Where a click ring shows.** Answered by Rotem on 2027-01-01: on his screen too, as he clicks, so the recording shows exactly what he saw. The other was only in the video, his screen left clean, which needs drawing into the recording's pictures. | Decided: on screen too. |
| C55 | **Which presses get a ring.** Answered by Rotem on 2027-01-01: the left click only. The others were left and right alike, and left and right in two colours. | Decided: left only. |
| C56 | **The ring's colour.** Answered by Rotem on 2027-01-01: Recon's blue, #2D41D7. The others were yellow, and white with a dark edge. | Decided: Recon's blue. |
| C57 | **How the rings are switched on.** Answered by Rotem on 2027-01-01: a switch in Settings, on until he switches it off. The others were the same switch off at first, and always on with no switch. | Decided: a switch, on. |

**Wanted with C9 to C15, before the interface, S5.11**

| # | The call | Recommended |
|---|---|---|
| C26 | **Video files that are not Recon's recordings.** "Play in the editor" is read here as: what Recon recorded plays in Recon. The other reading: an MP4 opened from Explorer, or dropped on the window, plays there too, as a picture opens today. | Recordings only, in this stage. The day outside videos come in, his rule that viewing a file never changes it covers them as it covers pictures. |
| C27 | **Trim, and "annotate this frame".** Answered by Rotem on 2026-12-26: they are split. "Annotate this frame" is in the first version: a paused frame, at the recording's own full size, becomes an ordinary document with all the notes tools. Trim waits. It was built on 2026-12-31, at his word to carry on to the next step (S5.13). | Decided. |

**Wanted after the first version**

| # | The call | Recommended |
|---|---|---|
| C21 | **Click rings.** Whether he uses Snagit's pointer highlight or click animation today. If yes it moves up to right after the first version; it has to be drawn into the picture, which is a different mechanism from everything else here. **Answered by Rotem on 2027-01-01:** build them. His own words gave the look: the ring shown, a copy of it growing outward in a fade, an echo, and the ring coming in with a jump, the easing known as back out. | Decided: built. |

---

# Part 3: how it is built

References to "Plan.md" mean `project-os/Plan.md`; a bare section number means this file.

## 3.1 The boundaries

**The pixels never pass through the page while a recording is made.** Plan.md part 5's split
holds: the host records, converts, encodes, stores, copies and saves. The page draws the
controls it is asked to and plays the finished file.

**One stated exception, bounded.** Playing the file in a `<video>` means the web view decodes
the H.264, which Plan.md part 5 forbids for pictures. The exception is playback of Recon's own
finished file and nothing else. A still never comes from the page: "annotate this frame" is
decoded by the host from the file, so "no picture is born in the renderer" stands.

**Four settled decisions are amended, and each step that does so closes with a Decisions
entry naming the one it amends:** "One native decode route, and the original never enters
the web view" (the exception above, S5.5 and S5.10); "The web view's security posture" (one
media address added to the content policy: decided at S5.5, written into the product's
configuration with the player, S5.10); "The clipboard is published by the host in
three formats" (a file as a fourth kind, S5.12); "The store: one folder per document"
(a new kind of source, S5.9).

**The still capture is not changed,** the overlay included. It stays one GDI copy of the
virtual screen, and Plan.md part 8's rule that a second STILL path is earned by a failure
stands. Video is a different job, and the measured figure says why: that copy takes 41 to
50 ms in a release build on this screen (Plan.md part 11), twenty to twenty-four pictures a
second at best with the processor doing all of it. The recorder is a sibling of
`CaptureSource`, which `host/src/capture/mod.rs` already expects in its header, in a module of
its own. `Frame`, a block of RGBA in memory, is the wrong currency for textures on the
graphics card and is not stretched to carry them.

**No codec and no encoder is shipped.** H.264 and AAC are encoded by what Windows and the
graphics driver provide, so the open-source release carries no patent-encumbered library and
no licence question [inference]. The cost is total dependence on the user's Windows and
driver, and 3.10 lists where that bites. That inference was checked on 2026-12-26, when
Rotem asked about FFmpeg (3.12): the licence allows an FFmpeg built without its GPL parts
beside Recon, and what shipping one would bring is the patents on H.264, which have not all
run out, and 81 MB or more. So a later contributor does not "fix" recording by bundling
FFmpeg or x264: FFmpeg comes in only as 3.12's named exit, at Rotem's word (C23). The
rewriter of the MP4 container in Recon's own code, which S5.4 called for, is container code
only and stays clean.

## 3.2 Getting the frames

Windows.Graphics.Capture, per display.

- `CreateForMonitor` through `IGraphicsCaptureItemInterop`, from an ordinary program with no
  package identity, no picker and no consent window [source]. The overlay returns a desktop
  rectangle inside one display and nothing else, so the recorder finds the display with
  `MonitorFromRect` and turns the rectangle into that display's own pixels through
  `capture/coords.rs`, the one conversion, and nowhere else.
- **The floor for recording is Windows 10 2004,** not the 1903 the capture call itself needs:
  the flag that keeps Recon's own windows out is a black box in the file before 2004, and the
  pointer switch arrives with it [source]. On any Windows 10 the yellow border cannot be
  removed, because the switch exists only from build 20348 [source]. The README says both.
- A frame pool made with `CreateFreeThreaded`, two or three buffers, BGRA8, on a Direct3D 11
  device created on the adapter that drives that display, with BGRA and video support and
  `ID3D11Multithread::SetMultithreadProtected(TRUE)`. With the Sink Writer hosting the encoder
  that last call is mandatory, since its threads and the pool's thread share the device
  [source]; the closest reference recorder omits it because all its work sits on one thread.
  A texture cloned from a frame's description has its `MiscFlags` zeroed [source].
- The handler does three things only: take the frame, copy the area into a texture the
  recorder owns, let the frame go. Anything slower starves the pool and Windows skips frames;
  the API's owner says so [source]. Nothing is freed inside the item's `Closed` handler [source].
- One recorder thread that lives as long as the process. After a recording it is never torn
  down: closing the capture and then leaving the thread's COM apartment, or unloading
  `graphicscapture.dll`, crashes about one run in ten in FFmpeg's use of the same API, open
  since 2025 [source]. The DLL is pinned, and the file is closed BEFORE the capture is, so a
  hang or crash in the teardown can never cost the recording. A tray program records many
  times in one run, so S5.7 proves thirty recordings in one process.
- The pointer is in the frames by a switch, from Windows 10 2004 [source].
- **The yellow border.** Microsoft's page describes turning it off for packaged apps only.
  Three programs ask for borderless access before setting the switch, the API owner's own
  unpackaged Rust tool, OBS, and the mirror window of PowerToys ZoomIt, whose source says the
  request "is granted without a prompt for desktop apps" and that the switch does nothing
  until it completes; four others, ZoomIt's own recorder among them, never ask [source].
  Whether the request is needed is unresolved and is S5.2's. Recon makes the call, off the
  window's thread because it blocks, and treats an error as harmless; the reference tool's
  form panics on an error and is not the pattern. Windows 11 also has a setting, "Let desktop
  apps turn off the screenshot border", with a company policy behind it: when that is off the
  border stays and no code removes it, so the plan owes a help line, not a bug hunt [source].
  The border is also reported to come back after a resolution change, an open bug [source].
- **A still screen sends nothing.** On Windows 11 24H2 and later a frame arrives only when
  something changed [source]; before 24H2 the opposite bug existed and frames could pour in at
  the display's full rate with nothing changing [source]. So the file is never driven by frame
  arrival. 3.4's pacer is, and it discards surplus frames as well as filling gaps.
- **`MinUpdateInterval` is not set at all in the first version.** On 24H2 and later the
  default is already a cap near sixty a second [source]. A non-zero interval, or a starved
  frame pool, together with a topmost window kept out of the capture, which is exactly Recon's
  bar, stopped frames arriving for some applications on 25H2. The API's owner reproduced it,
  and the reporter says it is gone after KB5086672, builds 26100.8117 and 26200.8117 [source].
  This machine has the fix. An open-source user on an older build does not, which is the
  second reason the handler never holds a frame.
- **HDR.** With Windows' HD colour on, a BGRA8 pool gives clipped, washed-out frames; OBS and
  FFmpeg switch to a wider pool and tone-map it themselves [source]. The first version reads
  the display's state at start, records the standard-range view, says so once, and logs it as
  the still capture does (F61). A change of HDR state or of frame format mid-recording ends
  the recording. How it looks on this panel is [untested] and stays so: Rotem never has HDR
  on (D11), so S5.2 made no clip of it. The wider pool with a tone map is the named later
  fix, for whoever does. **Found at S5.15:** a recording never says that HDR is on. The log
  has it from the capture's own freeze, and no line reaches the person; and that a change of
  HDR ends a recording rests on Windows' notice of a changed display and was never tried.
  The README claims neither.
- **What ends a recording at once** (C6), each a privacy matter as much as a technical one:
  the session locks, because the lock screen can sometimes land in the frames [source]; the
  display arrangement changes, because a capture has briefly delivered the OTHER display's
  picture at that moment, an open bug [source]; the capture item closes; the graphics device
  is lost; the HDR state changes. The notice of a lock arrives after the lock, so the file is
  cut back by a stated few hundred milliseconds rather than trusted. Sleep and a display
  powering off are [untested] and are treated the same way. Recon asks Windows to keep the
  display on while a recording runs [inference, checked in S5.7].
  **A screen saver is another matter (C30, 2026-12-29).** That asking does not hold one
  back [measured: his came on forty seconds into a recording that was asking, and the
  recording went on with the screen saver in it]. So from the release to the end the
  recorder switches Windows' screen saver off, and back on at the end, pauses included
  (`saver.rs`). The switch is for the sign-in only: what the person chose in Windows is
  never written to, and it is read again before the screen saver is switched back on, so
  one the person turned off in the meantime stays off, and one set by a rule for the
  computer is always put back. A note beside the working file says a recording switched
  it off, written before the switch; a recording that dies in the middle leaves the note,
  and the next start puts the screen saver back when it proves the file (3.6). Until that
  start, or the next sign-in, a computer whose Recon died while recording starts no
  screen saver: the price of holding it off, and the same as other recorders pay. A
  screen saver that locks is held off with the rest, as the display kept awake already
  keeps the session from locking by itself. [untested: a screen saver set by a rule for
  the computer, which Windows may not let a program switch off at all.]
  **As S5.7 built it:** Windows tells windows and not programs, so the recorder has one
  window nobody sees, on a thread of its own, and every one of these reaches it there
  (`host/src/video/watch.rs`). A session taken off the screen, as a second user or a remote
  connection takes it, counts as a lock. A changed display is told twice over, by Windows'
  notice and by a frame that no longer holds the area. The cut for a lock is half a second,
  fifteen pictures to the picture, and where it falls is written beside the working file
  before the file is closed, so a recovery at a later start cuts there too. The request
  that the display stay on is made at the release and withdrawn at the end; on this machine
  something else was asking for the same at the time, so Windows' own figure could not show
  the recorder's part apart from it (Part 5).
- **What it cannot see, said in the README:** the consent prompt's secure desktop, true
  exclusive-fullscreen games, protected video (black, with no warning). Inside a remote
  desktop session frames arrive at forty to fifty a second [source]. And one side effect:
  while any capture session runs, Windows draws the pointer in software system-wide, still
  true in 2026, a fix promised [source].
- **Access refused.** Creating the session can fail with "access denied" although the API says
  it is supported, because of Settings, Privacy, "Screenshots and video recording", or a
  company policy [source]. Recon says that in words and points at the setting.

**The fallback if gate S5.2 refuses this route:** Desktop Duplication, which then IS the first
version's route. It honours the keep-out flag too, by field report [source], and costs drawing
the pointer by hand, handling lost access, a limit of four clients, and rotation.

## 3.3 Converting, scaling and encoding

- **Recon does the conversion itself,** with the Direct3D 11 video processor: the BGRA area
  becomes an NV12 texture on the card, scaled in the same pass when D3 applies. The Sink
  Writer's hidden converter is not relied on: the one shipping library that uses it carries a
  fallback for when the Sink Writer refuses the input [source], and whether it runs on the
  card at all is undocumented.
- **The conversion is limited range, 16 to 235, with the BT.709 matrix, set explicitly.**
  Limited range is what every player assumes for a file with no tag [source]. The closest
  reference recorder converts with BT.601 through two magic numbers, 17 and 33, which are not
  carried over; 21 is BT.709 limited [source]. Whether NVIDIA's driver honours those bits
  exactly is [untested], and a mismatch shows as washed-out or crushed contrast, so S5.3
  checks that pure black and pure white come back as 0 and 255.
- The driver's "automatic processing" on the video processor is switched off. Left on, the
  NVIDIA control panel's video settings, edge enhancement, noise reduction, dynamic range, can
  change the pixels of text [source].
- **The scaled case is a shrink to four fifths, the worst case for text, and Recon does it
  itself.** S5.3 measured what NVIDIA's video processor does: the plainest filter there is,
  two neighbours weighed at each place, with the colours taken from single pixels, so text of
  12 px came out uneven and tinted. So a small shader shrinks first, across and then down, by
  Catmull and Rom's cubic curve made as much wider as the picture gets smaller, and the video
  processor converts one to one. Small letters are even and grey, and what moves takes a
  quarter less of the file. It is used only when scaling (`project-os/Decisions.md`,
  2026-12-27). Rotem's eye on it is owed.
- Each frame in flight gets its own texture from a small pool, because the encoder keeps its
  inputs alive; one reused texture corrupts frames [source]. The device context is flushed
  before a texture is handed over: Chromium's source says NVIDIA's encoder "may not see the
  data" otherwise [source].
- **Sizes.** H.264 wants even numbers. An odd area loses its last column or row rather than
  gaining a black one that was never on screen. The floor is 64x64: Chromium decodes in
  hardware only from there and Microsoft's decoder starts at 48x48 [source]; NVIDIA's encoder
  minimum is reported near 145x49 and measured at 146 across, so a picture under 256 px on a
  side goes through Windows' own encoder, which takes 64x64 (S5.3). The width ceiling is D3's. The height ceiling of 2304 is the plan's,
  from Microsoft's decoder page, and is C3. NVIDIA's H.264 encoder is reported capped at
  4096x4096 on every generation, this card included; that figure is from secondary sources and
  the only authority is the encoder refusing the type [untested], which is fine since Recon
  never asks for more.
- **The level.** Microsoft's own decoder is documented up to level 5.1 [source]. The rate is
  capped from the output size by `floor(983040 / (ceil(w/16) * ceil(h/16)))`. At thirty a
  second everything up to 4096x1440 fits, and so does a 2160x3840 display on its side; only
  4096x2304 itself goes past, and is capped at twenty-six. The encoder picks the level by
  itself, and too high past 2160 rows, where Recon states it (S5.3). Whether real players
  refuse 5.2 is [untested], and nothing asks it of them.
- **The encoder is hosted by the Sink Writer,** NV12 in and H.264 out, hardware transforms
  allowed, the same Direct3D device. That gives one writer for picture and sound, and the
  AAC encoder for free. That it also falls back to software by itself on a machine with no
  hardware encoder is an [inference]; the software encoder fed textures would need each frame
  read back to memory, so S5.3 forces it and reports whether it holds thirty a second at
  4096x1152 on this processor. That matters twice, because the software encoder is also the
  only exit if NVIDIA's output fails the pixel check: both alternatives below use the same
  NVIDIA encoder. The alternatives: driving the encoder by hand and using the Sink Writer as a
  muxer only, which is what the API owner's recorder does and which pins the encoder to the
  right adapter with `MFTEnum2` [source]; or `Windows.Media.Transcoding`, which most reference
  recorders use, does the conversion, the encoding and the AAC inside, and gives up control of
  quality, key frames and colour [source].
- **Every setting is set and read back.** No default can be assumed: the documented ones
  belong to Microsoft's software encoder, and the one dump of NVIDIA's shows different ones
  [source]. Set: High profile, a step stated for each kind of picture, below, no B-frames (so the order frames
  are decoded in is the order they are shown in, which trim and stepping both lean on), CABAC
  on, low-latency mode explicitly off, because Microsoft's software encoder otherwise stays in
  its lower-quality slice mode [source]. The B-frame count must reach the encoder before its
  output type is set, so it goes in through the input type's encoding parameters [source].
  Reading a setting back does not show what is in the file, so S5.1 builds a small box walker
  that prints, from the file itself, the profile and level, the colour description, whether
  B-frames exist, and the time base. The name of the encoder actually loaded is logged.
- **How finely it draws is said in H.264's own steps, 0 to 51 and less is finer: 15 for the
  key frames and 26 between them, Rotem's pick from the samples on 2026-12-27.** Fifteen is
  the last step at which the format leaves a key frame alone; from sixteen on it smooths each
  of them across its blocks' edges, and a still page flickered at every one, at a "quality" of
  100 too (Part 5). The setting is `AVEncVideoEncodeFrameTypeQP`, which a
  certified encoder has to take; one that has a single step for every picture takes
  `AVEncVideoEncodeQP` in its place [source: Microsoft's pages on both]. "Quality" is not
  used: 70 of it was step 24 in Windows' own encoder, and NVIDIA's does not say what it made
  of it.
- **Key frames by the clock, not by count, and five seconds apart.** The encoder's spacing is
  counted in frames, a hundred and fifty of them at a constant thirty. While nothing moves the
  key frames are nearly the whole of the file, and nothing that is seen hangs on their spacing
  any more, so with D12 they went from two seconds to five: a third off a busy minute, three
  fifths off a still one. A click on the timeline then shows its picture within an eighth of a
  second at 1920x1080 and a quarter for his whole screen, at the worst, in Edge on this
  machine; ten seconds apart it was a quarter and a half (Part 5). S5.5 timed it once more in
  the web view, from the ranged address: 122 ms and 264 to 272, the same. And by dragging,
  which does hang on the spacing: a hand moved along the line is shown about eighteen pictures
  a second of a 1920x1080 recording and seven of his whole screen, where places to start from
  two seconds apart gave thirty-three and eighteen. That is the five seconds' price, his to
  feel when the line exists (S5.10), and what a drag shows meanwhile is that step's to design.
- **The card takes its time:** `AVEncCommonQualityVsSpeed` at 100. It takes an eighth off a
  busy minute and is still several times faster than thirty a second. Windows' own encoder keeps its
  default, since there it is the processor's time.
- **No pass over the file after Stop.** It was tried, since Rotem would wait for it (D12): an
  hour takes the card six minutes at 1920x1080 and twelve for his whole screen, and comes out no
  lighter than the same settings used while recording: six per cent heavier the one, four
  lighter the other. Among the newer formats, tried while recording, HEVC gave a twentieth at
  the same looks. AV1 gave a third off a busy minute at 1920x1080 and a tenth off his whole
  screen, and does not open for everyone, which D3 rules out; it is the exit to take if a
  lighter file is ever worth that. Fifteen pictures a second in place of thirty made the file
  heavier: what scrolls then jumps too far from one picture to the next to be followed.
- **The colour tag is an open problem, named.** A file with no colour tag is guessed at, and
  the guesses differ: Chromium reads untagged video under 720 px tall as BT.601 and above as
  BT.709; mpv switches on width as well; Windows' own player is reported to assume 601 even
  for HD [source]. Most area recordings are under 720 tall. Only a real tag in the file gives
  the same colour everywhere, and whether NVIDIA's encoder writes one when asked is
  [untested]; Chromium's source warns that hardware encoders often write "unspecified" and
  that setting the attributes can break some. S5.3 measures it. If no tag can be had, the fix
  is a colour box written into the closed file, which costs almost nothing if S5.4 ends with
  Recon's own rewriter and is real work otherwise; S5.4's decision takes S5.3's finding as an
  input for that reason.
- NVIDIA's H.264 encoder has a history of wrong output from textures, a colour conversion
  inside it failing, date and driver unknown [source]. So the gate's first check compares a
  decoded frame with the truth. "A file was produced" proves nothing. Crashes when its rates
  are changed mid-recording and a possible leak are also on record [source]: one encoder per
  recording, never reconfigured.
- Text in strong colours on a dark ground goes slightly soft in any H.264 file, because the
  colour is stored at half resolution. It is the format's doing and every recorder has it.

## 3.4 The clock and the pacer

- **A constant thirty pictures a second.** A timer ticks thirty times a second and hands the
  encoder the newest frame, or the previous one again when nothing arrived, and drops any
  surplus. Microsoft's own ZoomIt ships a variable rate, and so does Snagit; Snagit's
  variable-rate files are a documented cause of sound drifting in Vegas and Premiere. A
  constant rate costs almost nothing, since a repeated frame encodes to next to no bytes,
  keeps the sound and the picture ending together, and plays the same in a browser, an editor
  and a chat's re-encoder. The very same texture goes in again in a sample of its own, which
  the encoder takes (S5.3).
- **One epoch for everything:** the moment he lets go of the mouse, never the first frame's
  arrival, which can be late (Rotem, 2026-12-26: no count, he talks at once). Sound is kept
  from that moment, and the first frame that arrives fills the picture back to it. To be
  ready by then, the capture, the encoder and both sounds are prepared while he marks the
  area, from the moment Ctrl counts (3.13); what is heard before the release is never kept,
  and a cancelled selection keeps nothing [design, untested: S5.7 and S5.8 prove it]. Picture and sound are stamped from the same clock, QPC in 100-nanosecond units.
  That the capture's timestamp uses those units is a strong [inference], since Microsoft's own
  recorders pass it straight through; the recorder reads the clock's frequency at start, logs
  it, and refuses to assume. The two stamps mark different events, when the screen was
  composed and when the sound card captured, so a constant offset of up to a frame plus the
  device's delay remains and is measured, not assumed away. S5.2 measured the first of the
  two: a frame's stamp is the moment the display shows it, on Windows' clock in those units,
  and can lie up to one picture of the display ahead of the handler's call (Part 5). S5.6
  measured the second, on the same clock in the same units: a packet of the microphone is
  stamped with the moment its first sample was taken, 13 to 21 ms before it reaches Recon,
  and a packet of the computer's sound with the moment it reaches the loudspeakers, 18 to
  35 ms after it reaches Recon. So what he hears and what he sees are stamped as they
  reach him, and no constant is added for the output on this machine.
- Timestamps are clamped to zero or later and strictly rising. ZoomIt's source records what
  happens otherwise: a first frame stamped a hair before the start makes the file's length
  balloon to the raw clock value [source].
- The first frame can take seconds to arrive. After three seconds with none, the recording
  stops and says the display is delivering no frames, as ZoomIt does for a remote session or
  a virtual machine [source], rather than writing an empty file. S5.7 proved both ends of
  it with frames withheld on purpose: one that comes two seconds late fills the file back
  to the release, sixty-one pictures of it, and none at all ends the recording after 3.02 s
  with no file left.
- **A recorder that finds its clock five seconds past the picture it owes ends the
  recording there,** and does not fill the stretch with one picture: the computer slept
  with no notice, or the program was held. Shorter than that, it hands over the pictures
  it missed, all of them the newest, so the file's time stays the clock's. New at S5.7.
- **A frame comes when anything on the display changes, not only in the area.** On a
  screen in use one comes at every tick, so nearly every picture is converted anew even
  where the area stands still; it costs two milliseconds a picture, and a picture that
  repeats the last is next to nothing in the file. Found at S5.7.
- **Pause** (C1): the paused span is taken out of both clocks, sound packets stamped inside it
  are dropped, and the sound mixer's expected position is moved on purpose, so the jump is
  not mistaken for drift.
- Writing to the file never happens on the capture's thread or a sound thread. The writer
  throttles by blocking, so a slow disk would stall the capture. The writer's own statistics,
  read once a second, show a stall before memory grows [source].

## 3.5 Sound

- Two WASAPI streams in shared mode: the default microphone, and the default output in
  loopback for the computer's sound. Both are asked for one fixed shape, 48 kHz stereo, with
  Windows doing the conversion through two documented flags [source]; two libraries use them
  with loopback, OBS and Chromium do not. Every device on this machine takes them, in
  floating point, two that take sound in and three that give it out, his output among them,
  which itself runs at 44.1 kHz (S5.6); a device that refuses stays possible elsewhere.
  On refusal that source falls back to its own format plus Windows' resampler, with a mono
  microphone copied to both sides by hand, since the resampler fills added channels with
  zeros [source]. The refusal was forced at S5.6, by asking for a rate the device does not
  run at with no conversion: Windows answers 0x88890008, and the source opens in its own
  form and gives its packets (`host/src/video/sound.rs`). The conversion from that form is
  S5.8's.
- **The microphone is opened in the console role, never the communications role.** Opened as a
  communications stream, Windows turns every other sound down by 80% by default, which is the
  very sound being recorded [source]. Opened the way Recon opens it, a steady tone is
  recorded as loud with the microphone open as before and after, to a hundredth of a dB, on
  his output and on a second one (S5.6). Opened as a call from the gate's own program, the
  tone did not fall either, so what the source says of a call was not seen here, and the
  rule stands on the source.
- **The mixer runs by the clock, not by the arrival of packets.** Loopback delivers nothing at
  all while nothing is playing [source], and how true that is depends on the driver [source].
  So for every ten-millisecond slot the mixer writes what the sources gave it, or silence. It
  runs a fixed 100 to 200 ms behind the clock, because a packet describing a moment arrives
  after that moment, later still from a USB or Bluetooth microphone; mixing "now" writes
  silence where the packet was about to land, which sounds like crackle [inference]. The
  figure comes from S5.6's measured worst lateness: his microphone's packets reach Recon
  13.5 ms after their first sample in the middle and 21.3 ms at the worst, in twenty minutes,
  so 40 ms would have had every one; the mixer keeps 100, for a Bluetooth microphone and a
  busier machine nobody measured. The computer's sound is the other way about: its packets
  come 18 to 35 ms BEFORE the moment they are stamped with, which is the moment the sound
  reaches the loudspeakers. Both silences were measured on two outputs: with nothing playing
  the computer's sound gives no packet at all, and with silence kept playing it gives one
  every ten milliseconds. So keeping a silent stream playing does make loopback steady;
  OBS does not do it and Chromium does it for another reason, and nothing rests on it.
  **As S5.8 began to build it** (`host/src/video/mix.rs`, `listen.rs`): each source has a
  thread of its own that hands its packets on with their stamps, and the recorder lays
  them at every tick and hands the writer the sum as far as a tenth of a second behind the
  clock, never past the pictures. A source is laid by its own count of samples, one packet
  after the other, so a stamp that wobbles makes no seam; the stamps are what the count is
  held against. Sound is kept from the release, before the first picture has come, and at
  the end both tracks stop together: within one picture of each other in every file the
  recorder's check makes, after Stop, after a pause, after every failure and after a
  lock's cut.
- A packet flagged with a timestamp error, or stamped more than about half a second from now,
  is stamped now minus its length instead [source: Chromium]. A packet flagged silent is
  written as zeros. No capture thread waits without a timeout, or Stop hangs during silence.
  The device-change callback only posts a message [source].
- **One track.** The microphone and the computer's sound are mixed into one stereo AAC track.
  Microsoft's MP4 writer takes exactly one picture stream and one sound stream, so two tracks
  are not an option on this route [source]; and standard players play only the first track
  anyway. Separate tracks later would mean a different muxer.
- Microsoft's AAC encoder takes 16-bit PCM only, at 44.1 or 48 kHz, and four bit rates, 96 to
  192 kbps for stereo. Recon asks for 96, enough for speech (D12); 192 was a third of a still
  page's file. Rotem's ear on it is owed at S5.8. Every sample needs a time and a length that is not zero; a zero length
  crashes it with a division by zero [source]. So the mixer turns its floating-point sum into
  16-bit, through a limiter, itself.
- **Drift is measured first, then corrected.** The sound advances on the sound card's crystal
  and the picture on the computer's clock. Fifty parts in a million is 30 ms in ten minutes
  [inference]; no source gives real figures, so S5.6 logs the difference every ten seconds per
  source and the slope is the answer. Measured there, on his machine: both cards give more
  sound than Windows' clock has time for, his microphone's about 20 parts in a million and
  his output's about 12, so the stamps fall behind the samples counted by 7 to 9 and 6 to 7 ms
  in ten minutes, and by 24 and 16 ms in thirty. Not evenly: in a microphone's first four to
  five minutes nothing shows, then a millisecond about every fifty seconds. So at a threshold
  of 20 to 40 ms the corrector acts once or twice in an hour of his voice and about once in
  an hour of the computer's sound, and a recording under a quarter of an hour never needs it
  (Part 5). The correction is OBS's rule, written anew since OBS is
  GPL: write sound by sample count, compare with each packet's stamp, and re-anchor past a
  threshold by adding silence or dropping samples, inside a quiet moment. OBS's threshold is
  70 ms, about where lips visibly part from words, so Recon's is 20 to 40 ms. Evidence says
  the loopback's stamps are dependable and a USB or Bluetooth microphone's are the risky ones
  [source].
- The MP4 writer cannot express "this track starts a little late", so both tracks start at
  zero, gaps are real silence, and at Stop the sound is cut to the last picture plus one
  frame. The AAC encoder's own start-up delay is a constant offset measured once and taken
  out of the stamps.
- **What changes in the middle** (C5). The default device changing raises no error on the old
  one, it just goes quiet, so Recon listens for the change and rebuilds that one stream while
  the file's format stays fixed. A device pulled out, or taken in exclusive mode by another
  program, is a "busy, trying again" state with its own words, different from "absent" and
  from "blocked by privacy" [source]. The recording carries on meanwhile, with silence from
  that source, and the bar says so.
- **No microphone, or the privacy switch off.** No device is one error and a refused one is
  another [source]. In both, the computer's sound is still recorded, the bar says the
  microphone is off and why, and a button opens the right page of Settings. The microphone is
  opened while the area is marked, once Ctrl counts, so a refusal, and the consent window Windows
  is about to add for desktop programs in 26H2 [press reports], is settled before the first
  frame and never lands inside the recording. The live level comes from the same samples.
- **Recon makes no sound of its own while recording.** Starting a recording pauses any
  recording playing in Recon's window, and playback stays off until Stop. That rule is what
  makes keeping Recon's own sounds out unnecessary.
- **Known limits, said in the README.** Echo from speakers. The Bluetooth headset's drop to
  telephone quality; the warning on the bar that was thought of here is not built, and the
  README says so. With Bluetooth headphones or a television as the output, the recorded sound can
  lead the picture by that device's delay; one constant per recording is reserved for it
  [inference]. A 5.1 or 7.1 output is mixed down and can come out quieter [source]; there is
  none on this machine, nor a Bluetooth device, so both stay unverified.
- **What is recorded of the computer's sound follows Windows' volume, and not its mute**
  (S5.6). With his output at 22%, as he had it, a tone is recorded 22.9 dB under what was
  played, about a fourteenth as loud; at a fifth of that, 46.9 dB under. Muted, it is
  recorded whole on his output, and on a second output as loud as before the mute. So muted
  speakers do not give a silent file, and speakers turned down give a quiet one beside a
  voice at full. On the second output Windows' own figure for the volume, 1.9 dB, is exactly
  what the recording lost, so the volume can be undone to the decibel; and Recon undoes it,
  his answer to C29 on 2026-12-29: the computer's sound is recorded as loud as it was
  made. Whatever an output's own processing does to the sound is in the recording
  too: the second output brings its sound up over some seconds after a long rest.

## 3.6 The file, and surviving a crash

An ordinary MP4 has its index at the end and is unreadable until it is closed properly. The
Snipping Tool loses a recording when it crashes, the machine sleeps or the disk fills.
Principle 7 says work survives. The design:

1. **Record into a fragmented MP4 working file**, `recording.part.mp4`, inside the document's
   own folder under `%LOCALAPPDATA%\Recon\documents\`. Never under Videos or Documents: those
   are often moved into OneDrive, which would try to upload a growing file of gigabytes, and
   Defender's protected folders block an unsigned program from writing there [inference from
   documented behaviour]. **Recon opens the file itself** and makes the fragmented sink
   itself, with the writer put around it. The file Windows' writer opens by itself cannot be
   opened a second time for writing, whatever it is told; Recon's can, and through that second
   handle Recon has Windows put the file on the disk every two seconds (S5.4). The fragments
   are left as the sink makes them, three a second.
2. **At Stop, rewrite it without re-encoding** into `recording.tmp.mp4` beside it, **by
   Recon's own rewriter** (`host/src/video/kept.rs`, S5.4): the fragments' indexes are read
   from the file's own bytes, one index is written at the file's front, and every picture and
   every piece of sound is copied byte for byte, at the time the encoder gave it. Only when
   that file is on the disk is it renamed to `recording.mp4`, and only after the rename is the
   working file deleted. A half-written file under the final name would look complete to the
   loader; a leftover `tmp` is written over at the next start and the rewrite redone. The cost
   is free space equal to the recording, which the low-disk floor counts, and next to no time:
   0.4 s for an hour, 3.6 s for five gigabytes. Windows' own rewriting, the way Microsoft's
   sample does it, was run beside it and set aside (Part 5).
3. **Until the rewrite ends the recording shows its thumbnail and a "finishing" state.** Play,
   "annotate this frame", Copy and Save As start when it ends. Playing the working file
   meanwhile is not offered: Chromium walks every fragment before the first frame, thousands
   of requests for a long recording [source], and the frame index does not exist yet.
4. **The leftover working file is the crash marker.** At the next start a working file that
   can be opened exclusively is orphaned: Recon reads it as far as its boxes are whole, **proves
   every sample in it,** rewrites what stands the same way, and shows a recovered recording
   (C8). The proving does not ask whether the writer closed the file: the writer's last box at
   its end says the file was closed, not that Windows put all of it on the disk, and a power
   cut just after Stop leaves a hole in a closed file as easily as in an open one (S5.4). Only
   at Stop itself, where this very run closed the file, is it kept as it is.
   One with nothing whole in it is removed quietly. Zeros, which NTFS can leave after a
   power cut, are never taken for a fragment, and never for a picture either: a fragment's
   index can be whole on the disk while its pictures are zeros. So a picture has to be pieces
   that fill it exactly, with no three zero bytes in a row, which H.264 forbids; a place to
   start from exactly when the picture says so itself; a piece of sound not all zeros; each
   sample beginning where the one before ended, which holds because a pause is taken out of
   the clocks (3.4); and the last sample left let go while it ends in a zero. What that cannot
   see is a gap inside one piece of sound with whole samples after it.

This is what OBS and FFmpeg do, in their own ways [source]. OBS converts in place with no
copy; Microsoft holds a patent on in-place conversion, to 2040 [source], so Recon takes the
conventional copy and stays clear of it.

**What nobody had a source for, as gate S5.4 settled it** (Part 5 has the figures):

- The fragmented writer puts the description of both streams on disk before the first
  fragment, so a file ended after two seconds has it. At close it goes back and changes that
  first index, and adds a last box; a file without them is whole all the same.
- Media Foundation reads its own fragmented file, whole and cut short. A file the writer
  closed comes back with its times shifted, all but the first twenty pictures; one a crash
  left comes back right; and zeros come back as pictures.
- The writer's buffers do not die with the process beyond a fragment or two: a kill costs 0.1
  to 0.3 s with Windows' own file, 0.4 to 0.6 with Recon's. With the sound in, S5.8, it is
  about 0.8 s, one fragment more: the sound runs a tenth of a second behind the pictures,
  and a fragment needs both.
- The fragmented sink made directly takes the card's encoder and every setting, and its own:
  told a second a fragment, it makes them so. Untold, it makes three a second.
- A fragmented file of 5 GB is written, read and rewritten like any other.

**Decided at S5.4** (`project-os/Decisions.md`, 2026-12-28), of the four outcomes it could end
with: **Recon's own rewriter,** written from the file format's specification and from no
other project's code. Windows' rewriting, the route as first written, moves the pictures in
time and marks one place to start differently; Recon's own file object under the writer was not needed,
since the shell's file stream under the sink does what was wanted of it; and the sidecar is
not needed, since a killed file describes its streams. Nothing rolls to a second working
file, and C2 gets no limit from the file.

**A power cut was not tried:** it needs one. By Windows' own word, what it was told to put on
the disk is there afterwards, so the design loses the last two seconds and a fragment or two,
and whatever is torn is let go by the proving. S5.7 builds the two-second flush; S5.4 showed
it takes about 10 ms through a second handle and that the recording is none the worse.

Traps with sources: never call the writer's `Flush`, which discards queued samples and is a
documented hang before `Finalize` with AAC on Windows 11; never use the "index first" switch,
which costs a second full copy and has an open report of files with no data. And one found
at S5.4: a sink Recon makes itself is Recon's to shut down, after the writer is let go, and
the file under it Recon's to close. The writer does neither [source: Microsoft's page on
`MFCreateSinkWriterFromMediaSink`], and left undone the file's last few thousand bytes never
reached it. S5.7 found the other half: when the writer refuses to close and the sink is not
shut down after it, the working file stays held and the next start cannot have it; so the
sink is shut down and the file let go whatever fails before them. The writer was to be
made with its async callback, so that closing completes by callback with a watchdog beside
it. As built, no callback is needed: the file is closed on the recorder's own thread, and
whoever asked waits for it five seconds at the most (below).

**Stop always answers.** Closing the file runs on a worker with a stated limit, five seconds
to begin with. After the limit the working file is left for recovery and Recon says so. In
ShareX a dead encoder leaves Stop doing nothing, and that report was closed unfixed.
**As S5.7 built it** (`host/src/video/engine.rs`, `project-os/Decisions.md` 2026-12-29): the
worker is the recorder's own thread, and the limit is whoever asked, waiting. The two agree
under one lock on who had the last word, so a file that closed in the instant the wait ran
out is not also given up. Given up, nothing more is taken from the screen, the working file
is left, and no recording begins until the hanging one lets go, which in practice is the
next start. When the file does close, whoever asked is answered at once, the copying into
the kept file starts on a thread of its own, and only then are the capture and the card
let go: a hang there costs neither the recording nor its answer. Stop answers in about 40
ms; with the writer hung on purpose, in 5.00 s.

**Shutting down.** A sign-out or a Windows Update restart is far likelier than a power cut.
Windows gives a few seconds: Recon asks it to wait, stops, closes the working file, skips the
rewrite, and leaves recovery to the next start. The request to wait must be made on the
thread that owns the window [source], which Tauri owns, so S5.7 decides where that message is
caught. Quit from the tray during a recording does a full Stop first; today Quit exits within
a second and a half and would leave a broken file.
**Decided at S5.7:** the message is caught in the recorder's own window (3.2), which is
asked about a shutdown like every other window of the program. It asks Windows to wait,
has the recording closed inside three seconds, and only then says yes; the editor's window
and Tauri's thread are not touched. Sent that message by the check, it said yes 41 ms
later with the file closed. A real shutdown or sign-out during a recording was not tried.

**The disk.** The writer's documentation does not say which call fails when the disk fills,
so Recon does not wait to find out: it watches free space and stops cleanly above a floor
that still leaves room to close the file and rewrite it. The floor, as S5.7 built it: the
recording's own length, since keeping it takes a second copy, and 512 MB more, looked at
once a second. With less than 512 MB free no recording begins.

**One way down.** Every failure, a lost device, a closed capture, a display change, sleep, a
lock, an HDR change, an encoder error, goes through one routine: stop feeding, close the file
if that works inside the limit, otherwise leave the working file for recovery, and say what
happened in plain words. Built at S5.7 as `end`, and every one of them proved to go through
it (Part 5). A folder takes one recording: one that already holds a kept recording, or a
working file left unfinished, is refused, so a recording is never written over.

## 3.7 The recording as a document

What exists today assumes a document is one still picture with a `source.png`. The store
refuses a folder without it, the record's fields are all required, its source is a closed
list of kinds, and every write takes the whole file in memory [source: the code].

- A recording is a new kind of source in `document.json`, with its new fields optional so
  every document already on disk still reads. An older Recon meeting such a folder fails to
  read that one record, logs that it skipped it, and leaves it alone, which is the safe
  outcome. Writing a poster as `source.png` to slip past the old loader would be the unsafe
  one: an old build would show the recording as a still and let it be annotated. One known
  cost: an old build's thirty-day sweep still removes a recording that was already in the trash.
- The folder holds `recording.mp4` written as 3.6 says, `document.json` with the kind, the
  size in pixels, the length, and later the trim, `thumb.png`, and an index of every frame's
  time built by reading the closed file back. The index is not taken from the times handed to
  the writer: an MP4 stores rounded gaps in a time base the writer chooses, undocumented
  [source].
- **The thumbnail** is written at Stop at exactly the size the store expects for the recorded
  size, so it is never judged stale. The host's thumbnail path gets a branch for a recording:
  when the file is missing, as for a recovered recording that has no recorder behind it, the
  frame reader of 3.8 decodes one and writes it. It never falls through to decoding a
  `source.png` that does not exist.
- The store's size figure counts the MP4 without a change, once it is told the folder changed.
- The timeline lists it through the path captures use, with two new fields for the badge. A
  finished recording announces itself with an event of its own, because the capture's event
  also triggers the automatic copy of a composed picture, which does not exist here. That
  event must add the recording to the selected tab exactly as a capture is added (Plan.md
  §3.8's feed rule): tabs store ids and take it for free, but joining the selected tab is
  the capture event's doing today, and without it a recording made with a tab selected would
  not be on the timeline he is looking at.
- Showing it is a new mode of the window: a `<video>` where the canvases are, tools off,
  always fitted (C15). Since C31 the tools' sidebar stays beside it and a pick makes the
  picture on screen a document; no tool works on the recording itself. Walking the timeline with Page Up and Page Down has to step onto a
  recording and off it again, which today's code would answer with an error.
- A file being played cannot be moved by Windows, so the server of 3.8 never keeps it open
  between requests, the page lets go of the video before a delete, and the host's frame
  reader is released first.
- `settings.rs` already has a flag named `RECORDING` that means "a shortcut is being picked".
  The recorder's names avoid that word, so a guard written for one is never read as the other.

**Undo (rule 23), each new action named.** A finished recording is not an act in the undo
list, as a finished capture is not: Ctrl+Z after Stop does not remove it. Deleting it is the
way, and that delete is undone by Ctrl+Z as a capture's is, once the trash accepts a folder
with no `source.png`. Throwing a recording away from the bar is not undone: by his answer to
C7 on 2026-12-28 it is gone for good, and Recon asks once first. It is the one act here
outside Ctrl+Z, and rule 23 gets its line for it at his `Go rule`, when the bar is built.
A trim is one act, undone and redone. "Annotate this frame" makes
an ordinary document and no act, whose own notes have their own undo. Starting, pausing and
stopping are not acts: a recording cannot be un-recorded into the past. The sound
switches are settings, and Settings stays outside undo.

## 3.8 Playing it

- H.264 with AAC in MP4 plays in WebView2 [source]. HEVC only where its extension is
  installed, which is one more reason the output is H.264.
- The page's `<video>` points at a new address the host serves, by the document's number and
  never by a path, answering each ranged request with a slice of at most a few megabytes,
  four as built (`host/src/video/serve.rs`, S5.5). The
  slice must be EXACTLY the bytes it names: WebView2 ignores the range written in the answer
  and reads whatever it is given [source]; an answer one byte short, tried at S5.5, and the
  film does not load at all. A request with no range is refused, never answered
  with a slice and never with the whole file; the video element always sends one [source],
  as it did in every one of S5.5's fourteen thousand requests.
  The arithmetic has its unit tests: the last short slice, a request past the end, a request
  for the last N bytes, a request with no range.
- **The address names the file's version too,** its length and when it was written, and only
  the host hands an address out (S5.5, `project-os/Decisions.md`, 2026-12-28). The web view
  keeps what it fetched from an address, and a film it holds whole it asks for no more: with
  another film put behind the same address the page went on showing the first, whatever the
  answers carried. So other bytes are another address, and a request whose version is not
  the file's is refused.
- It must stay on Tauri's `http://<name>.localhost` form. Microsoft says ranged video fails
  on a truly custom scheme and that this is unlikely to change [source]; nobody may tidy it
  into one later.
- The content policy in `tauri.conf.json` has no `media-src` today, so a video shows nothing
  and the only sign is a line in the console. Exactly that one address is added:
  `media-src http://video.localhost`, which S5.5 showed to be the whole of what is needed,
  the page refused without it and the film loaded with it. The line is in
  `tauri.conf.json` since the player, S5.10, in every build; only a build with the
  recorder answers at the address. The
  timeline's thumbnail, and any poster, stay the fetched pictures they are today, since the
  policy allows pictures from the page itself only.
- Every answer carries a strong tag and a modified time, because Chromium reuses what it
  fetched for five minutes [source]. They reach the web view only where it asks again, which
  for a film it holds whole it does not (S5.5): the address's version is what guards the
  moments a stored recording's bytes change, the rewrite's rename and a recovery.
- Recon's own controls, not the browser's. Its menu offers "Save video as", which would ask
  for the whole file in one piece.
- Each request is answered on its own thread, never through the one worker that serves
  picture regions, which would cancel the editor's own requests.
- **Which frame is on screen.** Chromium has no "next frame" and does not promise exact
  seeking. The page reads the shown frame's time from `requestVideoFrameCallback`, sends that
  number, and the host matches it against the index. Stepping seeks to a frame's time plus a
  millisecond and confirms by the same callback [source for the reasoning]. Measured at S5.5:
  a place moved to shows the picture whose time it lies in, the time read for it is the
  file's own to a third of a millionth of a second, and a step lands on the very next
  picture, forwards and back. Moved to a picture's own time to the last digit, the player
  shows the picture before it in one case of four, so the millisecond stays
  (`host/src/video/still.rs`).
- **The still for "annotate this frame"** is decoded by the host: the reader seeks to the key
  frame before, then decodes forward to the exact time [source for the seek]. The host asks
  the reader for NV12 and converts with the same matrix and range the recorder used, in
  Recon's own code, so the still matches the recording by construction. The reader's advanced
  processing is not used, because it converts frame rates and can restamp frames; the simple
  one is software only and cannot be combined with the graphics card [source]. The frame is
  cropped to its real size, since the decoder pads to sixteen pixels [source]. With a key
  frame every five seconds that is at most a hundred and fifty frames. It runs on its own thread, since
  every slice is completed on the window's thread and anything slow there stalls the video
  [source]. As built at S5.5: on flat colour the still is the paused player's picture to
  0.03 of 255; between colours it is weighed between the blocks a file keeps its colour in,
  as a player weighs it, which lies half as far from the player as taking each block's own;
  and it takes 55 to 245 ms at 1920x1080 and 130 to 520 ms for his whole screen, by how far
  the picture lies after a key frame (Part 5).
- The time Chromium reports and the time Media Foundation reports are the same number for
  the same picture, to a third of a millionth of a second (S5.5), so no offset is stored
  with the index. Chromium starts its timeline at the earlier of the two
  tracks [source], which is another reason both start at zero.
- **The volume** is the video element's own, set from Recon's control and remembered with
  the settings; mute is one press. As Recon's window is built, a recording with its sound
  starts playing with no press (measured, S5.5): the layer under Tauri lifts the browser's
  rule by default [source: wry's source]. So waiting for Space, as C17 has it, is the page's
  own doing and not the browser's. D6 asks for play,
  the line to move along and the volume, so the first version's controls are those three
  and the keys of C15.
- **Ranged serving held at S5.5,** so the fallback is not taken: WebView2's own mapping of a
  folder to a host name, which maps a folder by path and not a document by number.

## 3.9 Getting it out

- **Copy** puts a file on the clipboard, the way Explorer and Chromium do, with the "copy"
  hint, as a new kind of publish beside the two `clipboard.rs` has, inside the same single
  transaction. The page names the document and never a path, as the colour picker names a
  colour and never a text. Copy and Return does the same and returns to where he came from;
  if the file is still being finished, both wait and say so.
- The clipboard carries only a path, and the pasted file's name is that path's last part
  [source]. So the store's own `documents\12\recording.mp4` is never what goes on the
  clipboard: it would show the store's path to the target, carry a machine's name, and let a
  "cut and paste" move it out of the store. Copy writes a readable copy,
  `Recon 2026-09-21 14.32.mp4`, into `%LOCALAPPDATA%\Recon\outbox\`. A plain copy, not a hard
  link: a link is the same file for Windows' sharing rules, so an upload in progress could
  block deleting the document and the reverse [source]. A copy of tens of megabytes is a
  fraction of a second; of a gigabyte, several seconds [inference, S5.12 measures it].
- A second Copy in the same minute gets a suffix, never the same path, since the first may
  still be open in an uploader. The path stays under 260 characters, is built from the known
  folder and never from Rust's `canonicalize`, whose `\\?\` form Explorer and browsers
  mishandle, and is written as wide characters so a profile folder with Hebrew in it works.
- The outbox is swept by looking at the clipboard itself: a file the clipboard still names is
  kept, anything else older than some minutes goes. Counting clipboard changes does not work,
  because the count dies with the process while the clipboard's content does not [source].
  Deleting a recording for good also removes its outbox copies the clipboard no longer names.
  The outbox counts toward the disk figure. It is a new place Recon writes, and rule 11 is
  untouched because only Recon's own files are ever staged there.
- Whether a recording appears in Windows' clipboard history and its synced clipboard is
  settable with documented flags [source], and is C19. Whether Windows keeps copied FILES in
  that history at all is [untested], so S5.12 first proves a file copied without the flags
  does appear there; only then does the flags' check mean anything.
- **Every paste target is untested until pasted into.** That Chromium hands a pasted file to
  a page is sourced; that Slack, Teams, WhatsApp, Gmail or Notion then attach a video is each
  app's own behaviour. The check also plays the file back FROM the target, since they
  re-encode uploads.
- **Size limits that are real:** GitHub 10 MB on free plans, Notion's free plan 5 MB, Gmail
  25 MB, Teams 100 MB, Slack 1 GB [source, some secondary]. The size is shown at Copy.
- **Save As** is the still picture's: a new file only, a suggested name, the last export
  folder. A protected folder refusing the write gets readable words.
- **Trim.** The stored recording is never cut, so its bytes and its address never change on a
  trim; the trim is two numbers in the document, and the player honours them by clamping its
  time. **Copy and Save As always write the exact cut,** a fresh hardware encode of the kept
  range, so an export never holds a frame outside the handles. A cut without re-encoding can
  only start on a key frame [source], up to five seconds early, which keeps footage he meant to
  remove; it is not offered in the first version. A "smart" splice re-encoding only the first
  second is refused: LosslessCut's tracker shows it glitching, and Media Foundation gives no
  safe way to make the two halves match [source].
- **GIF, later.** The well-known quality encoder, gifski, is AGPL, and libimagequant is GPL,
  both wrong for the release. The `gif` crate already in the tree is MIT or Apache and does
  the job with Recon's own frame differencing; Windows' imaging component can also write a
  GIF with no dependency at all [source]. A GIF's frame delay is whole hundredths of a second,
  so the rates on offer are 10, 12.5, 16.7, 20 and 25 a second, not 15. Expect 5 to 25 MB for
  thirty seconds of interface work and far more for scrolling [untested].

## 3.10 The outline, the bar, and what the platform does to them

- Both are plain Win32 windows of the host's, not web view windows and not drawn with
  per-pixel transparency. The "keep me out of captures" flag fails on windows drawn that way,
  by design, on builds before 24H2 [source]; and a Tauri window with that flag turned black in
  captures after being hidden and shown, an open bug [source]. So the flag is set once, its
  answer is checked, and the windows are never hidden and shown during a recording.
- They take no focus, so the application being recorded keeps it, Escape included.
- They are kept thin and small. A browser stops painting when it believes it is covered, and
  a window kept out of the capture still counts as covering it, so a large one freezes the
  page under it in the recording [source].
- The outline is drawn outside the area wherever there is room. The overlay is reused
  unchanged and shows nothing about scaling; the word that the file will be scaled appears on
  the bar, beside the size, the moment the area is set.
- The flag hides them from other screen-sharing tools too, Teams or Zoom running alongside.
  Snagit shipped a fix in 2025 for its toolbar vanishing from the user's own sight under
  remote desktop; Recon's bar is checked under the sharing tool he uses.
- Whether Recon's own still capture, a GDI copy, leaves these windows out is [untested]. It
  matters only if C13 ever allows a capture during a recording.
- Windows now has a per-recording list of windows to leave out, shipped in 2026 [source]. It
  avoids every trap above, but it needs a newer `windows` crate than the one Tauri shares, so
  it is a later improvement.
- **Where the bar sits (D5).** At the bottom middle of the display the area is on, above
  the taskbar, whatever the area is. It is kept out of the file, so it may lie over the
  recorded area: then it hides what is under it from him and not from the file, which is
  why it can be dragged aside [inference; the dragging is the plan's, his to veto]. The
  screenshot bar of macOS sits at the bottom of the screen by default and is dragged the
  same way [source, by search].
- **A bar already exists to learn from.** The scrolling capture's bar, built the day after
  version 2, is a window of the host's: topmost, taking no focus, kept out of screen copies
  by the same flag, with its own drawing and hit testing, and Done and cancel on it
  [source: `host/src/scrolling/mod.rs`, `project-os/Design.md`]. It is drawn with per-pixel
  transparency, which the first point of this list rules out for builds before 24H2. So
  S5.11 chooses: reuse that drawing and keep the bar out of the file on 24H2 and later
  only, or draw a plain window as that point says. Its look, a pill 56 px tall, is the
  nearest stated thing to D5's bar; every value of the new bar is still his.
- **The tray.** The icon is built once, under the id `recon-tray` [source:
  `host/src/main.rs`]. Version 2 said no handle to it is kept; the id is the way to reach
  it [inference]. A recording state needs a second icon, and "Pause" and "Stop recording"
  items; a "Record" item went with C14.
- **The shortcuts.** D4 leaves one new slot at most, the pause key of C1. A slot joins six
  hard-coded places: the settings list, its tests, the saved file and its fixed save
  signature, the handler in `main.rs`, one row and one list in the page. The capture
  shortcut's handler asks the recorder's state before anything else, since the same press
  may stop a running recording (C13). Settings has had a switch row since 2026-09-21 and a
  checkbox row since 2026-09-27 [source: `project-os/Design.md`], so the sound switches
  reuse those rows; version 2 called them the first of a new type.
- **Windows N and KN editions ship without Media Foundation.** The `windows` crate binds its
  functions as static imports, so the moment Recon imports them the PROGRAM would not start
  there, the still capture and the viewer with it, not only recording [source for the missing
  DLL, inference for the rest]. Whether those imports can be loaded late is [untested]; if
  not, every Media Foundation call goes through a table of Recon's own filled at run time.
  That decides how the gates' code is written, so it is S5.1's first item, not a later step's.
  Recording then reports itself unavailable with a line naming the Media Feature Pack.
- **The `windows` crate stays at 0.61,** the one copy shared with Tauri. Its feature list
  roughly doubles, which lengthens the build. Waiting on an async call is `.get()` in this
  version and `.join()` in newer samples, and the borderless request needs a feature of its
  own; both are traps for whoever reads a newer example.

## 3.11 Whose code may be read, and whose could be copied

Whether anything is copied at all is C4, and rule 21 makes it Rotem's word; the plan
recommends writing anew. Either way the licences decide what is even possible, so they are
recorded once.

| Licence allows copying with attribution | May be read for the idea only |
|---|---|
| robmikh's repositories (MIT): `displayrecorder`, `Win32CaptureSample`, the window-exclusion demo | OBS Studio (GPL 2) |
| `windows-capture` (MIT) | ShareX (GPL 3) |
| Microsoft PowerToys ZoomIt (MIT), the closest reference: an ordinary Win32 recorder with area crop, both sound sources and MP4 | FFmpeg (LGPL and GPL) |
| WebRTC, Chromium (BSD) | Cap, except its `scap-*` and `cap-camera*` crates |
| NAudio, `wasapi-rs`, `drag-rs` (MIT or Apache) | untrunc, gifski, libimagequant |

## 3.12 The engine, asked again on 2026-12-26

Rotem asked on 2026-12-26, after another assistant suggested FFmpeg: check it, compare the
others, and say whether it carries Recon for years. 3.1's refusal to bundle it was an
[inference]; this is its check, cut short as "How this plan was made" says.

**An engine has four jobs here:** get the frames, get both sounds, compress to H.264 and
AAC, and write a file that survives a crash and plays everywhere.

| The job | Windows' own encoders, the September route | With FFmpeg |
|---|---|---|
| Getting the frames | Recon's code, 3.2 | Recon's code still |
| Getting both sounds | Recon's code, 3.5 | Recon's code still: FFmpeg has no input for the computer's sound on Windows [source] |
| Compressing | Windows and the card's driver, nothing shipped | FFmpeg driving the same card, or its own encoders |
| Writing a file that survives a crash | Media Foundation's fragments and Recon's own rewriter, proven at S5.4 | FFmpeg, built in and long used [source] |
| Pause | Recon's clock, 3.4 | Recon's clock still: no pause is documented for FFmpeg's command line [inference] |
| Added to the download | nothing: one program of 15 MB, as today [measured] | 81 MB zipped at the least [source] |
| In the release beside the program | nothing | a notices file and the source offered; the H.264 patents if its encoders are used |

**FFmpeg, the facts.**

- It is alive: FFmpeg 9.1 was released on 2026-11-20 [source]. It will outlive Recon, so
  lasting for years is not the question.
- It cannot hear the computer on Windows: the request for a WASAPI input, ticket 9408, is
  still open [source]. Recorders built on it install a virtual sound device or capture the
  sound themselves, and ShareX's tracker holds years of reports around that device
  [source].
- It has had a Windows.Graphics.Capture source since its 8.1 release [source, by search],
  the code 3.2's teardown crash was reported in. That source cannot feed Windows' own
  encoder: issue 20808, open since 2025-10-31 [source].
- So in every design that is sound for Recon, Recon still gets the frames and both sounds
  itself, and FFmpeg does only the last two jobs, compressing and writing, which are the
  two Windows already does.
- Where it is better is the file. It writes a file in fragments and turns it into an
  ordinary one at close, by one setting, `hybrid_fragmented` [source]: all of 3.6's design
  and gate S5.4, already built. It can also write two sound tracks, which 3.5 says
  Microsoft's writer cannot.
- What it weighs: its Windows builds without the GPL parts are 81 MB zipped as libraries
  and 171 MB zipped as one program [source: the builds' release list, 2026-12-26]. A build
  cut down to what Recon needs would be far smaller [inference], and then Recon keeps an
  FFmpeg build of its own alive for years.
- The licence: FFmpeg is LGPL unless it is built with GPL parts such as x264 [source]. An
  LGPL build beside Recon is allowed under whatever licence Recon picks, with its notices
  and its source offered [source]. Its legal page does not speak of a separate program
  started as a child [source]; that this is the easy case is an [inference].
- The patents: not all of H.264's have run out. The last known one in the United States
  runs to about 2027-11-29 and the last anywhere, in Brazil, to 2030-11-10 [source, by
  search]. An encoder that Windows or the graphics card supplies is theirs to license; one
  inside a file Recon ships is Recon's question [inference]. So 3.1 was half right: the
  licence is not the obstacle, the patents and the size are.

**The others.**

- **Windows' own encoders,** the September route. Microsoft's ZoomIt records MP4 with the
  computer's sound and a microphone and ships no FFmpeg [source, by search; its route is in
  3.11]. No statement that Media Foundation is being retired was found, which is not proof
  that none exists. Its weak point is 3.6: the file that survives a crash is the part
  nobody has a source for.
- **The closest relative, Cap,** a recorder on Tauri and Rust like Recon: frames from
  Windows.Graphics.Capture, a Media Foundation hardware encoder of its own, and FFmpeg's
  libraries for writing the file and as the fallback encoder [source: its crates
  `scap-direct3d`, `enc-mediafoundation`, `mediafoundation-ffmpeg`, `enc-ffmpeg`]. A
  hybrid: Windows compresses, FFmpeg writes. Its licence is not Recon's to copy from (3.11).
- **GStreamer:** maintained, 1.28.9 on 2026-11-06 [source, by search]. A whole framework
  with its own plugins to ship, for jobs Recon does in a few files [inference].
- **The web view recording by itself:** Chromium's recorder writes MP4 since version 126
  [source, by search], but the pixels would pass through the page, which 3.1's first
  boundary forbids.
- **libobs:** GPL, and an application's worth of code [inference].

**The verdict was a recommendation, and Rotem accepted it on 2026-12-26 (D9).** Keep the September route: Windows
compresses, nothing is shipped, Recon stays one small program. FFmpeg is good enough for
years and more. The reason not to carry it is that it would replace the two jobs Windows
already does and neither of the two Recon must write anyway, at five to eleven times
Recon's own size. It gets one named role, **the exit:** if S5.4 shows Media Foundation's
working file cannot be trusted, FFmpeg writes the file from what Windows compressed, the
way Cap is built; if S5.3 shows the card's encoder under Media Foundation fails the pixel
check, FFmpeg drives the card instead. Either exit is taken at Rotem's word, with a
Decisions entry, and whether FFmpeg is then put beside Recon or fetched once is asked then.
That FFmpeg can write a file from frames already compressed, fed through a pipe at a
constant thirty a second, is [untested].

**What would change it.** S5.3 or S5.4 failing, and neither did. Or Rotem weighing the two differently: the
shortest road to a first working recording is FFmpeg writing the file, and the lightest
product is Windows alone.

## 3.13 The way in: Ctrl held in the capture overlay (D4)

- **Today** [source: the code]. The overlay reads Ctrl once, at the release that makes the
  selection, the click on a lit area and the end of a drag alike (`host/src/overlay.rs`,
  `GetKeyState` in `WM_LBUTTONUP`), and keeps it beside the outcome. `host/src/main.rs`
  takes it after the selection and, with Ctrl held or with Show Recon after a screenshot
  unchecked, copies the capture and leaves the editor where it was. The round button's
  scrolling capture ignores Ctrl.
- **D4 gives that read a new meaning:** with Ctrl counting at the release, the selected
  rectangle goes to the recorder and no picture is made. It is read at the release and not
  at the press, so he can change his mind in the middle of a drag by letting go.
- **Ctrl counts only once it has been let go after the shortcut and pressed again,** his
  own words. The shortcut is Ctrl+4, so Ctrl is down when the overlay appears; counted as
  it stands, a quick click would start a recording nobody asked for. Today the same
  accident only leaves Recon down, which is harmless. So the overlay must see Ctrl up once
  before a Ctrl down means video [inference; how it sees that while it holds the screen is
  S5.11's].
- **The overlay says which of the two a release will make,** while Ctrl counts. Provisional
  until he states it, as `project-os/Design.md` asks: the size above the zoom circle gains
  a red dot and the word REC.
- **A click records too.** With Ctrl counting, a click on a lit window records that
  window's rectangle, as a drag records an area: D2 says choosing works as a capture does.
  The second thing to know in Part 1 holds: it is the rectangle, not the window.
- **A recording never starts while one runs.** What the capture shortcut does then is C13:
  a picture, and Ctrl means nothing in that capture.
- **Undo (rule 23).** Starting a recording is not an act of undo (3.7).
- **The copy with Recon left down goes (D8).** Ctrl held no longer copies a picture with the
  editor left where it was: the read's old meaning and what `main.rs` does with it are taken
  out when S5.11 is built, or sooner at his word, with a Decisions entry that supersedes the
  one of 2026-09-22 and the line in Plan.md §3.2. The Settings checkbox, Show Recon after a
  screenshot, stays as it is, his word the same day, so the path it shares with Ctrl stays
  in the code for it.

## 3.14 Export to Google Drive (D7)

**What he sees (D10).** A button, Export, at the top right corner of Recon; where exactly
beside the window's own buttons, and its look, are his to state. A press opens a dropdown
with one item, Export to Google Drive. A press on it starts the upload, and the button shows
loading until the upload ends. The link to the file in Drive is on the clipboard by itself,
as soon as Drive has given the file its id and before the upload ends ("The id first",
below). When the upload ends, a Windows notification says so. A failure says why in plain
words, in the notification and in Recon, and the recording is kept as it was.

**The one thing his flow cannot skip.** The very first export, once, opens his browser on
Google's own page, where he lets Recon add files to his Drive. Google refuses a sign-in
inside a program's own window [source], so no design avoids it. After that once, the flow
is exactly D10's, with no browser.

**How.**

- **The sign-in** is Google's flow for a program on a desktop: the system's browser, the
  answer coming back to an address on this machine, with PKCE [source]. Google's guide
  says desktop programs must open the system browser, so the sign-in never happens inside
  Recon's window [source].
- **The registration (C25).** Google gives a client id only from a project in its console.
  A desktop client's secret is not treated as a secret [source], so nothing in Recon has to
  be hidden for this. While a project is in "Testing", a sign-in lasts seven days
  [source], so the project is set to "In production". Recon asks for one permission,
  `drive.file`: it sees only the files it made itself, and Google classes that permission
  as non-sensitive, needing only its basic review for a public app [source]. What the
  consent page shows for his own registration is [untested].
- **The token** is kept by Windows for his user, never in `recon.json` and never in a log
  [inference: Credential Manager, or a file protected by Windows under
  `%LOCALAPPDATA%\Recon\`; S5.16 picks]. Sign out, in Settings, removes it and tells
  Google.
- **The upload** is Drive's resumable one: an address for this upload, then the file in
  pieces that are multiples of 256 KB. The address lives a week, so an upload cut by the
  network or by Quit carries on [source]. The file lands in one folder Recon makes once,
  under the readable name Copy gives it (C18).
- **The id first.** Drive hands out a file's id ahead of the upload, and an upload tried
  again under the same id never makes a second file [source]. That makes a retry safe, and
  it is how D10's link reaches the clipboard before the upload ends: the id is asked for
  first, and the link is built from it and copied. For the link to open for others that
  early, the file is made empty under that id, the permission of C24 added, and the bytes
  sent into it; or the permission is added the moment the upload ends. Which of the two
  Drive allows is [untested], and S5.16 tries the first. Someone who opens the link before
  the bytes are there meets a page with nothing to play [inference].
- **The Windows notification** is Windows' own. A program with no package needs an
  identity registered before its notifications show [inference]; whether Recon, run from
  `app\`, gets one through Tauri's own plugin or needs Windows' call is [untested].
- **The link.** One permission is added to that one file, "anyone with the link can view"
  if C24 says so, and the file's own link is read back [source: Drive's sharing guide and
  its permissions reference, the pages named and not read line by line]. On a work
  account an administrator can forbid such links; Recon then says so and gives the link
  that opens only for people he adds [inference; the refusal's shape is untested].
- **After the upload,** Drive needs a while before a new video streams for other people,
  and a visitor meanwhile is told it is still processing. Drive plays at most 1920x1080
  [source]. So a recording 4096 across is watched smaller in the browser and is whole only
  when downloaded; the notice says that once.
- **The first network call Recon ever makes.** `reqwest` is in the tree already, through
  Tauri, with no TLS library beside it [source: `host/Cargo.lock`]. S5.16 picks between
  giving it Windows' own TLS and calling Windows' own HTTP through the `windows` crate, by
  what each adds to the program [untested]. The page's content policy is not touched: the
  host uploads, and the page only names the document by its number, never a path and never
  a token (3.1).
- **What leaves the machine:** that one file, at that one press. No measuring, no update
  check. As built there are two moments more, and the README names them (S5.15): an upload
  that was cut off carries on at the next start, and Sign out tells Google. It also says
  what is not Recon's doing: the web view sends Microsoft diagnostic data of its own, by
  Windows' setting [source: Microsoft's page on data and privacy in WebView2].
- **The public release.** rclone, the largest open tool that talks to Drive, says its
  shared registration is being retired and stops working during 2026, and tells its users
  to make their own [source]. So Recon ships none of Rotem's: each user brings one, by the
  README's steps (C25).
- **Undo (rule 23).** An export is an output, like Copy and Save As, and is no act of
  undo: Ctrl+Z never deletes a file from Drive. Closing a link and removing an upload are
  items of their own (Part 8, idea 4).
- **With no sign-in at all,** Save As into the folder Google's own desktop program syncs
  already puts a recording in Drive from S5.12. No way to read a share link back from that
  folder was found, which is not proof there is none; so that route gives no link.

---

# Part 4: what could go wrong, and where it is caught

| Risk | Caught at |
|---|---|
| Recon will not start on Windows N | S5.1: the built program's import table; a flag that makes the late loader look for a wrong name, which must give the Media Feature Pack wording while still capture works. A real N edition is listed as unverified until someone has one |
| The border stays, or the user's setting forbids removing it | S5.2 by eye and in the frames, with the request and without it, with Windows' setting on and off; the help line |
| HDR on clips or washes out the picture | Not judged: Rotem never has HDR on (D11), and the README says a recording made with it on is unverified; a change mid-recording ends it |
| The encoder's output is wrong in colour or content, a known history on NVIDIA | S5.3: a decoded frame against the synthetic source's exact truth; a crop shifted by 1 px and a frame converted with the wrong matrix must both FAIL at the same tolerance (`project-os/QA.md` §12) |
| Washed-out or crushed contrast from a range mismatch | S5.3: pure black and white come back as 0 and 255 in Edge and in the host's decoded frame |
| Colours shift between players because the file carries no tag | S5.3: patches at a height under 720 and one over, the tag read from the file by the box walker |
| Text in a scaled whole-screen recording is too soft to read | S5.3, judged by Rotem beside a still capture, before the scaling method is fixed |
| A still screen breaks the file: no frames, wrong length, a refused repeat | S5.3: a counter that freezes for four seconds and resumes |
| A crash, a kill, a shutdown or a full disk loses the recording | S5.4: kill tests at 2, 10 and 60 s with a pass figure; S5.7: quit, shutdown and the disk floor |
| A half-written file under the final name looks complete | S5.4: the process killed during the rewrite |
| Media Foundation cannot read its own working file, or a killed file has no stream description | S5.4, with Recon's own rewriter and the sidecar as named exits |
| The video does not play or seek in the window, or memory climbs | S5.5: a file over 1 GB scrubbed for ten minutes, growth between minute 2 and minute 10 under a stated figure |
| "This frame" is not the frame that was on screen, or its colours differ | S5.5: the page's time, the host's decoded frame and the counter in the picture agree; the still's patches against the paused player |
| A silent walkthrough, or the wrong microphone | S5.6 for the facts, S5.8 and S5.11 for the name and the word when no sound comes in (C9) |
| Sound drifts from the picture, from the computer's sound or from the microphone | S5.8: the corrector proved by mis-stating a source's rate, and the same run with it switched off must FAIL; one run through the microphone |
| Windows turns the computer's sound down when the microphone opens | S5.6: a steady tone's level before and after the microphone opens; more than 1 dB fails |
| The lock screen or the other display lands in a recording | S5.7: a real lock and a real display change; every frame read back must carry the markers |
| Stop does nothing because the writer is blocked | S5.7: the writer blocked on purpose; Stop answers inside the limit |
| The second, tenth or thirtieth recording in one run crashes or leaks | S5.7: thirty short recordings in one process, memory flat from the fifth |
| A recording vanishes after a restart, an old build mangles it, or the new build mangles old documents | S5.9: restart and find it; the previous release against the new store, and this build against the previous release's store, by count and by hash |
| A recording made with a tab selected is not on the timeline he is looking at | S5.9 |
| Deleting a recording that is playing fails | S5.10 |
| The bar hides from the user under a screen share, or Recon steals focus or Escape | S5.11 |
| A pasted file has a machine's name, or moves out of the store, or a Hebrew path breaks | S5.12 |
| A recording of a client's screen sits in clipboard history | S5.12, after first proving a file lands there without the flags |
| A trimmed export still holds the cut footage | S5.13: the export's first and last counters are the handles' |
| Recording slows the thing being recorded | S5.3's load figures, judged by Rotem as F59 was |
| A later contributor bundles FFmpeg to "fix" something | 3.1 and the README say why not |
| A recording starts by surprise, because Ctrl was still down from the shortcut | S5.11: Ctrl+4 and a click with Ctrl never let go takes a picture; let go, pressed again and held, the same click records |
| The checkbox Show Recon after a screenshot stops working when Ctrl's copy is taken out, since both use one path | S5.11: with it unchecked a capture is still copied with Recon left down, the QA row of that name passing |
| The link on the clipboard opens for nobody, because it was copied before the file could be shared | S5.16: the link opened signed in to nothing, before the notification and after it |
| The Windows notification never shows, for a program with no package | S5.16, on the copy in `app\` |
| A client's screen is open to anyone by a link he did not mean | C24; the notice names who can open the link at every export; S5.16 opens the link signed in to nothing |
| The Drive sign-in dies every week | S5.16: the project "In production", and a token used again after eight days |
| An upload cut by the network or by Quit leaves two files in Drive, or none | S5.16: the network cut mid-upload and Recon quit mid-upload, exactly one file after each |
| The token lands in the settings file or a log | S5.16: both searched after an export |
| The plan leans on a December claim nobody re-checked | Part 5 says which; a step that leans on one reads its page first |

---

# Part 5: what is known, and what is assumed

**Measured on this machine:** the GDI copy of this screen takes 41 to 50 ms, which is why
video needs another route. The display is 5120x1440 at 100%. The card is an RTX 4090. The
build is 26200.9457, which has the fix for the capture bug of 3.2. The HEVC and AV1
extensions are installed.

**Read in documentation or source code:** everything marked [source] above. The ones the
design rests on most: the capture item and the free-threaded pool; a still screen sending
nothing on 24H2; the 25H2 bug with a set update interval and an excluded topmost window; the
lock screen and display-change leaks; HDR clipping a BGRA8 pool; the AAC encoder's input
rules; the MP4 writer's one picture stream and one sound stream, no edit lists, its index at
the end; loopback's silence; the communications role and ducking; WebView2 reading the whole
stream it is given; ranged video only on an http address; Chromium's five-minute reuse and
its colour guesses; the clipboard file's name being the path's last part; hard links sharing
locks; Claude taking no video; the licences in 3.11.

**Assumed until a gate measures it:** whether the border request is needed and what it
returns here; whether the border's pixels land in the frames; the frame rate delivered by
default on this panel; how HDR looks; whether GDI honours the keep-out flag; sleep and display
power-off; whether Media Foundation can be loaded late; whether NVIDIA's encoder accepts the
settings as asked, honours the range and matrix, writes colour tags, emits B-frames when told
not to, picks the level itself, or takes the same texture twice; whether the Sink Writer falls
back to software by itself and how fast that is; the working file's first index, Media
Foundation reading it back, the writer's buffers at a kill, the fragmented sink with the
hosted encoder, the rewrite's cost and files over 4 GB; the time base the writer picks; the
two decoders agreeing on a frame's time; autoplay; every paste target and whether Windows
keeps copied files in clipboard history; real drift in parts per million; whether every device
accepts the fixed sound format; loopback following the master volume; the megabytes a minute
on a real scrolling session.

**Read on 2026-12-26, for version 3, each marked where it is used:** FFmpeg 9.1 and its
date; that FFmpeg has no input for the computer's sound on Windows; that its Windows capture
cannot feed Windows' encoder; the weight of its Windows builds; its licence page; Cap's
crates; Google's guide for a desktop sign-in, its Drive permissions, uploads and ids ahead
of time; Drive's help on video; rclone's notice about its shared registration; ChatGPT's
upload page. Found by search and not opened: the H.264 patent dates, ZoomIt's recording
settings, FFmpeg's capture source in 8.1, GStreamer's version, Chromium's MP4 recorder,
Gemini's uploads, Snagit's two keys, the macOS bar. Measured here: Recon's program is
15 MB; `reqwest` is in the tree through Tauri with no TLS library; the overlay reads Ctrl
once, at the release; the tray icon has an id.

**Assumed until a step measures it, new in version 3:** that Ctrl let go and pressed again
is told apart reliably while the overlay holds the screen; what Google's consent page shows
for his own registration; the refusal on a work account; how long Drive takes before a new
recording streams; what TLS adds to the program's size; that FFmpeg can write a file from
frames Windows has already compressed, should 3.12's exit ever be taken; every idea in
Part 8. And one thing about method: nothing in version 3 was re-checked or reviewed.

**Measured at S5.1, 2026-12-26, on this machine,** RTX 4090, build 26200, debug build, the
synthetic source:

- The colour tag is not a problem here: NVIDIA's encoder writes BT.709, 16 to 235, into the
  stream, and the writer writes the same into the container. The encoder Windows falls back
  to writes it into the container only.
- As asked and as found in the file: High profile, no B-frames, a key frame every two
  seconds, the level picked by the encoder, 4.0 at 1920x1080, 5.1 at 4096x1152, 5.2 at
  4096x2304. The time base is 30000 for the picture and 48000 for the sound, and both
  tracks start at zero.
- **An area narrower than 146 px fails.** NVIDIA's encoder refuses 145 and takes 146; for
  less, Windows picks "Microsoft AVC DX12 Encoder HMFT" by itself, which fails on the first
  picture, 0xC00D36BB. The 64x64 floor of Part 1 does not stand on this route: S5.3 either
  makes the software encoder take those, or raises the floor. It did the first, below.
- **Wider than 4096, Windows falls back by itself** to an encoder that gives no name,
  the software one [inference]: 5120x1440 of noise at 34 pictures a second. D3 is not
  touched by it; it says the fallback exists and holds thirty a second here.
- The sound loses its first ten milliseconds, the first 512 samples, at the very start of a
  file and nowhere else; every later click is on its flash to the sample. Read back by
  Windows' own decoder, so which side drops it is not established.
- Windows' AAC encoder offers eleven rates at 48 kHz stereo here, 16 to 320 kbit/s, where
  3.5 has four from the documentation.
- A file in fragments gets about three of them a second by default, as 3.6 had it reported,
  and Windows' reader reads it back whole with every time right to 0.03 ms.
- Checked on 2026-12-27 in a release build: the three libraries are still found late, a
  file of 1.24 GB is written in 7.9 s and read back whole, and wanting `d3d11.dll` at the
  start costs 0.4 ms of a start of about 10 ms, over 300 starts each way.

**Measured at S5.2, 2026-12-27, on this machine,** the display at 5120x1440 and 240 Hz, HDR
off, a debug build, the real screen:

- The route runs from a program with no package. The first frame comes 7 to 10 ms after the
  start. Getting ready costs about 130 ms for the card, once, and 60 to 80 ms for each
  capture, most of it opening the display: the time 3.4's "prepared while he marks the
  area" has to cover.
- **The border.** The switch alone is taken, with the request and without it, and the
  request is answered "allowed". So 3.2's open question is answered here: the request is
  not needed on this machine. Recon still makes it, since it costs under 20 ms and a machine
  that wants it was not tried. The border is never in the frames, on or off.
- **A GDI copy shows where the border is.** With the border left on, every outermost pixel
  of a GDI copy of the screen is black, where the border lies; switched off, the copy has
  the screen's own edge. By that reading Windows agreed here, and his eye is still owed.
  Two things follow. Recon can tell a border that stayed, which S5.11's help line needs.
  And a still capture taken while a bordered capture runs would carry that black edge.
- **With Windows' setting switched off,** "Let desktop apps turn off the screenshot border",
  run by Rotem on 2026-12-27: the request is answered "denied by the user"; the switch is
  taken all the same and the session goes on saying the border is not required; and the
  border stays, the black edge in a GDI copy with it, whatever was asked. So the session's
  own word is not to be trusted. The request's answer and the screen's edge are, and
  S5.11's help line is shown on them. Every other check passed as with the setting on.
- In that run, opening the display took 2,065 ms, twice, where it takes 60; in a run
  minutes later with the setting still off it took 60 again. The cause is not established.
  S5.7's wait for the first frame, and the preparing of 3.4, have to bear two seconds.
- His eye: the border is orange, and it runs around the whole screen. With the border asked
  off and Windows' setting on, the screen's edge is clean, as the GDI copy had it.
- Not tried: a company's policy.
- The pointer is in the frames when switched on and not when switched off.
- Both kinds of window kept out, the ordinary one and the one with its own transparency, as
  the scrolling capture's bar is drawn, are absent from the frames and from a GDI copy. On
  this build S5.11 is free to reuse that bar's drawing; 3.10's caution is for builds before
  24H2.
- A moving screen sends 60 frames a second, 16.68 ms apart, on a display that shows 240,
  with the update interval left alone, as 3.2 has it from the source.
- **A frame's own time is when the display shows it.** It is on Windows' clock, in
  ten-millionths of a second, which 3.4 had as an inference; and the handler hears of a
  frame from 2 ms before that moment to 4 ms after it. So a frame's time can lie a little
  ahead of now, by one picture of the display at the most.
- The area is cut on the exact pixel, through the one conversion.
- Seven captures are started and let go in each run, and five runs ended cleanly, with the
  capture library pinned and COM never left. Thirty in one process is still S5.7's.
- A program with this code wants three libraries more at its start, each of them on every
  Windows 10: `d3d11.dll`, `dxgi.dll` and the WinRT core.

**Measured at S5.3 (a), 2026-12-27, on this machine,** a debug build, the made source:

- **The card converts as it is told.** Read back before any encoder, every flat colour is
  within 0.63 of its BT.709 numbers at 16 to 235, the rounding to whole numbers. 3.3 had
  NVIDIA's honouring of the range and the matrix as untested; it honours both.
- **The file holds what went in.** Decoded, every flat colour is within 1.22 of 255 on
  every channel, black is 0 and white is 255, through NVIDIA's encoder and through
  Windows' own in software alike, at quality 20, 70 and 100 alike. The loss of an H.264
  file is in its detail, not in its flat colour.
- Told to write BT.601 into a file that says BT.709, the card's numbers are 28 off before
  any encoder and a colour 40 off after: the check that would have caught 3.3's fear.
- Fed by the clock, a file gets 30.10 pictures a second; a picture takes 4 to 6 ms to
  convert and hand over, at 4096x1152 with noise too.
- Windows' own encoder in software, fed from memory, takes 216 pictures a second at
  1920x1080 of the made source. Its name is not said by Windows, and it writes the colours
  into the container only, as S5.1 saw past 4096.
- **Windows' decoder pads a picture to sixteens and says the unpadded size.** The gate's
  own reader took that size on trust at first and read every colour eight rows too high,
  which looked exactly like colours bleeding 3% into each other. Two encoders showing the
  identical fault gave it away. The layout is now told from the number of bytes. 3.8's
  still, "annotate this frame", reads through the same reader and inherits the fix.

**Measured at S5.3 (b) and (c), 2026-12-27, on this machine,** a debug build:

- **From the real screen to the file, thirty a second, nothing lost.** Six recordings of a
  1280x720 window: 360 pictures each in 12 seconds, none repeated, none skipped, none one
  late, when the newest frame is taken 25 ms after the window changes. A picture took 2.4 ms
  at the most to convert and hand over, and 12 once.
- **A still screen sends no frames, and the encoder takes the same texture again.** Of the
  120 still ticks, 97 or 98 had no new frame in five of the runs and 51 in the sixth; the
  others had one because something else on the screen moved. A repeat costs about 120 bytes of a plain 1920x1080 picture. It holds on to
  the picture it repeats; without that nothing was seen to go wrong here, and it stays as a
  precaution, since the pool may hand the texture out again [inference].
- **The key frames pulse.** A picture that stands still is drawn anew every two seconds, a
  little coarser than the one the encoder had polished, and is whole again one picture
  later. At quality 70 it is 256 pixels of two million, at the sharpest edges, by up to 43
  of 255; at 90 it is 42 pixels, by as much. Windows' own encoder does the same. Whether it
  shows on a page of text was left to (d), which found the cause and ended it, below.
- **The whole of his screen, 5120x1440, shrinks true:** every edge within 0.29 px of its
  computed place, and flat colours as exact as at full size. How the driver's shrinking
  treats thin strokes of text is not judged by that; (d) did, and Recon now shrinks by itself.
- **Small areas stand, 64x64 included,** through Windows' own encoder, which takes them all;
  a picture under 256 px on a side goes there. So Part 1's floor holds. His screen's whole
  width by 64 rows, shrunk to 4096x52, works too.
- **4096x2304 at twenty-six a second** is level 5.1, as 3.3 reckoned.
- **At thirty a second NVIDIA's encoder marks a picture taller than about 2160 rows as level
  5.2,** however narrow, 720x2304 too, where 5.1 would do. It takes a stated level, so 5.1 is stated
  there. Up to that height its own pick is 5.1 or less.
- **Windows' own encoder in software keeps up at 4096x1152:** 127 pictures a second of the
  plain source and 41 of noise, the reading back from the card included, and thirty by the
  clock with noise. So 3.3's way out stands on this processor.

**Measured at S5.3 (d), 2026-12-27, on this machine,** a release build of the checks, a page of
Hebrew and English text, pictures and tables in a real Edge, scrolled and typed in through the
browser's own input:

- **Why a still page flickered, and that it no longer does.** At every key frame about a
  thousand sharp pixels jumped by a quarter of the way to their neighbour and were back one picture
  later: a letter's edge, or the whole side of a picture. The numbers are those of H.264's own
  smoothing of a key frame's block edges, which the standard switches off below step 16. At 16
  it is there, by up to 45 of 255; at 15 a still stretch is one picture to the last bit from
  its first key frame on, through NVIDIA's encoder and Windows' own alike, and on the real
  screen. What has only just changed settles once, at the next key frame, within two seconds
  then and five now: 61 numbers of 1.4 million by up to 45, on the window that counts and
  freezes. It cost a still page 6.7 MB a minute where the default step takes 3.9, both with a
  key frame every two seconds.
- **What the step between the key frames costs and gives,** the same scripted minute of
  scrolling and typing at 1920x1080, all from the very same pictures: 16.6 MB at step 20, 12.9
  at 26 and 10.8 at 32, the sound's 1.4 not counted. Text that stands still is the same in all
  three. What moves, and the moment after it stops until the next key frame, is not: at 32
  dark pictures show their blocks. The whole screen, forty seconds of which eighteen scroll
  four columns at once: 62, 41 and 29 MB a minute.
- **Lighter, at Rotem's word of the same day (D12).** The same minute, its pictures alone, all
  from one run: 12.7 MB as picked, 8.7 with the key frames five seconds apart in place of two
  and 7.4 at ten; the card unhurried took an eighth more off, 6.5 for 7.4. As all of it is set
  now, in a run of its own, the minute takes 8.3. A still page went from 6.7 to 2.8, a wall of
  photographs takes 3.6, his whole screen went from 41 to 29 while it scrolls for half the time
  and from 18 to 8 standing still. With the sound at 96 kbit/s in
  place of 192 there is 0.7 a minute to add in place of 1.4. Sixteen ways were weighed on that
  minute, from the very same pictures; 3.3 has what was left out, and why.
- **A click on the timeline,** sixty at random in each film, in Edge, until the picture shows:
  at 1920x1080 the slowest took 39 ms with key frames two seconds apart, 123 at five and 263 at
  ten; for his whole screen 80, 252 and 534.
- **The card shrinks by the plainest filter,** found by shrinking the still capture ten ways
  and holding each against the card's: two neighbours at each place, 49.6 dB alike, the next
  best 41.5. Recon's own shader gives its formula's numbers within 1.3 of 255 on noise.
- **The load.** The recorder keeps 2 to 6% of one of the processor's 32 threads busy, and of the
  card 14% of its encoder at 1920x1080 and 26% for the whole screen, half of that before it was
  unhurried, with half a percent of its drawing. The page beside it goes on drawing 239 to 240
  pictures a second, with a recording and without one. NVIDIA's own tool says some ten watts more.
- **Nothing dropped:** 1200 pictures of 1200 at 1920x1080 and for the whole screen, each read
  for the moment of the page it shows, and 720 of 720 twice over at each with the lighter
  settings. With a build of another session taking half the
  processor, two pictures of the whole screen's 1200 showed nothing new: Windows had handed no
  frame over, the page itself having stood still for 46 ms.
- **In Edge** seven files play, seek and show their own colours, within 1 of 255 and 2.7 at
  200x120, black 0 and white 255: 1920x1080, 960x540 by both encoders, his whole screen,
  200x120, one in fragments, and 4096x2304. **In the playback engine
  Windows gives its programs, its own player among them [inference],** the same seven,
  within 1 and 2.4. So 3.3's report that Windows' player takes BT.601 does not
  hold for a file with its colours said.
- **How it was run.** The page was kept off the screen, since Rotem was working, and its window
  recorded in place of the display, by a trial build that is not kept. The display itself was
  recorded before that, twice for twelve seconds and the whole of it for eight: nothing
  dropped there either. The window of (b) was recorded once more off the real screen with the
  steps as they now are, and everything held.
- **In the editing engine Windows gives its programs** a film was opened, cut at both ends away
  from any key frame, joined to itself and written out: every one of its 530 pictures is the
  right one for its moment. An editor's own window was not opened, nor the player's: Rotem was
  at the computer. The file has none of what an editor stumbles on: thirty a second throughout,
  no edit list, no B-frames, each read from its bytes.

**Measured at S5.4, 2026-12-28, on this machine,** a release build of the checks, the made
source at 1920x1080, fed by the clock where a recording is ended and flat out elsewhere:

- **A recording ended by force is there but for its last moments.** Ended as the task manager
  would end it, 2, 10 and 60 s after its first picture: 1.80, 9.90 and 59.70 s are on disk with
  Windows' own file under the writer, and 1.50, 9.60 and 59.40 with a file of Recon's own
  opening, where the last fragment's tail waits in memory for the next. Every picture kept
  says its own number at its own time, and every click is on its flash. Of such a file
  Windows' reader lists nine pictures more each time, the last fragment's, which Recon lets
  go: the fragment is not all on the disk.
- **The file describes both streams from its first bytes.** At close the writer goes back
  and changes that first index, and adds a last box; without them the file is whole.
- **Recon's own rewriter:** ten minutes in 0.06 s; an hour, 73 MB, in 0.4 s, most of it reading
  eleven thousand fragments' indexes; 5.03 GB in 3.6 s. The hour's 276,750 samples are all
  in the kept file, each at its own time and the same to the last byte, with one index at
  the front, 5 MB lighter for the indexes it no longer has. Windows' reader reads the kept
  file with every time right, and every one of its 108,000 pictures decodes as its own.
- **Windows' own rewriting,** the route as first written: the hour in 5 s, and 107,980 of
  its 108,000 pictures begin at another time than the working file says; seven last another
  time; one is a place to start in one file and not in the other; the index is at the end.
  It is the reader that shifts them: a fragmented file the writer closed comes back with
  all but its first twenty pictures shifted, more the further in, 0.07 ms at ten minutes
  and 0.23 ms at the hour. One a crash left comes back right.
- **Torn eight ways,** a file ended by force and then cut, or given zeros, as a crash and a
  power cut leave them: after its end, in the middle of the last fragment's index, of its
  first picture, of its sound, from a picture's last byte on, a hole in the middle of the
  file, a hole over an index. Recon keeps exactly what lies before the first lost byte, each
  time. Windows' reader refuses two of the eight outright and takes zeros for pictures in
  three: 342 pictures where 333 are whole.
- **And a ninth, a file the writer closed.** A power cut just after Stop can leave a hole
  in a file that still ends in the writer's own last box, with every box in it whole: here
  4096 zeros in the middle of a file of 360 pictures. Proved, Recon keeps the 180 before the
  hole. Windows' reader hands over all 360. Kept unproved, as the gate first kept a closed
  file, 177 of the 360 are not their own pictures; so a file found at a start is proved
  whether the writer closed it or not (3.6).
- **Windows' software encoder,** which takes the small areas: two recordings, 1920x1080 and
  200x120, ended by force by hand about eight seconds in, come back with 221 pictures each,
  7.4 s, every one its own.
- **Proving costs next to nothing:** the hour's samples in 0.4 s, none let go. None of them
  ends in a zero byte, so letting go of a last sample that does costs a whole file nothing.
- **Past four gigabytes** nothing changes: 5.03 GB written through the same route, read,
  proved, rewritten and decoded, every picture its own. Its rewriting, ended by force at
  twelve moments of its 3.6 s, left a file under the lasting name only when that file was
  whole. Then, as at the next start, the working file was proved and the rewriting done once
  more, 5.9 s in all: the first rewriting to the last byte.
- **Only a file Recon opens can be put on the disk from outside.** The file Windows' writer
  opens can be read meanwhile and not opened for writing, by Windows' own file object told
  to share or not. Opened as the shell's stream under a sink of Recon's making, it can: 29
  times in a minute, 9.6 ms each on average and 11.4 at the most, the recording none the
  worse. The card's encoder comes along with every setting read back as told.
- **That sink's own setting takes:** told a second a fragment at the least, it makes them
  1.07 s at the longest, where it makes them 0.30 untold.
- **A fault found on the way.** Through the sink of Recon's making, the working file's last
  three thousand bytes were missing after Stop: the writer neither shuts down a sink it was
  given nor closes its file. Done in order, the file is whole (3.6).
- **Played.** In Edge, six kept files: two recovered after a kill, two from torn files, ten
  minutes and the hour, each sought at three places, the hour at 30:00 and at its last
  second, and played: the right picture each time, the colours their own. In Windows'
  playback engine, the two recovered, the ten minutes, the hour and the five gigabytes: the
  colours within 1 of 255. In Windows' editing engine a recovered file was cut at both
  ends, joined to itself and written out: 3,374 pictures, each its own to one picture.
- Not tried: a power cut; a disk filling while the rewriting runs; another disk than this
  one, where the flush may take longer. And one check of S5.1's could not run at the end:
  the still capture with a media library missing, because Windows handed over no copy of the
  screen at that hour, to Recon or to PowerShell alike, as with a locked screen; nothing of
  this step's. The older checks that need no screen were run again after the writer changed:
  the thirteen sizes, 204 pass, and a file made and read back four ways.

**Measured at S5.5, 2026-12-28, on this machine,** a release build of the checks, the films
played in the web view itself, WebView2 159, from the address that serves them in slices, on
a desktop nobody sees; where two figures are given they are the two whole runs':

- **The policy.** With the policy as `tauri.conf.json` has it the page is refused the address
  under `media-src`, and the film ends in an error. With `media-src http://video.localhost`
  added and nothing else, it loads and nothing is refused.
- **The address.** Every request the player made named a range, the first always from byte 0
  on: 14,006 of them in the run, 55 GB, none without one. Answered with four megabytes at
  the most, a film of 1.14 GB opens,
  plays with its sound near its start and past the gigabyte, each click within 11 ms of its
  flash by the film's own clock, and shows its own picture wherever it is moved to. An
  answer one byte short of what it names, put in on purpose, and the film does not load.
- **Another film behind the same address is not seen.** The web view keeps what it fetched
  from an address, and a film it holds whole it asks for no more: with another film renamed
  over the first, the page went on showing the first, though every answer carried a tag and
  a time. So the address names the file's version, its length and when it was written, the
  host alone hands it out, and at the new address the page shows the new film (3.8).
- **Memory.** Ten minutes of moving about in the 1.14 GB film, some 1,950 places and a
  second and a half of playing at every fifteenth. From minute 2 to minute 10, with 42 GB
  served, this program stood between 22 and 65 MB and grew by 0.3, and the web view's seven
  programs together stood between 548 and 589 MB and grew by 12, each read off a line
  through 96 readings; 16 and 150 MB were allowed. For each gigabyte served they rose by
  0.01 and 0.28 MB, where keeping what was served would be 1024. The run before it gave 3
  and no growth at all.
- **The exact frame.** In five films, sixteen places each, a place moved to shows the picture
  whose time it lies in; the time the page reads for it is the file's own to a third of a
  millionth of a second, so the two decoders agree and no offset is stored; and the picture
  Windows decodes for that time says the same number as the player's picture. With the host
  one picture off, put in on purpose, they agree in one place of sixteen. Moved to a
  picture's own time to the last digit, the player shows the picture before it in one case
  of four.
- **A step at a time,** a millisecond past each picture's own time: twenty forward and twenty
  back land on the very next picture, across the stretch where the picture stands still and
  its number with it, about 90 ms a step either way.
- **The still's colours.** On flat colour the still and the paused player are one picture to
  0.03 of 255, at 540 rows and at 1080, and both within 1 of the film's own colours. Read as
  BT.601 on purpose, the still is 22 off. Where four colours meet, a still weighed between the
  blocks a file keeps its colour in lies 1.7 of 255 from the player on average and one that
  takes each block's own 3.7, so the still is weighed.
- **The last row.** At 540 and 1080 rows, which a decoder pads to 544 and 1088, and at 1152:
  the player says the picture's own size, and its last row and the still's are the two
  corners' colours and the ground between them, within 1.
- **From "this frame" to a still:** 55 to 70 ms for a picture a player can start from, 125 to
  140 ms for one halfway to the next and 190 to 245 ms for the last before it, at 1920x1080;
  130 to 150, 305 to 325 and 420 to 520 ms for his whole screen at 4096x1152. The picture
  decoded is the one the page showed, eighteen of eighteen.
- **A recording with its sound starts with no press,** as Recon's window is built: the layer
  under Tauri lifts the browser's rule.
- **A click on the line** shows its picture within 122 ms at the worst at 1920x1080 and 264 to
  272 ms for his whole screen, with a place to start from every five seconds: what Edge took
  from a file at S5.3, 123 and 252. On S5.3's own recordings of a real page, whose places to
  start from are two seconds apart, 81 to 83 ms and 79 to 86; with them ten seconds apart on
  his whole screen, 530 to 552. The film of noise, 41 megabits a second: 339 to 367 ms.
- **A hand dragged along the line** for three seconds, one place asked for at a time: 51 to 58
  pictures of a 1920x1080 film and 19 to 21 of his whole screen, the longest wait between
  two 143 to 171 ms and 298 to 547, and the place let go of shows 120 to 136 ms and 265 to
  367 ms after. With places to start from two seconds apart, the real recordings showed 100
  and 52 pictures.
- **Replayed:** S5.3's whole screen shrunk to 4096x1152 and S5.4's recording recovered after
  a kill each play, and are moved about in, like the others.
- **How it was run.** On a desktop nobody sees, so the window was never on Rotem's screen,
  and the sound went to the page's own listener and to no speaker. The page there counts as
  visible and plays as on a screen; that a screen someone looks at gives the same times is
  an [inference]. No person has looked at it. The gate's own second program, which proves the
  policy refuses the address, once did not end there by itself; it now ends whatever the
  window's loop does, and five runs of it took six to eight seconds each.

**Measured at S5.6, 2026-12-28, on this machine,** a release build of the checks, both sounds
opened and nothing written; his microphone is a Logitech StreamCam's and his output a
Steinberg UR22C, both on USB:

- **The devices.** Two take sound in and three give it out. Every one runs in floating point
  with a turn of 10 ms, his output at 44.1 kHz and the others at 48, and every one takes the
  fixed form, 48 kHz in stereo, with Windows converting. Asked for a rate it does not run at
  with no conversion, each of his two is refused with 0x88890008, opens in its own form and
  gives its hundred packets a second.
- **Silence,** thirty seconds each way, on his output and on a second one, a digital output
  nothing is plugged into. With nothing playing the computer's sound gives no packet at all,
  in the fixed form and in its own. With silence kept playing it gives a packet every ten
  milliseconds in both. The microphone gives a hundred a second of 10 ms each throughout. The
  "four variants" of the step were read as these four: nothing playing or silence kept
  playing, in the fixed form or the device's own.
- **How late a packet is,** in two runs of ten minutes and one of thirty. A packet of the
  microphone reaches Recon 13.5 to 14.7 ms after its first sample in the middle, within
  20.5 ms for 999 in a thousand and 21.4 ms at the worst, with this session compiling beside
  it for part of the time. A packet of the computer's sound comes before the moment it is
  stamped with: 25 to 30 ms before in the middle, 18 ms at the least, 38 just after it opens.
  No stamp was marked as wrong in 600,000 packets, and beyond each stream's first packet one
  gap was marked in all, in the microphone's thirty minutes.
- **The clocks.** By the stamps on its packets against the samples counted, the microphone's
  card ran 14.5 and 16.5 parts in a million fast in the two ten minutes and 20.1 in the
  thirty; the output's about 12.5 in all three. Two other readings were taken beside the stamps:
  the moments the packets reached the gate, by its own reading of the clock, and what
  Windows calls the stream's own count. In ten minutes they said 4 and 0 for the microphone
  and 0 and 0 for the output; in thirty, 19 and 16, and 8 and 0. So over a long stretch they
  come to the stamps for the microphone, and in a stream's first minutes they say nothing of
  its card. The gate first held each of them against the stamps as a check, within ten parts
  in a million, and it failed both times by the nature of what it compared; it is taken out,
  and nothing checks the stamps against a second clock until S5.8's run through the
  loudspeaker and the microphone.
- **Opening the microphone.** A tone played at 40 dB under full is recorded on his output at
  62.9 dB under before the microphone opens, with it open and after it closes, and on the
  second output at 41.9 each time. Turned down to a fifth while the microphone is open, on
  purpose, it is recorded 14 dB lower and the check turns red. Opened as a call, on the
  device Windows keeps for calls, the tone did not fall: Windows' setting for calls is the
  default one here, so either it does not turn down a program's own sound or that output,
  which was not told apart.
- **The volume.** On his output at 22%, which Windows itself calls 22.9 dB down, the tone is
  recorded exactly 22.9 dB under what was played; at a fifth of that, 46.9 dB under; muted,
  not under at all. On the second output at 88%, 1.9 dB by Windows' word and in the
  recording; at a fifth, 26.3 dB under; muted, as before the mute. The step's "at 100%" was
  taken at the volume he had: the gate never sets the volume higher than it finds it, and
  puts it back.
- **What an output does is in the recording, and one thing is not explained.** In about a
  third of its runs the second output gave silence for one to seven seconds while the tone
  was playing, mostly after a rest, and then brought its sound up over some seconds; the
  gate now judges a fall only against a tone that is as loud after as before, and says NOT
  RUN otherwise. On his own output the tone was steady in both runs that were judged. One
  run before them recorded nothing at all of it for twelve seconds, at a time the gate did
  not yet look at the mute or print the meter: muted later, his output records the tone
  whole, so the mute does not explain it. Whether the output itself was silent then, or
  only what Recon was handed, is not known; S5.8's proof, a click in the file for every
  flash, is where it shows if it is real.
- **One library more.** With a device's name read, the program asks Windows for
  `propsys.dll` at its start, a library every Windows has; the product build has none of it.
- Not here to be tried: a Bluetooth headset, an output of eight channels, a microphone that
  is not on USB, another machine.

**Measured at S5.7, 2026-12-29, on this machine,** a release build of the checks. The
recorder records a window of 960x540 that counts thirty a second, on top of everything on
his real screen, and every file is read back picture by picture: one that is not the
window's, counted and whole, fails. In the run that closes the step's own part, twenty
files and 1,586 pictures, none failed. Each failure is named as what it was: real, put in
on purpose by a flag, or sent as a message to the recorder's own window.

- **Made ready and begun.** A recording is made ready in 0.5 to 0.6 s: the card opened,
  the capture started, the encoder found, the working file open. Begun, it answers in
  0.2 ms, and the first picture shows what the window showed at the release, to one count.
- **The pacer.** A picture for every tick of the recording's own clock, 121 for 120.3; the
  latest handed over 0.7 ms after its tick, and 1.9 ms at the most to convert and hand
  over; the writer one picture behind at the most. A pause of a second is out of the file:
  the window's count jumps once, by 31, and the file's time runs evenly across it.
- **Stop** answers with the file closed in about 40 ms, and the file is kept 7 ms after
  that. Meanwhile the working file was put on the disk through its second handle every two
  seconds, in 11.5 ms at the longest.
- **A small area,** 200x120, goes through Windows' own encoder from memory: 91 pictures for
  90.0 ticks, the first frame handed over again for every tick it was withheld.
- **What ends a recording, put in on purpose:** Windows closing the capture, the card lost,
  the encoder refusing a picture. Each ends it within 40 ms, and all sixty pictures handed
  over by then are kept. The disk's floor set a gigabyte above the room there is ends it at
  the first look, 1.05 s in. The recorder held up for six seconds ends it with the
  sixty-one pictures from before the stretch, and nothing of the stretch.
- **What ends a recording, by a message to its own window:** a lock, a changed display,
  going to sleep, the display switched off. Each is closed and kept 26 to 28 ms after the
  notice. A lock keeps 46 of the 61 pictures handed over, its last half second off; the
  others keep all 61.
- **Stop at its limit.** With the writer hung on one picture on purpose, Stop answers
  5.00 s later, the working file is left, and a new recording is refused while the old one
  hangs. The next start keeps the 45 pictures that had reached the file.
- **A close that is refused,** on purpose. With the sink shut down and the file let go all
  the same, Recon can open the working file alone and the next start keeps 72 of the 76
  pictures handed over: the last fragment is the price. With neither done, as the code was
  before this step, the file stays held and the next start cannot have it: the step's
  inference, proved.
- **Windows shutting down,** by the message Windows asks with: the recorder says yes 41 ms
  later with the file closed, the file is left and not yet kept, and the next start proves
  it sample by sample, though the writer closed it, and keeps all 76 pictures.
- **Quit** stops in full before it answers, in 42 ms. Stopped while paused, a recording is
  kept as far as the pause.
- **A crash,** real: the recording program killed six seconds in, a pause of a second in
  what it had recorded. The next start keeps 135 pictures for the 150 recorded by then,
  the pause still out of them. While it was still recording, its working file was not
  taken for an orphan.
- **Thirty recordings of five seconds in one program:** all kept, all five seconds long.
  Its memory does not grow: 126 to 132 MB from the second to the twenty-ninth in one run,
  76 to 89 MB throughout in another.
- **The display kept on.** The recorder's own request, as Windows hands it back when it is
  withdrawn, names the display. Windows as a whole was already being asked for the same by
  something else before the recording, so its figure could not show the recorder's part.
- **Two libraries more.** The checks build now asks for `wtsapi32.dll` and `powrprof.dll`
  at its start, for the notices of a lock and of sleep. Every Windows has both, an N
  edition too; the product build has neither yet.
- **The checks notice.** With the lock's cut left out on purpose, the lock's line fails;
  with the close left as it was before this step, the held file fails.

---

# Part 6: the steps

Each step closes on evidence, as every stage of Recon has. The diagnostic flags live behind
`stage0-checks`, use a store and settings of their own beside the executable and never the
user's, and the product build has none of them. Every new action's undo is named in 3.7.
Every step that changes behaviour is medium risk or higher and gets the review of
`project-os/Code_review.md`; S5.7, S5.9 and S5.12 touch files the user believes are kept and
are high. A step with letters is several short sessions, and each letter closes on its own
evidence, so a step is never ticked on part of it.

The first six steps are gates. They build no interface and their only product is evidence.
Any of them may send the plan back to a named fallback; that is what they are for. Files the
gates need are opened in Edge, the same engine as the web view, until S5.5 builds the address
the web view needs. `ffprobe`, where Rotem has it, is a second opinion on his machine only,
never shipped and never linked.

- [x] **S5.0 Rotem answers C1 to C4.** Answered on 2026-12-26: Pause by its button alone, no
      longest recording, the tall area as recommended, everything written anew; C22 and C23
      by D8 and D9. The others wait for the group named over them.
- [x] **S5.1 Gate: the ground.** (a) Build with the Media Foundation features on and list the
      program's import table. Pass: `mfplat.dll`, `mfreadwrite.dll` and `mf.dll` are not static
      imports; late loading or Recon's own run-time table is decided here, with a Decisions
      entry. (b) A synthetic source under `stage0-checks`: a frame counter, corner markers,
      colour patches, optional noise, any size up to 4096x2304, and 48 kHz sound with a click
      each second in step with a flash, feeding the same convert, encode and write path the
      product will use. It gives exact pixel truth, makes a 1 GB file in minutes with noise,
      and lets S5.4 and S5.5 run without waiting on any capture question. (c) The box walker
      of 3.3. Model: Fable 5.1, it decides how everything after it is written.
      **Built and run on 2026-12-26; checked at Rotem's `Check it` and closed on 2026-12-27.**
      (a) Linked the ordinary way, the program does not start at all with a broken
      `mfplat.dll` lying beside it, which stands in for a Windows that has none: exit
      0xC000012F and not a line printed, for a flag that has nothing to do with video too.
      Delay-loaded by `host/build.rs`, the same start runs, takes Windows' own three from
      Windows' own folder and works; told to look for a library no Windows has, it names the
      Media Feature Pack and the still capture works. A real N edition stays unverified.
      **Decided: delay-loading, over a table of Recon's own** (`project-os/Decisions.md`,
      2026-12-27). The `windows` crate types every function, where a table types the twelve
      in use by hand and a wrong one corrupts memory in silence. Its trap, that a call with
      no library there ends the program, is closed by `video::media`: nothing reaches Media
      Foundation without a `Media`, which exists only once all three were found. The check
      added three things. It holds in a release build. Everything made through that door
      now borrows it, so the compiler refuses a `Media` let go while a card or a writer
      lives, which is the teardown crash of 3.2. And `--video-ground` holds the late list
      against the twelve functions the checks call, both ways, which catches the linker
      leaving one out without a word (windows-rs issue 5442, open since 2026-11-19)
      [source]. `d3d11.dll` stays an ordinary import: 0.4 ms a start, measured. What would
      change it: another linker than Microsoft's, or a real N edition behaving otherwise
      than the stand-in.
      (b) `--video-make` paints and sounds the source and sends it through convert, encode
      and write; `--video-read` decodes the file and holds every picture's number and time,
      the flash and the click against what went in. Nine files, 146x64 to 4096x2304 and
      2160x3840, one of odd size, two in fragments, one of 1.24 GB written in 8 s by a debug
      build: all as they went in. Broken on purpose three ways, a repeated picture, a late
      sound, a shifted time, each turns red. (c) `--video-boxes` prints 3.3's facts from the
      file's bytes. What the three found is in Part 5.
- [x] **S5.2 Gate: frames only.** The capture of 3.2 with no encoder, frames read back as
      PNG: the route runs unpackaged; the border, with the request and without it, with
      Windows' setting on and off, by eye and in the frames; the pointer; Recon's keep-out
      windows absent from the frames and from a GDI copy; the frames delivered a second with
      the update interval left alone, on a moving and on a still screen; the clock's frequency
      and the capture's timestamp against it; one clip with HDR switched on by Rotem. Model:
      Fable 5.1, its evidence decides the capture route.
      **Built, run and closed on 2026-12-27; the route stands** (`project-os/Decisions.md`,
      2026-12-27). Rotem's eye: an orange border around the whole screen when it is drawn,
      and the screen's edge clean with the border asked off and Windows' setting on. He ran
      the gate with Windows' setting switched off (Part 5). The clip with HDR on is not
      made: D11.
      `--video-frames` captures the display
      through 3.2's route with no encoder and reads the frames back: nineteen checks pass.
      Broken on purpose four ways at once, the cut one pixel off, a window not kept out, the
      pointer never switched off, a frame's time in another unit, each turns red.
      `--video-look` holds one capture open for ten seconds, set as a recording will be,
      and says first what Windows answered. What was found is in
      Part 5; the route stands, and nothing in it sends the plan back to Desktop Duplication.
- [x] **S5.3 Gate: to a file.** (a) One size from the synthetic source, read back frame by
      frame: marker edges on the exact pixel; flat patches averaged over their inner area
      within 3 levels of 255 per channel; black and white as 0 and 255; thirty frames a second
      of wall time, plus or minus one; both tracks starting at zero. A crop shifted by 1 px and
      a frame converted with the wrong matrix must each FAIL at those same tolerances. (b) A
      captured window that counts for four seconds, freezes for four with the pointer still,
      and counts again: the frozen stretch decodes as identical pictures, counters advance by
      the expected step with repeats and skips printed, and the log says whether the encoder
      took the same texture twice. (c) Sizes: odd, 64x64, 1920x1080, 4096 wide, the scaled
      5120x1440 with markers within 1 px of their computed places, and from the synthetic
      source 4096x2304 capped at twenty-six a second and 2160x3840, each with the encoder's
      name, every setting read back, and profile, level, B-frames, colour tag and time base
      read from the file; the software encoder forced, with its rate at 4096x1152. (d) Load
      on processor and card, frames dropped, and the same scripted minute of real scrolling
      and typing at three quality values, each with its megabytes. It ends with files handed
      to Rotem: the scaled whole screen with 12 px Hebrew and English text beside a still
      capture, and a pixel-for-pixel 1920x1080 one at each quality. He judges the text and
      picks the quality, as F59 was judged, and the number goes into 3.3 and C2. The files
      are opened in Edge, in Windows' player and in one video editor. Model: Fable 5.1, its
      evidence decides the encoding route.
      S5.1 already found the 146 px floor and the fallback past 4096 (Part 5): (c) starts there.
      **Built, run, picked by Rotem and closed on 2026-12-27; the encoding route stands.** At 1920x1080 every corner ends
      on its own pixel, every flat colour comes back within 1.22 of 255 where 3 is allowed,
      black is 0 and white 255, the file holds thirty pictures a second fed by the clock,
      and both tracks start at zero. The picture one pixel off and the wrong colour matrix,
      each put in on purpose, each fail. The same holds at the six other sizes, in a file
      in fragments, and through Windows' own encoder in software, which `--software` forces
      and which (c) needs. What was found is in Part 5.
      (b) `--video-screen <file>`: a window on the real screen that counts, freezes and
      counts is recorded and held against what it showed and when. Every picture is the one
      the window had at that moment, none repeated and none skipped, and the frozen stretch
      is one picture. The encoder takes the same texture again, on a still screen and 120
      times in a row flat out. (c) `--video-sizes`: thirteen files, 64x64 to 4096x2304, his
      whole screen shrunk to 4096x1152 among them, every edge under a third of a pixel from its
      computed place; the encoder's name, its settings read back, and the file's own facts
      each judged. Broken on purpose seven ways, each turns red: a new frame missed, a
      frozen picture that changes, a picture two late, the shrunk picture two pixels narrow,
      a source one pixel off at its own size and shrunk, the wrong colour matrix.
      (d) `--video-record <folder> --area ...` records any part of the real screen, says what it
      took and how far behind the clock it fell, makes a file for each step from the very same
      pictures, and reads from every picture which moment of the page it shows. Two things
      came out of looking closely, and both are in 3.3: the key frames' flicker is ended, and
      a wide area is shrunk by Recon itself. Broken on purpose, each turns red: a key frame one
      step coarser, the card's own shrinking, a frame missed once in a hundred.
      Rotem saw the samples, the minute of scrolling and typing at three steps, a page standing
      still, and his whole screen shrunk by Recon and by the card, and picked B, step 26. The
      same day he said what the recordings are for, and that weight comes first (D12): the key
      frames went five seconds apart, the card takes its time, the sound went to 96 kbit/s, and
      a pass after Stop was tried and set aside (3.3, Part 5). Opened in Edge, in Windows'
      playback engine and in its editing engine. For a later hand, and holding nothing up: the
      player's and an editor's own windows, and another maker's card.
- [x] **S5.4 Gate: a recording that survives.** Through S5.3's exact pipeline, the same
      device, the hosted hardware encoder, the sound track, once with the writer making the
      fragmented file from the container type and once with the fragmented sink made directly
      and its settings on it. The boxes dumped. The process killed at 2, 10 and 60 s: pass is
      a recovered length of at least the kill time minus one fragment minus one second, the
      counter never backwards, the last counter matching the length, the flash-to-click offset
      unchanged. The rewrite timed on a ten-minute and a sixty-minute file, its times compared
      sample by sample with the working file's, and the process killed DURING the rewrite. A
      noise file past 4 GB. A tail of zeros. It ends with the Decisions entry of 3.6's four
      outcomes, taking S5.3's colour-tag finding as an input. Model: Fable 5.1, it decides
      what "kept" means.
      **Built, run and closed on 2026-12-28; the design of 3.6 stands, with two of its parts
      settled** (`project-os/Decisions.md`, 2026-12-28). `--video-survive <folder>` ends
      recordings by force 2, 10 and 60 s in, by both ways of writing the fragments, and holds
      what is left against what had been recorded: all but the last 0.1 to 0.6 s, every
      picture its own, every click on its flash. It rewrites ten minutes, an hour and five
      gigabytes, each sample held against the working file's to the last byte; ends the
      rewriting by force at twelve moments; and tears a file nine ways. **The kept file is
      written by Recon's own rewriter,** `host/src/video/kept.rs`: Windows' own moves an
      hour's pictures in time, all but twenty of them, and takes zeros for pictures. **The
      working file is one Recon opens itself,** so that it can be put on the disk every two
      seconds. **A file found at a start is proved first,** one the writer closed too.
      Broken on purpose, `--unproved` keeps the torn files without proving their
      samples, and the checks turn red. What was found is in Part 5; the colours need
      nothing more, both the stream and the container saying them since S5.1.
- [x] **S5.5 Gate: playing and the exact frame.** A throwaway page and the ranged address:
      the content policy; seek and play of a synthetic file over 1 GB, with sound; both
      processes' memory logged over ten minutes of scrubbing, growth between minute 2 and
      minute 10 under a stated figure and not rising with bytes served; the range
      arithmetic's unit tests; the page's frame time against the host's decoded frame against
      the counter in the picture; stepping across a run of repeated frames, where the counter
      stays and the index advances; the still's colour patches against the paused player, at a
      height under 720 and one over; a height that is not a multiple of 16, its last row
      picture and not padding; the time from "this frame" to a still; autoplay measured; a click
      on the timeline and a drag along it timed with the key frames five seconds apart, as 3.3
      has them, on his whole screen too. One
      S5.3 file and one S5.4 recovered file are replayed here in the web view itself. Model:
      Fable 5.1, it settles the exact frame.
      **Built, run and closed on 2026-12-28; playing from the ranged address stands, with one
      thing added to it** (`project-os/Decisions.md`, 2026-12-28). `--video-play <folder>`
      makes its films, plays them in the web view from `http://video.localhost`, on a desktop
      nobody sees, and judges what the page saw against the file's own index, the picture
      Windows decodes and the made picture's truth: 65 checks pass and none fails, in thirteen
      minutes.
      **The address names the file's version:** with another film put behind the same address
      the page went on showing the first, out of the web view's own memory, which the tag the
      plan relied on does not reach. **"This frame" is the frame:** the page's time, the
      host's picture and the number in the picture agree everywhere, and the still's colours
      are the paused player's. **The policy needs its one line and no more,** and gets it
      with the player, S5.10: no build has it yet. Broken on purpose three ways, each turns
      red: the host one picture off, the still read as BT.601, an answer one byte short. The
      times of a click, a drag and a still are measured and held against no figure; what was
      found is in Part 5. For a person's hand, and holding nothing up: a drag along the line
      of a whole-screen recording, which shows about seven pictures a second.
- [x] **S5.6 Gate: sound measured.** Both streams opened and nothing written: every device's
      format logged and the fixed format's refusal forced once; packets a second in thirty
      seconds of true silence, in the four variants 3.5 names; the worst packet lateness per
      source, which sets the mixer's delay; the drift's slope per source over ten minutes; a
      steady 1 kHz tone's loopback level before and after the microphone opens, where a drop
      of more than 1 dB fails; the level at 100%, at 20% and muted. A 7.1 output and a
      Bluetooth headset, each if he has one, otherwise written down as unverified. Model:
      Fable 5.1, two clocks.
      **Built, run and closed on 2026-12-28; the design of 3.5 stands, with its figures in.**
      `--video-sound` opens his microphone and his output the way a recording will
      (`host/src/video/sound.rs`), writes nothing, and says what it measured; it waits for
      the computer to be quiet before the parts that need it, plays a soft tone for a quarter
      of a minute, and never sets the volume higher than it finds it. **Every device here
      takes the one fixed form.** **A mixer 40 ms behind the clock would have had every
      packet;** it keeps 100. **The cards run 20 and 12 parts in a million fast,** so the
      corrector has work once or twice an hour, and none in a quarter of an hour. **Opening
      the microphone leaves the computer's sound as it was,** to a hundredth of a dB, and a
      fall put in on purpose turns the check red. **What is recorded of the computer's
      sound follows Windows' volume,** 23 dB under at his 22%, and not its mute: whether
      Recon undoes that is his call, C29, wanted before S5.8. A check of the gate's own was
      taken out: it held two other readings of a card's clock against the stamps, and they
      are not readings of it in a stream's first minutes. One run that recorded nothing of
      the tone is not explained, and is S5.8's to catch. What was found is in Part 5. Not
      here to be tried: a Bluetooth headset, an output of eight channels.
- [x] **S5.7 The engine.** *Ticked on 2027-01-01 at Rotem's word, the proofs it still owed let go: he runs Recon, and a bug he finds is fixed then.*
      Built, and run as far as one session can, on 2026-12-29; what
      is still owed is at this step's end. C5 to C8 are answered, 2026-12-28. (a) Start,
      pause, resume, stop, the pacer, the clock, the
      first-frame timeout proved with a flag that withholds frames. (b) The one way down, each
      failure named as real or injected: a lock (real, Win+L by Rotem), a display change
      (real, a resolution changed and restored by the flag), sleep and display power-off (real,
      by Rotem), a lost device and a dead encoder (injected, and named as injected), a full
      disk (the floor set by flag above the present free space). The recorded area is filled
      by the marker window, and afterwards every frame in the file is read back: a frame
      without the markers FAILS. Stop answering inside its limit with the writer blocked on
      purpose. The display kept awake. The working file as 3.6 has it since S5.4: opened by
      Recon, under a sink of its own making, put on the disk every two seconds through a second
      handle, and at Stop its last bytes written, the sink shut down and the file closed, in
      that order. Today `finish` stops at the first of the three that fails: on the one way
      down the sink is shut and the file closed all the same, or the working file may stay
      held and the recovery cannot have it [inference, proved here by an injected failure].
      (c) Quit and Windows shutting down during a recording;
      recovery at the next start, by `kept.rs`, every file found proved first, one the writer
      closed too, and a recording with a pause in it among them; thirty five-second recordings in one process with no crash
      and memory flat from the fifth to the thirtieth; one two-hour recording, the longest he expects (C2), its size,
      its drift and its seconds from Stop to a closed file; the Windows N wording and the
      privacy refusal's wording. Host only, driven by flags. Model: Fable 5.1, high risk.
      Ready before the release: the engine prepared while the area is marked, and with the
      first frame withheld for two seconds by a flag, the picture still starts at the release.
      **Built and run on 2026-12-29, and not ticked yet.** `host/src/video/engine.rs` is the
      recorder, `watch.rs` the window it hears Windows through, and `--video-engine <folder>`
      their check, on the real screen, in the checks build only. Everything in (a) holds;
      in (b) the lost card, the dead encoder, the closed capture and the full disk, put in
      on purpose, the lock, the changed display, sleep and the display switched off as
      messages to the recorder's own window, Stop at its limit with the writer hung, and
      the close that is refused; in (c) Quit, a shutdown as the message Windows asks with,
      recovery of a killed recording with a pause in it and of one the writer closed, and
      thirty recordings in one program. Every picture of every file was the marker
      window's. What was found is in Part 5, and how it is built in 3.2, 3.4 and 3.6 and
      in `project-os/Decisions.md`, 2026-12-29.
      **Where it left the plan's words:** the writer has no callback for being closed,
      since whoever asks Stop waits at its limit and that does the same; a session taken
      off the screen ends a recording as a lock does; a recorder that was not running for
      five seconds ends the recording there; a folder takes one recording. The sound's
      track is fed silence until S5.8 puts the mixer there. The words a person reads for
      each end and each refusal are written and provisional until S5.11 shows them; the
      one for an N edition is S5.1's, the one for a privacy refusal is new, and neither
      refusal could be had for real on this machine.
      **Still owed before this is ticked:** the two-hour recording; a lock, a sleep and the
      display switched off, each for real and by Rotem's hand, which the check waits for
      under `--only lock`, `sleep` and `display-off`; and the display's size really
      changed and put back, which `--only display` does by itself and waits for his word,
      since his screen blinks. A real shutdown or sign-out during a recording is not
      tried by anything here.
- [x] **S5.8 Sound in the file.** *Ticked on 2027-01-01 at Rotem's word, the proofs it still owed let go: he runs Recon, and a bug he finds is fixed then.*
      Begun on 2026-12-29; what is built and what is owed is
      at this step's end. C29 is answered, 2026-12-29: as it was made. (a) The mixer on S5.7's clock, the
      limiter, the corrector, on `sound.rs` as S5.6 left it: 100 ms behind the clock, the
      computer's sound placed by its stamp, which is the moment it is heard, and a watch for
      a stretch of the computer's sound that comes as silence while something plays.
      The proof: a window flashes white for 100 ms each second while the same thread plays a
      click at the same instant; ten minutes are recorded; the file is read back, the first
      white frame and the click's onset found, a line fitted through all six hundred offsets,
      and its slope, the per-source slopes from the packet log and the count and size of
      re-anchors printed. The corrector is proved with a flag that mis-states one source's
      rate by 500 parts in a million: the offset stays under the threshold with at least one
      re-anchor, and the same run with the corrector switched off must FAIL. A second
      ten-minute run has loopback off and the speaker audible to the microphone, or a loop
      cable, so the microphone's clock is the one judged. Both tracks end within one frame of
      each other after a normal Stop, after a pause and after a failure stop. The run starts
      with thirty seconds of true silence. (b) Device states: a default changed, a device
      pulled (C5), the busy state, no microphone, privacy off. Speech at 96
      kbit/s beside the same at 192, for Rotem's ear (D12). Model: Fable 5.1.
      The first words: a click played at the instant of the release, the first frame withheld
      for two seconds, must be in the file at its start; the same run with sound dropped
      until the first frame must FAIL.
      S5.1 measured that a file's first ten milliseconds of sound come back silent (Part 5), so
      a click no longer than that is lost by the encoding and not by the engine: the click here
      lasts longer, or the file is given a short lead-in, and which of the two is settled here.
      **Begun on 2026-12-29, by night, with nothing played.** Built, in the checks build
      only: `mix.rs`, the two sources laid by their count and added, the corrector, the
      limiter and the recording's clock with its pauses, all of it arithmetic and held by
      nine tests that make no sound, a card that runs 500 parts in a million fast among
      them, kept within the threshold with the corrector and run away without it;
      `listen.rs`, a thread for each source, which opens the device again when it goes or
      another takes its place, tells no device from one shut by privacy and from one not
      available, and hands the computer's sound on as loud as it was made (C29), 13.99
      times at his 22%; and the recorder, `engine.rs`, which lays and hands on the sum at
      every tick. The recorder's own check has a part for it, `--only sound`: his
      microphone and the computer's sound through six seconds with a pause in them, the
      microphone in the file from the release to Stop, nothing laid anew, nothing too
      late, the file not silent, and let go once judged since it holds the room.
      **Found on the way:** the recording's clock, read a tenth of a second behind just
      after a pause, stood past the pause's beginning, so a tenth of a second of the
      microphone was let go at every resume; it now stands still through a pause.
      **A screen saver is held off by the recorder (C30), found and built on 2026-12-29.**
      The first try of the flash and the click ran while Rotem was away: forty seconds in,
      his screen saver came on, and the recorder went on and recorded the screen saver for
      the rest of the run. Asking Windows to keep the display on does not hold a screen
      saver back. His call, the same day: held off. `saver.rs` switches Windows' screen
      saver off from the release to the end and back on after (3.2). The check's part
      `saver` holds it to that, three lines: off while a recording runs, with what he
      chose in Windows still reading as on, and on again after the end; left off by a
      recording program killed in the middle, and put back by the next start; and nothing
      switched where none would start anyway. That the switch does hold a screen saver
      back was seen on his computer: with it off, 1,008 s passed without a touch and none
      started, where his starts at 120. Not yet seen: a recording under its own hold
      through more than two minutes without a touch, which rides on S5.7's long run. A
      part of the check is no longer run while a screen saver is on the screen, and a run
      that one came into says so and judges nothing.
      **The first words are proved (2026-12-29).** `--only words`: a faint click played at
      the instant of the release, the first frame withheld for two seconds, is in the file
      31.9 ms in. With `--broken waits`, what was heard before the first frame let go, the
      same run FAILS: the file's first sound is 2,042 ms in. The click lasts 20 ms, twice
      what a file loses at its very start, and the file is given no lead-in: settled.
      **The flash and the click, as far as they went.** One whole run of ten minutes, on
      the build before the judgement changed and with the window at its earlier size:
      630 s recorded, all 600 clicks in the file, every flash with its click, a click
      +32.8 ms from its flash in the middle and +35.1 at the most; nothing laid anew, no
      gap, nothing too late, the stamps within 8.8 ms of the count, and 7.4 ms of parting
      over the run by the line that fits them. It FAILED all the same, on one flash:
      another sound of the computer's, 0.42 s before a click, was taken for that click.
      The judgement now looks for each flash's own click, a short sound with quiet before
      and after it, and names apart a flash another sound was over and a flash with no
      sound near it at all; and the click player says so when it stops by itself. The run
      on the final build is owed.
      **Found on the way, cause not established:** one build of the check stopped being
      heard by the recorder in the middle of a run, about when Rotem came back to the
      computer, and stayed unheard under that program's name, while the next build, under
      another name, was heard at once. Windows keeps a volume and an output for each
      program by itself, and the recorder hears only what is played on the output it
      listens to; what was read of Windows' own record for that program showed no mute.
      The recorder counted the stretch as one gone deaf, as it is built to; the word a
      person reads for it is S5.11's.
      **The clicks are stopped at Rotem's word, 2026-12-29:** he could not go on hearing
      them at the computer. A run of a minute or two is fine by him; the long ones wait
      until he says he is away. The clicks are now played at a hundredth of full, since
      the computer's sound is recorded as it was made and a faint click is found all the
      same. **The check's window is 480 by 270 in the bottom left corner from the same
      day,** his ask: it stood on top of what he was working in. The figures of Part 5
      measured before that are of 960 by 540.
      **Still owed, each of them minutes of clicks on end, so when Rotem says he is away
      from the computer:** the flash and the click through ten minutes on the final build,
      with its thirty seconds of true silence; the corrector's run and its run that must
      FAIL; and the run judged by the microphone, `--only clicks-mic`, whose clicks have
      to be loud enough to cross the room. With him: (b), the devices pulled and changed;
      and his ear on speech at 96 and 192. Also owed, and silent: a source that refuses
      the fixed form is said to be not supported yet and gives nothing, where the plan
      has it converted from its own form.
      **One picture that went back, 2026-12-29, cause not established.** In one silent
      run of the whole check, the thirtieth of thirty recordings held a picture from two
      frames back, count 5153 after 5155, and then that same picture to its end, 28 times,
      0.93 s; the program's memory after it stood at 135 MB, where it stands at 71 to 92
      after a thirtieth that went well. The same part twice more and the whole
      check once more were clean. The picture is the recorder's to explain before S5.7 is
      ticked: a capture that handed over an older frame and then none, or a card that
      stood still. From here the recorder counts frames that come saying a moment no later
      than one before them, the check says which picture went back, and `--only counts`
      reads any file's counts.
- [x] **S5.9 The recording as a document.** (a) The store: the new kind, the streamed write,
      the thumbnail and its branch, the frame index, the recovered recording, the disk figure,
      the trash, all of it back after a restart. Compatibility in both directions: the
      previous release started with its data folder pointed at a copy of the check store this
      step wrote, every file's hash the same before and after and the log showing the skipped
      line; and this build run against a store and a trash written by the previous release,
      every document, note, tab and trashed item opening, deleting and un-deleting as before,
      by count and by a hash of each folder. (b) The page: the timeline's badge, the event of
      its own, the selected tab, with a tab other than Main selected Stop shows the recording
      in that tab and in Main and after a restart, the timeline walk onto a recording and off
      it, delete and Ctrl+Z. Driven by recordings the flags make. Closes with a Decisions
      entry. Model: Fable 5.1, high risk.
      **Both letters are built and closed on their evidence, in the checks build only: (a)
      on 2026-12-29 and (b) on 2026-12-30.** (a), as built (`host/src/video/recorded.rs`, `store.rs`,
      `editor.rs`): a recording takes a document's number and folder when its area is
      chosen, and the recorder writes there as it runs; the folder gets its thumbnail and,
      last, its `document.json` of the kind `recording` once the file is kept, so a folder
      with a record always has its file. A recording is not among the picture documents:
      it stands in a list of its own beside them and the opened files, where nothing that
      composes, copies or annotates a picture can reach it, and the timeline's list, the
      thumbnail, the delete, the trash and the storage figure take it through the doors
      they have. Three things 3.7 left to the build: the index of its pictures is not
      kept as a file, it is the recording's own, read when asked for (S5.5's `Index`), so
      there is no second copy to disagree with the file; the thumbnail is the first
      picture, what a player shows before it plays; and a folder with a recording and no
      record is what a start takes for one left unfinished, noted by the startup read
      itself, proved and kept on a thread once the list is whole, and listed marked as
      recovered (C8). The kind exists only in a build that has the recorder: the product
      build reads such a record as every Recon before it does, as a kind it does not know,
      until S5.12.
      The proof, `node host/checks/recording-store.mjs`, 28 lines and none failing on the
      final build. The store's own check, `--video-document`: the working file in its own
      document's folder growing as it records, 12 KB a second in and 45 KB three seconds
      in, no record and not on the timeline yet; kept, the folder holds the recording,
      the record and the thumbnail and nothing else; the record says what the file's own
      index says, 3.03 s in 91 pictures, 480 by 270; the thumbnail 320 by 180; the
      timeline's line with its length; the storage figure equal to a walk of the folders;
      the thumbnail handed over as kept, and with it gone made again from the recording
      itself, the same bytes, no picture file looked for; a restart, the program started
      again on the store, seeing the same lines; deleted, the folder in the trash whole
      and the same bytes, off the timeline, in the trash's list, the figure down by its
      size, and a restart agreeing; brought back, the same bytes, and a restart agreeing;
      a recording whose program was killed three seconds in, kept by the next start with
      72 of about 90 pictures, marked as recovered, its working file and the screen
      saver's note gone, and nothing recovered a second time; a selection given up, and a
      recording that got no frame, leaving no folder; a record whose recording is gone,
      not listed and left as it is. Then the 1d54811 release, the one from before
      recordings, started for real on a copy of that store: every file of the documents
      and the trash, 14 of them, the same bytes after as before and none added, its log
      naming the recording it skipped as a kind it does not know, its timeline and its
      trash showing the pictures and not the recordings. And this build on a store that
      release wrote, three documents with their notes, two it had deleted and its tabs:
      each opened, deleted, brought back and opened again, each trashed one brought back
      and deleted again, every folder the same bytes after as before, the tabs untouched.
      The editor's own automated run, on a desktop nobody sees, on this code and on the
      code before it: the same lines pass, fail and are not run in both.
      **(b), as built** (`editor/index.html`, `editor.rs`, `recorded.rs`). Rotem's two
      calls on the timeline, 2026-12-29: a recording's length sits in a small dark label
      at its thumbnail's bottom right, and one a start kept has the word Recovered at its
      bottom left. With a recording on screen the window is in its other mode and holds
      no picture, in the page or in the host, so every tool, the copy, the save and the
      zoom find nothing to work on, as in the empty editor. The tools' sidebar is gone,
      the band under the stage shows the recording's size with the tabs where they were,
      and the recording's first picture, decoded by the host, stands fitted in the stage
      and never enlarged, until S5.10 puts the player there. A finished recording is put
      on screen by the host and announced by an event of its own, `recording-ready`, and
      the page adds it to the selected tab as it adds a capture; nothing is copied. One
      that a start kept is announced by `recording-recovered`: it appears on the
      timeline, in Main, and nothing else changes. Page Up and Page Down, a click on a
      thumbnail, Ctrl+Delete, the thumbnail's Delete, Ctrl+Z and Ctrl+Shift+Z take a
      recording as they take a picture. Over a recording Ctrl+C, Ctrl+Enter and Ctrl+S
      are taken and do nothing until S5.12, as Rogers' key is.
      The proof, `--editor-check --only-recordings` (`editor/recording-checks.js`), 20
      lines and none failing, on a desktop nobody sees, the recordings made by a flag of
      the checks from made pictures, the screen not recorded: the other mode and the
      picture fitted in it; the label 0:03 at the bottom right and no word Recovered; the
      status line and the band; the clipboard still holding the capture from before; a
      tool's key, a press on the stage and the three keys doing nothing; made with a tab
      after Main selected, in that tab and in Main, the tabs' file holding it; after a
      restart, the host's lists dropped and the store and the tabs read again from the
      disk, reopened as the latest document and in both; the walk from a recording onto
      a recording, onto a picture with its tools back, and onto the recording again; a
      click on its thumbnail; Ctrl+Delete into the trash with the neighbour shown, Ctrl+Z
      back on screen and still in its tab, Ctrl+Shift+Z and Ctrl+Z again; deleted from
      the timeline with a picture on screen, and back without taking the screen; one a
      start kept, the picture on screen staying and the tab not taking it, Recovered at
      the bottom left and its length at the bottom right; and the section taking its
      recordings out of the checks' store again. The editor's whole automated run, on
      a desktop nobody sees, against the same run on the code from before S5.9, whose
      806 lines are the measure: on the build with this page's code, every one of the
      806 with the same verdict and the new ones passing; on the final build, which
      differs from it in the checks' own code only, 805 the same, the 20 new ones
      passing, and one line failing that passed before, a batch delete whose three
      pictures were in the trash and whose notice stood behind a NOT COPIED from a
      capture copied while the next one arrived, a race among that section's own
      captures. It was named and not chased with another whole run.
      `recording-store.mjs` again on the final build, 28 lines. A picture of the page
      with a recording on screen was taken from the browser itself, looked at and shown
      to Rotem.
      **Left to the steps that own them:** the player and its controls, S5.10; a
      recording begun by a person, S5.11; copying and saving one, S5.12. In the trash's
      own view a recording has no length on it. The page's new parts are in the product's
      page too and cannot be reached there: no product host makes a recording or says
      the kind. The labels' own look, the font, the fill and the distances, is
      provisional in the page until Rotem states it. The known cost stands: an earlier
      Recon's thirty-day sweep removes a recording that was already in the trash.
- [x] **S5.10 Playing.** The ranged address in the product, as S5.5 left it: `serve.rs` and
      `still.rs`, the policy's one line written into `tauri.conf.json`, the address handed
      out by the host with the file's version in it, and what a drag along the line shows
      while the hand moves. Recon's own controls: play and
      pause, the line to move along, the volume and mute, remembered (D6); the keys of C15;
      delete while it plays; a playing recording paused when a new one starts. Stepping by
      frame, and "annotate this frame" giving the exact frame as an ordinary document, both in the
      first version (C27). The controls' look is his, from `project-os/Design.md` or a spec,
      none guessed (rule 1). Closes with a Decisions entry. Model: Fable 5.1 for the
      serving and the still, Opus 5 for the controls once it serves.
      **Built and closed on its evidence, 2026-12-30, in the checks build only, but for
      the policy's line, which every build now has.** Rotem's four calls of that day:
      the controls built plain and provisional, his to restyle (C32); it waits at Stop
      (C17); the keys as written (C15); and "annotate this frame" by picking a tool, the
      other way from the recommendation (C31). As built (`editor/index.html`,
      `editor.rs`, `recorded.rs`, `config.rs`, `tauri.conf.json`): the window's other
      mode holds a `<video>` where S5.9 put the first picture, played from
      `http://video.localhost/<number>?<the file's version>`, an address only the host
      hands out, each slice answered on a thread of its own. Under it, Recon's own bar
      in one row: play and pause, the time gone by, the line, the length, mute and the
      volume; never the browser's controls, and its menu is off. Space plays and
      pauses, the left and right arrows move five seconds, the up and down arrows change
      the volume by a tenth, M mutes, and the brackets step one picture, the host saying
      where the neighbour of the picture on screen is. The volume and the mute are kept
      in the settings file. A press on the line goes there and a drag follows the hand:
      a place asked for while the player is still on its way to the one before waits,
      and only the last one asked is gone to. A recording told again, as by a click on
      its own thumbnail, stays where it is. It is let go of before it is deleted, when
      another document comes on screen, and it is paused when a new recording is made
      ready. **This frame:** a tool picked over a recording pauses it and has the host
      decode the picture on screen at the recording's own size; it becomes a document
      of Recon's own, as a capture is, joins the selected tab, and takes the tool that
      was picked. The page says whose number it sends: the player's own word for the
      picture, which names it exactly, or, where that word has not come, the place the
      player stands at, which lies inside its picture; the host reads the first as the
      nearest picture and the second as the last one begun. The colour picker makes no
      document, over a recording as over a file.
      The proof, `--editor-check --only-recordings`, 39 lines and none failing on the
      final build, 19 of them the player's, on a desktop nobody sees, the films muted:
      the address and nothing refused by the policy; waiting at 0:00 of 0:12; M, Space
      and Space again, the arrows to 11 s, back to 6 s and to the start; the volume by
      tenths and remembered, the mute remembered; a step from picture 60 to 61 and back;
      a press at a quarter of the line and a drag to three quarters; a tool picked four
      seconds in making a 480 by 270 document from picture 120, the picture the player
      showed, which takes a note and joins the tab while the recording stays; shown
      again with the sound it was left with; deleted while playing and brought back
      waiting; paused by a new recording; let go when walked off. S5.5's gate, its
      policy section alone, since the policy now has its line: with the line taken out
      the page is refused the address, and as it is the film loads and nothing is
      refused. `recording-store.mjs`, 28 lines. The editor's whole automated run on a
      desktop nobody sees, against the run on the code from before S5.9: every one of the 806 lines of before with the same verdict, and the 39 of the recordings' section passing. Two
      pictures of the player were taken from the browser itself, looked at, and one
      was shown to Rotem.
      **Found on the way.** The page's own Space, which holds the pointer for a pan,
      was taking the key before the player could; the player's keys now come first. A
      click on the thumbnail of the recording on screen started it again from nothing.
      Inside the whole run the player's keys were held back by a Save As that a desktop
      nobody sees leaves open, and M went to the ruler: only the page's own menus and
      Settings hold them back now. And just after a move the player's last word is
      still of the picture before, which is why the page waits for it and says whose
      number it sends.
      **Found by Rotem's trial, 2026-12-30.** With a recording on screen after a capture,
      a press on the play button did nothing while Space played. The stage still took
      every press as a picture's: it began its own pan and held the pointer, so the
      button never heard its click. The sound button failed the same way, a drag along
      the line stopped at its first place, and with a tool left in hand a press began a
      note on the recording. Over a recording the stage now takes no press. The page's
      own checks could not see it, since a pointer event sent to the page cannot be held:
      `host/checks/player-press.mjs` has the browser itself press, move and release as a
      mouse does. On the code before, six of its eight lines FAIL; on the fix all pass.
      **Not done here:** the look is provisional until Rotem restyles it, and its
      values go into `project-os/Design.md` at his `Go rule`. Whether the still is the
      paused player's picture to the colour is S5.5's proof and was not run again. A
      real recording, made by a person and played with its sound, waits for S5.11; the
      films here are made pictures. Copying and saving a recording are S5.12's.
- [x] **S5.11 Choosing and controlling.** *Ticked on 2027-01-01 at Rotem's word, the proofs it still owed let go: he runs Recon, and a bug he finds is fixed then.*
      (a) The pause key if C1 keeps one, refused when
      taken like the others; the sound switches as C9
      decided, in the Settings rows that exist. (b) The overlay to the engine (D4, 3.13):
      Ctrl counts only once it has been let go after the shortcut and pressed again; the
      word on the overlay while it counts; a click on a lit window and a drag both record;
      Ctrl's copy with Recon left down taken out (D8), the checkbox still working as before; the capture shortcut during a recording
      as C13 decided. The proof that can fail: Ctrl+4 and a click with Ctrl never let go
      takes a picture; let go, pressed again and held, the same click records. (c) The
      outline, and the bar at the bottom middle of the display (D5): the time, Pause, Stop,
      X, the keep-out flag's answer checked, the window in front after the release being
      the one that was in front at the shortcut, Escape reaching the recorded application,
      the bar dragged aside and staying there. (d) The bar's live parts: the time standing
      still while paused, X as C7 decided, the word when the microphone is off or silent as
      C9 decided, the scaled word, where a failure's notice shows, the tray's Pause and
      Stop, and C10 as decided. The bar seen under the sharing tool he uses, or Quick
      Assist. Every size, colour and distance comes from `project-os/Design.md` or from
      Rotem, none guessed (rule 1). Until S5.12 closes, Ctrl held records only in builds
      made with the checks. Model: Fable 5.1, a new interaction.
      **Built on 2026-12-30, in the checks build, and not ticked.** His five answers of that
      day are C9, C10, C13, C33 and C34.
      **(a)** No pause key (C1). The two sound switches are on the bar (C9), kept in the
      settings file as `recording_microphone` and `recording_computer`, both on until he
      switches one off. For that the recorder listens through threads that are always
      there: a source switched off opens nothing, so Windows shows nobody listening, and
      lies in the file as silence; switched on while it runs, it is opened and joins from
      that moment (`listen.rs`, `Engine::sounds`). The recorder also says what each source
      is doing and how loud its last packet was, for the level.
      **(b)** `host/src/overlay.rs`: Ctrl is looked at on every tick of the frame's clock,
      every move, press and release, and counts only once it has been seen up since the
      overlay came up and is down again (`CtrlRule`); the capture says whether a release
      with Ctrl counting records at all, which it does not in a product build, nor while a
      recording runs. While it counts, the size above the zoom circle gains a red dot and
      REC, provisional. A click on a lit window and a drag both record. `host/src/main.rs`:
      with Ctrl counting the area goes to `video/session.rs` and no picture is made; the
      application that was in front at the shortcut gets the front back; Ctrl's copy with
      Recon left down is out of every build (D8) and the checkbox's path stands as it was;
      a capture during a recording is a picture (C13), copied with Recon left down (C35).
      **(c)** `host/src/video/bar.rs`, windows of the host's own on a thread of their own,
      on top and taking no focus. The outline is four thin windows, solid `#00B9F7`, each
      outside the area where the display has room and on the area's own edge where it has
      none; a side on the edge is shown only where Windows keeps it out of screen copies.
      The bar is the scrolling capture's kind of window, its own picture handed whole to
      Windows, which S5.4 found absent from the frames on this build: the time, Pause,
      Stop, the two sounds each with its level, and X. It is asked to be kept out once and
      the answer is read; refused, it goes to the top middle if it would lie over the area,
      and the log says when it is in the file. It is dragged by its own body and stays
      where it was put for that recording; the next one starts in the bottom middle.
      The notice that the microphone is gone (C36) is a third window of the bar's kind, at
      the bottom right, up until the microphone is back or it is pressed away, and up
      again if it goes again; one Windows will not keep out is shown only clear of the area.
      **(d)** `host/src/video/session.rs`: one thread waits for the end, however it comes.
      The time is the recording's own pictures, so it stands still through a pause. X puts
      its question on the bar itself and pauses the recording while it stands, so nothing
      of the asking is in a recording he keeps; Keep stands where X stood, so a second
      press keeps it; Throw away ends it and nothing of it is left on the disk (C7). An
      area recorded smaller says so where the time is, for four seconds. At Stop the bar
      goes and Recon comes forward on the recording (C10). An end that was not his Stop
      says why in Recon's own line, which stays; so does a recording that could not start,
      and, once in a run, a line on where Windows' setting is when Windows kept its border
      on the screen (3.2). The tray's menu opens on Pause, which turns to Resume, and
      Stop, while a recording runs; Quit there stops and keeps it first.
      Undo (rule 23): starting, pausing and stopping are no acts of undo (3.13), a
      recording thrown away is outside it by C7, and the two switches are settings, which
      rule 23 keeps outside it. Deleting a kept recording and Ctrl+Z are S5.9's.
      **The proofs,** all on the final code. `--video-interface <folder>`, on the real
      screen for half a minute, the window that counts in the bottom left corner and the
      microphone never opened: 24 lines, none failing. Windows' own word for the bar's
      window is the keep-out one; it stays on top and takes no focus; 308 by 56 in the
      bottom middle, 24 px over the taskbar; the outline up on four sides, three outside
      and one on the area's edge; a second release refused; 30 pictures a second; none in
      a second and a half of pause; dragged over the area and found there a second later;
      X pausing and asking, Keep going on; the computer's sound heard from its switch and
      let go at its switch, the settings file following; the window in front the same
      throughout; Stop ending it with the bar gone and a document of 211 pictures; where
      the bar lay over the area 0.0% of the file's pixels are its blue, and none of the
      3,000 on the picture's edge the outline's; thrown away, no document and no folder.
      The microphone stood in for as gone, no device touched: the bar's word, the notice
      224 by 56 in the bottom right with Windows' keep-out word, gone when the microphone
      is back, up again when it goes again, and pressed away while it is still gone.
      With `--broken shown`, the bar and the notice left unasked for the flag, the same
      run FAILS on three lines as it must: Windows' word 0 for each, and 88.5% of the
      pixels where the bar lay its blue.
      `--only looks` draws the bar's nine states and the notice as a picture, for his eye.
      The Ctrl rule: three unit tests of `CtrlRule`, the first of them Ctrl down from the
      shortcut and never let go through fifty looks; and on the real overlay, at his word,
      `--selftest --only-ctrl`: Ctrl down when the overlay came up and never let go, the
      drag is a picture's; let go and pressed again, Ctrl counts; where the capture did not
      say that Ctrl records, a drag with Ctrl is a picture's; a click with Ctrl on a lit
      part counts. The bar's layout, its place, the notice's, the outline's sides, the
      time's words and the level: nine unit tests. The recorder's own check, parts
      basic, sound, small, cancel and quit, after the change to its listening: 29 lines,
      none failing. The page (`--editor-check --only-recordings`, a hidden desktop): the
      recording on screen at Stop, and a line that says why it ended, still there five
      seconds on. The editor's whole run there, on the code before the notice, which
      touches nothing that run drives: all 845 lines of before with the same verdict. The
      four checks: 207 host and 18 pixel tests pass.
      **His trial, 2026-12-30:** a recording by his own hand in the checks build, from
      Ctrl+4 to the recording on screen in Recon, worked, in his words; it found the
      player's play button dead, which is S5.10's and is fixed there.
      **Still owed before the tick.** The tray's two items, which no check reaches and
      his trial did not name. The
      bar seen under the sharing tool he uses, or Quick Assist. A microphone that is on
      and gives nothing, said after three seconds, which needs the microphone open. A
      sound switched on in the middle heard in the file, which needs a sound played and
      joins S5.8's proofs. And C37.
- [x] **S5.12 Getting it out.** *Ticked on 2027-01-01 at Rotem's word, the proofs it still owed let go: he runs Recon, and a bug he finds is fixed then.*
      Copy as a file inside the clipboard's one transaction, Copy
      and Return, the outbox, its names and its sweep, C16 to C20 as decided, the size shown,
      Save As. A file copied WITHOUT the history flags is first shown to appear in Win+V. The
      clipboard's path read back under a profile folder with Hebrew in it. Copy, delete the
      recording, restart Recon, then paste. A cut and paste tried. Pasted into a folder,
      Slack, ChatGPT, Gmail and whatever else Rotem names, each result written down with the
      date, and the file played back from the target. The copy of a 1 GB file timed. Closes
      with a Decisions entry. Model: Fable 5.1, the clipboard's contract changes.
      Two times measured and written down, for a recording of one, ten and sixty minutes:
      from Stop until it plays, and from Stop until it can be pasted (Rotem, 2026-12-26).
      **Built on 2026-12-30, in the checks build, and not ticked.** At Rotem's word to
      start the next step while he was away, so none of its calls was put to him first:
      C18 and C19 are built as the plan recommends, each one line to change. C16 he
      answered on his return, `At Stop`, and it is built.
      **At Stop** (C16). When his own Stop has made the recording a document, Recon comes
      forward first and then the recording goes onto the clipboard by itself, exactly as
      Ctrl+C puts it there; the line says so for a moment. A copy that failed stays said.
      An end that was not his Stop copies nothing, so his clipboard is never written over
      by something he did not do.
      **Found on the way.** With a copy and a read of the clipboard meeting on two
      threads the program ended, its memory corrupted: Windows lets a second thread of
      one program open a clipboard the first holds with no window of its own, and one's
      emptying frees what the other reads. One thread at a time reaches the clipboard
      now, pictures included. `--clipboard-race`, on a desktop of its own: on the code
      before it the program ends inside six seconds; on the fix, 13,660 publishes against
      989,712 reads in twenty seconds, and it is still there.
      **Copy.** Over a recording Ctrl+C copies it as a file: `clipboard.rs` gains a third
      kind of publish, a file's path with the hint that a paste copies it, in the same
      single transaction, and with Windows' three documented marks that keep it out of the
      clipboard's history and the synced clipboard (C19). The path is never the store's:
      new `host/src/video/outbox.rs` writes a plain copy, flushed, into `outbox\` beside
      the documents, named `Recon 2026-12-30 16.09.mp4` by the minute the recording was
      made (C18); a name that is there gets ` (2)`. The line on screen says the name and
      the size. Ctrl+Enter does the same and the editor goes down, unless he moved on.
      **The sweep.** At every copy and at every start the clipboard itself is read: a
      copy it still names stays, and any other older than ten minutes goes. A clipboard
      that cannot be opened sweeps nothing. The outbox counts toward the disk figure.
      **Save As.** Ctrl+S opens Windows' own dialog on the last export folder with that
      name and MP4 its one type; a new file only, a name that exists is offered a free
      one, and the outcome is said as a picture's is.
      **The proofs.** `--editor-check --only-recordings` on a desktop nobody sees, the
      program run from a folder with a Hebrew name: the clipboard names one path, under
      that folder, read back letter for letter; the hint is copy; the three marks are
      there; the copy counts in the disk figure and the recording is where it was; a
      second copy gets ` (2)`; Save As writes a new file and offers a free name for one
      that exists; copied, deleted and the store read again, the clipboard still names
      the copy and it is still there; at his own Stop the recording is on the clipboard
      by itself and its line goes after a moment, and one that is only announced leaves
      the clipboard as it was; Ctrl+Enter copies and the editor goes down. A file
      of 1.14 GB is copied whole and flushed in 1.1 to 1.5 seconds, three times. Three
      unit tests: the name by the local clock across a day's and a leap day's end, the
      sweep, and a copy that is whole and never over a file. The whole editor run and the
      four checks are in the History row.
      **Still owed before the tick.** His word on C18 and C19. A real Stop by his own
      hand, with the recording pasted somewhere straight after. A file copied WITHOUT the marks shown to appear in
      Win+V, and one with them shown absent: both need his real clipboard, which a check
      would write over, so they wait for his word. A cut and paste tried in Explorer.
      Pasted into a folder, Slack, ChatGPT, Gmail and whatever else he names, and played
      back from each. The dialog itself by his hand. The two times for one, ten and sixty
      minutes, which come with S5.7's long run.
      **Out of the checks build, 2026-12-31,** the step this one named as his word; he gave
      it as "carry on to the next task". Recording, its ways out and the export are in every
      build, and the checks' own commands, plants and stand-ins in none but theirs. The
      export goes in with its button showing before Google is connected, his answer (C42).
      Nothing else he sees was changed.
      **The proofs,** on the release build itself, on a desktop nobody sees and a store of
      its own. New `host/checks/recording-product.mjs`, 19 lines, none failing, and failing
      at its first line on the release before: two recordings left by a Recon that died, one
      whole and one torn, are documents after a start; no command of the checks is there;
      played and paused by the mouse; trimmed by the frame, copied as its cut under a
      readable name onto that desktop's clipboard, undone and done again, the recording's
      own file untouched; the export says it is not registered and sends nothing; a tool
      over it makes a document; one deleted is in the trash; the registration's flag keeps
      every other setting; and all of it after another start. `lasso-start.mjs`: every
      check, as before. Ten starts each, in turns: ready in 192 ms, 195 before. At rest the
      program holds 6.4 MB, 6.2 before. The file is 16.9 MB, 15.6 before. Nine libraries
      more at its start, each in every Windows 10; Media Foundation's three are still looked
      for late. The checks build's whole editor run: every verdict as at S5.13.
      **What no check reaches:** the release with Ctrl counting in the product, since a
      desktop nobody sees has no screen to take. The code is the one his trial of 2026-12-30
      ran. His first recording in his own Recon shows it.
      **Found on the way, not changed.** In a store that holds nothing but recordings a
      crash left, the window opens empty and the timeline shows them only at the start after
      that; with one picture beside them it does not happen. And the log the product keeps
      holds a capture's timing lines and none of a recording's, so a recording that fails in
      his Recon says why on screen and leaves no trace.
- [x] **S5.16 Export to Google Drive** *Ticked on 2027-01-01 at Rotem's word, the proofs it still owed let go: he runs Recon, and a bug he finds is fixed then.*
      (D7, 3.14). It follows S5.12, and is numbered last so
      that no step is renumbered. (a) Rotem makes the registration (C25), from steps written
      out for him; its id goes into the settings file, never into the repository. (b) The
      sign-in: his browser, the answer on this machine, the token kept by Windows and found
      in neither `recon.json` nor any log; Sign out in Settings, after which an export asks
      again. (c) The upload and the link: a recording of 50 MB and one of 1 GB; the network
      cut in the middle, and Recon quit in the middle, each ending with exactly one file in
      Drive; the link read back and opened in a browser signed in to nothing; C24 as
      decided, and its refusal on a work account if he has one, otherwise written down as
      unverified. (d) As he sees it (D10): Export at the top right, its dropdown, the button loading until
      the upload ends, the link on the clipboard before the end, the Windows notification at
      the end, C28 as decided; the link opened signed in to nothing; who can open
      it, and each failure plainly: no network, the sign-in refused or run out, Drive full,
      links forbidden. A token used again after eight days proves the project is not in
      Testing. The log names the host Recon spoke to and nothing else. High risk: a file
      leaves the machine. Closes with a Decisions entry and the README's line on what
      leaves the machine. Model: Fable 5.1, it sends kept work out.
      **Built on 2026-12-30, in the checks build, against a Google of the checks' own, and
      not ticked: not one byte has gone to Google yet.** His two answers of that day are
      C24 and C38.
      **What 3.14 left for this step to pick.** The network is Windows' own HTTP
      (`host/src/video/net.rs`): no network library and no TLS library joined the tree,
      Windows' own certificates and proxy are used, and a call to any host but Google's two
      is refused before a socket opens. The sign-in for later is a file Windows encrypts
      for this user (`secret.rs`), beside the documents: the Credential Manager would put
      a line of Recon's among his saved passwords. The notification is Windows' own call
      (`toast.rs`), with Recon's name written once into his own part of the registry.
      **(a)** `recon-host.exe --drive-register <id> <key>` writes his registration into
      the settings file, every other setting kept, so the file is never edited by hand.
      His steps at Google are under this step.
      **(b)** `host/src/video/drive.rs`: the system's browser on Google's page, the answer
      back to an address on this machine, PKCE, one permission, `drive.file`. A sign-in
      Google took back is found out at the next export, which asks again. Sign out is a
      row in Settings, shown only while a sign-in is kept.
      **(c)** The id first: the file is made empty under an id Drive hands out, opened to
      anyone with the link (C24), the link put on the clipboard, and only then are the
      bytes sent, in pieces of two megabytes. An upload's address is written down, for
      this user only; cut by the network it is asked where it stands and goes on from
      there; left by a Quit it carries on at the next start. One whose address Drive no
      longer knows, or whose recording was deleted, is let go and its part taken out of
      Drive. A full Drive leaves no empty file behind.
      **(d)** Export at the top right, beside Settings, only while a recording is on
      screen (C28): its dropdown, the item, loading until the end, each step in Recon's
      line, the end in Windows' notification too.
      **The proofs,** on a desktop nobody sees and a clipboard of its own, nothing leaving
      the machine. `--video-drive`, 19 lines, none failing: refused in words with no
      registration, and nothing called; the browser opened once, asked for the one
      permission and to answer on this machine, the code proved by PKCE; what is kept
      does not hold the sign-in as itself, and neither the settings file nor the log
      holds any of it; one file in Recon's folder with the recording's own bytes; made
      and opened to the link before a byte was sent, the link on the clipboard when the
      first piece arrived; a second export with no browser and no second folder, 1.39 MB
      in six pieces of 256 KB; a piece cut half way sent again from where Drive stood; an
      upload stopped, written down and carried on as the same one file; an address Drive
      no longer knows, and a recording deleted in the middle; a link the account
      forbids; a full Drive; Sign out; a sign-in taken back; a no on Google's page.
      The page (`--editor-check --only-recordings`), five lines: the button's place and
      size and that a picture does not show it, the dropdown and Escape, an export to its
      end with the link on the clipboard, Sign out in Settings, and no registration.
      **Found on the way.** Windows' HTTP took Drive's answer to a piece, 308, for a move
      to another address and failed on it. Nothing is followed anywhere now, which also
      keeps a token from being carried to an address Recon was not given.
      **Still owed before the tick, all of it with Rotem.** His registration, by the
      steps below. Then the real thing: the consent page as Google shows it; a recording
      of 50 MB and one of 1 GB; the network cut and Recon quit in the middle, with one
      file in Drive each; the link opened in a browser signed in to nothing, before the
      end and after it; a work account's refusal, if he has one; Windows' notification
      on his own screen, which no check shows; a token used again after eight days; the
      look. The README's lines on what leaves the machine were written at S5.15, and not
      in the words first put here, "at one moment only": the code has two moments more
      (3.14). The README's steps for a registration (C25) wait until his have been walked.
      **Connected and exported, 2026-12-31.** Rotem walked the short way below with his own
      account: Personal mode, a Desktop app client named Recon, Drive's API enabled, and the
      registration written by his own hand. "It works, amazing", in his words, of an export
      to his own Drive: the first bytes Recon sent to Google. So that mode takes `drive.file`
      after all. Read on his computer after it: the sign-in is kept in the file Windows
      encrypts, unreadable as itself, and neither the settings file nor either log holds any
      of it; no upload was left behind.
      **Still owed before the tick:** the link opened in a browser signed in to nothing; a
      recording of 50 MB and one of 1 GB; the network cut and Recon quit in the middle, one
      file in Drive after each; a sign-in used again after eight days, from 2027-01-08; the
      refusal on a work account, if he has one; the look.
      **The cloud, and the history of exports, 2026-12-31** (C50 to C53), asked for by
      Rotem the evening of his first export. The button's icon is a cloud with an arrow
      going up into it, and the button is there over a picture too. Every export that
      reaches Drive is remembered: its name, its link, who can open it, its size and when.
      The menu lists them under its two lines and a rule, the newest on top, each a line
      with its name and when it went; twenty show and the rest scroll inside the menu. A
      press on a line copies that export's link again and says who can open it. Over a
      picture the two lines are away and the history is the whole menu; with none made
      yet it says so.
      *Where it is kept.* On this computer alone, beside the sign-in, in a file Windows
      encrypts for his user (`drive-exports.json`): the links open for anyone who has
      them. The page is handed names and moments only; a link never reaches it, the host
      copies it. Nothing is asked of Google to list it, so no call was added: a line says
      what was sent, not what Drive holds today, and a file he deleted in Drive keeps its
      line here, with a link that no longer opens. A history that cannot be read is set
      aside under another name, never written over. Sign out leaves it, by his word (C53).
      Nothing removes a line yet.
      *What it does not hold.* His export of 2026-12-31, made before it was built: only
      Google could say, and asking is a call Recon does not make.
      *The proofs,* on a desktop nobody sees. `--video-drive`, 23 lines, none failing, two
      of them new: two exports read back from the disk in their order, each with its own
      link, from a file that holds no link and no name as itself; and a history that
      cannot be read set aside, the list starting anew. The page, seven lines new or
      reworded: the cloud at 16 px and the button over a picture; an export listed from
      then on; a second on top of it, and a press on the older one putting the first link
      back on the clipboard; over a picture the history alone; twenty-seven exports with
      twenty showing and the rest scrolling down to the first; the file not readable as a
      link; and no export made yet. Built broken on purpose, the newest at the bottom and
      the file unencrypted, five of those lines and one of the host's fail. The product
      build's own check has a line more: over a picture the button is there and its menu
      says no export was made yet. Not tried: anything on his own screen.
      **His steps at Google, the short way, found on 2026-12-31** when he asked how to
      connect: Google's Personal mode, for a program only its owner signs in to. Read on
      Google's own pages that day, and walked by him the same evening. One page makes the project and the
      client together; no warning of an unverified app, nothing to publish or verify, and
      the seven days of a Testing sign-in do not apply [source:
      support.google.com/cloud/answer/15544987 and 15549945]. Drive's one permission,
      `drive.file`, is a non-sensitive one [source: Google's page on Drive's scopes]; that
      Personal mode takes it is not said there, and his first export shows it.
      1. Open `console.cloud.google.com/auth/overview/personal` with the Google account whose
         Drive the recordings should go to. Desktop app, accept the terms, Continue. A box
         shows a Client ID and a Client secret; the secret is shown this once.
      2. Open `console.cloud.google.com/apis/library/drive.googleapis.com` with that project,
         `personal-mode-app` unless he names it, chosen at the top, and press Enable.
      3. Run the command he is given, which asks for the two values and hands them to
         `--drive-register`, so neither is written into a command's history nor sent to the
         assistant. Then Export over a recording: the browser opens once, on Google's page.
      The command was tried on 2026-12-31 on a settings file of the test's own, with the
      copy in `app\`: the two values land in it, every other setting stands, and an id of
      another shape is refused. The longer way below stays as the fallback, and is the one
      for a program other people sign in to.
      **His steps at Google, once, about ten minutes.** As Google's console stood when
      this was written; its names move, and the steps are untested until he walks them.
      1. Open `console.cloud.google.com` and sign in with the Google account whose Drive
         the recordings should go to.
      2. At the top, open the project list, press New project, name it Recon, press
         Create, and choose it.
      3. In the menu: APIs and services, Library. Search for Google Drive API, open it,
         press Enable.
      4. In the menu: APIs and services, OAuth consent screen. Press Get started. App
         name: Recon. Support email: his own. Audience: External. Contact: his own.
         Agree, and Create.
      5. There, under Audience, press Publish app, so that it reads In production. Left
         in Testing, a sign-in lasts seven days.
      6. There, under Data access, press Add or remove scopes, tick the one that ends in
         `auth/drive.file`, press Update, then Save.
      7. There, under Clients, press Create client. Application type: Desktop app. Name:
         Recon. Create. A box shows a Client ID and a Client secret.
      8. Put the two into the command Recon's assistant gives him, in place of its two
         words, and run it. Then press Export in Recon: the browser opens once, on
         Google's page, where he lets Recon add files to his Drive.
- [x] **S5.13 Trim.** *Ticked on 2027-01-01 at Rotem's word, the proofs it still owed let go: he runs Recon, and a bug he finds is fixed then.*
      It waits, and is built at Rotem's word (C27).
      Two handles on the scrubber, kept in the document, the player clamped to
      them, the stored file and its address unchanged. The exact cut at Copy and Save As: a
      counter recording trimmed at a time that is not a key frame gives an export whose first
      and last counters are exactly the handles', smaller in bytes, its flash-to-click offset
      within one frame of the original's, with the encoder's name and the time taken printed.
      Ctrl+Z and Ctrl+Shift+Z restore and re-apply both numbers. Model: Fable 5.1, it
      re-encodes kept work.
      **Built on 2026-12-31, in the checks build, and not ticked.** At Rotem's word to
      carry on to the next step. He was asked two things first and answered both: the
      handles are a frame (C39), and a trimmed recording shows its kept length (C40).
      **The trim.** Two numbers in the recording's `document.json`: where the kept part
      begins and where it ends, in seconds. Absent until it is trimmed, so every record
      already on disk reads as it did. The host puts each at a picture's own edge: the
      start at the picture that begins nearest, the end at the picture's end that lies
      nearest, one picture kept at the least. Both sides back at the ends, and no trim
      is left. `recording.mp4` is never written, so its address is what it was.
      **The frame.** On the player's line, around the kept part: the brand's blue, its
      two sides the handles, each taken on itself and up to 8 px outside it, so a press
      inside the frame is always the line's. While a side is dragged the kept part
      follows the hand and the picture the side stands on shows, so the cut is made by
      eye; a press alone on a side shows that picture. The cut ends of the line are
      dimmed. The frame is around the whole line until it is trimmed.
      **The player.** It never leaves the kept part: a move, the arrows, a step and a
      press on a cut end all stop at the frame's sides; playing stops on the last kept
      picture and never shows the one after it; play at the end starts the kept part
      again; a trimmed recording comes on screen waiting on its first kept picture. The
      two times, the timeline's label and the status line count the kept part (C40).
      **What leaves.** Copy, Copy and Return, Save As and the export to Drive all send
      the exact cut. New `host/src/video/cut.rs` reads the kept pictures back from the
      recording, on from the last one a player can start from, and writes them fresh
      the way a recording goes: the same writer and settings, a working file and Recon's
      own kept file of it, with the sound of exactly that stretch, sample for sample.
      Each picture keeps the tick it stood at, so a recording that lost pictures to a
      crash stays in step with its sound. The card's encoder writes it, and Windows' own
      where the card's will not. In the outbox it is written under a name of the
      process's own and given its readable name once it is whole; Save As copies it from
      there, so no working file ever stands in a folder of his; a cut on its way to Drive
      stays in the outbox until the upload is done, and the sweep leaves it. A cut has a
      thread of its own, so a recording that ends meanwhile, a thumbnail and "annotate
      this frame" do not wait behind it. The line on screen counts its hundredths. While
      a recording is being cut it cannot be deleted; Recon says so, and it can be once
      the cut is done.
      **Undo** (rule 23). Each drag of a side is one act: Ctrl+Z puts both numbers back
      and Ctrl+Shift+Z applies them again, in the document too, whichever document is on
      screen by then.
      **How long.** 14.3 seconds for a minute of recording at 3840x1080, the size his
      screen gives, and 7.5 at 1920x1080: the release build, his card, two minutes of
      made pictures each.
      **The proofs.** `--video-trim`, nothing recorded and nothing shown: a recording of
      made pictures that each say their own number is cut from picture 97 to 282, neither
      one a player can start from, at 1920x1080 by the card's encoder and at 320x200 by
      Windows' own. The cut's first picture says 97 and its last 282; every picture
      between is there, in order, at its own place from zero; the cut is smaller; every
      click is where the recording has it by its flash, 0.00 ms off; the sound runs as
      long as the pictures; nothing is left of the two files it was written through.
      With `--broken`, which judges the cut as if it began one picture early, four lines
      of each size fail as they must. `--editor-check --only-recordings`, sixteen new
      lines on a desktop nobody sees: the frame and its colour; a side dragged; the two
      numbers in the document; the kept length in three places; the same address; the
      player held inside; played to its end with no picture past the last shown; undo
      and redo; a copy, a save and an export that each hold pictures 97 to 282 and no
      other; through a restart; and, untrimmed again, a copy that holds all 360.
      `host/checks/player-press.mjs`, four new lines: the two sides carried by a real
      mouse, and a press inside the frame left to the line. Five unit tests.
      **Still owed before the tick.** A recording of his own trimmed by his hand and
      pasted somewhere. His eye on the frame, which is his to restyle. His word on C41,
      what the clipboard holds after a trim. The trim has no keys of its own: its two
      sides are dragged.
      **Changed at his word, 2026-12-31** (C46 to C49), after he had used it. The frame is
      no longer there all the time: a trim button at the bar's right end switches trim on,
      lit like a tool in hand, and only then are the frame and its two sides there, on a
      line that is the whole recording. A side carried is nobody's yet. A small Save at
      the line's right end keeps it, as the two numbers S5.13 describes, and switches trim
      off; the trim button pressed again, or another document, drops it. Switched off,
      the line is the kept part alone: a press on its middle is the middle of the kept
      part. **Undo** (rule 23): a Save is one act, where every drag was one; the switch
      itself is no act, as picking a tool is none. Undone or done again while trim is on,
      what the hands have starts from it.
      **The volume** left the bar the same day: its line opens upward from the sound
      button while the pointer is over the button or the line, upright, in the tooltip's
      look, and stays open while it is held. A press on the button still mutes.
      **Proved:** the page's section, reworked, 22 lines, each passing on a desktop
      nobody sees: no frame and no Save until the button; a side carried is not in the
      document; the button again drops it; Save keeps it at pictures' own edges and
      switches off; the line the kept part alone; one act of undo. `player-press.mjs`,
      20 lines by a real mouse: the switch, the sides, Save, the dropped change, a hover
      that moves nothing after a press, on the line and on the volume, and the volume
      opening above its button. `recording-product.mjs`, 21 lines on the product build.
      **Not asked, and left as it was:** Escape with trim on hides Recon as it always
      does, and trim is still on when it is back.
      **The volume's keys,** at his `Show it` the same day: the up and down arrows open the
      volume's line as the pointer does, standing where the volume now is, and it closes a
      second after the last press. The second is provisional. One line more in the page's
      section, which reads the line shut before the key, open at it and shut again.
- [ ] **S5.14 By use, each only at Rotem's word,** in Part 1's order: a smaller copy; a
      microphone picker; the key frames as stills for Claude, at most twenty, cropped to the
      area; click rings (C21) and the pointer's switch; the 16:9 lock and sizes, the same
      area again, restart; a mute key and a warning at one hour; GIF, sixty a second, shown
      keystrokes, separate tracks; following a window; the window-exclusion list; the wider
      pool and tone map for HDR; trim, S5.13 (C27); and
      whichever of Part 8's ideas he picks. Model: named when one is taken up.
      **Click rings, built on 2027-01-01, in every build** (C21, C54 to C57), at Rotem's
      word and in his words for the look. While a recording runs, a left press inside the
      area gets a ring where it landed: Recon's blue, coming in with a small jump past its
      size, with a copy of it growing outward and fading, all of it over in half a second.
      A press on the recording's own bar gets none, nor one outside the area or while the
      recording is paused. Settings has a switch, Click rings in recordings, on until he
      switches it off; it holds from the next recording.
      *How.* The plan held that a ring has to be drawn into the picture, a mechanism it
      does not have. Checked, that is true only for a ring he does not see: a small window
      of its own on the screen, not kept out of screen copies, is recorded with everything
      else. So nothing in the recording's route changed. The window takes no press and no
      focus. Windows tells Recon of mouse presses only while a recording with rings runs,
      and Recon keeps none of it but a count. Every move of the mouse passes through that
      telling, so it does next to nothing: for a left press it leaves a note of where, and
      the ring is made after it has returned. It takes no lock and cannot end Recon.
      *The sizes and times, provisional and his to restyle:* a radius of 16 px and a line
      of 3 px at 100%; in over 180 ms, whole until 260, gone at 480; the echo from 60 ms,
      out to 1.9 times the radius, with a line of 2 px.
      *The proofs,* on a desktop nobody sees: `--video-rings`, 10 lines, a press planted as
      Windows would tell of one, a second recording straight after the first among them;
      three tests of the look's numbers and its pixels; three lines for the switch in
      Settings; a picture of the ring at nine moments, looked at.
      *Not shown, and his to see in one recording:* a real mouse, which such a desktop has
      none of, and the ring in a recording's pictures.
      *Not tried:* a press in a program that runs as administrator, of which Windows may
      not tell a program that does not [inference]; a ring over a game drawn straight to
      the screen.
      *Not built:* the switch that keeps the pointer out of a recording.
      **A smaller copy, built on 2026-12-31, in every build.** At Rotem's `Smaller copy`;
      his three answers of that day are C43, C44 and C45.
      **What he sees.** Over a recording, the Export menu has a second line, Copy under
      25 MB. A recording that is under that as it stands goes onto the clipboard whole, and
      the line says so. A heavier one is written again, coarser, while the line counts its
      hundredths, and goes onto the clipboard under the name a copy has, with the words
      "made smaller to fit 25 MB". One that cannot fit and stay readable is not copied: the
      line says the smallest it can be made, and stays. A trimmed recording's smaller copy
      is its kept part.
      **How** (`host/src/video/smaller.rs`). The exact cut's way, with coarser steps; the
      picture's size, its thirty a second and the sound are the recording's. Never coarser
      than a floor, 28 for the key frames and 38 between, looked at on a window and on a
      whole screen, each a real page scrolled: text of twelve pixels reads while it moves
      and when it rests. One pass at the floor says whether it fits at all and to the byte
      how small it can be made; what it came to says which finer steps should fit, and a
      second pass writes those. Over the size, or failed, the floor's copy goes out. A
      recording far too long is refused before anything is written, with the two sizes its
      smallest lies between. 25 MB is 25 million bytes. A rate asked of the card's encoder
      was tried first and set aside (`project-os/Decisions.md`, 2026-12-31).
      **Measured,** on five recordings of real pages: at the floor a window of 1920x1080
      comes to 49 and 51 hundredths of its weight, a whole screen of 4096x1040 to 22 and 24,
      a small counting window to 37. A pass takes 8 seconds for a minute of the window and
      16 for the whole screen. So 25 MB holds some six busy minutes of a window and under
      three of a whole screen.
      **Undo** (rule 23): a copy is an output, as Copy is, and no act of undo.
      **The proofs.** `--video-smaller`, nothing recorded and nothing shown, 35 lines and
      none failing: a recording of made pictures with noise, at 1920x1080 by the card's
      encoder and at 320x200 by Windows' own, is written as it was where there is room;
      asked to fit half way between its weight and the floor's it comes to 92 and 93
      hundredths of the size in two passes, finer than the floor, every picture in it in
      its order, the size, the length and the sound the recording's, one ordinary file and
      nothing else left; asked for exactly what the floor comes to, it is the floor's copy
      to the byte; for one byte less it is refused with that figure and no file; for a
      tenth of its pictures it is refused with nothing written; trimmed, the copy holds
      the kept pictures and no other; and two seconds that weigh 37.5 MB come to 23 MB for
      the product's own 25. With `--broken`, a copy at the recording's own steps whatever
      the size, 13 lines fail as they must. `--editor-check --only-recordings`, seven new
      lines on a desktop nobody sees: the menu's second line, drawn as the first; a
      recording under the size copied whole; one made to fit three quarters of its weight,
      every picture in it; nothing left in the outbox; trimmed and made to fit; refused at
      a twentieth, the clipboard as it was; the size 25 MB again.
      `host/checks/recording-product.mjs`, one new line, on the product build: the menu's
      line pressed by a real mouse copies the kept part of a trimmed recording. Three unit
      tests of the rule and one of a stretch's weight.
      **Still owed.** His eye on a smaller copy of a recording of his own, and the copy
      pasted into a mail. A recording of his own over 25 MB: the checks' heavy ones are made
      pictures. The floor is the assistant's eye on two recordings. A fitting cannot be
      stopped once begun.
- [ ] **S5.15 The README's known limits,** written from 3.2, 3.3, 3.5 and 3.10, **and a week
      of real recordings,** the friction written to `project-os/History.md` and anything
      deferred to the Backlog at his word. Model: Opus 5, it records.
      **The README is written, 2026-12-31; the week has not begun, so not ticked.** There
      was no README, so `README.md` was made, in the project's root: the opening line
      Plan.md gives it, and this feature's limits, nothing else. Each limit was held against
      the code as it is now or against what Part 5 measured, and what rests on a source
      alone was not written as tried: a list at the end names what was never tried.
      **Found on the way,** each now said where it stands: "one moment only" was not true of
      the network as built (3.14); a recording says nothing of HDR (3.2); no Bluetooth
      warning is built (3.5).
      **Still owed before the tick.** The week of real recordings, from the day the release
      with recording in it is the Recon he runs. The steps for a registration at Google, once
      his have been walked.

**The order, and why.** The gates come first because the foundation questions have no source
anywhere and each can change the design; the synthetic source is built first so that no gate
waits on another's answer. Sound is measured before the engine is built, because the mixer's
delay, the cut at Stop and the re-base on pause are part of the engine's clock, and measuring
needs no file and no engine. The document and the player come before the interface because
flags can drive them, and because a shortcut that works while a finished recording has
nowhere to go is a broken product. The cost is that nothing can be used by hand until S5.11,
and nothing reaches the product build until S5.12. The Drive export, S5.16, comes right
after S5.12: it sends out the same finished file, and nothing else waits on it.

**Depends on:** the store (S1.8), the timeline and its tabs, Settings and its shortcuts, all
built. When it starts relative to the daily-use release and Stage 3 is Rotem's word.

---

# Part 7: sources

Getting the frames
- [CreateForMonitor](https://learn.microsoft.com/en-us/windows/win32/api/windows.graphics.capture.interop/nf-windows-graphics-capture-interop-igraphicscaptureiteminterop-createformonitor) · the capture item from an ordinary program.
- [Direct3D11CaptureFramePool](https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.direct3d11captureframepool) · the free-threaded pool.
- [IsBorderRequired](https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.isborderrequired) · the border switch, its build, and the consent call it describes.
- [robmikh/Win32CaptureSample issues](https://github.com/robmikh/Win32CaptureSample/issues) · the API owner's answers: 34 and 104 the software pointer, 35 the lock screen, 59 and 97 display changes, 61 cloned textures, 80 frames on a still screen before 24H2, 92 the default rate, 99 the teardown crash, 100 remote sessions, 103 the 25H2 bug, 106 the exclusion list, 107 access denied.
- [robmikh/displayrecorder](https://github.com/robmikh/displayrecorder) · a Rust display recorder on this route, MIT.
- [PowerToys ZoomIt](https://github.com/microsoft/PowerToys/tree/main/src/modules/ZoomIt/ZoomIt) · Microsoft's own recorder: the borderless note, the first-frame timeout, the negative timestamp.
- [WebRTC's capture session](https://webrtc.googlesource.com/src/+/refs/heads/main/modules/desktop_capture/win/wgc_capture_session.cc) · still frames skipped on 24H2.
- [SetWindowDisplayAffinity](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity), [the layered-window failure](https://github.com/microsoft/Windows.UI.Composition-Win32-Samples/issues/56) and [Tauri issue 14189](https://github.com/tauri-apps/tauri/issues/14189) · keeping Recon's own windows out.
- [Privacy policies](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy) · programmatic capture and the border, as policies.

Encoding
- [H.264 Video Encoder](https://learn.microsoft.com/en-us/windows/win32/medfound/h-264-video-encoder) and [H.264 Video Decoder](https://learn.microsoft.com/en-us/windows/win32/medfound/h-264-video-decoder) · inputs, rate control, the hardware encoder taking over, the decoder's ceiling.
- [MPEG-4 File Sink](https://learn.microsoft.com/en-us/windows/win32/medfound/mpeg-4-file-sink) · one picture stream, one sound stream, no edit lists, fragments, 4 GB.
- [Chromium's Media Foundation encoder](https://raw.githubusercontent.com/chromium/chromium/main/media/gpu/windows/media_foundation_video_encode_accelerator_win.cc) · the NVIDIA flush, colour written as unspecified.
- [Chromium's colour guess](https://raw.githubusercontent.com/chromium/chromium/main/media/ffmpeg/ffmpeg_common.cc) and [mpv's](https://raw.githubusercontent.com/mpv-player/mpv/master/video/csputils.c) · why an untagged file changes colour between players.
- [Automatic processing on the video processor](https://learn.microsoft.com/en-us/windows/win32/api/d3d11/nf-d3d11-id3d11videocontext-videoprocessorsetstreamautoprocessingmode), [MFTEnum2](https://learn.microsoft.com/en-us/windows/win32/api/mfapi/nf-mfapi-mftenum2), [the first-frame offset](https://learn.microsoft.com/en-gb/answers/questions/2117723/mediafoundation-timestamp-of-first-frame-is-not-ge), [NVIDIA's encoder and textures](https://alax.info/blog/2114).
- [Media Feature Pack and the missing DLL](https://learn.microsoft.com/en-us/answers/questions/5915168/mfplat-dll-missing-install-media-feature-pack) · Windows N.

The file
- [MFCreateFMPEG4MediaSink](https://learn.microsoft.com/en-us/windows/win32/api/mfidl/nf-mfidl-mfcreatefmpeg4mediasink) · the fragmented writer.
- [MF_SINK_WRITER_DISABLE_THROTTLING](https://learn.microsoft.com/en-us/windows/win32/medfound/mf-sink-writer-disable-throttling) and [GetServiceForStream](https://learn.microsoft.com/en-us/windows/win32/api/mfreadwrite/nf-mfreadwrite-imfsinkwriter-getserviceforstream) · the offline rewrite.
- [FFmpeg's hybrid fragmented mode](https://ffmpeg.org/ffmpeg-formats.html) and OBS's hybrid MP4 · the same pattern, prior practice.
- [Writer statistics](https://learn.microsoft.com/en-us/windows/win32/api/mfreadwrite/ns-mfreadwrite-mf_sink_writer_statistics), [ShutdownBlockReasonCreate](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-shutdownblockreasoncreate), [protected folders](https://learn.microsoft.com/en-us/defender-endpoint/controlled-folders).

Sound
- [AAC Encoder](https://learn.microsoft.com/en-us/windows/win32/medfound/aac-encoder) · its input rules and the zero-length crash.
- [The communications device](https://learn.microsoft.com/en-us/windows/win32/coreaudio/using-the-communication-device) and [stream attenuation](https://learn.microsoft.com/en-us/windows/win32/coreaudio/stream-attenuation) · ducking.
- [Recovering from an invalid device](https://learn.microsoft.com/en-us/windows/win32/coreaudio/recovering-from-an-invalid-device-error), [IMMNotificationClient](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nn-mmdeviceapi-immnotificationclient), [Bluetooth audio on Windows](https://learn.microsoft.com/en-us/windows-hardware/drivers/bluetooth/bluetooth-classic-audio).
- [HEnquist/wasapi-rs](https://github.com/HEnquist/wasapi-rs) · a small Rust reference for the capture half, MIT.

Playing
- [Working with local content in WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/working-with-local-content), [WebView2Feedback 2679](https://github.com/MicrosoftEdge/WebView2Feedback/issues/2679) and [3230](https://github.com/MicrosoftEdge/WebView2Feedback/issues/3230) · exact slices, and ranged video on an http address only.
- [Chromium's media cache](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/platform/media/url_index.cc) and [its renderer's first-frame rule](https://raw.githubusercontent.com/chromium/chromium/main/media/renderers/video_renderer_impl.cc).
- [The source reader's advanced processing](https://learn.microsoft.com/en-us/windows/win32/medfound/mf-source-reader-enable-advanced-video-processing) · why the still's conversion is Recon's own.

Getting it out
- [Clipboard formats](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-formats) · the file format and the history flags.
- [CreateHardLinkW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-createhardlinkw) · why the outbox holds a copy.
- [Claude's vision limits](https://platform.claude.com/docs/en/build-with-claude/vision), [GitHub's attachment limits](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/attaching-files), [Notion's](https://www.notion.com/help/images-files-and-media).
- [crabnebula-dev/drag-rs](https://github.com/crabnebula-dev/drag-rs) · dragging a file out of a Tauri window, for later.

The check of 2026-12-26, for version 3
- [FFmpeg's news](https://ffmpeg.org/index.html) · 9.1, 2026-11-20. [Ticket 9408](https://trac.ffmpeg.org/ticket/9408) · the WASAPI input, still open. [Issue 20808](https://code.ffmpeg.org/FFmpeg/FFmpeg/issues/20808) · its Windows capture cannot feed `h264_mf`. [Legal](https://ffmpeg.org/legal.html) · the LGPL checklist. `hybrid_fragmented` is in the formats page already listed under The file.
- [BtbN's builds](https://github.com/BtbN/FFmpeg-Builds/releases) · their weight on 2026-12-26, and which variant holds x264. ShareX's tracker, searched for its sound device and pause.
- [Have the patents for H.264 expired yet?](https://meta.wikimedia.org/wiki/Have_the_patents_for_H.264_MPEG-4_AVC_expired_yet%3F) · found by search, not opened.
- [Cap](https://github.com/CapSoftware/Cap) · the crates `scap-direct3d`, `enc-mediafoundation`, `mediafoundation-ffmpeg`, `enc-ffmpeg`. [ZoomIt in PowerToys](https://learn.microsoft.com/en-us/windows/powertoys/zoomit) · by search. [wry](https://github.com/tauri-apps/wry) · the autoplay switch.
- [OAuth for desktop apps](https://developers.google.com/identity/protocols/oauth2/native-app) · the loopback answer, PKCE, the system browser, the secret that is not one. [OAuth overview](https://developers.google.com/identity/protocols/oauth2) · seven days in Testing.
- [Drive's permissions](https://developers.google.com/workspace/drive/api/guides/api-specific-auth), [uploads](https://developers.google.com/workspace/drive/api/guides/manage-uploads), [sharing](https://developers.google.com/workspace/drive/api/guides/manage-sharing), [ids ahead of time](https://developers.google.com/workspace/drive/api/reference/rest/v3/files/generateIds).
- [Video in Drive](https://support.google.com/drive/answer/2423694) · processing, 1920x1080. [rclone and Drive](https://rclone.org/drive/) · its shared registration retired during 2026.
- [ChatGPT's file uploads](https://help.openai.com/en/articles/8555545-file-uploads-faq) · video understanding on some plans. [Gemini's uploads](https://support.google.com/gemini/answer/14903178) · by search. [Snagit's keys](https://www.techsmith.com/learn/tutorials/snagit/snagit-hotkeys/) · by search.

---

# Part 8: ideas around the feature

Asked for by Rotem on 2026-12-26: more ideas, creatively. These are the plan's own, written
after the readers were stopped. None was checked against another tool in this pass, so a
likeness to one is from memory and says so. None is in scope until he picks it; a picked one
gets its step under S5.14 and its undo named (rule 23). Ranked by what each would change for
a designer who records walkthroughs and gives feedback, against what it costs.

1. **Steps from clicks.** While he records, Recon remembers every click: when, and where.
   After Stop, "Make steps" turns the recording into stills, one per click, each already
   carrying a callout anchored where he clicked, numbered in order, in a tab of their own.
   A walkthrough becomes a written guide he can paste into Claude or a client's mail. Only
   Recon would do it this way: callouts, numbers and tabs are what it already is, and
   Claude reads pictures, not video. Cost: medium. The click log is small; the stills need
   the frame reader of 3.8. Step-guide tools do this inside a browser [from memory].
2. **Numbered moments.** A key pressed while recording drops a mark. In the player the
   marks are numbered ticks on the line, a key jumps between them, and each takes a line of
   text, in Hebrew or English. Copied, they are a list, "1 · 00:14 the menu flickers", that
   goes beside the link. Notes on the line, never on the picture, so D6 holds. Cost: small
   to medium.
3. **The link first.** Taken into the feature by D10 on 2026-12-26. The share link is on the clipboard the moment the upload starts, not
   when it ends: Drive hands out a file's id ahead of the upload (3.14). He pastes the link
   into the chat while the upload still runs. Risk: someone faster than the upload meets a
   page that is not there yet [inference]. Cost: small, on top of S5.16.
4. **A link that tidies itself.** Recon remembers what it uploaded. From a recording's
   menu: Stop sharing, which closes the link, and Remove from Drive. A setting removes
   uploads older than thirty days. For a recording of a client's screen, the way back is
   one press. Cost: small, on top of S5.16.
5. **Copy for Claude.** One key puts the stills at the marks or the clicks, at most twenty,
   and the moments' texts on the clipboard, as pictures and text Claude can read. It is
   Part 1's "key frames for Claude", fed by ideas 1 and 2. Cost: medium.
6. **A voice note on a picture.** In the editor, a key held while he talks attaches a short
   voice note to a screenshot. Exported, it is a small video: the still, its callouts, his
   voice. For the client who will not read ten bubbles. It needs only the sound half of the
   recorder. Cost: medium.
7. **Keep a window out.** Before a recording he marks a window, a chat or a password
   manager, and it is simply not in the file. Windows has had such a list for a recording
   since 2026 (3.10), behind a newer `windows` crate. Cost: medium.
8. **Skip the still stretches.** An export that leaves out every stretch where neither the
   screen nor his voice changed for some seconds. Ten minutes with thinking pauses become
   six. The stored recording stays whole. Cost: medium to large: it is trim's fresh encode,
   many times over.
9. **It starts when he starts.** Ruled out by C12: he talks at once. No count: the recording begins at his first move or key
   after the selection, so the file never opens on a still second with the pointer racing
   out of the corner. It would answer C12 with no switch. Risk: a recording he believes is
   running and is not, so the bar must say it is waiting. Cost: small.
10. **Fit a size.** Taken into the feature on 2026-12-31, for 25 MB (S5.14). "Copy under
    10 MB" and "under 25 MB": the export picks the quality that lands under GitHub's or
    Gmail's limit (3.9). Already first in Part 1's list of what waits; named here because
    daily use will ask for it first.

**Tempting, and wrong for now.** A webcam bubble, automatic zoom on clicks, backgrounds and
padding: that is a video editor, which Part 1 rules out. A laser pointer, or ink that fades:
it has to be drawn into the picture, the one mechanism this plan does not have (C21). A
written transcript of his voice: a speech model of hundreds of megabytes beside a program of
15 MB [inference], worth asking again once recordings are part of his day.
