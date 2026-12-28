//! A picture and a sound made from nothing but a frame's number, so a file written from them
//! can be held against the exact truth, with no screen and no microphone in the question.
//!
//! What is in the picture, each for a check that reads it back:
//! - a square at each corner in a colour of its own: a shift of one pixel, a flip or a scale
//!   shows at their edges;
//! - the frame's number, as black and white cells with every cell's opposite under it, so a
//!   frame half made of two others reads as no number at all; and in figures, for a person;
//! - flat patches of known colours, black and white among them;
//! - a square that turns white for a tenth of a second at every whole second, in step with a
//!   click in the sound;
//! - when asked, a band of noise, new in every frame, which no encoder can make small.

use super::FPS;

pub const RATE: u32 = 48_000;
pub const CHANNELS: usize = 2;

/// How long a source that stands still counts first, and how long it then stands, in seconds:
/// long enough for two key frames to come while it does (`path::KEY_FRAME_EVERY`).
const COUNTS: u32 = 4;
pub const STANDS: u32 = 8;
/// How long the click is, in samples: ten milliseconds.
const CLICK: u32 = RATE / 100;

/// The number's cells: two rows of twelve, and the same two rows turned over under them.
const CELLS_ACROSS: u32 = 12;
const NUMBER_BITS: u32 = 24;

/// Colours are written blue, green, red, the order of the frame's own bytes.
pub(super) const GROUND: [u8; 3] = [48, 48, 48];
const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [0, 0, 0];

/// How many pixels of noise there are beyond one frame's.
const NOISE_SPARE: usize = 1 << 20;

/// One flat rectangle and its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub bgr: [u8; 3],
}

/// Where everything sits in a picture of one size.
#[derive(Clone, Debug)]
pub struct Layout {
    /// The side of one of the number's cells, which everything else is a multiple of.
    unit: u32,
    /// Top left, top right, bottom left, bottom right.
    pub corners: [Block; 4],
    /// Left out where the picture is too small to hold them.
    pub patches: Vec<Block>,
    pub flash: Block,
    number: (u32, u32),
    figures: Option<(u32, u32)>,
    /// The first row of the noise and how many there are.
    noise: Option<(u32, u32)>,
}

impl Layout {
    /// `None` under 64 pixels a side, the smallest area the plan records.
    pub fn of(width: u32, height: u32, noisy: bool) -> Option<Layout> {
        if width < 64 || height < 64 {
            return None;
        }
        let unit = (width.min(height) / 36).clamp(4, 32) & !1;
        let side = 2 * unit;
        let square = |x, y, bgr| Block {
            x,
            y,
            width: side,
            height: side,
            bgr,
        };
        let (right, bottom) = (width - side, height - side);
        let left = (width - CELLS_ACROSS * unit) / 2;
        let flash = Block {
            x: left,
            y: 8 * unit,
            width: 4 * unit,
            height: 4 * unit,
            bgr: BLACK,
        };
        // Six figures, each two units wide with a unit after it.
        let figures = (left + 5 * unit, flash.y);
        let patches_top = 13 * unit;
        let patches = if patches_top + 2 * side + unit <= bottom {
            const COLOURS: [[u8; 3]; 12] = [
                BLACK,
                WHITE,
                [128, 128, 128],
                [64, 64, 64],
                [192, 192, 192],
                [0, 0, 255],
                [0, 255, 0],
                [255, 0, 0],
                [0, 255, 255],
                [255, 255, 0],
                [255, 0, 255],
                [150, 170, 200],
            ];
            COLOURS
                .iter()
                .enumerate()
                .map(|(n, &bgr)| {
                    let n = n as u32;
                    square(left + (n % 6) * side, patches_top + (n / 6) * side, bgr)
                })
                .collect()
        } else {
            Vec::new()
        };
        let noise_top = 18 * unit;
        Some(Layout {
            unit,
            corners: [
                square(0, 0, WHITE),
                square(right, 0, [0, 255, 255]),
                square(0, bottom, [255, 255, 0]),
                square(right, bottom, [0, 255, 0]),
            ],
            patches,
            flash,
            number: (left, 3 * unit),
            figures: (figures.0 + 18 * unit <= width).then_some(figures),
            // It stops one cell short of the bottom corners, so every corner has plain ground
            // on all its sides and its edges can be judged, noise or not.
            noise: (noisy && noise_top + 2 * unit < bottom)
                .then(|| (noise_top, bottom - unit - noise_top)),
        })
    }

