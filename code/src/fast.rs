//! The same answers as in `pair.rs`, with much less work.
use crate::pair::{Pair, ask_all as slow};

impl Pair {
    pub fn plus(self, other: Pair) -> Pair {
        Pair { up: self.up + other.up, side: self.side + other.side }
    }

    pub fn minus(self, other: Pair) -> Pair {
        Pair { up: self.up - other.up, side: self.side - other.side }
    }

    /// Turn the point further round, as far as the point `by` has turned.
    pub fn turned(self, by: Pair) -> Pair {
        Pair {
            up: self.up * by.up - self.side * by.side,
            side: self.side * by.up + self.up * by.side,
        }
    }
}

/// Ask for all tones. While the list can be halved, halve it.
pub fn ask_all(list: &[f64]) -> Vec<Pair> {
    let n = list.len();
    if n % 2 == 1 || n == 0 {
        return slow(list);
    }
    let first: Vec<f64> = list.iter().step_by(2).copied().collect();
    let second: Vec<f64> = list.iter().skip(1).step_by(2).copied().collect();
    let (first, second) = (ask_all(&first), ask_all(&second));

    let mut all = first.clone();
    for k in 0..n / 2 {
        let late = second[k].turned(Pair::wheel(k as f64 / n as f64));
        all[k] = first[k].plus(late);
        all.push(first[k].minus(late));
    }
    all
}

/// Back to the list, the fast way: ask the same question of the ups and of
/// the sides.
pub fn back(pairs: &[Pair]) -> Vec<f64> {
    let n = pairs.len() as f64;
    let ups: Vec<f64> = pairs.iter().map(|p| p.up).collect();
    let sides: Vec<f64> = pairs.iter().map(|p| p.side).collect();
    let (ups, sides) = (ask_all(&ups), ask_all(&sides));
    ups.iter().zip(sides).map(|(a, b)| (a.up + b.side) / n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mix::string;

    #[test]
    fn the_two_ways_agree() {
        let list = string(220.0, 0.05);
        for n in [0, 1, 2, 7, 8, 96, 100, 256, 800] {
            let (a, b) = (slow(&list[..n]), ask_all(&list[..n]));
            assert_eq!(a.len(), b.len());
            assert!(a.iter().zip(&b).all(|(x, y)| x.minus(*y).length() < 1e-9));
        }
    }

    #[test]
    fn there_and_back_the_fast_way() {
        let list = string(220.0, 0.05);
        let again = back(&ask_all(&list));
        assert!(list.iter().zip(again).all(|(x, y)| (x - y).abs() < 1e-9));
    }
}
