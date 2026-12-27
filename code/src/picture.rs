//! A picture of a sound, and picture files.
use crate::fast::ask_all;
use crate::sound::{RATE, save};
use crate::tuner::soften;

/// A new piece begins after so many numbers: 100 pieces in a second.
pub const STEP: usize = 160;

/// Cut the list into overlapping pieces and ask each one for all tones.
/// Hands back one column for each piece, with the lowest tone first.
pub fn columns(list: &[f64], piece: usize) -> Vec<Vec<f64>> {
    let half = vec![0.0; piece / 2];
    let list = [&half, list, &half].concat();
    let pieces = list.windows(piece).step_by(STEP);
    let one = |piece: &[f64]| {
        let pairs = ask_all(&soften(piece));
        pairs[..=piece.len() / 2].iter().map(|p| p.length()).collect()
    };
    pieces.map(one).collect()
}

/// From 0 to 1: how bright each spot is. Each time the sound is ten times
/// weaker, the spot loses the same amount. After 1/10,000 it is black.
pub fn brightness(columns: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let largest = columns.iter().flatten().fold(1e-9, |top: f64, x| top.max(*x));
    let spot = |x: &f64| (1.0 + (x / largest).max(1e-9).log10() / 4.0).max(0.0);
    columns.iter().map(|c| c.iter().map(spot).collect()).collect()
}

/// Write columns as a picture, the first number of each at the bottom.
/// Each spot becomes `wide` by `high` dots.
pub fn draw(
    path: &str,
    columns: &[Vec<f64>],
    wide: usize,
    high: usize,
) -> Result<(), String> {
    let width = columns.len() * wide;
    let height = columns.first().map_or(0, |c| c.len()) * high;
    write(path, width, height, |x, y| columns[x / wide][y / high])
}

/// A picture file. `dot` gives the brightness from 0 to 1, counted from the
/// left and from the bottom.
pub fn write(
    path: &str,
    width: usize,
    height: usize,
    dot: impl Fn(usize, usize) -> f64,
) -> Result<(), String> {
    let row = (3 * width).next_multiple_of(4);
    let mut file = Vec::new();
    file.extend(b"BM");
    for number in [54 + row * height, 0, 54, 40, width, height] {
        file.extend((number as u32).to_le_bytes());
    }
    file.extend(1u16.to_le_bytes());
    file.extend(24u16.to_le_bytes());
    file.extend([0; 24]);
    for y in 0..height {
        for x in 0..width {
            file.extend([(dot(x, y).clamp(0.0, 1.0) * 255.0).round() as u8; 3]);
        }
        file.resize(54 + row * (y + 1), 0);
    }
    save(path, &file)
}

/// A tone that climbs evenly from `from` to `to` turns a second.
pub fn climb(from: f64, to: f64, seconds: f64) -> Vec<f64> {
    let mut turned = 0.0;
    let count = (seconds * RATE) as usize;
    let number = |i: usize| {
        let now = from + (to - from) * i as f64 / count as f64;
        turned += now / RATE;
        0.5 * crate::sound::height(turned)
    };
    (0..count).map(number).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bright_row_is_the_tone() {
        let columns = columns(&crate::sound::tone(1000.0, 0.5), 400);
        let middle = &columns[25];
        let brightest = (0..middle.len()).max_by(|&a, &b| middle[a].total_cmp(&middle[b]));
        assert_eq!(brightest, Some(25));
        assert_eq!(columns.len(), 51);
    }
}
