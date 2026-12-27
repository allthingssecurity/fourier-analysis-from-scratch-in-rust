//! The same picture, closer to the way we hear.
use crate::picture::columns;
use crate::sound::RATE;

/// So many numbers go into one piece: 25 thousandths of a second.
pub const PIECE: usize = 400;

/// From steps for the ear to turns a second. 15 even steps lead to 1,000.
/// From there on, 27 steps make it 6.4 times as much.
pub fn turns(mel: f64) -> f64 {
    if mel < 15.0 {
        mel * 1000.0 / 15.0
    } else {
        1000.0 * 6.4_f64.powf((mel - 15.0) / 27.0)
    }
}

/// The way back.
pub fn mel(turns: f64) -> f64 {
    if turns < 1000.0 {
        turns * 15.0 / 1000.0
    } else {
        15.0 + 27.0 * (turns / 1000.0).ln() / 6.4_f64.ln()
    }
}

/// `count` bands from 0 up to `top`, evenly spaced for the ear. Each band
/// has a beginning, a middle and an end, in turns a second.
pub fn bands(count: usize, top: f64) -> Vec<[f64; 3]> {
    let step = mel(top) / (count + 1) as f64;
    let corner = |i: usize| turns(step * i as f64);
    (0..count).map(|i| [corner(i), corner(i + 1), corner(i + 2)]).collect()
}

/// How much a tone counts in a band: most in the middle, nothing at both
/// ends. Wide bands count less, so that they don't win by their width.
pub fn weight(band: [f64; 3], turns: f64) -> f64 {
    let [begin, middle, end] = band;
    let climb = (turns - begin) / (middle - begin);
    let fall = (end - turns) / (end - middle);
    climb.min(fall).max(0.0) * 2.0 / (end - begin)
}

/// The mel spectrogram: one column for each piece, one number for each band.
pub fn spectrogram(list: &[f64], count: usize) -> Vec<Vec<f64>> {
    let bands = bands(count, RATE / 2.0);
    let one = |column: &Vec<f64>| {
        let band = |b: &[f64; 3]| {
            let rows = column.iter().enumerate();
            rows.map(|(k, x)| x * x * weight(*b, k as f64 * RATE / PIECE as f64)).sum()
        };
        bands.iter().map(band).collect()
    };
    columns(list, PIECE).iter().map(one).collect()
}

/// The numbers as a speech model wants them: count in tenfolds, cut off
/// what is 8 tenfolds below the largest, and bring all near 0.
pub fn for_a_model(columns: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let tenfolds = |x: &f64| x.max(1e-10).log10();
    let largest = columns.iter().flatten().map(tenfolds).fold(f64::MIN, f64::max);
    let number = |x: &f64| (tenfolds(x).max(largest - 8.0) + 4.0) / 4.0;
    columns.iter().map(|c| c.iter().map(number).collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back_again() {
        for hz in [0.0, 300.0, 1000.0, 5000.0] {
            assert!((turns(mel(hz)) - hz).abs() < 1e-9);
        }
        assert!((turns(42.0) - 6400.0).abs() < 1e-9);
    }

    #[test]
    fn bands_overlap_by_half() {
        let bands = bands(80, 8000.0);
        assert!(bands.windows(2).all(|two| two[0][1] == two[1][0]));
        assert!((bands[79][2] - 8000.0).abs() < 1e-6);
    }
}
