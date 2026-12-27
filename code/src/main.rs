//! tarang: sounds, and the tones that are in them.
mod sound;

use sound::{height, tone, write};
use std::process::exit;

/// One small tone in eight numbers, rounded to whole numbers.
fn small(turns: f64, loud: f64) -> Vec<f64> {
    (0..8).map(|i| (loud * height(turns * i as f64 / 8.0)).round() + 0.0).collect()
}

/// The numbers of a list in one line.
fn row(list: &[f64]) -> String {
    list.iter().map(|x| format!("{:5}", x.round() + 0.0)).collect()
}

fn number(word: &str) -> Result<f64, String> {
    word.parse().map_err(|_| format!("{word} is not a number"))
}

fn run(words: &[&str]) -> Result<(), String> {
    match words {
        ["small", turns] => {
            println!("{}", row(&small(number(turns)?, 10.0)));
        }
        ["tone", turns] => {
            let list = tone(number(turns)?, 2.0);
            write("out/tone.wav", &list)?;
            println!("{} numbers in out/tone.wav", list.len());
        }
        _ => println!("{HELP}"),
    }
    Ok(())
}

const HELP: &str = "\
tarang, tones and what is made of them. Try:
  small 1        eight numbers for one turn of the wheel
  tone 440       write a tone into out/tone.wav";

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(|word| word.as_str()).collect();
    if let Err(message) = run(&words) {
        println!("{message}");
        exit(1);
    }
}
