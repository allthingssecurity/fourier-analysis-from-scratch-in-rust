//! Putting tones together.
use crate::sound::{RATE, tone};

/// Make a list louder or softer.
pub fn times(list: &[f64], by: f64) -> Vec<f64> {
    list.iter().map(|number| number * by).collect()
}

/// Two sounds at once: add the numbers that stand at the same place.
pub fn add(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

/// As loud as the loudspeaker can do without going too far.
pub fn fit(list: &[f64]) -> Vec<f64> {
    let largest = list.iter().fold(0.0, |top: f64, x| top.max(x.abs()));
    if largest == 0.0 { list.to_vec() } else { times(list, 0.9 / largest) }
}

/// Something like a plucked string: the tone itself, then tones that turn
/// twice, three times, four times as fast, each softer and sooner gone.
pub fn string(turns: f64, seconds: f64) -> Vec<f64> {
    let mut sum = tone(0.0, seconds).iter().map(|_| 0.0).collect::<Vec<f64>>();
    for part in 1..=8 {
        let part = part as f64;
        let pure = tone(part * turns, seconds);
        let fading = pure.iter().enumerate().map(|(i, x)| {
            let time = i as f64 / RATE;
            x / part * 0.5_f64.powf(time * part * 2.0)
        });
        sum = add(&sum, &fading.collect::<Vec<f64>>());
    }
    fit(&sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_tones_add_up() {
        assert_eq!(add(&[10.0, 7.0, 0.0], &[5.0, 0.0, -5.0]), [15.0, 7.0, -5.0]);
    }

    #[test]
    fn a_string_is_not_too_loud() {
        assert!(string(220.0, 0.5).iter().all(|x| x.abs() < 0.901));
    }
}
