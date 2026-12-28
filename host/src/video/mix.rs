//! A recording's sound, put together (the plan's 3.5; step S5.8).
//!
//! Two sources, the microphone and the computer's own sound, each a run of packets that say
//! when their first sample was. Every packet is laid in the recording's own time, counted in
//! samples, the two are added, and the sum is handed on as sixteen bits through a limiter.
//!
//! A source is laid by its own count of samples and not by its stamps: one packet follows
//! the one before, so a stamp that wobbles by a millisecond makes no click. The stamps are
//! what the count is held against. A sound card's crystal is not the computer's clock, so
//! the two part by some thousandths of a second in an hour; past thirty of them the source
//! is laid anew by its stamp, with silence added or samples let go, in a quiet moment where
//! one comes. A stretch with no packets at all is silence of that length: the computer's
//! sound sends nothing while nothing plays.
//!
//! Nothing here asks Windows anything: it is arithmetic on samples, so all of it is held to
//! account by tests that make no sound.

use std::collections::VecDeque;

/// Samples in a second, in the file and in everything here.
pub const RATE: i64 = 48_000;

/// Windows' clock counts in ten-millionths of a second.
const SECOND: i64 = 10_000_000;

/// How far behind the clock the sum is handed on: a packet that describes a moment arrives
/// after it, a microphone's 21 ms after at the worst measured (S5.6), later from a Bluetooth
/// one nobody measured.
pub const BEHIND: i64 = SECOND / 10;

/// How far a source's stamps may part from its count before it is laid anew: 30 ms, under
/// the 70 at which lips are seen to part from words.
pub const PARTED: i64 = RATE * 30 / 1000;

/// Parted by twice that, a source is laid anew whether the moment is quiet or not.
const PARTED_FOR_GOOD: i64 = 2 * PARTED;

/// A source whose stamp is this far ahead of its count did not drift there: it stood still,
/// as the computer's sound does while nothing plays.
const STOOD: i64 = RATE / 10;

/// Under this, a packet is quiet enough for samples to be added or let go unheard: 50 dB
/// under full.
const QUIET: f32 = 0.003;

/// What the limiter lets through at the most, of full.
const CEILING: f32 = 0.98;

/// How much of its hold the limiter gives back in one block, of full.
const RELEASE: f32 = 0.01;

/// The limiter works in blocks of ten milliseconds.
pub const BLOCK: usize = 480;

/// One moment of sound: left and right.
pub type Frame = [f32; 2];

/// The recording's clock: the release, and every pause since, on Windows' clock. A moment
/// inside a pause is in no recording, and the time after it runs on from where the pause
/// began (the plan's 3.4).
#[derive(Clone, Debug)]
pub struct Clock {
    start: i64,
    /// Every pause that has ended: from, to.
    pauses: Vec<(i64, i64)>,
    paused: Option<i64>,
}

impl Clock {
    pub fn new(start: i64) -> Clock {
        Clock {
            start,
            pauses: Vec::new(),
            paused: None,
        }
    }

    pub fn pause(&mut self, at: i64) {
        self.paused.get_or_insert(at);
    }

    pub fn resume(&mut self, at: i64) {
        if let Some(from) = self.paused.take() {
            self.pauses.push((from, at.max(from)));
        }
    }

    /// How much of Windows' clock the pauses have taken out so far.
    #[cfg(test)]
    pub fn out(&self) -> i64 {
        self.pauses.iter().map(|(from, to)| to - from).sum()
    }

    /// The recording's own time at a moment. A moment inside a pause is the moment the
    /// pause began: the recording's time stands still there.
    fn at(&self, moment: i64) -> i64 {
        let out: i64 = self
            .pauses
            .iter()
            .map(|(from, to)| moment.clamp(*from, *to) - from)
            .sum();
        moment - self.start - out
    }

