# Beethoven.rs

[中文](README.zh-CN.md) · [Download the edition](https://github.com/SDFSCSFDSD/Beethoven.rs/releases/latest) · [Read the proofs](proofs/Ninth.lean)

**Beethoven’s Ninth Symphony in Rust, with 28 proofs in Lean 4.**

> A review of the entire correspondence preserved for this edition has brought to light no objection on the part of Ludwig van Beethoven.[¹](#correspondence)

![The four movements of Op. 125, as rendered by Beethoven.rs](images/score-en.png)

## An editorial experiment

In bar 93 of the finale, the cellos introduce the theme of Joy on F sharp. We tried F natural. Out of respect for the composer, the double basses were left alone.

The duration of the entire movement remained unchanged. On this point we have [a proof](proofs/Ninth.lean). On four other points, [Lean begs to differ](proofs/negative-test.txt).

Pending a reply from Vienna, we have retained the sharp.

## Consult the score

Download [Beethoven.html](https://github.com/SDFSCSFDSD/Beethoven.rs/releases/latest/download/Beethoven.html) and open it in a modern browser. Everything needed to perform the score is in that one file. On Windows the [standalone launcher](https://github.com/SDFSCSFDSD/Beethoven.rs/releases/latest/download/Beethoven.exe) opens the same edition in Edge or your default browser. The executable is unsigned.

Select **English** in the top right. Choose **A conjectural emendation** to inspect the experiment, or open **Inspect bar**, choose IV, bar 93, and select *Violoncello*. The running edition retains the original reading. The error report comes from a separate copy checked at build time.

Click any point in a movement to start there. **Play all at once** starts the four movements together. The portrait of the composer turns at two revolutions per minute in either case.

## What is in the repository?

- [The score](src/score) contains all four movements, 2,222 written bars and 154,066 records, including rests. Each `N` holds a part index, onset, duration, sounding pitch, flags and velocity. A quarter note takes 24 ticks.
- [The Rust synthesiser](src/sound.rs) renders the notes directly. The edition uses a wordless chorus and simplified dynamics, tempo and articulation. A sequential performance lasts about 59 minutes 51 seconds.
- [The Lean file](proofs/Ninth.lean) checks the Rust export against the imported baseline, part lengths, event bounds, the route through repeats and selected musical relationships. It also considers the feasibility of consulting the composer in person.
- [The sources](edition/NOTICE) identify the historical edition and the digital transcription. The proofs start at the imported data. They do not certify the original engraving, the MusicXML importer, the sound of the orchestra or the whole Rust implementation. Data-intensive checks use `native_decide` and trust Lean’s native compilation path.

## Reproduce the checks

Tested on Windows x64 with Rust 1.101.0, Lean 4.37.1 and Python 3.12. The Lean version is pinned for Elan. No third-party Rust crates or Python packages are required.

```sh
cargo run --locked --release
lean proofs/Ninth.lean
cargo test --locked --release
```

The first command exports the compiled score to `proofs/rust*.hex` and `proofs/route*.hex`. Running Lean alone checks the last export. On Windows, `verify.cmd` runs all three steps. To render every frame without opening an audio device, run `cargo test --release --test complete -- --ignored --nocapture`.

To build the offline edition from the repository root, use Python 3 as `python` and Cargo’s default target directory.

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown --lib
python bind.py
```

Run the checks first. On Windows with PowerShell 7, `pwsh -File ./build.ps1` performs the checks, builds the HTML and compiles the Windows launcher. The packager verifies that the one-note substitution fails exactly four propositions.

**Editing the score?** Change the Rust files and run the checks. Run `python import_score.py` only when intentionally rebuilding *both* those files and the reference data from MusicXML. It overwrites local score edits.

## Correspondence

¹ One draft letter survives, unsent. The composer’s replies number zero. Each has been examined individually.

The correspondence is fictional. The chronological premises for the visit are documented in the [Vienna cemetery register](https://www.friedhoefewien.at/media/files/2021/wiener%20zentral_374202.pdf#page=4) and the [history of network email, section 24](https://www.livescience.com/33749-top-25-inventions-changed-world.html).

## Licence and credits

The original software, proofs and editorial material are available under the [MIT License](LICENSE) as of v0.10.0. **Commercial use is permitted.** Keep the copyright and permission notices in copies or substantial portions of the software. See [NOTICE](NOTICE).

The music is Beethoven’s. The score follows Henry Litolff’s edition, plate 2773, through Hansen Wu’s [OpenScore transcription](https://musescore.com/openscore/scores/5733014) and the [Hauptstimme corpus](https://github.com/MarkGotham/Hauptstimme). The CC0 score, separately licensed research annotations and Joseph Karl Stieler’s 1820 portrait retain their respective terms. See [edition/NOTICE](edition/NOTICE).
