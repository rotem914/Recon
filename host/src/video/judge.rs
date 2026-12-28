//! What a picture read back is held against: the made picture of `synthetic.rs` as it should
//! have come through, at its own size or shrunk. Every gate that reads a file judges by this.

use super::colour::{from_file, to_file, Nv12};
use super::path::kept;
use super::synthetic::{Block, Layout, GROUND};

type Numbers = (f64, f64, f64);

/// How far an edge may lie from its computed place, in the file's pixels: half of one is the
/// pixel itself.
const EDGE: f64 = 0.5;

/// How far a flat colour may come back from its own, of 255 on any channel.
const COLOUR: f64 = 3.0;

/// How far any number of a still stretch may stray from its first key frame's. At the steps a
/// recording has nothing strays at all, though an encoder draws the picture anew at every key
/// frame (`path::STEPS`). One step coarser, 39 of three million jump by up to 45 for the one
/// picture (2026-12-27).
const STRAY: u8 = 3;

/// A patch narrower than this in the file is not judged for its colour: an encoder works in
/// blocks of eight pixels, and runs what is smaller into its neighbours.
const PATCH: f64 = 16.0;

/// Counts what passed and what did not, and says each in one line.
#[derive(Default)]
pub struct Tally {
    failed: usize,
}

impl Tally {
    pub fn check(&mut self, holds: bool, what: &str) {
        println!("{} {what}", if holds { "pass" } else { "FAIL" });
        if !holds {
            self.failed += 1;
        }
    }

    pub fn code(&self) -> i32 {
        i32::from(self.failed > 0)
    }
}

/// A colour as red, green and blue, from the order the made picture writes it in.
pub fn rgb(bgr: [u8; 3]) -> (u8, u8, u8) {
    (bgr[2], bgr[1], bgr[0])
}

/// The furthest any of three numbers stands from its own.
pub fn apart(a: Numbers, b: Numbers) -> f64 {
    (a.0 - b.0)
        .abs()
        .max((a.1 - b.1).abs())
        .max((a.2 - b.2).abs())
}

/// The made picture of an area, and where each of its pixels lands in the file's.
pub struct Truth {
    layout: Layout,
    across: f64,
    down: f64,
}

impl Truth {
    /// `None` for an area too small to hold the made picture.
    pub fn of(area: (u32, u32), file: (u32, u32)) -> Option<Truth> {
        let (width, height) = kept(area.0, area.1);
        Some(Truth {
            layout: Layout::of(width, height, false)?,
            across: f64::from(file.0) / f64::from(width),
            down: f64::from(file.1) / f64::from(height),
        })
    }

    fn place(&self, x: u32, y: u32) -> (u32, u32) {
        (
            ((f64::from(x) + 0.5) * self.across) as u32,
            ((f64::from(y) + 0.5) * self.down) as u32,
        )
    }

    /// The number the picture says.
    pub fn number(&self, held: &Nv12) -> Option<u32> {
        self.layout.read_number(|x, y| {
            let (x, y) = self.place(x, y);
            held.brightness(x, y)
        })
    }

    /// Whether the square that flashes is white.
    pub fn flash(&self, held: &Nv12) -> bool {
        let flash = &self.layout.flash;
        let (x, y) = self.place(flash.x + flash.width / 2, flash.y + flash.height / 2);
        held.brightness(x, y) > 128
    }

    pub fn corners(&self) -> &[Block] {
        &self.layout.corners
    }

    /// The patches of flat colour, or none where the file has them too small to be judged.
    pub fn patches(&self) -> &[Block] {
        let wide = self.layout.patches.first().map_or(0, |patch| patch.width);
        if f64::from(wide) * self.across.min(self.down) < PATCH {
            return &[];
        }
        &self.layout.patches
    }

    /// The inner half of a flat block, away from its edges, in the file's pixels: where it
    /// begins and how wide and tall it is.
    pub fn middle(&self, block: &Block) -> (u32, u32, u32, u32) {
        let (x, y) = self.place(block.x + block.width / 4, block.y + block.height / 4);
        let half = |length: u32, scale: f64| ((f64::from(length / 2) * scale) as u32).max(1);
        (
            x,
            y,
            half(block.width, self.across),
            half(block.height, self.down),
        )
    }

    /// What a picture holds on average over the inner half of a flat block.
    pub fn inner(&self, held: &Nv12, block: &Block) -> Numbers {
        let (x, y, width, height) = self.middle(block);
        held.average(x, y, width, height)
    }

