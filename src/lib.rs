//! Op.125, Henry Litolff's Verlag no.209, plate 2773.
//! Quarter = 24. N(part, offset, length, concert pitch, flags, dynamic).
//! Flags: voice minus one (2 bits), chord, tie out, tie in, short, hidden head, tremolo.
//! R is a rest. Zero duration denotes a grace note.
//! Bar(numerator, denominator, actual ticks, quarter/min, first record, count).
pub struct N(pub u8, pub u8, pub u8, pub u8, pub u8, pub u8);
pub struct Bar(pub u8, pub u8, pub u8, pub u16, pub usize, pub usize);
pub struct Movement {
    pub parts: &'static [&'static str],
    pub bars: &'static [Bar],
    pub notes: &'static [N],
}
pub mod score;
pub use score::SCORE;
impl Movement {
    pub fn at(&self, number: usize) -> &[N] {
        let b = &self.bars[number - 1];
        &self.notes[b.4..b.4 + b.5]
    }
    pub fn export(&self) -> String {
        use std::fmt::Write;
        let mut s = String::new();
        let mut next = 0;
        for (i, &Bar(num, den, t, bpm, idx, count)) in self.bars.iter().enumerate() {
            assert_eq!(idx, next);
            next += count;
            write!(s, "{num:02x}{den:02x}{t:02x}{bpm:04x}{count:04x}").unwrap();
            for &N(p, x, d, k, f, v) in self.at(i + 1) {
                write!(s, "{p:02x}{x:02x}{d:02x}{k:02x}{f:02x}{v:02x}").unwrap();
            }
        }
        assert_eq!(next, self.notes.len());
        s
    }
}
// Second movement: D.C. without interior repeats, skip first endings on return.
pub fn route(m: usize) -> Vec<usize> {
    if m != 1 {
        return (1..=SCORE[m].bars.len()).collect();
    }
    [
        (1, 150),
        (9, 399),
        (159, 387),
        (400, 435),
        (428, 433),
        (436, 506),
        (437, 505),
        (507, 546),
        (1, 387),
        (400, 407),
        (547, 575),
    ]
    .into_iter()
    .flat_map(|(a, b)| a..=b)
    .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_cycle() {
        for (i, m) in SCORE.iter().enumerate() {
            let r = route(i);
            assert!((1..=m.bars.len()).all(|b| r.contains(&b)));
            assert_eq!(
                m.export(),
                std::fs::read_to_string(format!("proofs/source{}.hex", i + 1)).unwrap()
            );
        }
    }
}

pub mod sound;
