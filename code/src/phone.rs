//! Which key was pressed? Each key of a phone is two tones at once.
use crate::ask::how_loud;
use crate::mix::{add, fit};
use crate::sound::tone;

const ROWS: [f64; 4] = [697.0, 770.0, 852.0, 941.0];
const COLUMNS: [f64; 3] = [1209.0, 1336.0, 1477.0];
const KEYS: [&str; 4] = ["123", "456", "789", "*0#"];

/// The sound of a key: the tone of its row and the tone of its column.
pub fn press(key: char) -> Option<Vec<f64>> {
    let row = KEYS.iter().position(|keys| keys.contains(key))?;
    let column = KEYS[row].find(key)?;
    Some(fit(&add(&tone(ROWS[row], 0.2), &tone(COLUMNS[column], 0.2))))
}

/// Ask for each of the seven tones, and take the loudest of each group.
pub fn which(list: &[f64]) -> char {
    let row = loudest(list, &ROWS);
    let column = loudest(list, &COLUMNS);
    KEYS[row].as_bytes()[column] as char
}

fn loudest(list: &[f64], tones: &[f64]) -> usize {
    let mut best = 0;
    for (i, &turns) in tones.iter().enumerate() {
        println!("{turns:>5}: {:.2}", how_loud(list, turns).abs());
        if how_loud(list, turns).abs() > how_loud(list, tones[best]).abs() {
            best = i;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_found() {
        for key in KEYS.concat().chars() {
            assert_eq!(which(&press(key).unwrap()), key);
        }
        assert!(press('x').is_none());
    }

    #[test]
    fn it_does_not_matter_when_the_key_begins() {
        for late in 0..40 {
            assert_eq!(which(&press('5').unwrap()[late..]), '5');
        }
    }
}
