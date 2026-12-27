# Beethoven.rs

[English](README.md) · [下载发行版](https://github.com/SDFSCSFDSD/Beethoven.rs/releases/latest) · [查阅证明原文](proofs/Ninth.lean)

**贝多芬《第九交响曲》Rust 修订本，附 Lean 4 形式化证明二十八项。**

> 遍考本次校订所存往来文献，未见路德维希·范·贝多芬本人对本修订本提出异议的记载。[〔一〕](#编校往还)

![第九交响曲四个乐章的总谱与校验界面](images/score-zh.png)

## 校勘一例

末乐章第九十三小节，大提琴初奏欢乐主题，首音为升 F。编者试将此音改作 F。为尊重原作者的意愿，低音提琴仍照原谱。

经仔细测定，改后全章演奏所需时间与未改以前分毫不差。此事已有[证明](proofs/Ninth.lean)。至于其余各节，Lean [谨陈异议四端](proofs/negative-test.txt)。

在未得贝多芬先生复函以前，本版仍保留原谱之升 F。

## 查阅与演奏

下载 [Beethoven.html](https://github.com/SDFSCSFDSD/Beethoven.rs/releases/latest/download/Beethoven.html)，用现代浏览器打开即可离线查阅和演奏。Windows 用户也可下载 [Beethoven.exe](https://github.com/SDFSCSFDSD/Beethoven.rs/releases/latest/download/Beethoven.exe)，由启动程序在 Edge 或默认浏览器中打开同一版本。可执行文件未经数字签名。

点选「校勘一例」，可查阅编者函稿与 Lean 对试改副本的实际复核意见。若想单听该处，点「查阅小节」，选第四乐章第 93 小节，再选 Violoncello。演奏采用原谱。

点选各乐章图中任一位置，即自该处起奏。选择「四章并奏」可令四个乐章同时开始。两种演奏方式下，作曲家均以每分钟两周的速度旋转。

## 本版所收

- [Rust 总谱](src/score)收录四个乐章，计 2,222 个记谱小节，共 154,066 条记录，含休止符。每条 `N` 依次记载分谱序号、起点、时值、实音、记谱标记与力度。四分音符长 24 个时间单位。
- [Rust 声音合成程序](src/sound.rs)依谱生成声音，合唱采用无词音色。按本版速度与反复次序，顺次演奏约需 59 分 51 秒。速度、力度与奏法作了简化。
- [Lean 证明](proofs/Ninth.lean)核对 Rust 导出结果与转录基准，检查各分谱主声部时值、记录边界、反复次序及若干主题的关系。另附访贝多芬未果考。
- [底本及数字谱来源](edition/NOTICE)另列。证明从导入后的数据开始，未涵盖印刷底本、MusicXML 转换程序、合成音响及 Rust 实现的全部行为。大规模数据检查使用 `native_decide`，依赖 Lean 原生编译器。

## 复核与编译

本版在 Windows x64 上使用 Rust 1.101.0、Lean 4.37.1 和 Python 3.12 测试。工程以 `lean-toolchain` 指定 Lean 版本。无需第三方 Rust 或 Python 库。

```sh
cargo run --locked --release
lean proofs/Ninth.lean
cargo test --locked --release
```

第一条命令将当前 Rust 总谱导出到 `proofs/rust*.hex` 与 `proofs/route*.hex`。单独运行 Lean 只会复核上次导出的版本。Windows 用户可双击 `verify.cmd` 完成上述三步。如需逐帧合成全曲并检查采样，可运行 `cargo test --release --test complete -- --ignored --nocapture`，此项测试不会播放声音。

完成复核后，在仓库根目录运行以下命令即可制作离线版。请使用 Cargo 默认构建目录，且确保 `python` 指向 Python 3。

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown --lib
python bind.py
```

Windows 上使用 PowerShell 7 运行 `pwsh -File ./build.ps1`，可依次复核、生成离线 HTML、编译 Windows 启动程序。打包时还会对改动一个音的副本执行反例测试，核实恰有四项命题不成立。

**修改乐谱时**，直接编辑 Rust 分谱再复核即可。只有在决定从 MusicXML 重新生成 Rust 分谱与校验基准时，才运行 `python import_score.py`。此命令会覆盖分谱中的手工改动。

## 编校往还

〔一〕本次校订存函稿一通，未寄。原作者复函零通，均经编者逐件核阅。

编校往还系虚构。有关年代参见[维也纳中央公墓名录](https://www.friedhoefewien.at/media/files/2021/wiener%20zentral_374202.pdf#page=4)与[网络邮件史第 24 节](https://www.livescience.com/33749-top-25-inventions-changed-world.html)。

## 许可及致谢

本项目原创程序、证明与编校文字自 v0.10.0 起采用 [MIT 许可证](LICENSE)，**允许商业使用**。复制或分发软件及其实质部分时，请保留版权及许可声明。另见 [NOTICE](NOTICE)。

作品由贝多芬作曲。数字谱据亨利·利托尔夫出版社第 2773 版号总谱，采用 Hansen Wu 的 [OpenScore 转录](https://musescore.com/openscore/scores/5733014)及 [Hauptstimme 资料库](https://github.com/MarkGotham/Hauptstimme)所收分章数据。CC0 乐谱、另行授权的研究标注与施蒂勒 1820 年所绘肖像各循原有许可及权利状态，详见[资料来源](edition/NOTICE)。
