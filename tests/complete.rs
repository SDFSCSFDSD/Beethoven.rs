// Optional headless, full-length Rust rendering test.
// cargo test --release --test complete -- --ignored --nocapture
use beethoven::{
    sound::{make, render, RATE},
    SCORE,
};
#[test]
#[ignore = "Renders all four movements without opening an audio device"]
fn complete() {
    let mut buf = vec![0.0; 32768];
    for m in 0..SCORE.len() {
        let piece = make(m);
        let mut peak = 0.0_f32;
        let mut power = 0.0_f64;
        let mut f = 0;
        let mut silence = 0;
        let mut gap = 0;
        while f < piece.frames {
            let len = (piece.frames - f).min(16384);
            let slice = &mut buf[..len as usize * 2];
            render(1 << m, f, slice, -1);
            let mut amp = 0.0_f32;
            for &x in slice.iter() {
                assert!(x.is_finite() && x.abs() < 0.94);
                amp = amp.max(x.abs());
                power += (x * x) as f64;
            }
            if amp < 0.00001 {
                silence += len;
                gap = gap.max(silence)
            } else {
                silence = 0
            }
            peak = peak.max(amp);
            f += len;
        }
        println!(
            "m{} frames {}  peak {:.3}  rms {:.3}  longest whole-block rest {:.2}s",
            m + 1,
            f,
            peak,
            (power / (2 * f) as f64).sqrt(),
            gap as f32 / RATE as f32
        );
        assert!(peak > 0.1 && power > 500.);
    }
}
