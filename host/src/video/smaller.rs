//! The smaller copy (the plan's S5.14, the first of what waits; Rotem's word of 2026-12-31): a
//! recording written again, coarser, so that it fits the size a place sets for what is
//! pasted into it.
//!
//! It is the exact cut's way (`cut.rs`) with coarser steps, and nothing else of the picture
//! changes: the same size, the same thirty a second. The copy is never drawn coarser than
//! the floor below, at which small text was still read while a page scrolled; a recording
//! that does not fit at the floor is refused, with the smallest it can be made (his answer:
//! Recon says so, and does not make it smaller and blurrier).
//!
//! By steps and not by a rate. The card's encoder was asked for a rate first: it came out
//! at the same weight for 700 and for 500 kbit/s, and at the same again for 300 and 150, up
//! to four fifths over what it was told, and at one weight its worst pictures were 5 dB
//! further from the recording's than the steps' (measured on 2026-12-31, on five
//! recordings of real pages). Steps come out the same on every run, lighter with every
//! step, so two passes at the most find the copy: one at the floor, which says whether it
//! fits at all and is the copy if nothing finer does, and one at the finest steps that the
//! first says will fit.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use super::cut;
use super::media::Media;
use super::path::{Steps, STEPS};
use super::still::Index;

/// Gmail's limit for an attachment, the one size Rotem picked (2026-12-31), counted in
/// millions of bytes: the smaller of the two things "25 MB" is taken to mean, so the copy
/// is under it whichever a place means.
pub const LIMIT: u64 = 25_000_000;

/// The coarsest a copy is drawn. Looked at on 2026-12-31, a window of 1920x1080 and a
/// whole screen of 4096x1040, each a real page scrolled: text of twelve pixels reads while
/// the page moves and when it rests. Six steps coarser between the key frames it is ragged
/// while it moves. At the floor a window came to half its weight and a whole screen to a
/// quarter.
pub const FLOOR: Steps = Steps {
    key: 28,
    between: 38,
};

/// How many rungs lie between a recording's own steps and the floor: one for each step
/// between the key frames.
const RUNGS: u32 = FLOOR.between - STEPS.between;

/// Below this share of its pictures' weight no recording came at the floor: the lightest of
/// the five came to 22 hundredths. One that would not fit even so is refused before
/// anything is written.
const LEAST: u64 = 15;

/// What the five came to at the floor, the lightest and the heaviest, in hundredths: said as
/// "about" where nothing was written to know it by.
const ABOUT: (u64, u64) = (20, 50);

/// The size in force: the limit, or one a check set.
static LIMIT_NOW: AtomicU64 = AtomicU64::new(LIMIT);

pub fn limit() -> u64 {
    LIMIT_NOW.load(Ordering::SeqCst)
}

/// For the checks, whose recordings are a few hundred kilobytes.
#[cfg(feature = "stage0-checks")]
pub fn set_limit(limit: Option<u64>) {
    LIMIT_NOW.store(limit.unwrap_or(LIMIT), Ordering::SeqCst);
}

/// The steps `n` rungs down from a recording's own; the floor at the last.
pub fn rung(n: u32) -> Steps {
    let n = n.min(RUNGS);
    Steps {
        key: STEPS.key + ((FLOOR.key - STEPS.key) * n + RUNGS / 2) / RUNGS,
        between: STEPS.between + n,
    }
}

/// A size in millions of bytes, as the limit is counted, rounded up to a tenth: what is over
/// the limit never reads as under it.
pub fn megabytes(bytes: u64) -> String {
    let tenths = bytes.div_ceil(100_000);
    if tenths.is_multiple_of(10) {
        format!("{} MB", tenths / 10)
    } else {
        format!("{}.{} MB", tenths / 10, tenths % 10)
    }
}

