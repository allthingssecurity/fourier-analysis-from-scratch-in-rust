//! tarang: sounds, and the tones that are in them.
mod ask;
mod clean;
mod everyday;
mod fast;
mod mel;
mod mix;
mod pair;
mod phone;
mod photo;
mod picture;
mod sound;
mod tuner;

use clean::size;
use fast::ask_all;
use mix::{add, string};
use pair::{back, loudest};
use sound::{RATE, height, read, save, tone, write};
use std::process::exit;
use std::time::{Duration, Instant};
use tuner::soften;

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
        ["mix"] => {
            let (slow, fast) = (small(1.0, 10.0), small(2.0, 5.0));
            println!("slow {}", row(&slow));
            println!("fast {}", row(&fast));
            println!("mix  {}", row(&add(&slow, &fast)));
        }
        ["string", turns] => {
            write("out/string.wav", &string(number(turns)?, 1.0))?;
            println!("a string is in out/string.wav");
        }
        ["ask", turns] => {
            let mix = add(&small(1.0, 10.0), &small(2.0, 5.0));
            let test = small(number(turns)?, 10.0);
            let products: Vec<f64> = mix.iter().zip(&test).map(|(x, y)| x * y).collect();
            println!("mix      {}", row(&mix));
            println!("test     {}", row(&test));
            println!("products {}", row(&products));
            println!("sum      {}", products.iter().sum::<f64>());
        }
        ["key", key, rest @ ..] => {
            let key = key.chars().next().and_then(phone::press);
            let list = key.ok_or("there is no such key")?;
            let late = rest.first().map_or(Ok(0.0), |x| number(x))? as usize;
            write("out/key.wav", &list[late.min(list.len())..])?;
            println!("the key is in out/key.wav");
        }
        ["which"] => {
            let key = phone::which(&read("out/key.wav")?);
            println!("that was {key}");
        }
        ["all"] => {
            let mix = add(&small(1.0, 10.0), &small(2.0, 5.0));
            let pairs = ask_all(&mix);
            for (turns, pair) in pairs.iter().enumerate() {
                let short = |x: f64| (x * 10.0).round() / 10.0 + 0.0;
                let (up, side) = (short(pair.up), short(pair.side));
                println!(
                    "{turns} turns: up {up:5.1}, side {side:5.1}, loud {:.1}",
                    pair.length() / 4.0
                );
            }
            println!("back: {}", row(&back(&pairs)));
        }
        ["tones", file] => {
            let list = read(file)?;
            let start = Instant::now();
            let pairs = ask_all(&list);
            let time = start.elapsed().as_secs_f64();
            println!("{} numbers, {:.4} s", list.len(), time);
            for (turns, loud) in loudest(&pairs, list.len() as f64 / RATE, 5) {
                println!("{turns:7.1} turns a second, loudness {loud:.3}");
            }
        }
        ["race"] => {
            for count in [1000, 4000, 16000] {
                let list = string(220.0, count as f64 / RATE);
                let start = Instant::now();
                let slow = pair::ask_all(&list);
                let middle = Instant::now();
                let fast = ask_all(&list);
                let end = Instant::now();
                let apart = slow.iter().zip(&fast).map(|(a, b)| a.minus(*b).length());
                let apart = apart.fold(0.0, f64::max);
                let ms = |time: Duration| time.as_secs_f64() * 1000.0;
                println!(
                    "{count:5} numbers: slow {:.2} ms, fast {:.2} ms",
                    ms(middle - start),
                    ms(end - middle)
                );
                assert!(apart < 1e-6, "the two ways don't agree");
            }
        }
        ["smear"] => {
            for turns in [10.0, 10.5] {
                let list: Vec<f64> =
                    (0..64).map(|i| height(turns * i as f64 / 64.0)).collect();
                for (name, list) in [("hard", list.clone()), ("soft", soften(&list))] {
                    let pairs = ask_all(&list);
                    let loud =
                        pairs[6..=15].iter().map(|p| format!("{:.3}", p.length() / 32.0));
                    println!("{turns:4} {name}: {}", loud.collect::<Vec<_>>().join(" "));
                }
            }
        }
        ["tuner", file] => {
            let turns = tuner::pitch(&read(file)?);
            let (name, goal) = tuner::note(turns);
            println!(
                "{turns:.2} turns a second. The nearest note is {name}, with {goal:.2}"
            );
        }
        ["clean", file, hum] => {
            let (clean, taken) = clean::without_hum(&read(file)?, number(hum)?);
            write("out/clean.wav", &clean)?;
            write("out/taken.wav", &taken)?;
            println!("the clean sound is in out/clean.wav, the rest in out/taken.wav");
        }
        ["only", file, low, high] => {
            write("out/only.wav", &clean::only(&read(file)?, number(low)?, number(high)?))?;
            println!("what is left is in out/only.wav");
        }
        ["compare", one, other] => {
            let (one, other) = (read(one)?, read(other)?);
            let apart: Vec<f64> = one.iter().zip(&other).map(|(x, y)| x - y).collect();
            println!(
                "sizes {:.4} and {:.4}, apart {:.4}",
                size(&one),
                size(&other),
                size(&apart)
            );
        }
        ["climb"] => {
            write("out/climb.wav", &picture::climb(200.0, 6000.0, 2.0))?;
            println!("a climbing tone is in out/climb.wav");
        }
        ["picture", file, rest @ ..] => {
            let piece = rest.first().map_or(Ok(400.0), |x| number(x))? as usize;
            let columns = picture::columns(&read(file)?, piece.max(2));
            let high = (600 / columns[0].len()).max(1);
            picture::draw("out/picture.bmp", &picture::brightness(&columns), 4, high)?;
            println!(
                "{} columns with {} numbers each, in out/picture.bmp",
                columns.len(),
                columns[0].len()
            );
        }
        ["bands"] => {
            for [begin, middle, end] in mel::bands(8, 8000.0) {
                println!("{begin:6.0} {middle:6.0} {end:6.0}");
            }
        }
        ["mel", file] => {
            let columns = mel::for_a_model(&mel::spectrogram(&read(file)?, 80));
            let line = |c: &Vec<f64>| {
                c.iter().map(|x| format!("{x:.6}")).collect::<Vec<_>>().join(" ")
            };
            let lines: Vec<String> = columns.iter().map(line).collect();
            save(
                "out/mel.txt",
                lines
                    .join(
                        "
",
                    )
                    .as_bytes(),
            )?;
            let all = || columns.iter().flatten().copied();
            let (low, high) =
                (all().fold(f64::MAX, f64::min), all().fold(f64::MIN, f64::max));
            let bright =
                |c: &Vec<f64>| c.iter().map(|x| (x - low) / (high - low)).collect();
            picture::draw(
                "out/mel.bmp",
                &columns.iter().map(bright).collect::<Vec<_>>(),
                4,
                5,
            )?;
            println!(
                "{} columns with 80 numbers each, from {low:.2} to {high:.2}",
                columns.len()
            );
        }
        ["row"] => {
            let dots = [50.0, 52.0, 56.0, 70.0, 110.0, 150.0, 164.0, 168.0];
            let answers = photo::ask_row(dots);
            println!("dots    {}", row(&dots));
            println!("answers {}", row(&answers));
            for count in [2, 4] {
                let few = std::array::from_fn(|k| if k < count { answers[k] } else { 0.0 });
                println!("back from {count}: {}", row(&photo::back_row(few)));
            }
        }
        ["shrink", file, count] => {
            let photo = photo::read(file)?;
            let less = photo::shrink(&photo, number(count)? as usize);
            let apart =
                photo.dots.iter().zip(&less.dots).map(|(a, b)| (a - b).abs()).sum::<f64>();
            let (width, height) = (less.width, less.height);
            picture::write("out/photo.bmp", width, height, |x, y| {
                less.dots[y * width + x] / 255.0
            })?;
            println!(
                "a dot is off by {:.1} of 255 on average",
                apart / photo.dots.len() as f64
            );
        }
        ["pulse", beats] => {
            let list = everyday::finger(number(beats)?);
            println!("{:.0} beats a minute", everyday::pulse(&list));
        }
        ["send", word] => {
            let list = everyday::send(word);
            write("out/word.wav", &list)?;
            println!(
                "{} letters in {:.2} s, in out/word.wav",
                word.len(),
                list.len() as f64 / RATE
            );
        }
        ["receive"] => println!("{}", everyday::receive(&read("out/word.wav")?)),
        _ => println!("{HELP}"),
    }
    Ok(())
}

