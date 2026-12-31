//! A recording's colour arithmetic, in one place: BT.709 with brightness from 16 to 235, as
//! the converter is told to write it (`path.rs`) and as a picture is read back for a check or,
//! later, for a still (the plan's 3.8). Recon's own code, so both ends agree by construction.

const RED: f64 = 0.2126;
const BLUE: f64 = 0.0722;
const GREEN: f64 = 1.0 - RED - BLUE;

type Rgb = (u8, u8, u8);

/// What a file holds for a colour: its brightness and its two colour differences, unrounded.
pub fn to_file((r, g, b): Rgb) -> (f64, f64, f64) {
    let (r, g, b) = (f64::from(r), f64::from(g), f64::from(b));
    let light = RED * r + GREEN * g + BLUE * b;
    (
        16.0 + 219.0 * light / 255.0,
        128.0 + 224.0 * (b - light) / (2.0 * (1.0 - BLUE)) / 255.0,
        128.0 + 224.0 * (r - light) / (2.0 * (1.0 - RED)) / 255.0,
    )
}

/// The colour a file's three numbers stand for, unrounded and not cut to 0 to 255.
pub fn from_file((y, cb, cr): (f64, f64, f64)) -> (f64, f64, f64) {
    let light = (y - 16.0) * 255.0 / 219.0;
    let r = light + 2.0 * (1.0 - RED) * (cr - 128.0) * 255.0 / 224.0;
    let b = light + 2.0 * (1.0 - BLUE) * (cb - 128.0) * 255.0 / 224.0;
    (r, (light - RED * r - BLUE * b) / GREEN, b)
}

/// A picture as a file holds it: a plane of brightness, then a plane half as wide and half as
/// tall of the two colour differences, side by side.
pub struct Nv12 {
    pub width: u32,
    pub height: u32,
    /// How many bytes a row takes and how many rows the brightness has. A decoder pads both
    /// past the picture, to sixteens.
    stride: usize,
    rows: usize,
    bytes: Vec<u8>,
}

impl Nv12 {
    /// `None` when the bytes are too few for a picture laid out so.
    pub fn new(
        width: u32,
        height: u32,
        stride: usize,
        rows: usize,
        bytes: Vec<u8>,
    ) -> Option<Nv12> {
        let fits = stride >= width as usize
            && rows >= height as usize
            && bytes.len() >= stride * rows + stride * rows.div_ceil(2);
        fits.then_some(Nv12 {
            width,
            height,
            stride,
            rows,
            bytes,
        })
    }

    /// The picture's own bytes, when nothing pads it: brightness, then colour.
    pub fn unpadded(&self) -> Option<&[u8]> {
        (self.stride == self.width as usize && self.rows == self.height as usize)
            .then_some(&self.bytes[..])
    }

