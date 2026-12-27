//! Makes pixel art larger with smooth edges, by the rules of xBRZ (Zenju's variant of Hyllian's xBR).
//!
//! Where two diagonals cross between four pixels, the one with less contrast along it is an edge. Each pixel at the end of an
//! edge then gives up a corner to its neighbours: how much of it depends on whether the edge is steep, shallow or diagonal.
//! The original has tables with the shares of the small pixels for every size; here they are measured from the shapes.

use std::num::NonZero;

/// Red, green, blue and opacity.
pub type Pixel = [u8; 4];

/// How much more the pixels at a crossing count than those around it.
const CENTRE: f32 = 4.0;
/// An edge with this much less contrast than the other diagonal certainly is one.
const DOMINANT: f32 = 3.6;
/// An edge is steep or shallow if it is this much clearer in that direction.
const STEEP: f32 = 2.2;
/// Colours that differ less are the same.
const SAME: f32 = 30.0;

/// How many pixels are worth a thread of their own.
const PER_THREAD: usize = 4096;

/// How a picture goes on at its borders.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Border {
    /// With its outermost pixels.
    Ends,
    /// With its other side, as pictures on walls do.
    Repeats,
}

/// Whether a pixel gives up a corner.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Blend {
    #[default]
    None,
    Normal,
    Dominant,
}

/// What a pixel gives up at its lower right corner.
#[derive(Clone, Copy, Debug)]
enum Shape {
    Corner,
    Diagonal,
    Shallow,
    Steep,
    Both,
}
const SHAPES: usize = 5;

impl Shape {
    /// Whether it covers a spot in a pixel, whose sides are 1 long.
    fn covers(self, x: f32, y: f32) -> bool {
        let is_below = |x: f32, y: f32| x / 2.0 + y > 1.0;
        match self {
            // what is outside of a circle
            Self::Corner => x > 0.5 && y > 0.5 && (x - 0.5).hypot(y - 0.5) > 0.5,
            Self::Diagonal => x + y > 1.5,
            Self::Shallow => is_below(x, y),
            Self::Steep => is_below(y, x),
            Self::Both => is_below(x, y) || is_below(y, x),
        }
    }
}

/// A quarter turn clockwise, as often as `turns` says, around the middle of a square; the corners are `most` apart.
fn turned((mut x, mut y): (isize, isize), turns: usize, most: isize) -> (isize, isize) {
    for _ in 0..turns {
        (x, y) = (most - y, x);
    }
    (x, y)
}

/// Makes pictures larger by a whole number.
pub struct Enlarger {
    factor: usize,
    /// For each shape and each turn of it: which small pixels it covers, and how much of them.
    shares: Vec<Vec<(usize, f32)>>,
}

/// The source with a frame of two pixels around it.
struct Source {
    pixels: Vec<Pixel>,
    /// Brightness, blueness, redness, and opacity from 0 to 1.
    colors: Vec<[f32; 4]>,
    stride: usize,
}

const FRAME: usize = 2;

impl Source {
    fn new(pixels: &[Pixel], width: usize, height: usize, border: Border) -> Self {
        let place = |at: usize, length: usize| match border {
            Border::Ends => at.saturating_sub(FRAME).min(length - 1),
            Border::Repeats => (at + FRAME * (length - 1)) % length,
        };
        let stride = width + 2 * FRAME;
        let mut framed = Vec::with_capacity(stride * (height + 2 * FRAME));
        for y in 0..height + 2 * FRAME {
            let row = &pixels[place(y, height) * width..][..width];
            framed.extend((0..stride).map(|x| row[place(x, width)]));
        }
        Self {
            colors: framed.iter().map(|&pixel| color(pixel)).collect(),
            pixels: framed,
            stride,
        }
    }

