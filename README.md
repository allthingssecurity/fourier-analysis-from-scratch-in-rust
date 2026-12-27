# Fourier Analysis from Scratch in Rust: the code

This is the code for the book **Fourier Analysis from Scratch in Rust: From pure tones to mel spectrograms**, by Shashank Mohan Jain.

A recording is a list of numbers. This program finds the tones in it, takes some of them out, draws a picture of a sound, and makes the mel spectrogram that speech programs start from. It is called **tarang**, the Hindi word for a wave, and it uses nothing but Rust's standard library.

## Try it

You need git and Rust from [rustup](https://rustup.rs). The program was tested on macOS on an Apple M-series Mac. It was not tested on Linux.

```
git clone https://github.com/allthingssecurity/fourier-analysis-from-scratch-in-rust.git
cd fourier-analysis-from-scratch-in-rust/code
cargo run -q -- tones sounds/tape.wav
cargo run -q -- clean sounds/tape.wav 50
cargo run -q -- picture sounds/voice.wav
cargo run -q -- mel sounds/voice.wav
cargo run -q -- shrink photos/raccoon.bmp 10
```

The sounds and pictures that it makes are in the folder `out`.

## One tag for each chapter

`git checkout ch05` gives the code as it stands at the end of chapter 5.

| Tag | Chapter | What is new |
|---|---|---|
| `ch01` | A sound is a list of numbers | a pure tone in a sound file |
| `ch02` | Mixing tones | a plucked string from eight tones |
| `ch03` | Which tones are inside? | multiply and add up; the keys of a phone |
| `ch04` | Two numbers for each tone | the DFT, and the way back |
| `ch05` | The fast way | the FFT |
| `ch06` | When the answer is wrong | false tones, smeared tones, a tuner |
| `ch07` | Cleaning the tape | a hum goes out of a recording |
| `ch08` | A picture of a sound | the spectrogram |
| `ch09` | The way we hear | the mel spectrogram |
| `ch10` | A photo is a mix, too | the DCT, as in JPEG |
| `ch11` | An ordinary day | a pulse, and a word on eight tones |

## Where the data comes from

- `code/sounds/voice.wav` is one sentence from the [LJ Speech](https://keithito.com/LJ-Speech-Dataset/) collection, brought to 16,000 numbers a second. The collection is in the public domain. `tape.wav` is the same sentence with a hum that we added.
- `code/photos/raccoon.bmp` is a photo by Judy Weggelaar, released under CC0, made smaller and grey.

## Licence

The code has the MIT licence, see `LICENSE`. For your own programs, use a tested library such as `rustfft`.
