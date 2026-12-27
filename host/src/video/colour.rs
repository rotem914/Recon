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
}