    /// The part of a stretch of sound that is in the recording: how many of its samples to
    /// pass over at its front, how many to keep, and the sample of the recording the first
    /// kept one is. `None` when none of it is: heard before the release, or in a pause.
    pub fn part(&self, stamp: i64, samples: usize) -> Option<(usize, usize, i64)> {
        let length = samples as i64 * SECOND / RATE;
        let (mut from, mut to) = (stamp.max(self.start), stamp + length);
        // A pause that holds the stretch's beginning moves it to the pause's end, and one
        // that begins inside it ends it there.
        for (begins, ends) in self
            .pauses
            .iter()
            .copied()
            .chain(self.paused.map(|begins| (begins, i64::MAX)))
        {
            if from >= begins && from < ends {
                from = ends;
            } else if begins > from && begins < to {
                to = begins;
            }
        }
        if from >= to {
            return None;
        }
        let skip = ((from - stamp) * RATE + SECOND / 2) / SECOND;
        let keep = ((to - from) * RATE + SECOND / 2) / SECOND;
        let keep = (keep.max(0) as usize).min(samples.saturating_sub(skip as usize));
        (keep > 0).then(|| {
            (
                skip as usize,
                keep,
                (self.at(from) * RATE + SECOND / 2).div_euclid(SECOND),
            )
        })
    }

    /// The sample of the recording a moment of Windows' clock is, for a moment that is in it.
    pub fn sample(&self, moment: i64) -> i64 {
        let moment = match self.paused {
            Some(begins) => moment.min(begins),
            None => moment,
        };
        (self.at(moment) * RATE).div_euclid(SECOND)
    }
}

/// What became of one source, for whoever judges the recording.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Laid {
    /// Samples laid in the recording.
    pub samples: u64,
    /// Each time the source was laid anew because its stamps and its count had parted:
    /// where, and by how many samples. More than nothing is silence added, less is samples
    /// let go.
    pub anchored: Vec<(i64, i64)>,
    /// Each stretch the source sent nothing, laid as silence.
    pub gaps: u32,
    /// Samples that came for a moment already handed on, and were let go.
    pub late: u64,
    /// The furthest its stamps were from its count while it was not being laid anew.
    pub furthest: i64,
}

/// One source's place in the recording.
#[derive(Default)]
struct Track {
    /// Where its next sample goes.
    next: Option<i64>,
    /// Samples still to be let go, when its count ran ahead of its stamps.
    owed: i64,
    laid: Laid,
    /// A check's fault: one sample in so many is laid twice, as a card that runs fast would
    /// hand over more of them than the clock has time for.
    twice_every: Option<u32>,
    counted: u32,
}

/// What a packet is, beside its samples.
#[derive(Clone, Copy, Debug, Default)]
pub struct Said {
    /// Windows says sound was lost before it.
    pub after_a_gap: bool,
}

/// The two sources added, from the sample `from` on, and handed on through the limiter.
pub struct Mixer {
    sum: VecDeque<Frame>,
    from: i64,
    tracks: [Track; 2],
    /// Whether a source that parted from its stamps is laid anew. Off only for a check.
    correcting: bool,
    gain: Option<f32>,
}

impl Mixer {
    pub fn new(correcting: bool) -> Mixer {
        Mixer {
            sum: VecDeque::new(),
            from: 0,
            tracks: [Track::default(), Track::default()],
            correcting,
            gain: None,
        }
    }

    /// Has one source hand over one sample in so many twice. Only a check asks.
    pub fn runs_fast(&mut self, source: usize, twice_every: u32) {
        self.tracks[source].twice_every = Some(twice_every.max(2));
    }

    pub fn laid(&self, source: usize) -> &Laid {
        &self.tracks[source].laid
    }