/// A copy that fits.
#[derive(Debug)]
pub struct Fitted {
    pub file: PathBuf,
    pub bytes: u64,
    /// What its pictures are drawn with: the recording's own, where its kept part fitted as
    /// it was.
    pub steps: Steps,
    /// How many times the pictures were written to get it.
    pub passes: u32,
}

/// Why there is no copy.
#[derive(Debug, PartialEq)]
pub enum No {
    /// It does not fit at the floor. The smallest it can be made: one figure where it was
    /// written to know, two where it was too far off to write.
    TooLong {
        limit: u64,
        from: u64,
        to: u64,
    },
    Failed(String),
}

impl std::fmt::Display for No {
    /// The words a person reads, after "NOT COPIED:".
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            No::TooLong { limit, from, to } if from == to => write!(
                f,
                "it is too long to fit {}: at its smallest it is {}. Trim it and try again.",
                megabytes(*limit),
                megabytes(*from)
            ),
            No::TooLong { limit, from, to } => write!(
                f,
                "it is too long to fit {}: at its smallest it would be about {} to {}. Trim it and try again.",
                megabytes(*limit),
                megabytes(*from),
                megabytes(*to)
            ),
            No::Failed(why) => write!(f, "{why}"),
        }
    }
}

/// What a copy of pictures `first` to `last` holds beside its pictures, its sound and its
/// index, taken to be the recording's own for as long as the copy runs.
pub fn rest(bytes: u64, index: &Index, first: usize, last: usize) -> u64 {
    let beside = bytes.saturating_sub(index.weight(0, index.len() - 1));
    let (from, to) = index.span(first, last);
    (beside as f64 * (to - from) / index.length.max(0.001)).ceil() as u64
}

/// How many rungs down the finest copy that fits is likely to be, by what the floor came
/// to: every rung takes the same share off. None when it is the floor, or within a rung of
/// it, where a second pass would gain nothing worth its time.
fn finer(pictures: u64, at_floor: u64, room: u64) -> Option<u32> {
    if at_floor == 0 || at_floor >= pictures {
        return None;
    }
    let a_rung = (pictures as f64 / at_floor as f64).ln() / f64::from(RUNGS);
    // A twenty-fifth under the room: the rule is a guess, and the copy has to fit.
    let wanted = room as f64 * 0.96;
    let down = ((pictures as f64 / wanted).ln() / a_rung).ceil().max(1.0);
    (down + 1.0 < f64::from(RUNGS)).then_some(down as u32)
}

