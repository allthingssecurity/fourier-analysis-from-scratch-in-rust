//! Taking tones out of a recording.
use crate::fast::{ask_all, back};
use crate::pair::Pair;
use crate::sound::RATE;

/// Take out a hum: its tone and the tones that turn two to six times as
/// fast, and with each of them everything up to 2 turns a second beside it.
/// Hands back the clean sound and what was taken out.
pub fn without_hum(list: &[f64], hum: f64) -> (Vec<f64>, Vec<f64>) {
    let mut keep = ask_all(list);
    let nothing = Pair { up: 0.0, side: 0.0 };
    let mut taken = vec![nothing; keep.len()];
    let n = keep.len();
    for k in 1..n {
        let turns = k.min(n - k) as f64 * RATE / n as f64;
        let near = |part: i32| (turns - part as f64 * hum).abs() <= 2.0;
        if (1..=6).any(near) {
            taken[k] = keep[k];
            keep[k] = nothing;
        }
    }
    (back(&keep), back(&taken))
}

/// Keep only the tones from `low` to `high` turns a second.
pub fn only(list: &[f64], low: f64, high: f64) -> Vec<f64> {
    let mut pairs = ask_all(list);
    let n = pairs.len();
    for (k, pair) in pairs.iter_mut().enumerate() {
        let turns = k.min(n - k) as f64 * RATE / n as f64;
        if turns < low || turns > high {
            *pair = Pair { up: 0.0, side: 0.0 };
        }
    }
    back(&pairs)
}

/// The usual size of the numbers in a list. Squares make all of them
/// positive, and the root at the end undoes the squares.
pub fn size(list: &[f64]) -> f64 {
    (list.iter().map(|x| x * x).sum::<f64>() / list.len() as f64).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mix::{add, times};
    use crate::sound::tone;

    #[test]
    fn a_tone_outside_the_borders_goes() {
        let (low, high) = (tone(200.0, 1.0), tone(1000.0, 1.0));
        let kept = only(&add(&low, &high), 300.0, 3400.0);
        assert!(kept.iter().zip(&high).all(|(x, y)| (x - y).abs() < 1e-9));
    }

    #[test]
    fn the_hum_goes_and_the_tone_stays() {
        let wanted = times(&tone(440.0, 1.0), 0.5);
        let hum = times(&tone(50.0, 1.0), 0.2);
        let (clean, taken) = without_hum(&add(&wanted, &hum), 50.0);
        assert!(clean.iter().zip(&wanted).all(|(x, y)| (x - y).abs() < 1e-9));
        assert!(taken.iter().zip(&hum).all(|(x, y)| (x - y).abs() < 1e-9));
    }
}