    /// The made picture's own layout, and how many of the file's pixels one of its pixels is,
    /// across and down: for a reader that is not this code (`play_check.rs`).
    pub fn laid_out(&self) -> (&Layout, f64, f64) {
        (&self.layout, self.across, self.down)
    }

    /// How far the furthest edge of the four corners lies from its computed place, in the
    /// file's pixels. Judged by brightness, which a file keeps for every pixel, where it keeps
    /// colour for every four.
    pub fn edges(&self, held: &Nv12) -> f64 {
        let mut furthest = 0.0f64;
        for corner in &self.layout.corners {
            let (its, grounds) = (to_file(rgb(corner.bgr)).0, to_file(rgb(GROUND)).0);
            // How much of a pixel is the corner's: 1 inside it, 0 on the ground.
            let share = |x: u32, y: u32| (f64::from(held.held(x, y).0) - grounds) / (its - grounds);
            let (across, down) =
                self.place(corner.x + corner.width / 2, corner.y + corner.height / 2);
            for edge in [corner.x, corner.x + corner.width] {
                let place = f64::from(edge) * self.across;
                furthest = furthest.max(off(|x| share(x, down), place, held.width));
            }
            for edge in [corner.y, corner.y + corner.height] {
                let place = f64::from(edge) * self.down;
                furthest = furthest.max(off(|y| share(across, y), place, held.height));
            }
        }
        furthest
    }
}

/// How far from its place a line of pixels passes from corner to ground: where it is half and
/// half, told in proportion between the middles of two pixels. Endless when that is not within
/// four pixels, and nothing for the picture's own edge, which has no ground past it.
fn off(share: impl Fn(u32) -> f64, place: f64, end: u32) -> f64 {
    if place < 1.0 || place > f64::from(end) - 1.0 {
        return 0.0;
    }
    let near = place as u32;
    (near.saturating_sub(4)..(near + 4).min(end - 1))
        .filter_map(|n| {
            let (one, next) = (share(n) - 0.5, share(n + 1) - 0.5);
            ((one < 0.0) != (next < 0.0)).then(|| f64::from(n) + 0.5 + one / (one - next))
        })
        .map(|found| (found - place).abs())
        .min_by(f64::total_cmp)
        .unwrap_or(f64::INFINITY)
}

/// The worst that a run of pictures showed, of edges and of flat colours.
#[derive(Default)]
pub struct Found {
    looked_at: u32,
    edges: f64,
    furthest: Option<(f64, Block, Numbers)>,
    black: f64,
    white: f64,
}

impl Found {
    pub fn look(&mut self, truth: &Truth, held: &Nv12) {
        self.looked_at += 1;
        self.edges = self.edges.max(truth.edges(held));
        for patch in truth.patches() {
            let found = from_file(truth.inner(held, patch));
            let its = rgb(patch.bgr);
            let far = apart(
                found,
                (f64::from(its.0), f64::from(its.1), f64::from(its.2)),
            );
            if self.furthest.as_ref().is_none_or(|worst| far > worst.0) {
                self.furthest = Some((far, *patch, found));
            }
            match its {
                (0, 0, 0) => self.black = self.black.max(far),
                (255, 255, 255) => self.white = self.white.max(far),
                _ => {}
            }
        }
    }

    pub fn say(&self, tally: &mut Tally) {
        tally.check(
            self.looked_at > 0 && self.edges <= EDGE,
            &format!(
                "the four corners end on their own pixel: the furthest edge is {:.2} px from its computed place, in {} pictures looked at",
                self.edges, self.looked_at
            ),
        );
        let Some((far, patch, found)) = self.furthest else {
            println!("the patches of colour are too small here to be judged");
            return;
        };
        tally.check(
            far <= COLOUR,
            &format!(
                "every flat colour comes back within {COLOUR} of 255 on every channel: the furthest, {:?}, is {:.1}, {:.1}, {:.1}, off by {far:.2}",
                rgb(patch.bgr), found.0, found.1, found.2
            ),
        );
        tally.check(
            self.black <= 1.0 && self.white <= 1.0,
            &format!(
                "black comes back as 0 and white as 255: off by {:.2} and {:.2} at the most",
                self.black, self.white
            ),
        );
    }
}