    fn distance(&self, a: usize, b: usize) -> f32 {
        if self.pixels[a] == self.pixels[b] {
            return 0.0;
        }
        let ([y, u, v, alpha], [y2, u2, v2, alpha2]) = (self.colors[a], self.colors[b]);
        let (dy, du, dv) = (y - y2, u - u2, v - v2);
        let distance = (dy * dy + du * du + dv * dv).sqrt();
        alpha.min(alpha2) * distance + 255.0 * (alpha - alpha2).abs()
    }

    fn is_same(&self, a: usize, b: usize) -> bool {
        self.distance(a, b) < SAME
    }

    /// Which of the four pixels around a crossing give up their corner there: upper left, upper right, lower left, lower
    /// right. `at` is the upper left one.
    fn crossing(&self, at: usize) -> [Blend; 4] {
        let p = |x: isize, y: isize| {
            at.wrapping_add_signed(x)
                .wrapping_add_signed(y * self.stride as isize)
        };
        let (f, g, j, k) = (at, p(1, 0), p(0, 1), p(1, 1));
        let is = |a: usize, b: usize| self.pixels[a] == self.pixels[b];
        if is(f, g) && is(j, k) || is(f, j) && is(g, k) {
            return [Blend::None; 4];
        }
        let d = |a, b| self.distance(a, b);
        let rising =
            d(p(-1, 1), f) + d(f, p(1, -1)) + d(p(0, 2), k) + d(k, p(2, 0)) + CENTRE * d(j, g);
        let falling =
            d(p(-1, 0), j) + d(j, p(1, 2)) + d(p(0, -1), g) + d(g, p(2, 1)) + CENTRE * d(f, k);
        let strength = |edge: f32, other: f32| {
            if DOMINANT * edge < other {
                Blend::Dominant
            } else {
                Blend::Normal
            }
        };
        let mut blends = [Blend::None; 4];
        if rising < falling {
            let blend = strength(rising, falling);
            if !is(f, g) && !is(f, j) {
                blends[0] = blend;
            }
            if !is(k, j) && !is(k, g) {
                blends[3] = blend;
            }
        } else if falling < rising {
            let blend = strength(falling, rising);
            if !is(g, f) && !is(g, k) {
                blends[1] = blend;
            }
            if !is(j, f) && !is(j, k) {
                blends[2] = blend;
            }
        }
        blends
    }
}

/// Brightness, blueness and redness as in BT.2020.
fn color([r, g, b, alpha]: Pixel) -> [f32; 4] {
    const RED: f32 = 0.2627;
    const BLUE: f32 = 0.0593;
    let [r, g, b] = [r, g, b].map(|part| part as f32);
    let y = RED * r + (1.0 - RED - BLUE) * g + BLUE * b;
    let (u, v) = (0.5 * (b - y) / (1.0 - BLUE), 0.5 * (r - y) / (1.0 - RED));
    [y, u, v, alpha as f32 / 255.0]
}

/// `share` of `over` on top of the rest of `under`.
fn mix(under: Pixel, over: Pixel, share: f32) -> Pixel {
    let (a, b) = (over[3] as f32 * share, under[3] as f32 * (1.0 - share));
    let whole = a + b;
    if whole <= 0.0 {
        return under;
    }
    let part = |i: usize| (over[i] as f32 * a + under[i] as f32 * b) / whole;
    [part(0), part(1), part(2), whole].map(|value| (value + 0.5) as u8)
}