    /// Where the number's first cell is and how long a cell's side is, for a reader that is
    /// not this code: the page that S5.5's gate plays a film in (`play_check.rs`).
    pub fn number_cells(&self) -> ((u32, u32), u32) {
        (self.number, self.unit)
    }

    /// The number a picture carries, read from its brightness, 0 to 255 at each pixel.
    pub fn read_number(&self, brightness: impl Fn(u32, u32) -> u8) -> Option<u32> {
        number_at(self.number, self.unit, brightness)
    }
}

/// Where one of a number's cells is, with the first at `from` and each `unit` pixels a side.
fn cell(from: (u32, u32), unit: u32, index: u32) -> (u32, u32) {
    (
        from.0 + (index % CELLS_ACROSS) * unit,
        from.1 + (index / CELLS_ACROSS) * unit,
    )
}

/// A number written in cells as this picture writes its own, whoever wrote it, read from the
/// brightness around it, 0 to 255 at each pixel. `None` when a cell and its opposite do not
/// disagree clearly, as in a frame blended of two.
pub fn number_at(from: (u32, u32), unit: u32, brightness: impl Fn(u32, u32) -> u8) -> Option<u32> {
    // The middle half of a cell, away from what the encoder does at its edges.
    let quarter = unit / 4;
    let average = |index: u32| {
        let (x, y) = cell(from, unit, index);
        let mut sum = 0u32;
        let mut count = 0u32;
        for dy in quarter..unit - quarter {
            for dx in quarter..unit - quarter {
                sum += u32::from(brightness(x + dx, y + dy));
                count += 1;
            }
        }
        (sum / count) as i32
    };
    let mut number = 0;
    for bit in 0..NUMBER_BITS {
        let difference = average(bit) - average(bit + NUMBER_BITS);
        if difference.abs() < 128 {
            return None;
        }
        number = number << 1 | u32::from(difference > 0);
    }
    Some(number)
}

/// Which strokes each figure is drawn with: top, top right, bottom right, bottom, bottom left,
/// top left, middle.
const FIGURES: [[bool; 7]; 10] = {
    const O: bool = false;
    const I: bool = true;
    [
        [I, I, I, I, I, I, O],
        [O, I, I, O, O, O, O],
        [I, I, O, I, I, O, I],
        [I, I, I, I, O, O, I],
        [O, I, I, O, O, I, I],
        [I, O, I, I, O, I, I],
        [I, O, I, I, I, I, I],
        [I, I, I, O, O, O, O],
        [I, I, I, I, I, I, I],
        [I, I, I, I, O, I, I],
    ]
};

/// The picture itself, painted into one buffer that every frame reuses.
pub struct Synthetic {
    /// Laid out on the part of the picture a file keeps: an odd picture loses its last column
    /// or row on the way (`path::kept`), and what is lost is plain ground.
    pub layout: Layout,
    /// How many frames a second it is made for: thirty until told otherwise.
    pub rate: u32,
    /// The picture's own width, which is how far one row is from the next.
    width: u32,
    /// Four bytes a pixel, blue, green, red and a solid alpha, top row first.
    picture: Vec<u8>,
    /// More noise than one frame takes, so each frame's piece starts somewhere else.
    noise: Vec<u8>,
}