    /// Lays a packet of a source: `at` is the sample of the recording its stamp says its
    /// first sample is.
    pub fn place(&mut self, source: usize, at: i64, frames: &[Frame], said: Said) {
        if frames.is_empty() {
            return;
        }
        let quiet = frames
            .iter()
            .all(|frame| frame[0].abs() < QUIET && frame[1].abs() < QUIET);
        let correcting = self.correcting;
        let track = &mut self.tracks[source];
        let mut skip = 0usize;
        let start = match track.next {
            None => at,
            Some(next) => {
                let off = at - next;
                if said.after_a_gap || off > STOOD {
                    // The source stood still, or lost sound: silence, and by the stamp again.
                    track.laid.gaps += 1;
                    track.owed = 0;
                    at.max(next)
                } else if correcting
                    && track.owed == 0
                    && (off.abs() > PARTED_FOR_GOOD || (off.abs() > PARTED && quiet))
                {
                    track.laid.anchored.push((next, off));
                    if off > 0 {
                        // Its stamps ran ahead of its count: silence is added.
                        at
                    } else {
                        // Its count ran ahead of its stamps: samples are let go, this
                        // packet's first and, where it is too short, the next ones'.
                        track.owed = -off;
                        next
                    }
                } else {
                    if track.owed == 0 {
                        track.laid.furthest = track.laid.furthest.max(off.abs());
                    }
                    next
                }
            }
        };
        if track.owed > 0 {
            skip = (track.owed as usize).min(frames.len());
            track.owed -= skip as i64;
        }
        let mut place = start;
        for frame in &frames[skip..] {
            let times = match track.twice_every {
                Some(every) => {
                    track.counted += 1;
                    if track.counted.is_multiple_of(every) {
                        2
                    } else {
                        1
                    }
                }
                None => 1,
            };
            for _ in 0..times {
                if place < self.from {
                    track.laid.late += 1;
                } else {
                    let index = (place - self.from) as usize;
                    if index >= self.sum.len() {
                        self.sum.resize(index + 1, [0.0; 2]);
                    }
                    let into = &mut self.sum[index];
                    into[0] += frame[0];
                    into[1] += frame[1];
                    track.laid.samples += 1;
                }
                place += 1;
            }
        }
        track.next = Some(place);
    }

    /// Hands on every whole block up to the sample `until`, as sixteen bits, left and right
    /// in turn, added to `into`; and with `last`, what is left of a block as well, since
    /// nothing more is coming. Says the sample the first one handed on is.
    pub fn take(&mut self, until: i64, last: bool, into: &mut Vec<i16>) -> i64 {
        let first = self.from;
        loop {
            let left = (until - self.from).max(0) as usize;
            let block = if left >= BLOCK {
                BLOCK
            } else if last && left > 0 {
                left
            } else {
                break;
            };
            // The limiter looks one block ahead, so the sum is filled out that far.
            if self.sum.len() < block + BLOCK {
                self.sum.resize(block + BLOCK, [0.0; 2]);
            }
            let peak = |frames: std::collections::vec_deque::Iter<'_, Frame>| {
                frames.fold(0.0f32, |peak, frame| {
                    peak.max(frame[0].abs()).max(frame[1].abs())
                })
            };
            let wanted = |peak: f32| if peak > CEILING { CEILING / peak } else { 1.0 };
            let this = wanted(peak(self.sum.range(..block)));
            let next = wanted(peak(self.sum.range(block..block + BLOCK)));
            let begin = self.gain.unwrap_or(this).min(this);
            let end = this.min(next).min(begin + RELEASE);
            for (n, frame) in self.sum.drain(..block).enumerate() {
                // The hold moves evenly across the block, so it is never heard to step.
                let gain = begin + (end - begin) * (n + 1) as f32 / block as f32;
                for side in frame {
                    let sample = (side * gain * 32_767.0).round();
                    into.push(sample.clamp(-32_768.0, 32_767.0) as i16);
                }
            }
            self.gain = Some(end);
            self.from += block as i64;
        }
        first
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A packet of ten milliseconds, every sample the same on both sides.
    fn packet(level: f32) -> Vec<Frame> {
        vec![[level; 2]; 480]
    }

    /// Everything handed on up to a sample, as left-side numbers.
    fn handed(mixer: &mut Mixer, until: i64) -> Vec<i16> {
        let mut both = Vec::new();
        mixer.take(until, true, &mut both);
        both.as_chunks::<2>().0.iter().map(|pair| pair[0]).collect()
    }

    #[test]
    fn a_source_is_laid_by_its_count_so_a_stamp_that_wobbles_leaves_no_seam() {
        let mut mixer = Mixer::new(true);
        // A ramp across a second, in packets whose stamps are off by up to five milliseconds.
        let ramp: Vec<Frame> = (0..48_000).map(|n| [n as f32 / 96_000.0; 2]).collect();
        for (n, frames) in ramp.chunks(480).enumerate() {
            let wobble = [0, 200, -240, 90, -30][n % 5];
            mixer.place(0, n as i64 * 480 + wobble, frames, Said::default());
        }
        let out = handed(&mut mixer, 48_000);
        assert_eq!(out.len(), 48_000);
        for (n, pair) in out.windows(2).enumerate() {
            assert!(pair[1] >= pair[0], "a seam at sample {n}");
            assert!(pair[1] - pair[0] <= 1, "a jump at sample {n}");
        }
        assert_eq!(mixer.laid(0).anchored, Vec::new());
        assert_eq!(mixer.laid(0).furthest, 240);
    }