impl Enlarger {
    pub fn new(factor: usize) -> Self {
        /// In how many places of a small pixel, in each direction, is looked whether a shape covers it.
        const SAMPLES: usize = 16;
        let side = factor * SAMPLES;
        let mut shares = Vec::with_capacity(4 * SHAPES);
        for shape in [
            Shape::Corner,
            Shape::Diagonal,
            Shape::Shallow,
            Shape::Steep,
            Shape::Both,
        ] {
            let mut covered = vec![0_u32; factor * factor];
            for (x, y) in (0..side * side).map(|i| (i % side, i / side)) {
                let at = |i: usize| (i as f32 + 0.5) / side as f32;
                let is_covered = shape.covers(at(x), at(y));
                covered[y / SAMPLES * factor + x / SAMPLES] += is_covered as u32;
            }
            for turns in 0..4 {
                let small = covered.iter().enumerate().filter(|(_, count)| **count > 0);
                let share = |(i, &count): (usize, &u32)| {
                    let at = ((i % factor) as isize, (i / factor) as isize);
                    let (x, y) = turned(at, turns, factor as isize - 1);
                    let share = count as f32 / (SAMPLES * SAMPLES) as f32;
                    (y as usize * factor + x as usize, share)
                };
                shares.push(small.map(share).collect());
            }
        }
        Self { factor, shares }
    }

    pub fn factor(&self) -> usize {
        self.factor
    }

    /// The larger picture. `pixels` are rows of `width` pixels.
    pub fn enlarge(&self, pixels: &[Pixel], width: usize, border: Border) -> Vec<Pixel> {
        if pixels.is_empty() || width == 0 {
            return Vec::new();
        }
        let height = pixels.len() / width;
        assert_eq!(pixels.len(), width * height);
        let source = Source::new(pixels, width, height, border);
        let mut out = vec![[0; 4]; pixels.len() * self.factor * self.factor];
        // small pictures are not worth a thread
        let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
        let threads = threads.min(pixels.len() / PER_THREAD).max(1);
        let rows = height.div_ceil(threads);
        let mut parts = out.chunks_mut(rows * width * self.factor * self.factor);
        let first = parts.next();
        std::thread::scope(|scope| {
            for (number, part) in parts.enumerate() {
                let source = &source;
                scope.spawn(move || self.enlarge_rows(source, width, (number + 1) * rows, part));
            }
            if let Some(part) = first {
                self.enlarge_rows(&source, width, 0, part);
            }
        });
        out
    }

    /// Fills `out` with the rows of the source from `first` on.
    fn enlarge_rows(&self, source: &Source, width: usize, first: usize, out: &mut [Pixel]) {
        let n = self.factor;
        let rows = out.len() / (width * n * n);
        // the crossings around each pixel, beginning with the one at the upper left
        let across = width + 1;
        let crossings: Vec<_> = (0..across * (rows + 1))
            .map(|i| {
                let (x, y) = (i % across + FRAME - 1, first + i / across + FRAME - 1);
                source.crossing(y * source.stride + x)
            })
            .collect();
        let mut block = vec![[0; 4]; n * n];
        for (x, y) in (0..rows * width).map(|i| (i % width, i / width)) {
            let middle = (first + y + FRAME) * source.stride + x + FRAME;
            block.fill(source.pixels[middle]);
            let at = y * across + x;
            // clockwise from the lower right
            let corners = [
                crossings[at + across + 1][0],
                crossings[at + across][1],
                crossings[at][3],
                crossings[at + 1][2],
            ];
            if corners != [Blend::None; 4] {
                for turns in 0..4 {
                    self.blend(&mut block, source, middle, corners, turns);
                }
            }
            for (row, small) in block.chunks_exact(n).enumerate() {
                let start = (y * n + row) * width * n + x * n;
                out[start..start + n].copy_from_slice(small);
            }
        }
    }

