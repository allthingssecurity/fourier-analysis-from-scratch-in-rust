//! A photo is a mix, too.
use std::f64::consts::PI;
use std::fs;

/// A grey photo: 0 is black, 255 is white. The bottom row comes first.
pub struct Photo {
    pub width: usize,
    pub height: usize,
    pub dots: Vec<f64>,
}

/// Read a picture file with 24 bits for each dot, as `picture.rs` writes it.
pub fn read(path: &str) -> Result<Photo, String> {
    let file = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    if file.len() < 54 || &file[..2] != b"BM" || file[28] != 24 {
        return Err(format!("{path}: I can only read files like my own"));
    }
    let number = |at: usize| {
        u32::from_le_bytes([file[at], file[at + 1], file[at + 2], file[at + 3]]) as usize
    };
    let (start, width, height) = (number(10), number(18), number(22));
    let row = (3 * width).next_multiple_of(4);
    if file.len() < start + row * height {
        return Err(format!("{path}: the file is too short"));
    }
    let dot = |i: usize| file[start + row * (i / width) + 3 * (i % width)] as f64;
    let dots = (0..width * height).map(dot).collect();
    Ok(Photo { width, height, dots })
}

/// Test pattern `k` for a row of 8: `k` half turns, seen from the middle of
/// each dot. The factor makes all eight patterns equally strong.
fn pattern(k: usize, i: usize) -> f64 {
    let factor = if k == 0 { 0.125_f64.sqrt() } else { 0.5 };
    factor * (PI * k as f64 * (i as f64 + 0.5) / 8.0).cos()
}

/// Ask a row of 8 numbers for the eight patterns.
pub fn ask_row(row: [f64; 8]) -> [f64; 8] {
    std::array::from_fn(|k| (0..8).map(|i| row[i] * pattern(k, i)).sum())
}

/// Back from the eight answers to the row.
pub fn back_row(answers: [f64; 8]) -> [f64; 8] {
    std::array::from_fn(|i| (0..8).map(|k| answers[k] * pattern(k, i)).sum())
}

type Square = [[f64; 8]; 8];

/// Do something with every row, and then with every column.
fn both_ways(square: Square, work: fn([f64; 8]) -> [f64; 8]) -> Square {
    let rows = square.map(work);
    let columns: Square =
        std::array::from_fn(|x| work(std::array::from_fn(|y| rows[y][x])));
    std::array::from_fn(|y| std::array::from_fn(|x| columns[x][y]))
}

/// Keep the `count` largest of the 64 answers and forget the rest.
fn keep(square: Square, count: usize) -> Square {
    let mut sizes: Vec<f64> = square.iter().flatten().map(|x| x.abs()).collect();
    sizes.sort_by(|a, b| b.total_cmp(a));
    let limit = sizes[count.clamp(1, 64) - 1];
    square.map(|row| row.map(|x| if x.abs() >= limit { x } else { 0.0 }))
}

/// Go through the photo in squares of 8 by 8 and keep `count` numbers of
/// each. Dots beyond the last full square stay as they are.
pub fn shrink(photo: &Photo, count: usize) -> Photo {
    let mut dots = photo.dots.clone();
    for top in (0..photo.height / 8).map(|y| 8 * y) {
        for left in (0..photo.width / 8).map(|x| 8 * x) {
            let at = |y: usize, x: usize| (top + y) * photo.width + left + x;
            let square =
                std::array::from_fn(|y| std::array::from_fn(|x| photo.dots[at(y, x)]));
            let less = both_ways(keep(both_ways(square, ask_row), count), back_row);
            for y in 0..8 {
                for x in 0..8 {
                    dots[at(y, x)] = less[y][x].round().clamp(0.0, 255.0);
                }
            }
        }
    }
    Photo { width: photo.width, height: photo.height, dots }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_comes_back() {
        let row = [50.0, 52.0, 56.0, 70.0, 110.0, 150.0, 164.0, 168.0];
        let again = back_row(ask_row(row));
        assert!(row.iter().zip(again).all(|(x, y)| (x - y).abs() < 1e-9));
    }

    #[test]
    fn all_64_numbers_give_the_photo_back() {
        let dots = (0..256).map(|i| (i * 37 % 256) as f64).collect();
        let photo = Photo { width: 16, height: 16, dots };
        assert_eq!(shrink(&photo, 64).dots, photo.dots);
    }
}