    #[test]
    fn two_sources_are_added_and_a_stretch_with_no_packets_is_silence() {
        let mut mixer = Mixer::new(true);
        mixer.place(0, 0, &packet(0.25), Said::default());
        mixer.place(1, 240, &packet(0.5), Said::default());
        // The second source sends nothing for a second, as the computer's sound does.
        mixer.place(1, 48_720, &packet(0.5), Said::default());
        let out = handed(&mut mixer, 49_200);
        let level = |n: usize| (f32::from(out[n]) / 32_767.0 * 100.0).round() / 100.0;
        assert_eq!(level(100), 0.25);
        assert_eq!(level(300), 0.75);
        assert_eq!(level(600), 0.5);
        assert_eq!(level(30_000), 0.0);
        assert_eq!(level(48_800), 0.5);
        assert_eq!(mixer.laid(1).gaps, 1);
        assert_eq!(mixer.laid(1).anchored, Vec::new());
    }

    /// A click every second in a source whose card hands over one sample in two thousand
    /// too many: where each click lands, against where its stamp says it was.
    fn clicks_from_a_fast_card(correcting: bool) -> (Vec<i64>, Laid) {
        let mut mixer = Mixer::new(correcting);
        mixer.runs_fast(0, 2_000);
        let seconds = 600;
        let mut lands = Vec::new();
        let mut out = Vec::new();
        for n in 0..seconds * 100 {
            let at = n * 480;
            // Loud for one packet at every whole second, silent between.
            let frames = packet(if n % 100 == 0 { 0.5 } else { 0.0 });
            mixer.place(0, at, &frames, Said::default());
            if n % 100 == 99 {
                let first = mixer.take(at - 4_800, false, &mut out);
                if let Some(found) = out
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .position(|pair| pair[0] > 8_000)
                {
                    lands.push(first + found as i64 - (n - 99) * 480);
                }
                out.clear();
            }
        }
        (lands, mixer.laid(0).clone())
    }

    #[test]
    fn a_card_that_runs_fast_is_laid_anew_and_its_clicks_stay_within_the_threshold() {
        let (lands, laid) = clicks_from_a_fast_card(true);
        assert!(lands.len() > 590, "{} clicks found", lands.len());
        let worst = lands.iter().map(|off| off.abs()).max().unwrap_or(0);
        assert!(worst <= PARTED + 480, "a click {worst} samples off");
        assert!(laid.anchored.len() >= 5, "laid anew {:?}", laid.anchored);
        // Every time, samples were let go, a threshold's worth and no more than a packet over.
        for (_, by) in &laid.anchored {
            assert!((-PARTED - 480..-PARTED).contains(by), "laid anew by {by}");
        }
    }

    #[test]
    fn the_same_card_with_nothing_laid_anew_runs_away() {
        let (lands, laid) = clicks_from_a_fast_card(false);
        let worst = lands.iter().map(|off| off.abs()).max().unwrap_or(0);
        // Ten minutes at one sample in two thousand: three tenths of a second by the end.
        assert!(
            worst > 9 * PARTED,
            "the furthest click is {worst} samples off"
        );
        assert_eq!(laid.anchored, Vec::new());
    }

    #[test]
    fn a_source_is_laid_anew_in_a_quiet_moment_and_only_past_twice_the_threshold_in_a_loud_one() {
        let lay = |level: f32, off: i64| {
            let mut mixer = Mixer::new(true);
            mixer.place(0, 0, &packet(level), Said::default());
            mixer.place(0, 480 + off, &packet(level), Said::default());
            mixer.laid(0).anchored.clone()
        };
        assert_eq!(lay(0.0, PARTED + 1), vec![(480, PARTED + 1)]);
        assert_eq!(lay(0.0, PARTED), Vec::new());
        assert_eq!(lay(0.5, PARTED + 1), Vec::new());
        assert_eq!(
            lay(0.5, PARTED_FOR_GOOD + 1),
            vec![(480, PARTED_FOR_GOOD + 1)]
        );
        assert_eq!(
            lay(0.5, -PARTED_FOR_GOOD - 1),
            vec![(480, -PARTED_FOR_GOOD - 1)]
        );
    }