/// Pictures `first` to `last` of a kept recording, written so that the file is `limit`
/// bytes at the most: as it was recorded where that fits, and if not at the finest steps
/// that do, down to the floor. Every file is made by `scratch`, and none is left but the
/// one handed back. `tell` hears how far it is, in hundredths.
#[allow(clippy::too_many_arguments)]
pub fn fit(
    media: &Media,
    from: &Path,
    index: &Index,
    first: usize,
    last: usize,
    rest: u64,
    limit: u64,
    scratch: &dyn Fn() -> Result<PathBuf, String>,
    tell: &dyn Fn(u32),
) -> Result<Fitted, No> {
    let pictures = index.weight(first, last);
    let room = limit.saturating_sub(rest);
    let pass = |steps: Steps, part: (u32, u32)| -> Result<(PathBuf, u64), No> {
        let into = scratch().map_err(No::Failed)?;
        let said = &|done: u32, of: u32| {
            tell(part.0 + (part.1 - part.0) * done / of.max(1));
        };
        cut::write_with(media, from, index, first, last, &into, steps, said)
            .map(|written| (into, written.bytes))
            .map_err(No::Failed)
    };
    let gone = |file: &Path| {
        let _ = std::fs::remove_file(file);
    };

    // As it was recorded, where that is likely to fit: the kept part of a trimmed one.
    if pictures <= room / 100 * 95 {
        let (file, bytes) = pass(STEPS, (0, 100))?;
        if bytes <= limit {
            return Ok(Fitted {
                file,
                bytes,
                steps: STEPS,
                passes: 1,
            });
        }
        gone(&file);
    }
    if pictures / 100 * LEAST > room {
        return Err(No::TooLong {
            limit,
            from: rest + pictures / 100 * ABOUT.0,
            to: rest + pictures / 100 * ABOUT.1,
        });
    }
    let (floor, floor_bytes) = pass(FLOOR, (0, 50))?;
    if floor_bytes > limit {
        gone(&floor);
        return Err(No::TooLong {
            limit,
            from: floor_bytes,
            to: floor_bytes,
        });
    }
    let at_floor = Fitted {
        file: floor,
        bytes: floor_bytes,
        steps: FLOOR,
        passes: 1,
    };
    let Some(down) = finer(pictures, floor_bytes.saturating_sub(rest), room) else {
        tell(100);
        return Ok(at_floor);
    };
    // A finer copy that does not fit after all, or could not be written, leaves the floor's.
    match pass(rung(down), (50, 100)) {
        Ok((file, bytes)) if bytes <= limit => {
            gone(&at_floor.file);
            Ok(Fitted {
                file,
                bytes,
                steps: rung(down),
                passes: 2,
            })
        }
        Ok((file, _)) => {
            gone(&file);
            Ok(Fitted {
                passes: 2,
                ..at_floor
            })
        }
        Err(_) => Ok(Fitted {
            passes: 2,
            ..at_floor
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rungs_run_from_a_recording_s_own_steps_to_the_floor() {
        assert_eq!(rung(0), STEPS);
        assert_eq!(rung(RUNGS), FLOOR);
        assert_eq!(rung(99), FLOOR);
        // Coarser with every rung, both kinds of picture, and never past the floor.
        for n in 0..RUNGS {
            let (here, next) = (rung(n), rung(n + 1));
            assert_eq!(next.between, here.between + 1);
            assert!(next.key >= here.key && next.key <= FLOOR.key, "rung {n}");
        }
        assert_eq!(
            rung(6),
            Steps {
                key: 22,
                between: 32
            }
        );
    }

    #[test]
    fn the_finest_copy_that_fits_is_found_from_what_the_floor_came_to() {
        // Pictures of 8 million bytes that came to 4 at the floor: a rung takes 5.6 % off.
        let (pictures, at_floor) = (8_000_000, 4_000_000);
        // Room for nearly all of it: one rung down.
        assert_eq!(finer(pictures, at_floor, 8_200_000), Some(1));
        // Room for three quarters: by the rule 5.7 rungs, so six.
        assert_eq!(finer(pictures, at_floor, 6_000_000), Some(6));
        // Room for little more than the floor's: the floor's copy is the copy.
        assert_eq!(finer(pictures, at_floor, 4_300_000), None);
        assert_eq!(finer(pictures, at_floor, 4_000_000), None);
        // A floor that took nothing off says nothing of the rungs.
        assert_eq!(finer(pictures, pictures, 9_000_000), None);
        assert_eq!(finer(pictures, 0, 9_000_000), None);
    }

    #[test]
    fn a_size_over_the_limit_never_reads_as_under_it() {
        assert_eq!(megabytes(25_000_000), "25 MB");
        assert_eq!(megabytes(25_000_001), "25.1 MB");
        assert_eq!(megabytes(31_150_000), "31.2 MB");
        assert_eq!(megabytes(180_000), "0.2 MB");
        let exact = No::TooLong {
            limit: LIMIT,
            from: 31_150_000,
            to: 31_150_000,
        };
        assert_eq!(
            exact.to_string(),
            "it is too long to fit 25 MB: at its smallest it is 31.2 MB. Trim it and try again."
        );
        let about = No::TooLong {
            limit: LIMIT,
            from: 60_000_000,
            to: 130_000_000,
        };
        assert!(about.to_string().contains("would be about 60 MB to 130 MB"));
    }
}