impl Synthetic {
    pub fn new(width: u32, height: u32, noisy: bool) -> Option<Synthetic> {
        let layout = Layout::of(width & !1, height & !1, noisy)?;
        let still: Vec<Block> = std::iter::once(Block {
            x: 0,
            y: 0,
            width,
            height,
            bgr: GROUND,
        })
        .chain(layout.corners)
        .chain(layout.patches.iter().copied())
        .collect();
        let mut source = Synthetic {
            picture: vec![0; width as usize * height as usize * 4],
            noise: match layout.noise {
                Some((_, rows)) => noise(width as usize * rows as usize + NOISE_SPARE),
                None => Vec::new(),
            },
            layout,
            rate: FPS,
            width,
        };
        for block in still {
            source.fill(block);
        }
        Some(source)
    }

    /// Frame `n`, whole. The buffer returned is the exact truth a file is held against.
    pub fn frame(&mut self, n: u32) -> &[u8] {
        let layout = self.layout.clone();
        let painted = |index: u32, on: bool| {
            let (x, y) = cell(layout.number, layout.unit, index);
            Block {
                x,
                y,
                width: layout.unit,
                height: layout.unit,
                bgr: if on { WHITE } else { BLACK },
            }
        };
        for bit in 0..NUMBER_BITS {
            let on = n >> (NUMBER_BITS - 1 - bit) & 1 == 1;
            self.fill(painted(bit, on));
            self.fill(painted(bit + NUMBER_BITS, !on));
        }
        self.fill(Block {
            bgr: if flashes(n, self.rate) { WHITE } else { BLACK },
            ..layout.flash
        });
        if let Some((x, y)) = layout.figures {
            for place in 0..6 {
                let figure = n / 10u32.pow(5 - place) % 10;
                self.figure(x + place * 3 * layout.unit, y, figure as usize);
            }
        }
        if let Some((top, rows)) = layout.noise {
            // A long step, so no two frames near each other start near each other either, and
            // the encoder finds nothing that merely moved.
            let from = (n as usize * 1_000_003 % NOISE_SPARE) * 4;
            let row = self.width as usize * 4;
            let into = top as usize * row..(top + rows) as usize * row;
            let length = into.len();
            self.picture[into].copy_from_slice(&self.noise[from..from + length]);
        }
        &self.picture
    }

    fn figure(&mut self, x: u32, y: u32, figure: usize) {
        let unit = self.layout.unit;
        let stroke = unit / 2;
        let (wide, tall) = (2 * unit, 4 * unit);
        let half = tall / 2;
        self.fill(Block {
            x,
            y,
            width: wide,
            height: tall,
            bgr: GROUND,
        });
        let strokes = [
            (0, 0, wide, stroke),
            (wide - stroke, 0, stroke, half),
            (wide - stroke, half, stroke, half),
            (0, tall - stroke, wide, stroke),
            (0, half, stroke, half),
            (0, 0, stroke, half),
            (0, half - stroke / 2, wide, stroke),
        ];
        for ((dx, dy, width, height), drawn) in strokes.into_iter().zip(FIGURES[figure]) {
            if drawn {
                self.fill(Block {
                    x: x + dx,
                    y: y + dy,
                    width,
                    height,
                    bgr: WHITE,
                });
            }
        }
    }

    fn fill(&mut self, block: Block) {
        let [b, g, r] = block.bgr;
        let row = [b, g, r, 255].repeat(block.width as usize);
        let stride = self.width as usize * 4;
        for y in block.y..block.y + block.height {
            let at = y as usize * stride + block.x as usize * 4;
            self.picture[at..at + row.len()].copy_from_slice(&row);
        }
    }
}

/// Whether the square is white in frame `n`, at so many frames a second.
pub fn flashes(n: u32, rate: u32) -> bool {
    n % rate < rate / 10
}

/// Which frame a source shows at tick `n` when it counts for four seconds, stands still for
/// eight, and goes on counting from where it stood.
pub fn standing(n: u32, rate: u32) -> u32 {
    let last = COUNTS * rate - 1;
    if n <= last {
        n
    } else {
        last.max(n.saturating_sub(STANDS * rate))
    }
}

