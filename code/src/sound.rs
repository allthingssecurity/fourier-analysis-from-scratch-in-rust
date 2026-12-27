//! Tones, lists of numbers, and sound files.
use std::f64::consts::TAU;
use std::fs;

/// So many numbers make one second of sound.
pub const RATE: f64 = 16_000.0;

/// How high the point on the wheel is. `turns` says how far the wheel has
/// turned since the point was at the top.
pub fn height(turns: f64) -> f64 {
    (turns * TAU).cos()
}

/// A pure tone: `turns` turns in each second, for so many seconds.
pub fn tone(turns: f64, seconds: f64) -> Vec<f64> {
    let count = (seconds * RATE) as usize;
    (0..count).map(|i| height(turns * i as f64 / RATE)).collect()
}

/// Write a list as a sound file. 1 is as far out as the loudspeaker goes.
pub fn write(path: &str, list: &[f64]) -> Result<(), String> {
    let size = 2 * list.len() as u32;
    let rate = RATE as u32;
    let mut file = Vec::new();
    file.extend(b"RIFF");
    file.extend((36 + size).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16u32.to_le_bytes());
    file.extend(1u16.to_le_bytes());
    file.extend(1u16.to_le_bytes());
    file.extend(rate.to_le_bytes());
    file.extend((2 * rate).to_le_bytes());
    file.extend(2u16.to_le_bytes());
    file.extend(16u16.to_le_bytes());
    file.extend(b"data");
    file.extend(size.to_le_bytes());
    for number in list {
        let whole = (number.clamp(-1.0, 1.0) * 32_767.0).round() as i16;
        file.extend(whole.to_le_bytes());
    }
    save(path, &file)
}

/// Save a file. If its folder is not there yet, make it.
pub fn save(path: &str, bytes: &[u8]) -> Result<(), String> {
    if let Some((folder, _)) = path.rsplit_once('/') {
        fs::create_dir_all(folder).map_err(|e| format!("{folder}: {e}"))?;
    }
    fs::write(path, bytes).map_err(|e| format!("{path}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_numbers_for_one_turn() {
        let wheel: Vec<f64> =
            (0..8).map(|i| (10.0 * height(i as f64 / 8.0)).round()).collect();
        assert_eq!(wheel, [10.0, 7.0, 0.0, -7.0, -10.0, -7.0, 0.0, 7.0]);
    }
}
