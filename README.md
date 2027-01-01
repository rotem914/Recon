# Recon

A Windows image viewer, screen capture and annotation tool.

## Screen recording: known limits

Everything here was built and measured on one computer, with Windows 11 and an NVIDIA card. What was not tried is at the end.

### The picture

- A recording takes an area of one display. Click a window and you get the area it covered: if the window moves, the recording does not follow.
- An area smaller than 64 by 64 pixels is refused.
- The file is at most 4096 pixels across and 2304 down. A larger area is scaled down whole, and small text in it comes out softer.
- Thirty pictures a second. A file close to the largest size gets fewer, twenty-six at the least.
- Text in strong colours on a dark ground is slightly soft. The format keeps colour at half the resolution of the picture.
- The pointer is always in the recording.
- A protected video, such as a film in a browser, comes out black, with no warning.
- Windows' own permission prompt and games in exclusive full screen are not recorded.
- A notification that appears over the area is recorded. Windows gives a program no public way to hold its notifications back, so turn on Do Not Disturb before you start.

### The sound

- The microphone and the computer's sound are mixed into one track. They cannot be separated or balanced afterwards.
- With speakers playing, the microphone hears them and the recording echoes. Headphones avoid it.
- Turning the speakers down or muting them does not quiet the recording. The switch on the bar does.
- The microphone is the one Windows has as its default. To use another, change it in Windows.
- A Bluetooth headset used as the microphone drops everything you hear to telephone quality while you record. That is Bluetooth, and Recon does not warn about it.

### What ends a recording

- Locking the computer, sleep, the display switching off, a change in the displays, or a disk that is nearly full. What was recorded until then is kept. A lock also takes off the last half second, so that the lock screen is not in the file.
- Keeping a recording takes room for a second copy of it. It ends while there is still that room, and half a gigabyte more.
- If Recon crashes, all but about the last half second comes back when it next starts. After a power cut it should be all but the last two or three seconds.
- While it records, Recon keeps the display on and holds off the screen saver. If it crashes meanwhile, the screen saver stays off until Recon starts again or you next sign in to Windows.

### Windows

- Recording needs Windows 10 version 2004 or later.
- Windows can draw a coloured border around the whole screen while something records it. The border is not in the file. Windows 10 gives no way to remove it. On Windows 11 Recon asks for it to be left off, and a setting or a company's policy can refuse: Settings, Privacy & security, Screenshot borders, "Let desktop apps turn off the screenshot border".
- The outline and the bar are kept out of the recording, and so out of what a meeting or a screen sharing program shows. Before Windows 11 24H2, Windows may not keep the bar out. Recon then moves it off the area if there is room, and if there is none it is in the recording.
- The N and KN editions of Windows need Microsoft's Media Feature Pack for recording. The rest of Recon works without it.
- If Windows refuses to let Recon record, look in Settings, under Privacy, at "Screenshots and video recording". On a computer from work, a policy may have switched it off.
- In a remote session or a virtual machine, Windows may hand over no picture at all. Recon says so, and nothing is recorded.
- While anything records the screen, the pointer can feel slightly heavier. That is Windows.
- Click rings are shown on your screen as you click, which is how they get into the recording, so anyone watching your screen live sees them too. Left clicks only. Settings switches them off.
- Recon ships no video encoder. Windows and the graphics card's driver do that work. FFmpeg is left out on purpose: it would bring the question of H.264's patents with it, and add 81 MB or more, about five times what Recon weighs.

### Pasting it somewhere

- Places limit what is pasted into them: GitHub 10 MB, a mail in Gmail 25 MB. The size is said at every copy.
- Copy under 25 MB, in the Export menu, writes the recording again, coarser. At best it comes to about half the weight of a window's recording and a quarter of a whole screen's, so it holds some six busy minutes of a window and under three of a whole screen. A longer one is refused, with the smallest it can be made: trim it, or export it to Drive.
- Making the smaller copy takes a while, up to half a minute for each minute of a whole screen, and cannot be stopped once begun.

### What leaves the computer

- Recon itself uses the network for one thing: Export to Google Drive. When you press it, that one recording goes to your own Drive, after you sign in at Google the first time.
- An upload that was cut off carries on when Recon next starts. Sign out, in Settings, tells Google.
- The Export button lists the exports made, and a press on one copies its link again. The list is kept on your computer only, in a file Windows encrypts for your user; listing it calls nothing. It says what was sent: a recording you deleted in Drive stays in the list, and its link no longer opens.
- There is no other call: no measuring, no update check.
- Anyone who has the link can watch the recording.
- Export needs a registration of your own at Google. The steps are not written here yet.
- Recon's window is drawn by Microsoft Edge WebView2, which sends Microsoft diagnostic data of its own. Windows' diagnostic data setting decides how much.

### Not tried

- Windows 10, and the N and KN editions.
- An AMD or an Intel graphics card.
- A display with HDR on. The colours of a recording made there may be wrong.
- A Bluetooth headset.
- Bluetooth headphones or a television as the output. The recorded sound may run slightly ahead of the picture.
- An output with more than two channels. It is mixed down to two and may come out quieter.
- A power cut in the middle of a recording.