/// A stretch of pictures that should all be one picture, from its first key frame on. What has
/// only just changed is drawn more coarsely, and settles once: at that key frame, five seconds
/// later at the most.
#[derive(Default)]
pub struct Still {
    /// The stretch's first key frame, or its first picture until one comes.
    first: Option<Nv12>,
    last: Option<Nv12>,
    pub count: u32,
    keys: u32,
    /// How many came after the first key frame, and how many of those are the one before them to
    /// the last bit.
    after: (u32, u32),
    /// The furthest any number strayed from the first key frame's, and the most that were off in
    /// one picture.
    strays: (u8, usize),
    /// The same of the first key frame itself, from the picture the stretch began with.
    settled: (u8, usize),
}

impl Still {
    pub fn add(&mut self, held: Nv12, key: bool) {
        self.count += 1;
        self.keys += u32::from(key);
        let Some(first) = &self.first else {
            self.first = Some(held);
            return;
        };
        let strayed = first.strays_from(&held, STRAY);
        if key && self.keys == 1 {
            self.settled = strayed;
            self.first = Some(held);
        } else if self.keys > 0 {
            self.strays = (self.strays.0.max(strayed.0), self.strays.1.max(strayed.1));
            let before = self.last.as_ref().unwrap_or(first);
            let same = before.strays_from(&held, 0).0 == 0;
            self.after = (self.after.0 + 1, self.after.1 + u32::from(same));
            self.last = Some(held);
        }
    }

    /// `wanted` is how many pictures the stretch should hold, give or take one at each end. It
    /// has to hold a second key frame, since that is where an encoder draws everything anew.
    pub fn say(&self, wanted: u32, tally: &mut Tally) {
        let numbers = self.first.as_ref().map_or(0, |first| {
            first.width as usize * first.height as usize * 3 / 2
        });
        tally.check(
            self.count.abs_diff(wanted) <= 2 && self.keys > 1 && self.strays.1 == 0,
            &format!(
                "a still screen is one picture from its first key frame on: {} pictures for {wanted}, {} key frames among them; of the {} after the first, {} are the one before to the last bit, and at the most {} of {numbers} numbers were off by more than {STRAY}, the furthest by {}; at that key frame {} had settled, the furthest by {}",
                self.count, self.keys, self.after.0, self.after.1, self.strays.1, self.strays.0, self.settled.1, self.settled.0
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of pixels that are the corner's up to `edge` and the ground's past it, the pixel
    /// the edge crosses in proportion.
    fn line(edge: f64) -> impl Fn(u32) -> f64 {
        move |n| (edge - f64::from(n)).clamp(0.0, 1.0)
    }

    #[test]
    fn an_edge_is_found_where_it_lies_and_not_where_it_should() {
        for edge in [60.0, 51.2, 1.6, 98.0] {
            assert!(off(line(edge), edge, 100) < 0.11, "at {edge}");
            for by in [-2.0, -1.0, -0.8, 0.8, 1.0, 2.0] {
                let found = off(line(edge), edge + by, 100);
                // The picture's own edges are never judged, whatever is asked of them.
                if (1.0..=99.0).contains(&(edge + by)) {
                    assert!(
                        (found - f64::abs(by)).abs() < 0.11,
                        "{edge} by {by}: {found}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_still_stretch_may_settle_at_its_first_key_frame_and_never_move_after_it() {
        let picture = |light: u8| {
            let bytes = [vec![light; 16], vec![128; 8]].concat();
            Nv12::new(4, 4, 4, 4, bytes).expect("a picture")
        };
        let holds = |pictures: &[(u8, bool)]| {
            let mut stretch = Still::default();
            for &(light, key) in pictures {
                stretch.add(picture(light), key);
            }
            let mut tally = Tally::default();
            stretch.say(pictures.len() as u32, &mut tally);
            tally.code() == 0
        };
        // It begins coarse, settles at the key frame, and the next key frame is the same.
        assert!(holds(&[
            (90, false),
            (90, false),
            (140, true),
            (140, false),
            (140, true)
        ]));
        // The next key frame jumps: the flicker of 2026-12-27.
        assert!(!holds(&[
            (140, true),
            (140, false),
            (90, true),
            (140, false)
        ]));
        // With one key frame nothing has been seen of what happens at the next.
        assert!(!holds(&[(140, true), (140, false), (140, false)]));
    }

    #[test]
    fn an_edge_that_is_nowhere_near_is_endlessly_far_and_the_picture_s_own_is_none() {
        assert_eq!(off(line(20.0), 60.0, 100), f64::INFINITY);
        assert_eq!(off(line(20.0), 0.0, 100), 0.0);
        assert_eq!(off(line(20.0), 100.0, 100), 0.0);
    }
}
