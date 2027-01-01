# Recon — Map

The architecture snapshot: the stack in a line, the folder tree, where the data
lives, what owns what.

Read it at task pickup to find your way around. Keep it true, because a map that
lies costs more than no map.

## How you maintain this file

- **Replace the skeleton tree below with the real one during setup.** Walk the
  project root, then write what is actually there. Until you do, this file
  describes a project that does not exist.
- **Update it in the same change** that adds, moves or removes a folder, a route,
  a data store, or a major file. Never as a follow-up task — a follow-up is a
  task that does not happen.
- One line per entry: what it is, not how it works. The how lives in the code.
- Paths are relative to the repository root.
- This is a snapshot, not a plan. Nothing here describes work that has not landed.

## Stack

A Rust host (`host/`, windows-rs for the screen, Tauri v2 for the tray, the hotkey and the
window) and a WebView2 editor (`editor/`, plain HTML and JavaScript, embedded into the binary
at build time). A recommended candidate under Stage 0, per `project-os/Plan.md` part 5.

| Setting | Value |
|---|---|
| Project root | this repository, wherever this copy of it lives |
| Runs locally at | no server: `host/target/debug/recon-host.exe`, and `--open <file>` opens a file into it. Built with `--features stage0-checks` it also answers `--editor-check` (with `--only-lasso`, its section on Lasso's notes alone), `--editor-demo`, `--capture-demo`, `--open-demo <file>`, `--make-fixtures <dir>`, `--decode-report <dir>`, `--selftest`, `--bench`, `--video-ground`, `--video-make <file>`, `--video-boxes <file>`, `--video-read <file>`, `--video-sizes`, `--video-screen <file>`, `--video-record <folder> --area 1920x1080+0+0`, `--video-survive <folder>`, `--video-keep <working file> --into <kept file>` (proved first, or with `--at-stop` kept as it is), `--video-play <folder>` (on a desktop nobody sees, through `host/checks/hidden.ps1`), `--video-engine <folder>` (it puts a counting window on the real screen for some minutes; `--only lock`, `sleep` and `display-off` wait for a person to do it, `--only display` changes the display's size and puts it back, `--only long --minutes 120` records that long), `--video-sound` (it plays a soft tone and turns Windows' volume down and back, so `--wait-quiet 600` has it wait until nothing plays), `--video-frames` and `--video-look`, and `--video-trim <folder>` (a recording of made pictures cut between two of them and the cut read back; `--size 3840x1080 --seconds 120` times one), and `--video-smaller <folder>` (a recording of made pictures asked to fit sizes on both sides of what it can come to; `--video-smaller-try <recording>` writes a kept recording again at pairs of steps, with pieces of its pictures to look at); `--release` for any number that will be quoted |
| Checks | in `host/`: `cargo fmt --check`, then `cargo clippy --all-targets --all-features -- -D warnings`, then `cargo build`, then `cargo test --workspace --all-features` |
## Tree

The real tree. The host is the first code in the project, from step S0.1.

```text
Recon/
├── CLAUDE.md                       # entry file, read first every session
├── Installation.md                 # the record of how ProjectOS was installed here
├── README.md                       # for a stranger: what Recon is, and screen recording's known limits
├── .gitignore                      # keeps backups/, .tmp/, app/ and host/target/ out of git
├── app/                            # the Recon Rotem runs: each release copied here, the one before it in previous/
├── host/                           # the Rust host process: native, owns the pixels
│   ├── Cargo.toml
│   ├── build.rs                    # Tauri's own step, and Windows' media libraries linked to be found late
│   ├── tauri.conf.json             # zero windows in the config: the host creates its own, hidden
│   ├── capabilities/default.json   # what the editor page may call: the host's commands and events
│   ├── icons/                      # the Recon logo: icon.ico for the exe and the taskbar, icon.png for the tray
│   ├── pixels/                     # recon-pixels: crop, resample and the scrolling capture's stitcher, optimised in every profile
│   ├── references/s06/             # the six reviewed reference outputs and their environment (S0.6)
│   ├── checks/                     # runs on a desktop nobody sees: hidden.ps1 makes one, lasso-start.mjs takes Lasso's notes across starts and kills on it; recording-store.mjs holds a recording's store against the release from before recordings, both ways; player-press.mjs presses the player as a mouse does, through the browser itself, the two sides of the trim's frame among it; recording-product.mjs starts the product build itself on recordings a crash left, and plays, trims, copies, asks the Export menu for a smaller copy and deletes there
│   └── src/
│       ├── main.rs                 # tray, hotkey, capture to editor, the selection guard, the diagnostic flags
│       ├── marks.rs                # S0.7's marks on one clock: hotkey to overlay usable, selection to editor usable
│       ├── logfile.rs              # the timing log: a capture's timing lines and the first-open outcomes kept in a file, capped, one older file beside it
│       ├── platform.rs             # what the platform is: each display's HDR state, who owns the foreground window
│       ├── focus.rs                # the return target: the application the capture began in, back in front on hide
│       ├── handoff.rs              # the second instance: the hand-off to the running Recon, and its editor window raised from the click's own process
│       ├── registration.rs         # the file types in "Open with" and Default apps, under the user, never a default taken
│       ├── startup.rs              # Start with Windows: the tray's tick, one value under the user's Run key, and --startup for a start in the tray
│       ├── dialog.rs               # Ctrl+O and Ctrl+S: Windows' own picker and Save As, owned by the editor, on their own thread
│       ├── export.rs               # Save As: the suggested name, the last export folder, a new file only, an available name when one exists
│       ├── folder.rs               # the folder context: listed once, logical order, previous and next, a gone file skipped
│       ├── from_lasso.rs           # the notes Lasso leaves: their folder watched, each read whole and handed to the page, removed once a document on disk holds it
│       ├── store.rs                # the document store: one folder per document, source.png once or a recording's own file, document.json atomically
│       ├── measure.rs              # --measure and --walk: the thirty-run measurement and memory sample, feature-gated
│       ├── config.rs               # the three shortcuts: read at startup, saved by Settings, and where they were read from
│       ├── overlay.rs              # the Win32 selection overlay, one window per display; and whether Ctrl counts at the release, which records the area (the recording plan's 3.13)
│       ├── magnifier.rs            # the zoom circle's panel, one unit: drawn here for the capture, the Ruler and the Color picker
│       ├── scrolling/              # the scrolling capture: the person scrolls, Recon joins what passes
│       │   ├── mod.rs              # the live part: the dim with the area clear, the bar, Enter and Escape, the copies handed to the stitcher
│       │   ├── detect.rs           # whether the area under the pointer scrolls, asked on a thread of its own
│       │   └── draw.rs             # a bitmap with its own transparency, round shapes, text; the round button's picture
│       ├── selftest.rs             # --selftest and --capture-demo: S0.2's evidence, feature-gated
│       ├── settings.rs             # Settings: the global shortcuts swapped live, two for the capture, a taken one refused, all let go while one is pressed
│       ├── bench.rs                 # --bench: S0.3's boundary measurement, feature-gated
│       ├── editor.rs                # the editor window, the image and its pyramid, the one region worker, copy, the managed documents in memory
│       ├── compose.rs               # the composer: source exact at the margin offset, the layer over it
│       ├── clipboard.rs             # the clipboard: PNG, CF_DIBV5 and CF_DIB in one transaction
│       ├── capture/
│       │   ├── mod.rs              # the capture interface and the frame it produces
│       │   ├── coords.rs           # the ONE desktop-to-image conversion, with its tests
│       │   ├── display.rs          # DPI awareness and the live display layout
│       │   ├── pointer.rs          # the mouse pointer at the freeze: its picture and place, drawn into the frozen pixels
│       │   └── screen.rs           # the chosen path: one copy of the whole virtual screen
│       ├── video/                   # screen recording (Stage 5): in every build since 2026-12-31, but for the *_check.rs files, check.rs, judge.rs, synthetic.rs and imports.rs, which only the checks build has
│       │   ├── media.rs            # the one door to Windows' media parts: found in Windows' own folder, or said to be missing
│       │   ├── imports.rs          # what a built program asks Windows for, at the start or late, read from the program file
│       │   ├── path.rs             # a picture on the card to NV12, to the encoder, to the file: the product's own way
│       │   ├── shrink.rs           # an area too large for a file, shrunk on the card by Recon's own shader; shrink.hlsl, and its compiled form in the two .cso
│       │   ├── kept.rs             # the kept file: a working file in fragments written again as an ordinary MP4 by Recon's own rewriter, and proved sample by sample after a crash
│       │   ├── synthetic.rs        # pictures and sound made from a frame's number, the exact truth a file is held against
│       │   ├── reader.rs           # a file decoded back, for the checks and for a still
│       │   ├── serve.rs            # a recording handed to the page a slice at a time, at an address that names its number and its file's version
│       │   ├── still.rs            # which picture of a kept file is which, and one of them as a still, for the time the page reads; and which pictures a trim keeps, each at its own edge
│       │   ├── sound.rs            # a recording's two sounds as Windows hands them over: the microphone and the computer's own, in packets that say when they were
│       │   ├── engine.rs           # the recorder (S5.7): made ready, begun, paused, stopped, the pacer and its clock, and the one way every recording ends; `recover` for the next start
│       │   ├── watch.rs            # the window nobody sees through which the recorder hears of a lock, a changed display, sleep and a shutdown
│       │   ├── saver.rs            # the screen saver held off while a recording runs (C30): switched off for the sign-in, a note beside the file, and put back at the end or at the next start
│       │   ├── recorded.rs         # a recording as a document (S5.9): its folder among the documents, its record of a kind of its own written last, a list of its own beside the pictures, its thumbnail, and one left unfinished kept at the next start; and what its player asks (S5.10): its address, a step, the picture on screen as a still; and its trim (S5.13): the two numbers kept in its record, the way it leaves, whole or as its cut, and the thread of its own a cut runs on
│       │   ├── rings.rs            # click rings (S5.14, C21): while a recording runs, a left press inside the area gets a ring in a small window of its own, which the recording shows; Windows tells of presses only then
│       │   ├── rings_check.rs      # `--video-rings`: a planted press gets a ring's window where it landed, not kept out of a recording, gone when its time is over
│       │   ├── mix.rs              # a recording's sound put together (S5.8): two sources laid by their count, laid anew when their stamps part, added, and limited; the recording's clock with its pauses
│       │   ├── listen.rs           # the two sources listened to, a thread each; a device that goes or is replaced is opened again; the computer's sound as loud as it was made
│       │   ├── boxes.rs            # what is in an MP4, read from its own bytes
│       │   ├── colour.rs           # a recording's colour arithmetic, BT.709 at 16 to 235, and a picture as a file holds it
│       │   ├── frames.rs           # the screen's own frames: one display captured, the area's newest picture kept on the card
│       │   ├── frames_check.rs     # S5.2's gate, --video-frames, and --video-look for a person's eye
│       │   ├── judge.rs            # what a picture read back is held against: edges, flat colours, a still stretch
│       │   ├── screen_check.rs     # S5.3's --video-screen: a window that counts and freezes, recorded and judged
│       │   ├── record_check.rs     # S5.3's --video-record: any part of the real screen into files, with the load, the drops and what each file lost
│       │   ├── survive_check.rs    # S5.4's --video-survive: recordings ended in the middle, long files and five gigabytes rewritten, files torn as a power cut tears them
│       │   ├── play_check.rs       # S5.5's --video-play: films played in the web view from the sliced address, and judged against the file's index and the still
│       │   ├── sound_check.rs      # S5.6's --video-sound: both sounds opened and measured, the devices, the silences, a tone and ten minutes of the clocks, nothing written
│       │   ├── engine_check.rs     # S5.7's --video-engine: the recorder on the real screen, every end it has, each file read back picture by picture
│       │   ├── outbox.rs           # where a copied recording stands as a file with a readable name (S5.12): the copy, its name, and the sweep that reads the clipboard; a trimmed recording's cut is written here under a name of the process's own until it is whole (S5.13)
│       │   ├── cut.rs              # the exact cut of a trimmed recording (S5.13): its kept pictures decoded and written fresh the way a recording goes, with the sound of exactly that stretch
│       │   ├── smaller.rs          # the smaller copy (S5.14): a recording written again with coarser steps so that it fits 25 MB, never coarser than a floor looked at by eye, in two passes at the most, or refused with the smallest it can be made
│       │   ├── smaller_check.rs    # S5.14's --video-smaller: copies asked to fit sizes on both sides of the floor, each read back picture by picture; and --video-smaller-try, by which the floor was found
│       │   ├── trim_check.rs       # S5.13's --video-trim: a recording of made pictures cut between two that no player can start from, and the cut read back picture by picture
│       │   ├── drive.rs            # the export to Google Drive (S5.16): the sign-in in the system's browser, the file made under its id first, the link, the upload in pieces that carries on
│       │   ├── net.rs              # the one way Recon speaks to the network: Windows' own HTTP, to Google's two hosts and no other, following nothing
│       │   ├── secret.rs           # random bytes, SHA-256, base64 for an address, and a secret Windows encrypts for this user
│       │   ├── toast.rs            # Windows' own notification, under a name written once into the user's registry
│       │   ├── drive_check.rs      # S5.16's --video-drive: a Google of the check's own on this machine, and what Recon is held to against it
│       │   ├── session.rs          # a recording a person makes (S5.11): from the release with Ctrl counting to Stop, what the bar shows, the two sound switches, X and its question, the tray's two items, and Recon forward at the end
│       │   ├── bar.rs              # the outline and the bar of that recording, and the notice when the microphone goes: the host's own windows on a thread of their own, on top, taking no focus, kept out of screen copies
│       │   ├── interface_check.rs  # S5.11's --video-interface: the bar pressed with messages on the real screen for half a minute, and the file read back where the bar lay
│       │   ├── document_check.rs   # S5.9's --video-document: a recording in a store of the check's own, through a restart, the trash and a killed program; and this build on an earlier Recon's store
│       │   └── check.rs            # --video-ground, -make, -boxes, -read and -sizes, and the lines they print
│       └── source/
│           ├── mod.rs              # the image source: sniff, open, the decoded-image contract, sRGB once
│           ├── raster.rs           # PNG, JPEG, BMP, GIF, WebP through the image crate; orientation once
│           ├── svg.rs              # SVG through resvg, rasterized at a chosen scale
│           ├── wic.rs              # TIFF, HEIC, AVIF through the Windows Imaging Component
│           ├── fixtures.rs         # --make-fixtures: the marked test files, feature-gated
│           └── report.rs           # --decode-report: one evidence line per file, and the hash check
├── plans/                          # a feature's complete plan as a file of its own, only at Rotem's word
│   └── 2026-09-21-screen-recording-plan.md  # Stage 5, screen recording: all six of its gates closed; the recorder and its sound built, S5.7 and S5.8 not ticked yet; the recording as a document and its player, S5.9 and S5.10, closed; choosing and controlling, getting it out, the export to Drive and trim, S5.11, S5.12, S5.16 and S5.13, built and not ticked; in every build since 2026-12-31
├── editor/                         # the web view surface, a placeholder until S0.4
│   ├── index.html                  # the editor: the scene, the callout, the text layer
│   ├── editor-checks.js            # --editor-check: S0.4's evidence, not product code
│   ├── lasso-checks.js             # its section on the notes Lasso leaves, in a file of its own
│   ├── recording-checks.js         # its section on a recording on the page (S5.9), its player (S5.10), the end of one a person made (S5.11), its ways out (S5.12, S5.16), its trim (S5.13) and its smaller copy (S5.14), in a file of its own, run last
│   ├── fonts/                      # Google Sans, medium, Latin, from Google Fonts, with its OFL.txt; the .woff2 for the page, the same face as .ttf for the host's magnifier
│   ├── video-check.html            # the page S5.5's gate plays its films in, not product code
│   └── bench.html                  # the web view half of S0.3, not product code
└── project-os/                     # the process docs and their enforcement
    ├── Plan.md                     # the whole plan, read at task pickup
    ├── Workflow.md                 # the path every task walks
    ├── QA.md                       # what must be true before anything is done
    ├── Conversations.md            # how every reply is written
    ├── Conversations-2.md          # the reply rules, continued: rules 21 on
    ├── Code_review.md              # the review calibration
    ├── Visual_QA.md                # the hands-on testing method
    ├── Design.md                   # the design system: Rotem's tokens and components, read before a visible change
    ├── Map.md                      # this file
    ├── History.md                  # what changed, one row per task
    ├── Decisions.md                # why non-obvious choices were made
    ├── Backlog.md                  # the owner's open items
    ├── BugAtlas.md                 # recurring bug classes
    ├── Mistakes.md                 # the assistant's corrected slips
    ├── Hooks.md                    # what is enforced mechanically
    ├── Hooks-settings.json         # the hooks the installer merges in
    ├── Install-project-hooks.mjs   # installs those hooks
    ├── Check-command.json          # the quick check the plugin runs when a turn ends
    ├── Archive-old-rows.mjs        # archives the growing docs at Go commit; Archive-old-rows.ps1 is its twin
    ├── Backup-whole-project.mjs    # the Go backup snapshot; Backup-whole-project.ps1 is its twin
    ├── Audit-project-records.mjs   # Go audit: gaps in the records, counted, never fixed
    ├── Compare-kit-files.mjs       # Go update kit: this project against a newer kit
    ├── Find-heavy-files.mjs        # the heavy things listed at Go commit
    ├── Rule-reasons.md             # why each rule exists, for the owner
    ├── Kit-version.json            # the kit commit this project is level with
    ├── guards/
    │   ├── Path-guard.mjs          # refuses any write outside the project
    │   ├── Destructive-guard.mjs   # refuses one-way commands
    │   └── Check-on-stop.mjs       # runs the quick check when a turn that changed code ends
    └── mcp/                        # one folder per outside server
        ├── Figma/Figma_MCP_Rules.md
        └── Google_analytics/Google_Analytics_MCP_Rules.md
```

Update this tree in the same change that adds the first application folder.

## Data

Where state lives and who is allowed to write it.

| What | Where | Format | Written by |
|---|---|---|---|
| The process docs | `CLAUDE.md`, `project-os/*.md` | Markdown | the assistant, under the rules each file states |
| The hooks setting | `.claude/settings.local.json` | JSON | `project-os/Install-project-hooks.mjs` only. Machine-local, not committed. |
| The two shortcuts | `%APPDATA%\Recon\recon.json`, the keys `hotkey` and `open_hotkey`, `capture_pointer`, Settings' switch for the mouse pointer, and `click_rings`, its switch for click rings in a recording | JSON | the host only, when Settings changes a shortcut: every other key kept, flushed and renamed into place. Read at startup, and the log says where the value came from. |
| Start with Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, the value `Recon` | the command `"<exe>" --startup` | the host only, at the tray's "Start with Windows" tick, and at every start of the copy in `app\` when the value names another copy; removed when it is unticked |
| The timing log | `%LOCALAPPDATA%\Recon\timing.log`, and `timing.old.log` beside it | plain text, one line each, stamped in milliseconds since 1970: the S0.7 marks, each image's encode, the page's capture shown and copied lines, the host's copy split, the two lines saying how a start while Recon sat in the tray ended, counts only, and each note of Lasso's, its id, size and times or why it could not be read, never its words; never the window a capture began in or a file opened, which stay on the standard output. Past 4 MB the file becomes `timing.old.log`, replacing it | the host only, appending, by a writer thread of its own, from the product's start; the second instance appends its one line straight into the file before it quits. A checks build writes `s-timing.log` beside its executable instead |
| Recon's trash | `%LOCALAPPDATA%\Recon\trash\<number>\` | a deleted document's folder, whole, plus `trashed` with the time; removed for good at a startup thirty days on | the host only, at a delete and at the startup sweep |
| The timeline's tabs | `%LOCALAPPDATA%\Recon\tabs.json` | JSON, schema 1: the selected tab, the moment it was entered, `since`, from which its hour counts, and every tab after Main with its name and the ids of its captures, in the tab's own order, the one the strip shows last listed first; rewritten whole through a temporary file. One that does not parse is set aside as `tabs.broken-<ms>.json` | the host only, at every change the page makes to the tabs. The checks use `host/target/debug/tabs.json` instead |
| The opened files | `%LOCALAPPDATA%\Recon\opened.json` | JSON, schema 1: for each file opened by name, its path, its size in pixels and its number; never pixels, and its thumbnail is made in memory. Rewritten whole through a temporary file; one that does not parse is set aside as `opened.broken-<ms>.json` | the host only: when a file is opened by name, taken off the timeline, annotated, or found gone. The checks use `host/target/debug/opened.json` instead |
| Lasso's notes | `%LOCALAPPDATA%\Recon\from-lasso\<milliseconds>-<counter>\` | its picture and a small JSON file, as the head of `host/src/from_lasso.rs` says; a name that starts with a dot is still being written, or, ending in `.taken`, being deleted | Lasso writes a note and renames it into place. The host removes its folder once a document on disk holds it; one it cannot read stays where it is, for the next start to try. The checks use `host/target/debug/from-lasso` instead |
| Managed documents | `%LOCALAPPDATA%\Recon\documents\<number>\` | `source.png`, the preserved image, written once; `document.json`, schema 1, the size, the source, the page's notes and the ids of Lasso's notes in it, rewritten whole through a temporary file; `thumb.png`, the timeline's thumbnail, made once from the image and written anew with the notes composed over it at every save of them | the host only: the record and the image at a capture, at Annotate or for a note of Lasso's, the notes on every save the page sends. The checks use `host/target/debug/s18-store` instead, never this folder. A recording's folder holds `recording.mp4`, written once and never cut, in the picture's place, its record of a kind of its own with the trim in it, and while it is made `recording.part.mp4` and its notes |
| Recordings waiting to be pasted | `%LOCALAPPDATA%\Recon\outbox\` | a copy, or a trimmed one's cut, under a readable name; swept at every copy and every start once the clipboard no longer names it and ten minutes have passed | the host only |
| The sign-in at Google | `%LOCALAPPDATA%\Recon\drive.token`, and `%LOCALAPPDATA%\Recon\drive-upload.json` while an upload is on its way | encrypted by Windows for this user | the host only, at an export and at Sign out. The registration itself is `drive_client_id` and `drive_client_secret` in `recon.json`, by `--drive-register` |
| The history of exports | `%LOCALAPPDATA%\Recon\drive-exports.json` | every export that reached Drive, oldest first: its name, its link, who can open it, its size and when; encrypted by Windows for this user; one that cannot be read is set aside as `drive-exports.broken-<time>.json` | the host only: a line added when an export ends, read whole when the Export menu opens and when a line's link is copied. The page is handed names and moments, never a link |

## Ownership

Which area owns which files. Use this to answer "who owns this?" before changing
anything.

| Area | Files | Notes |
|---|---|---|
| Process and rules | `CLAUDE.md`, `project-os/*.md` | One rule has one home. Never write the same rule in two files. |
| Enforcement | `project-os/guards/*`, `project-os/Hooks-settings.json`, `project-os/Install-project-hooks.mjs` | Hooks are read at session start. Re-run the installer after editing the settings file. |
| Outside servers | `project-os/mcp/*` | One folder per server, read before that server's first call. |
| The plan | `project-os/Plan.md` | One file, and there is never a second: the product, the decisions, the architecture and the stages. Free-standing documents go in `notes/`, created when one is needed, never at the root. |
| A feature's plan of its own | `plans/*` | Only when Rotem asks for one as a file. `project-os/Plan.md` names it from the stage it belongs to, and the part it replaces there says it is superseded. Today: screen recording, Stage 5. |
| The host | `host/*` | Tray, hotkey, freeze, overlay, the region service, the editor window, decode, the composer and the clipboard today; the store later. It never renders an annotation. Check-only code is behind the `stage0-checks` feature. |
| The composer and the clipboard | `host/src/compose.rs`, `host/src/clipboard.rs` | One function makes every output: the source byte for byte at the margin offset, the page's layer over it. The clipboard publishes that output in three formats and never reads it in the product. The references the output is checked against live in `host/references/s06/`, with the environment they are valid for. |
| The pixel crate | `host/pixels/*` | Crop, resample and the stitcher of a scrolling capture, non-generic on purpose so the work is compiled optimised even in a debug build. Knows nothing about screens, windows or files. |
| The scrolling capture | `host/src/scrolling/*`, `host/pixels/src/stitch.rs`, the round button in `host/src/overlay.rs` | A second way a capture gets its pixels: live copies of one area while the person scrolls it, joined into one frame that arrives in the editor as any capture does. Its own windows are excluded from screen copies by Windows. It writes no file. |
| The notes Lasso leaves | `host/src/from_lasso.rs`, the section of that name in `editor/index.html`, `editor/lasso-checks.js`, `host/checks/*` | The host watches the folder, reads, writes and removes; the page lays the bubble out and says when nothing is in his hand. What is in the folder is agreed with Lasso, so neither program changes it alone. |
| The one conversion | `host/src/capture/coords.rs` | The only place allowed to subtract a frame origin. Part 5 names the four coordinate spaces; this file is the edge between two of them. |
| The image source | `host/src/source/*` | Path in, decoded frame out, for all nine formats. Only ever reads a file (rule 11); the decode report hashes every file before and after to prove it. Orientation and the colour profile are applied here, once. |
| Screen recording | `host/src/video/*`, the linker lines of `host/build.rs` | Stage 5, in every build; its gates and whatever a check plants or stands in for are behind `stage0-checks`. Nothing calls Media Foundation without a `Media`, which exists only once Windows' three libraries were found. It says video and never recording: `settings.rs` has a flag of that name. |
| The editor | `editor/*` | The scene, the callout and the text layer. Laid out in image pixels; one CSS transform does the zoom. Embedded into the binary at build time, so an edit here needs a rebuild. |
