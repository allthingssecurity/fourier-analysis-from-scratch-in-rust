//! The same question about things that are not sound.
use crate::fast::ask_all;
use crate::mix::{add, times};
use crate::sound::{RATE, height, tone};
use crate::tuner::soften;

/// Light on a finger, 25 readings a second for 30 seconds. The heart is
/// weak in it. Breathing and the shaking of the hand are stronger.
/// These readings are made up.
pub fn finger(beats: f64) -> Vec<f64> {
    let mut dice: u32 = 7;
    let reading = |i: usize| {
        let minutes = i as f64 / 25.0 / 60.0;
        dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let shaking = dice as f64 / u32::MAX as f64 * 2.0 - 1.0;
        0.3 * height(beats * minutes) + height(15.0 * minutes) + shaking
    };
    (0..750).map(reading).collect()
}

/// Beats a minute: the loudest tone between 40 and 200 turns a minute.
pub fn pulse(list: &[f64]) -> f64 {
    let pairs = ask_all(&soften(list));
    let minutes = list.len() as f64 / 25.0 / 60.0;
    let heart = |k: &usize| (40.0..=200.0).contains(&(*k as f64 / minutes));
    let loudest = (0..pairs.len() / 2)
        .filter(heart)
        .max_by(|&a, &b| pairs[a].length().total_cmp(&pairs[b].length()));
    loudest.unwrap_or(0) as f64 / minutes
}

/// So many numbers carry one letter: a twentieth of a second.
const LETTER: usize = 800;

/// The eight tones, one for each bit: 1,000, 1,200 and so on up to 2,400.
fn turns(bit: usize) -> f64 {
    1000.0 + 200.0 * bit as f64
}

/// Send a word. For each letter, up to eight tones sound at once.
pub fn send(word: &str) -> Vec<f64> {
    let mut list = Vec::new();
    for letter in word.bytes() {
        let mut sum = vec![0.0; LETTER];
        for bit in (0..8).filter(|bit| letter >> bit & 1 == 1) {
            sum = add(&sum, &tone(turns(bit), LETTER as f64 / RATE));
        }
        list.extend(times(&sum, 0.1));
    }
    list
}

/// Hear which tones are in each piece, and put the letters together.
pub fn receive(list: &[f64]) -> String {
    let letter = |piece: &[f64]| {
        let pairs = ask_all(piece);
        let loud = |bit: &usize| {
            let k = (turns(*bit) * LETTER as f64 / RATE) as usize;
            pairs[k].length() * 2.0 / LETTER as f64 > 0.05
        };
        (0..8).filter(loud).map(|bit| 1u8 << bit).sum::<u8>() as char
    };
    let (pieces, _) = list.as_chunks::<LETTER>();
    pieces.iter().map(|piece| letter(piece)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heart_is_found() {
        for beats in [50.0, 72.0, 120.0, 180.0] {
            assert!((pulse(&finger(beats)) - beats).abs() <= 2.0);
        }
    }

    #[test]
    fn a_word_arrives() {
        assert_eq!(receive(&send("Namaste 123!")), "Namaste 123!");
    }
}
