//! Deterministic additive chamber orchestra, written in Rust. No samples.
//! Score time uses the printed metronome marks, without rubato. Release tails
//! belong to the instrument, not the notated duration verified by Lean.
use crate::{route, N, SCORE};
use std::f32::consts::TAU;
use std::sync::OnceLock;
pub const RATE: u32 = 32000;
const W: usize = 4096;
struct Sound {
    start: u32,
    end: u32,
    hz: f32,
    gain: f32,
    kind: usize,
    pan: f32,
    phase: f32,
    flags: u8,
    part: u8,
}
pub struct Piece {
    pub bars: Vec<(usize, u32, u16)>,
    seq: Vec<Sound>,
    pub frames: u32,
    pub longest: u32,
}
pub fn make(m: usize) -> Piece {
    let sc = &SCORE[m];
    let mut seq: Vec<Sound> = vec![];
    let mut bars = vec![];
    let mut ties = [[None::<usize>; 128]; 36];
    let mut now = 0.0;
    for b in route(m) {
        let bar = &sc.bars[b - 1];
        // Molto vivace resumes at Coda, replacing the transitional ritardando.
        let q = if m == 1 && (547..563).contains(&b) {
            348
        } else {
            bar.3
        };
        let tick = RATE as f64 * 2.5 / q as f64;
        bars.push((b, now as u32, q));
        for &N(p, x, d, k, f, v) in sc.at(b) {
            if k == 0 || f & 64 != 0 {
                continue;
            }
            let name = sc.parts[p as usize];
            let kind = if name.contains("Timpani") || name == "Bass Drum" {
                5
            } else if name == "Triangle" || name == "Cymbals" {
                6
            } else if name.starts_with("Vio") || name == "Contrabass" {
                0
            } else if name.contains("Horn") || name.contains("Trombone") || name.contains("Trumpet")
            {
                2
            } else if name.contains("Flute") || name == "Piccolo" {
                1
            } else if name.contains("oon") || name.contains("Oboe") || name.contains("Clarinet") {
                3
            } else {
                4
            };
            let pan = match name {
                "Violin 1" => -0.58,
                "Violin 2" => -0.28,
                "Viola" => 0.18,
                "Violoncello" => 0.42,
                "Contrabass" => 0.55,
                _ => (p as f32 * 0.381966).fract() * 0.86 - 0.43,
            };
            let mut st = (now + tick * x as f64) as u32;
            let mut en = (now + tick * (x as f64 + d as f64)) as u32;
            if d == 0 {
                st = st.saturating_sub(1500);
                en = en.max(st + 960)
            }
            let old = &mut ties[p as usize][k as usize];
            if f & 16 != 0 {
                if let Some(ix) = *old {
                    if seq[ix].end.abs_diff(st) < 3 {
                        seq[ix].end = en;
                        if f & 8 == 0 {
                            *old = None
                        }
                        continue;
                    }
                }
            }
            *old = if f & 8 != 0 { Some(seq.len()) } else { None };
            let hz = 440.0 * 2f32.powf((k as f32 - 69.0) / 12.0);
            let gain = [1.0, 0.65, 0.81, 0.7, 1.14, 1.5, 0.32][kind]
                * (0.18 + v as f32 / 111.0)
                * (330.0 / hz).powf(0.16).clamp(0.58, 1.5);
            seq.push(Sound {
                start: st,
                end: en,
                hz,
                gain,
                kind,
                pan,
                phase: (seq.len() as f32 * 0.618034).fract(),
                flags: f,
                part: p,
            });
        }
        now += tick * bar.2 as f64;
    }
    seq.sort_by_key(|s| s.start);
    let longest = seq.iter().map(|s| s.end - s.start).max().unwrap() + RATE / 2;
    Piece {
        bars,
        seq,
        frames: now as u32,
        longest,
    }
}
fn waves() -> &'static Vec<Vec<f32>> {
    static WAVES: OnceLock<Vec<Vec<f32>>> = OnceLock::new();
    WAVES.get_or_init(|| {
        let weights: [&[f32]; 7] = [
            &[
                1., 0.55, 0.33, 0.25, 0.21, 0.11, 0.08, 0.08, 0.03, 0.04, 0.03,
            ],
            &[1., 0.14, 0.06, 0.012],
            &[1., 0.62, 0.39, 0.21, 0.12, 0.06, 0.03],
            &[1., 0.22, 0.53, 0.15, 0.15, 0.08, 0.09],
            &[1., 0.46, 0.33, 0.51, 0.28, 0.15, 0.13],
            &[1., 0.31, 0.14],
            &[1., 0.4, 0.25],
        ];
        weights
            .iter()
            .map(|h| {
                (0..W)
                    .map(|x| {
                        h.iter()
                            .enumerate()
                            .map(|(a, w)| {
                                w * (TAU * (x * (a + 1)) as f32 / W as f32 + 0.47 * a as f32).sin()
                            })
                            .sum()
                    })
                    .collect()
            })
            .collect()
    })
}
fn lookup(w: &[f32], phase: f32) -> f32 {
    w[(phase as usize) & (W - 1)]
}
impl Piece {
    pub fn mix(&self, start: u32, out: &mut [f32], only: i32) {
        let finish = start + out.len() as u32 / 2;
        let lo = self
            .seq
            .partition_point(|n| n.start < start.saturating_sub(self.longest));
        let ws = waves();
        for s in &self.seq[lo..] {
            if s.start >= finish {
                break;
            }
            if only >= 0 && s.part as i32 != only {
                continue;
            }
            let kind = s.kind;
            let dur = s.end - s.start;
            let gate = if s.flags & 32 != 0 { dur * 5 / 10 } else { dur };
            let attack = [1250, 710, 760, 460, 1650, 68, 65][kind].min((gate / 3).max(32));
            let rel = [3970, 2650, 3400, 2400, 5100, 11000, 9200][kind].min(gate + 1900);
            let stop = finish.min(s.start + gate + rel);
            let first = start.max(s.start);
            if first >= stop {
                continue;
            }
            let w = &ws[kind];
            let inc = s.hz * W as f32 / RATE as f32;
            let l = s.gain * (1. - s.pan).sqrt();
            let r = s.gain * (1. + s.pan).sqrt();
            let g = if kind == 0 || kind == 4 {
                0.0039
            } else {
                0.0012
            };
            for frame in first..stop {
                let i = (frame - s.start) as f32;
                let t = i / RATE as f32;
                let mut env = (i / attack as f32).min(1.)
                    * (1. - (i - gate as f32).max(0.) / rel as f32).powi(2);
                let phase = inc * i + W as f32 * s.phase;
                let vib = lookup(&ws[1], W as f32 * (5.2 * t + s.phase)) * g * s.hz * 100.;
                let sample = match kind {
                    5 => {
                        (lookup(w, phase)
                            + 0.52 * lookup(w, phase * 1.506)
                            + 0.18 * lookup(w, phase * 2.46))
                            / (1. + t * 9.0)
                    }
                    6 => {
                        let h = (frame.wrapping_mul(2654435761)
                            ^ (frame.wrapping_mul(23104759) >> 8))
                            .rotate_right(11);
                        (h as i32 as f32 / 2147483648. + 0.3 * lookup(w, phase * 4.7))
                            / (1. + t * 13.)
                    }
                    _ => {
                        if s.flags & 128 != 0 {
                            env *= 0.76 + 0.22 * lookup(&ws[1], W as f32 * t * 13.);
                        }
                        let x = lookup(w, phase + vib);
                        let y = lookup(w, phase * (1. + g) + vib * 0.43 + 230.);
                        let z = lookup(w, phase * (1. - g * 0.87) - vib * 0.35 + 480.);
                        0.56 * x + 0.29 * y + 0.24 * z
                    }
                };
                let j = 2 * (frame - start) as usize;
                out[j] += l * env * sample;
                out[j + 1] += r * env * sample;
            }
        }
    }
}
static PIECES: OnceLock<Vec<Piece>> = OnceLock::new();
fn pieces() -> &'static [Piece] {
    PIECES.get_or_init(|| (0..4).map(make).collect())
}
pub fn render(mask: u32, frame: u32, out: &mut [f32], only: i32) {
    out.fill(0.);
    for (j, p) in pieces().iter().enumerate() {
        if mask & (1 << j) != 0 {
            p.mix(frame, out, only)
        }
    }
    let gain = 0.114 / (mask.count_ones().max(1) as f32).sqrt();
    for x in out {
        let y = *x * gain;
        *x = 0.93 * y / (1. + y.abs())
    }
}
#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::*;
    use std::cell::RefCell;
    thread_local! {static PCM:RefCell<Vec<f32>>=RefCell::new(vec![0.;32768]);}
    #[no_mangle]
    pub extern "C" fn synth(mask: u32, frame: u32, only: i32) -> *const f32 {
        PCM.with(|buf| {
            let mut x = buf.borrow_mut();
            render(mask, frame, &mut x, only);
            x.as_ptr()
        })
    }
    #[no_mangle]
    pub extern "C" fn end(m: usize) -> u32 {
        pieces()[m].frames
    }
    #[no_mangle]
    pub extern "C" fn steps(m: usize) -> usize {
        pieces()[m].bars.len()
    }
    #[no_mangle]
    pub extern "C" fn visit(m: usize, i: usize) -> usize {
        pieces()[m].bars[i].0
    }
    #[no_mangle]
    pub extern "C" fn start(m: usize, i: usize) -> u32 {
        pieces()[m].bars[i].1
    }
    #[no_mangle]
    pub extern "C" fn bpm(m: usize, i: usize) -> u16 {
        pieces()[m].bars[i].2
    }
    #[no_mangle]
    pub extern "C" fn data(m: usize) -> *const u8 {
        static ALL: OnceLock<Vec<String>> = OnceLock::new();
        ALL.get_or_init(|| SCORE.iter().map(|s| s.export()).collect())[m].as_ptr()
    }
    #[no_mangle]
    pub extern "C" fn nbytes(m: usize) -> usize {
        let s = &SCORE[m];
        s.bars.len() * 14 + s.notes.len() * 12
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_sections_sound() {
        let mut buf = vec![0.; 32768];
        for (m, p) in pieces().iter().enumerate() {
            assert!(p.frames > RATE * 500);
            for &(bars, t, _) in p.bars.iter().step_by(70) {
                render(1 << m, t, &mut buf, -1);
                assert!(
                    buf.iter().all(|s| s.is_finite() && s.abs() < 0.94),
                    "{m} {bars}"
                );
            }
            assert!(p.seq.len() > 6500);
        }
        for mask in [1, 2, 4, 8, 15] {
            render(mask, 0, &mut buf, -1);
            assert!(buf.iter().any(|s| s.abs() > 0.01));
        }
    }
}