const HELP: &str = "\
tarang, tones and what is made of them. Try:
  small 1        eight numbers for one turn of the wheel
  tone 440       write a tone into out/tone.wav
  mix            add two small tones
  string 220     write a plucked string into out/string.wav
  ask 1          multiply the small mix by a test tone and add up
  key 5          write the sound of a phone key into out/key.wav
  which          find out which key is in out/key.wav
  all            ask the small mix for all tones, and go back
  tones FILE     the loudest tones in a sound file
  race           the slow way against the fast way
  smear          a tone that fits, and one that doesn't
  tuner FILE     the nearest note
  clean FILE 50  take out a hum
  only FILE 300 3400  keep the tones between two borders
  compare A B    how far apart two sound files are
  climb          write a climbing tone into out/climb.wav
  picture FILE   draw a sound file into out/picture.bmp
  bands          eight bands for the ear
  mel FILE       draw the mel picture into out/mel.bmp
  row            ask eight dots for eight patterns
  shrink FILE 10 keep 10 of 64 numbers of a photo
  pulse 72       find a heartbeat in shaky readings
  send WORD      eight tones at once, into out/word.wav
  receive        read the word again";

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(|word| word.as_str()).collect();
    if let Err(message) = run(&words) {
        println!("{message}");
        exit(1);
    }
}