/// Which sample of the sound is the first of frame `n`. Counted from the start, since a frame
/// is not a whole number of samples at every rate.
pub fn sound_at(n: u32, rate: u32) -> u64 {
    u64::from(n) * u64::from(RATE) / u64::from(rate)
}

/// The sound from sample `start` on, 16 bits, left and right the same: a click at every whole
/// second, loud from its very first sample, and silence between.
pub fn sound(start: u64, into: &mut [i16]) {
    for (n, pair) in into.as_chunks_mut::<CHANNELS>().0.iter_mut().enumerate() {
        let since = ((start + n as u64) % u64::from(RATE)) as u32;
        let sample = if since < CLICK {
            let fade = 1.0 - since as f32 / CLICK as f32;
            let turn = since as f32 * 2_000.0 / RATE as f32 * std::f32::consts::TAU;
            (turn.cos() * fade * 0.8 * f32::from(i16::MAX)) as i16
        } else {
            0
        };
        pair.fill(sample);
    }
}

/// Solid pixels of noise, the same ones in every run.
fn noise(pixels: usize) -> Vec<u8> {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut bytes = Vec::with_capacity(pixels * 4);
    for _ in 0..pixels {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let [b, g, r, ..] = state.to_le_bytes();
        bytes.extend_from_slice(&[b, g, r, 255]);
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(picture: &[u8], width: u32, x: u32, y: u32) -> [u8; 3] {
        let at = (y as usize * width as usize + x as usize) * 4;
        [picture[at], picture[at + 1], picture[at + 2]]
    }

    /// Green stands in for the brightness a decoder hands back, which is enough for a number
    /// written in black and white.
    fn number(source: &Synthetic, picture: &[u8]) -> Option<u32> {
        source
            .layout
            .read_number(|x, y| pixel(picture, source.width, x, y)[1])
    }

    #[test]
    fn a_frame_says_its_own_number_at_every_size() {
        for (width, height) in [(64, 64), (65, 97), (1920, 1080), (4096, 1152), (720, 1280)] {
            let mut source = Synthetic::new(width, height, true).expect("a picture");
            for n in [0, 1, 2, 29, 30, 0x5a_5a5a, (1 << NUMBER_BITS) - 1] {
                let picture = source.frame(n).to_vec();
                assert_eq!(
                    number(&source, &picture),
                    Some(n),
                    "{width}x{height}, frame {n}"
                );
            }
        }
    }

    /// An odd picture is laid out on the even part a file keeps, and the column and the row
    /// that are lost hold nothing but ground.
    #[test]
    fn an_odd_picture_keeps_everything_on_the_part_a_file_keeps() {
        let mut source = Synthetic::new(1921, 1081, false).expect("a picture");
        let picture = source.frame(3).to_vec();
        let at = |x, y| pixel(&picture, 1921, x, y);
        assert_eq!(at(1859, 0), GROUND);
        assert_eq!(at(1860, 0), [0, 255, 255]);
        assert_eq!(at(1919, 0), [0, 255, 255]);
        assert_eq!(at(1920, 0), GROUND);
        assert_eq!(at(1919, 1079), [0, 255, 0]);
        assert_eq!(at(1919, 1080), GROUND);
        assert_eq!(number(&source, &picture), Some(3));
    }

    #[test]
    fn a_frame_blended_of_two_says_no_number() {
        let mut source = Synthetic::new(640, 360, false).expect("a picture");
        let one = source.frame(7).to_vec();
        let other = source.frame(8).to_vec();
        let blended: Vec<u8> = one
            .iter()
            .zip(&other)
            .map(|(&a, &b)| ((u16::from(a) + u16::from(b)) / 2) as u8)
            .collect();
        assert_eq!(number(&source, &blended), None);
    }

    /// Written as places in the picture and not through the layout, so the layout is on one
    /// side only: at 1920 by 1080 a unit is 30 pixels and a corner 60.
    #[test]
    fn the_corners_end_on_the_exact_pixel() {
        let mut source = Synthetic::new(1920, 1080, true).expect("a picture");
        let picture = source.frame(0).to_vec();
        let at = |x, y| pixel(&picture, 1920, x, y);
        assert_eq!(at(0, 0), [255, 255, 255]);
        assert_eq!(at(59, 59), [255, 255, 255]);
        assert_eq!(at(60, 0), GROUND);
        assert_eq!(at(0, 60), GROUND);
        assert_eq!(at(1859, 0), GROUND);
        assert_eq!(at(1860, 0), [0, 255, 255]);
        assert_ne!(at(0, 1019), [255, 255, 0]);
        assert_eq!(at(0, 1020), [255, 255, 0]);
        assert_eq!(at(60, 1079), GROUND);
        assert_eq!(at(1919, 1079), [0, 255, 0]);
    }

    #[test]
    fn the_flash_and_the_click_start_together_at_every_second() {
        let mut source = Synthetic::new(640, 360, false).expect("a picture");
        let flash = source.layout.flash;
        for n in 0..2 * FPS + 1 {
            let white = pixel(source.frame(n), 640, flash.x, flash.y) == WHITE;
            assert_eq!(white, n % 30 < 3, "frame {n}");
        }
        let mut whole = vec![0i16; 2 * 48_000 * CHANNELS + CHANNELS];
        sound(0, &mut whole);
        for second in 0..3 {
            let first = second * 48_000 * CHANNELS;
            assert!(whole[first] > 26_000, "second {second}");
            if second > 0 {
                assert_eq!(whole[first - 1], 0, "silent right before second {second}");
            }
        }
        // Asked for in pieces, it is the same sound.
        let mut piece = vec![0i16; 1_600 * CHANNELS];
        sound(47_000, &mut piece);
        assert_eq!(
            piece[..],
            whole[47_000 * CHANNELS..(47_000 + 1_600) * CHANNELS]
        );
    }

    #[test]
    fn a_source_that_stands_still_repeats_one_frame_for_eight_seconds_and_loses_none() {
        let shown: Vec<u32> = (0..480).map(|n| standing(n, 30)).collect();
        assert_eq!(shown[..120], (0..120).collect::<Vec<_>>()[..]);
        assert_eq!(shown[120..360], [119; 240]);
        assert_eq!(shown[360..], (120..240).collect::<Vec<_>>()[..]);
    }

    #[test]
    fn a_second_of_frames_is_a_second_of_sound_at_any_rate() {
        for rate in [26, 30] {
            assert_eq!(sound_at(0, rate), 0);
            assert_eq!(sound_at(rate, rate), 48_000);
            assert_eq!(sound_at(7_200 * rate, rate), 7_200 * 48_000);
        }
        assert_eq!(sound_at(1, 26), 1_846);
    }

    #[test]
    fn the_noise_is_new_in_every_frame_and_the_rest_is_left_alone() {
        let mut source = Synthetic::new(1280, 720, true).expect("a picture");
        let (top, rows) = source.layout.noise.expect("a band of noise");
        let row = 1280 * 4;
        let one = source.frame(10).to_vec();
        let other = source.frame(11).to_vec();
        let band = top as usize * row..(top + rows) as usize * row;
        let pixels = |picture: &[u8]| picture[band.clone()].as_chunks::<4>().0.to_vec();
        let same = pixels(&one)
            .iter()
            .zip(&pixels(&other))
            .filter(|(a, b)| a == b)
            .count();
        assert!(same < 100, "{same} pixels of noise the same in both");
        assert_eq!(one[band.end..], other[band.end..]);
    }

    #[test]
    fn too_small_an_area_has_no_picture() {
        assert!(Synthetic::new(63, 500, false).is_none());
        assert!(Synthetic::new(500, 63, false).is_none());
    }
}