    #[test]
    fn what_comes_for_a_moment_already_handed_on_is_let_go_and_counted() {
        let mut mixer = Mixer::new(true);
        mixer.place(0, 0, &packet(0.25), Said::default());
        let mut out = Vec::new();
        mixer.take(960, false, &mut out);
        assert_eq!(out.len(), 960 * 2);
        mixer.place(1, 480, &packet(0.5), Said::default());
        assert_eq!(mixer.laid(1).late, 480);
        assert_eq!(mixer.laid(1).samples, 0);
    }

    #[test]
    fn quiet_sound_goes_through_the_limiter_untouched() {
        let mut mixer = Mixer::new(true);
        let wave: Vec<Frame> = (0..4_800)
            .map(|n| [(n as f32 * 0.05).sin() * 0.4; 2])
            .collect();
        mixer.place(0, 0, &wave, Said::default());
        let out = handed(&mut mixer, 4_800);
        for (n, sample) in out.iter().enumerate() {
            assert_eq!(
                *sample,
                (wave[n][0] * 32_767.0).round() as i16,
                "sample {n}"
            );
        }
    }

    #[test]
    fn two_loud_sources_together_are_held_under_full_and_never_stepped() {
        let mut mixer = Mixer::new(true);
        let tone = |turn: f32| -> Vec<Frame> {
            (0..48_000)
                .map(|n| [(n as f32 * turn).sin() * 0.8; 2])
                .collect()
        };
        // Quiet for the first tenth of a second, then both at once.
        mixer.place(0, 4_800, &tone(0.05), Said::default());
        mixer.place(1, 4_800, &tone(0.0507), Said::default());
        let out = handed(&mut mixer, 52_800);
        let ceiling = (CEILING * 32_767.0).ceil() as i16 + 1;
        let loudest = out.iter().map(|sample| sample.abs()).max().unwrap_or(0);
        assert!(loudest <= ceiling, "{loudest} of {ceiling}");
        assert!(loudest > 30_000, "held too far down: {loudest}");
        // No sample is further from the one before than the two tones themselves can move.
        let step = out
            .windows(2)
            .map(|pair| (i32::from(pair[1]) - i32::from(pair[0])).abs())
            .max()
            .unwrap_or(0);
        assert!(step < 3_400, "a step of {step}");
    }

    #[test]
    fn a_pause_is_out_of_the_recording_s_time_and_sound_heard_in_it_is_in_no_recording() {
        let second = SECOND;
        let mut clock = Clock::new(100 * second);
        // Heard before the release: none of it, or only what follows the release.
        assert_eq!(clock.part(99 * second, 480), None);
        assert_eq!(clock.part(100 * second - 50_000, 480), Some((240, 240, 0)));
        assert_eq!(clock.part(101 * second, 480), Some((0, 480, 48_000)));
        clock.pause(102 * second);
        // A packet that runs into the pause keeps what came before it.
        assert_eq!(
            clock.part(102 * second - 50_000, 480),
            Some((0, 240, 2 * 48_000 - 240))
        );
        assert_eq!(clock.part(103 * second, 480), None);
        assert_eq!(clock.sample(103 * second), 2 * 48_000);
        clock.resume(105 * second);
        assert_eq!(clock.out(), 3 * second);
        // And one that begins in it keeps what follows it, laid where the pause began.
        assert_eq!(
            clock.part(105 * second - 50_000, 480),
            Some((240, 240, 2 * 48_000))
        );
        assert_eq!(clock.part(106 * second, 480), Some((0, 480, 3 * 48_000)));
        assert_eq!(clock.sample(106 * second), 3 * 48_000);
        // What was heard before the pause is still where it was.
        assert_eq!(clock.part(101 * second, 480), Some((0, 480, 48_000)));
        // The recording's time stood still through the pause, looked at from after it too:
        // a tenth of a second behind the clock, just after the pause ended, is still in it.
        assert_eq!(clock.sample(103 * second), 2 * 48_000);
        assert_eq!(clock.sample(105 * second - 1), 2 * 48_000);
        assert_eq!(clock.sample(105 * second + second / 10), 2 * 48_000 + 4_800);
    }
}
