//! Two numbers for each tone: how much of it goes up, and how much sideways.
use std::f64::consts::TAU;

/// The two sums for one test tone. They belong together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pair {
    pub up: f64,
    pub side: f64,
}

impl Pair {
    /// The point on a wheel that has turned this far. It starts at the top.
    pub fn wheel(turns: f64) -> Pair {
        let (side, up) = (turns * TAU).sin_cos();
        Pair { up, side }
    }

    /// How far the point is from the middle.
    pub fn length(self) -> f64 {
        (self.up * self.up + self.side * self.side).sqrt()
    }
}

/// Ask for one tone, with both test tones.
pub fn ask(list: &[f64], turns: f64) -> Pair {
    let n = list.len() as f64;
    let mut sum = Pair { up: 0.0, side: 0.0 };
    for (i, x) in list.iter().enumerate() {
        let wheel = Pair::wheel(turns * i as f64 / n);
        sum.up += x * wheel.up;
        sum.side += x * wheel.side;
    }
    sum
}

/// Ask for all of them: no turn, 1 turn, 2 turns, and so on.
pub fn ask_all(list: &[f64]) -> Vec<Pair> {
    (0..list.len()).map(|turns| ask(list, turns as f64)).collect()
}

/// Back to the list. Every tone comes in with its two numbers.
pub fn back(pairs: &[Pair]) -> Vec<f64> {
    let n = pairs.len() as f64;
    let number = |i: usize| {
        let mut sum = 0.0;
        for (turns, pair) in pairs.iter().enumerate() {
            let wheel = Pair::wheel((turns * i) as f64 / n);
            sum += pair.up * wheel.up + pair.side * wheel.side;
        }
        sum / n
    };
    (0..pairs.len()).map(number).collect()
}

/// The loudest tones: turns a second and loudness. Only peaks count, that
/// is, tones that are louder than both of their neighbours.
pub fn loudest(pairs: &[Pair], seconds: f64, count: usize) -> Vec<(f64, f64)> {
    let loud: Vec<f64> =
        pairs.iter().map(|p| 2.0 * p.length() / pairs.len() as f64).collect();
    let mut peaks: Vec<(f64, f64)> = (1..pairs.len() / 2)
        .filter(|&k| loud[k] > loud[k - 1] && loud[k] >= loud[k + 1])
        .map(|k| (k as f64 / seconds, loud[k]))
        .collect();
    peaks.sort_by(|a, b| b.1.total_cmp(&a.1));
    peaks.truncate(count);
    peaks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_eighth_of_a_turn_late() {
        let late = [7.0, 10.0, 7.0, 0.0, -7.0, -10.0, -7.0, 0.0];
        let pair = ask(&late, 1.0);
        assert!((pair.up - pair.side).abs() < 1e-9);
        assert!((pair.length() / 4.0 - 10.0).abs() < 0.1);
    }

    #[test]
    fn there_and_back() {
        let list = [15.0, 7.0, -5.0, -7.0, -5.0, -7.0, -5.0, 7.0, 3.0];
        let again = back(&ask_all(&list));
        assert!(list.iter().zip(again).all(|(x, y)| (x - y).abs() < 1e-9));
    }
}