    /// The picture's own bytes whatever pads it: brightness, then colour, row after row with
    /// nothing between them. As an encoder takes a picture from memory (the exact cut, S5.13).
    pub fn packed(&self) -> std::borrow::Cow<'_, [u8]> {
        if let Some(bytes) = self.unpadded() {
            let own =
                self.width as usize * (self.height as usize + self.height.div_ceil(2) as usize);
            return std::borrow::Cow::Borrowed(&bytes[..own]);
        }
        let (width, height) = (self.width as usize, self.height as usize);
        let mut packed = Vec::with_capacity(width * (height + height.div_ceil(2)));
        for row in 0..height {
            let at = row * self.stride;
            packed.extend_from_slice(&self.bytes[at..at + width]);
        }
        let colour = self.stride * self.rows;
        for row in 0..height.div_ceil(2) {
            let at = colour + row * self.stride;
            packed.extend_from_slice(&self.bytes[at..at + width]);
        }
        std::borrow::Cow::Owned(packed)
    }

    /// What the file holds at a pixel. The colour differences are those of its two by two
    /// block, taken as they are and not smoothed.
    pub fn held(&self, x: u32, y: u32) -> (u8, u8, u8) {
        let (x, y) = (x as usize, y as usize);
        let pair = self.stride * self.rows + (y / 2) * self.stride + (x / 2) * 2;
        (
            self.bytes[y * self.stride + x],
            self.bytes[pair],
            self.bytes[pair + 1],
        )
    }

    /// The picture as red, green, blue and a solid alpha, row after row with nothing between
    /// them, and nothing of what a decoder pads it with: a still (the plan's 3.8). `reading`
    /// says which colour a file's three numbers stand for and is a straight line in each of
    /// them, as `from_file` is. A file keeps its colour differences once for every two by two
    /// pixels: each pixel takes its block's own, or with `smooth` what lies between the blocks
    /// around it, the differences standing where H.264 says they do when a file says nothing
    /// else, on the left of their two columns and between their two rows.
    pub fn rgba(
        &self,
        reading: impl Fn((f64, f64, f64)) -> (f64, f64, f64),
        smooth: bool,
    ) -> Vec<u8> {
        // A straight line is known by where it begins and how it climbs along each number.
        let begins = reading((16.0, 128.0, 128.0));
        let climbs = |along: (f64, f64, f64)| {
            let there = reading(along);
            [
                (there.0 - begins.0) as f32,
                (there.1 - begins.1) as f32,
                (there.2 - begins.2) as f32,
            ]
        };
        let begins = [begins.0 as f32, begins.1 as f32, begins.2 as f32];
        let by_light = climbs((17.0, 128.0, 128.0));
        let by_blue = climbs((16.0, 129.0, 128.0));
        let by_red = climbs((16.0, 128.0, 129.0));

        let (wide, tall) = (self.width as usize, self.height as usize);
        let colours = self.stride * self.rows;
        // A row holds no more blocks than fit in it whole: an odd picture's last column takes the
        // block before it, never the bytes after its row.
        let (across, down) = (wide.div_ceil(2).min(self.stride / 2), tall.div_ceil(2));
        // The two differences of one block, the blocks past the picture's edge being its last.
        let block = |i: usize, j: usize| {
            let at = colours + j.min(down - 1) * self.stride + i.min(across - 1) * 2;
            (f32::from(self.bytes[at]), f32::from(self.bytes[at + 1]))
        };
        let mut rgba = Vec::with_capacity(wide * tall * 4);
        for y in 0..tall {
            // How far down between two rows of blocks this row of pixels lies.
            let (above, lower) = match (smooth, y) {
                (false, _) => (y / 2, 0.0),
                (true, 0) => (0, 0.0),
                (true, _) => ((y - 1) / 2, if y % 2 == 1 { 0.25 } else { 0.75 }),
            };
            for x in 0..wide {
                let light = f32::from(self.bytes[y * self.stride + x]) - 16.0;
                let (blue, red) = if smooth {
                    let (left, right) = (x / 2, if x % 2 == 1 { 0.5 } else { 0.0 });
                    let mix = |a: (f32, f32), b: (f32, f32), share: f32| {
                        (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share)
                    };
                    mix(
                        mix(block(left, above), block(left + 1, above), right),
                        mix(block(left, above + 1), block(left + 1, above + 1), right),
                        lower,
                    )
                } else {
                    block(x / 2, above)
                };
                let (blue, red) = (blue - 128.0, red - 128.0);
                for colour in 0..3 {
                    let value = begins[colour]
                        + light * by_light[colour]
                        + blue * by_blue[colour]
                        + red * by_red[colour];
                    rgba.push(value.round().clamp(0.0, 255.0) as u8);
                }
                rgba.push(255);
            }
        }
        rgba
    }

    /// The brightness at a pixel, stretched from 16 to 235 out to 0 to 255.
    pub fn brightness(&self, x: u32, y: u32) -> u8 {
        let raw = i32::from(self.held(x, y).0);
        ((raw - 16) * 255 / 219).clamp(0, 255) as u8
    }

    /// How far this picture is from another of its size, brightness and colour alike: the
    /// furthest any number is from the same one there, 0 when the two are one picture, and
    /// how many are further from it than `by`.
    pub fn strays_from(&self, other: &Nv12, by: u8) -> (u8, usize) {
        let (wide, rows) = (self.width as usize, self.height as usize);
        let row = |picture: &'_ Nv12, n: usize| {
            // Past the brightness's own rows, the colour's begin after the padded ones.
            let n = if n < rows { n } else { n - rows + picture.rows };
            n * picture.stride..n * picture.stride + wide
        };
        (0..rows + rows / 2)
            .map(|n| (&self.bytes[row(self, n)], &other.bytes[row(other, n)]))
            .filter(|(one, two)| one != two)
            .flat_map(|(one, two)| one.iter().zip(two).map(|(a, b)| a.abs_diff(*b)))
            .fold((0, 0), |(furthest, many), off| {
                (furthest.max(off), many + usize::from(off > by))
            })
    }

    /// How far each pixel's brightness lies from the same one's in another picture of its size:
    /// how many are the same, how many are one apart, and so on.
    pub fn apart(&self, other: &Nv12) -> [u64; 256] {
        let mut counted = [0; 256];
        for n in 0..self.height as usize {
            let row =
                |picture: &'_ Nv12| n * picture.stride..n * picture.stride + self.width as usize;
            for (a, b) in self.bytes[row(self)].iter().zip(&other.bytes[row(other)]) {
                counted[usize::from(a.abs_diff(*b))] += 1;
            }
        }
        counted
    }

    /// What the file holds on average over a rectangle: for a flat patch, its one colour.
    pub fn average(&self, x: u32, y: u32, width: u32, height: u32) -> (f64, f64, f64) {
        let mut sum = (0.0, 0.0, 0.0);
        for row in y..y + height {
            for column in x..x + width {
                let (light, cb, cr) = self.held(column, row);
                sum.0 += f64::from(light);
                sum.1 += f64::from(cb);
                sum.2 += f64::from(cr);
            }
        }
        let count = f64::from(width) * f64::from(height);
        (sum.0 / count, sum.1 / count, sum.2 / count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_white_and_red_are_the_numbers_bt_709_gives_them() {
        let near = |a: (f64, f64, f64), b: (f64, f64, f64)| {
            (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01 && (a.2 - b.2).abs() < 0.01
        };
        assert!(near(to_file((0, 0, 0)), (16.0, 128.0, 128.0)));
        assert!(near(to_file((255, 255, 255)), (235.0, 128.0, 128.0)));
        // Red, worked by hand: 16 + 219 x 0.2126, and the red difference at its top.
        assert!(near(to_file((255, 0, 0)), (62.56, 102.34, 240.0)));
        // Under BT.601 red's brightness would be 81.5; the two must not be mistaken.
        assert!((to_file((255, 0, 0)).0 - 81.5).abs() > 15.0);
    }

    /// A picture of four by two as a decoder hands it back, padded to eight across and four
    /// down with a filler that must not get out: its own bytes alone, brightness then colour.
    #[test]
    fn a_padded_picture_is_packed_to_its_own_bytes() {
        let (stride, rows) = (8usize, 4usize);
        let mut bytes = vec![0xEEu8; stride * rows + stride * rows.div_ceil(2)];
        for row in 0..2 {
            for x in 0..4 {
                bytes[row * stride + x] = (10 * (row + 1) + x) as u8;
            }
        }
        for x in 0..4 {
            bytes[stride * rows + x] = 100 + x as u8;
        }
        let padded = Nv12::new(4, 2, stride, rows, bytes).expect("a padded picture");
        assert!(padded.unpadded().is_none());
        assert_eq!(
            padded.packed().as_ref(),
            [10, 11, 12, 13, 20, 21, 22, 23, 100, 101, 102, 103]
        );
        // One that nothing pads is its own bytes as they are, however many came after them.
        let own: Vec<u8> = (0..12).chain([0xEE; 5]).collect();
        let plain = Nv12::new(4, 2, 4, 2, own).expect("a plain picture");
        assert_eq!(plain.packed().as_ref(), (0..12).collect::<Vec<u8>>());
    }

    #[test]
    fn a_colour_comes_back_from_its_own_numbers() {
        for colour in [
            (0, 0, 0),
            (255, 255, 255),
            (255, 0, 0),
            (0, 255, 0),
            (0, 0, 255),
            (200, 170, 150),
            (48, 48, 48),
        ] {
            let (r, g, b) = from_file(to_file(colour));
            assert!(
                (r - f64::from(colour.0)).abs() < 0.001
                    && (g - f64::from(colour.1)).abs() < 0.001
                    && (b - f64::from(colour.2)).abs() < 0.001,
                "{colour:?} came back as {r}, {g}, {b}"
            );
        }
    }

    #[test]
    fn a_pixel_takes_its_block_s_colour_and_a_padded_picture_reads_the_same() {
        // Four by two, padded to a stride of six and four rows: brightness 0 to 7, and two
        // blocks of colour, (100, 110) and (120, 130).
        let mut bytes = vec![0; 6 * 4 + 6 * 2];
        for y in 0..2 {
            for x in 0..4 {
                bytes[y * 6 + x] = (y * 4 + x) as u8;
            }
        }
        bytes[24..28].copy_from_slice(&[100, 110, 120, 130]);
        let picture = Nv12::new(4, 2, 6, 4, bytes).expect("a picture");
        assert_eq!(picture.held(0, 0), (0, 100, 110));
        assert_eq!(picture.held(1, 1), (5, 100, 110));
        assert_eq!(picture.held(2, 0), (2, 120, 130));
        assert_eq!(picture.held(3, 1), (7, 120, 130));
        assert_eq!(picture.average(0, 0, 4, 2), (3.5, 110.0, 120.0));
        assert!(Nv12::new(4, 2, 6, 4, vec![0; 35]).is_none());
    }

    #[test]
    fn two_pictures_are_as_far_apart_as_their_furthest_number_and_padding_is_none_of_it() {
        // Four by two with no padding, and the same picture padded to six by four.
        let plain = |bytes: [u8; 12]| Nv12::new(4, 2, 4, 2, bytes.to_vec()).expect("a picture");
        let one = plain([1, 2, 3, 4, 5, 6, 7, 8, 100, 110, 120, 130]);
        let mut padded = vec![9u8; 6 * 4 + 6 * 2];
        padded[0..4].copy_from_slice(&[1, 2, 3, 4]);
        padded[6..10].copy_from_slice(&[5, 6, 7, 8]);
        padded[24..28].copy_from_slice(&[100, 110, 120, 130]);
        let same = Nv12::new(4, 2, 6, 4, padded).expect("a picture");
        assert_eq!(one.strays_from(&same, 0), (0, 0));
        assert_eq!(same.strays_from(&one, 0), (0, 0));
        // A colour alone differs, then a brightness in the last row by more.
        let colour = plain([1, 2, 3, 4, 5, 6, 7, 8, 100, 110, 120, 125]);
        assert_eq!(colour.strays_from(&same, 5), (5, 0));
        let both = plain([1, 2, 3, 4, 5, 6, 7, 28, 100, 110, 120, 125]);
        assert_eq!(same.strays_from(&both, 4), (20, 2));
        assert_eq!(same.strays_from(&both, 5), (20, 1));
        // By brightness alone, one pixel of the eight is twenty apart, whatever the colours do.
        let mut counted = [0; 256];
        counted[0] = 7;
        counted[20] = 1;
        assert_eq!(same.apart(&both), counted);
    }

    /// Four by two of one colour, padded to six by four with numbers that are no part of it.
    fn flat(colour: Rgb) -> Nv12 {
        let (light, blue, red) = to_file(colour);
        let mut bytes = vec![7u8; 6 * 4 + 6 * 2];
        for row in 0..2 {
            bytes[row * 6..row * 6 + 4].fill(light.round() as u8);
        }
        for block in 0..2 {
            bytes[24 + 2 * block] = blue.round() as u8;
            bytes[25 + 2 * block] = red.round() as u8;
        }
        Nv12::new(4, 2, 6, 4, bytes).expect("a picture")
    }

    #[test]
    fn a_still_is_the_picture_s_own_size_and_colours_and_nothing_a_decoder_pads_it_with() {
        for colour in [(255, 0, 0), (0, 0, 0), (255, 255, 255), (200, 170, 150)] {
            for smooth in [false, true] {
                let rgba = flat(colour).rgba(from_file, smooth);
                assert_eq!(rgba.len(), 4 * 2 * 4);
                for pixel in rgba.as_chunks::<4>().0 {
                    let off = [colour.0, colour.1, colour.2]
                        .iter()
                        .zip(pixel)
                        .map(|(its, found)| its.abs_diff(*found))
                        .max();
                    assert!(
                        off <= Some(1) && pixel[3] == 255,
                        "{colour:?}, smooth {smooth}: {pixel:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn between_two_blocks_a_smooth_still_weighs_their_colours_and_a_plain_one_takes_each_s_own() {
        // Grey throughout in brightness; the right block leans to red, by less than would
        // run off the top of what a colour can be.
        let mut picture = flat((128, 128, 128));
        picture.bytes[27] = 168;
        let reds = |smooth: bool| -> Vec<u8> {
            picture
                .rgba(from_file, smooth)
                .as_chunks::<4>()
                .0
                .iter()
                .take(4)
                .map(|pixel| pixel[0])
                .collect()
        };
        let plain = reds(false);
        assert_eq!((plain[0], plain[2]), (plain[1], plain[3]));
        assert!(plain[2] > plain[0] + 60 && plain[2] < 255);
        // A column that stands on a block's own place takes it; the one between two is halfway.
        let smooth = reds(true);
        assert_eq!(
            (smooth[0], smooth[2], smooth[3]),
            (plain[0], plain[2], plain[2])
        );
        let halfway = (u16::from(plain[0]) + u16::from(plain[2])) / 2;
        assert!(u16::from(smooth[1]).abs_diff(halfway) <= 1, "{smooth:?}");
    }
}