    /// Blends one corner of a pixel: the lower right one after `turns` quarter turns.
    fn blend(
        &self,
        block: &mut [Pixel],
        source: &Source,
        middle: usize,
        corners: [Blend; 4],
        turns: usize,
    ) {
        let corner = |more: usize| corners[(turns + more) % 4];
        if corner(0) == Blend::None {
            return;
        }
        let at = |x: isize, y: isize| {
            let (x, y) = turned((x + 1, y + 1), turns, 2);
            middle.wrapping_add_signed((y - 1) * source.stride as isize + x - 1)
        };
        let (b, c) = (at(0, -1), at(1, -1));
        let (d, e, f) = (at(-1, 0), middle, at(1, 0));
        let (g, h, i) = (at(-1, 1), at(0, 1), at(1, 1));
        let same = |a, b| source.is_same(a, b);
        let is_line = if corner(0) == Blend::Dominant {
            true
        } else if corner(3) != Blend::None && !same(e, g) || corner(1) != Blend::None && !same(e, c)
        {
            // lines do not blend at both ends of a side, else single pixels would be lost
            false
        } else {
            // nor do they in an L
            same(e, i) || !(same(g, h) && same(h, i) && same(i, f) && same(f, c))
        };
        let shape = if is_line {
            let is = |a: usize, b: usize| source.pixels[a] == source.pixels[b];
            let (fg, hc) = (source.distance(f, g), source.distance(h, c));
            let is_shallow = STEEP * fg <= hc && !is(e, g) && !is(d, g);
            let is_steep = STEEP * hc <= fg && !is(e, c) && !is(b, c);
            match (is_shallow, is_steep) {
                (true, true) => Shape::Both,
                (true, false) => Shape::Shallow,
                (false, true) => Shape::Steep,
                (false, false) => Shape::Diagonal,
            }
        } else {
            Shape::Corner
        };
        let nearer = if source.distance(e, f) <= source.distance(e, h) {
            f
        } else {
            h
        };
        let over = source.pixels[nearer];
        for &(small, share) in &self.shares[shape as usize * 4 + turns] {
            block[small] = mix(block[small], over, share);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: Pixel = [255, 255, 255, 255];
    const O: Pixel = [0, 0, 0, 255];

    #[test]
    fn plain_and_straight_things_stay_as_they_are() {
        let enlarger = Enlarger::new(3);
        let half = [O, O, X, X].repeat(4);
        let large = enlarger.enlarge(&half, 4, Border::Ends);
        for (i, &pixel) in large.iter().enumerate() {
            assert_eq!(pixel, half[i % 12 / 3]);
        }
    }

    #[test]
    fn a_diagonal_becomes_smooth() {
        let stairs: Vec<_> = (0..64).map(|i| if i % 8 > i / 8 { X } else { O }).collect();
        let large = Enlarger::new(4).enlarge(&stairs, 8, Border::Ends);
        // along a line parallel to the diagonal everything looks the same
        let along: Vec<_> = (8..22).map(|i| large[i * 32 + i + 3]).collect();
        assert!(
            along.iter().all(|p| p[0].abs_diff(along[0][0]) < 70),
            "{along:?}"
        );
    }

    #[test]
    fn all_directions_are_alike() {
        let picture: Vec<_> = (0..49_u32)
            .map(|i| if i * i % 11 < 5 { X } else { O })
            .collect();
        let turn = |p: &[Pixel], n: usize| -> Vec<_> {
            (0..n * n).map(|i| p[(n - 1 - i % n) * n + i / n]).collect()
        };
        let enlarger = Enlarger::new(4);
        let large = enlarger.enlarge(&picture, 7, Border::Repeats);
        let turned = enlarger.enlarge(&turn(&picture, 7), 7, Border::Repeats);
        let far = |(a, b): (&Pixel, &Pixel)| a[0].abs_diff(b[0]);
        let turned_later = turn(&large, 28);
        // corners that overlap are blended in another order
        assert!(turned.iter().zip(&turned_later).map(far).max() < Some(40));
    }

    #[test]
    fn threads_do_not_change_the_picture() {
        let row = |y: usize| (0..100).map(move |x| if x * x * y % 7 < 3 { X } else { O });
        let picture: Vec<_> = (0..200).flat_map(row).collect();
        let enlarger = Enlarger::new(2);
        let source = Source::new(&picture, 100, 200, Border::Ends);
        let mut alone = vec![O; picture.len() * 4];
        enlarger.enlarge_rows(&source, 100, 0, &mut alone);
        assert!(alone == enlarger.enlarge(&picture, 100, Border::Ends));
    }
}
