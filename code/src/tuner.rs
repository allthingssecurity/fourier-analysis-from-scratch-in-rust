//! A soft start and end, and a tuner.
use crate::fast::ask_all;
use crate::pair::{ask, loudest};
use crate::sound::{RATE, height};

/// Let the piece begin and end softly. In the middle nothing changes.
pub fn soften(list: &[f64]) -> Vec<f64> {
    let n = list.len() as f64;
    let soft = |i: usize| 0.5 - 0.5 * height(i as f64 / n);
    list.iter().enumerate().map(|(i, x)| x * soft(i)).collect()
}

/// The loudest tone, closer than the whole turns can tell.
pub fn pitch(list: &[f64]) -> f64 {
    let list = soften(list);
    let seconds = list.len() as f64 / RATE;
    let Some(&(near, _)) = loudest(&ask_all(&list), seconds, 1).first() else {
        return 0.0;
    };
    let mut best = (0.0, 0.0);
    for step in -100..=100 {
        let turns = near * seconds + step as f64 / 100.0;
        let length = ask(&list, turns).length();
        if length > best.1 {
            best = (turns / seconds, length);
        }
    }
    best.0
}

const NAMES: [&str; 12] = ["A", "A#", "B", "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#"];

/// The nearest note: its name, and how many turns a second it should have.
pub fn note(turns: f64) -> (&'static str, f64) {
    let steps = (12.0 * (turns / 440.0).log2()).round();
    let name = NAMES[steps.rem_euclid(12.0) as usize];
    (name, 440.0 * 2f64.powf(steps / 12.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mix::string;

    #[test]
    fn a_string_that_is_a_little_low() {
        let turns = pitch(&string(217.3, 1.0));
        assert!((turns - 217.3).abs() < 0.1, "{turns}");
        assert_eq!(note(turns), ("A", 220.0));
        assert_eq!(note(262.0).0, "C");
    }
}
