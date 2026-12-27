//! The question of the book: how much of this tone is in the list?
use crate::pair::ask;
use crate::sound::RATE;

/// The loudness of a tone with so many turns a second.
pub fn how_loud(list: &[f64], per_second: f64) -> f64 {
    let n = list.len() as f64;
    2.0 * ask(list, per_second * n / RATE).length() / n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_is_found_and_others_are_not() {
        let list = crate::sound::tone(500.0, 0.2);
        assert!((how_loud(&list, 500.0) - 1.0).abs() < 1e-9);
        assert!(how_loud(&list, 600.0).abs() < 1e-9);
    }
}
