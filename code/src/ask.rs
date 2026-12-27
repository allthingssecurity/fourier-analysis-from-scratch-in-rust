//! The question of the book: how much of this tone is in the list?
use crate::sound::{RATE, height};

/// Multiply the list by a test tone, number by number, and add up.
/// The test tone makes `turns` turns over the whole list.
pub fn sum(list: &[f64], turns: f64) -> f64 {
    let n = list.len() as f64;
    let products = list.iter().enumerate();
    products.map(|(i, x)| x * height(turns * i as f64 / n)).sum()
}

/// The loudness of a tone with so many turns a second.
pub fn how_loud(list: &[f64], per_second: f64) -> f64 {
    let n = list.len() as f64;
    2.0 * sum(list, per_second * n / RATE) / n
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
