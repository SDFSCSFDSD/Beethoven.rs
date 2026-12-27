use beethoven::{route, SCORE};
fn main() {
    for (i, m) in SCORE.iter().enumerate() {
        let n = i + 1;
        let r = route(i);
        let s = m.export();
        std::fs::write(format!("proofs/rust{n}.hex"), &s).unwrap();
        std::fs::write(
            format!("proofs/route{n}.hex"),
            r.iter().map(|b| format!("{b:04x}")).collect::<String>(),
        )
        .unwrap();
        let time: f64 = r
            .iter()
            .map(|b| {
                let bar = &m.bars[b - 1];
                bar.2 as f64 * 2.5
                    / if i == 1 && (547..563).contains(b) {
                        348.0
                    } else {
                        bar.3 as f64
                    }
            })
            .sum();
        println!(
            "{n}  {} parts  {} bars -> {}  {} records   {:.2} s",
            m.parts.len(),
            m.bars.len(),
            r.len(),
            m.notes.len(),
            time
        );
    }
}
