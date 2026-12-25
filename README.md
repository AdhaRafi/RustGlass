<p align="center">
  <img src="assets/rustify_logo.png" width="112" alt="RustGlass logo">
</p>

<h1 align="center">RustGlass</h1>

<p align="center">
  <strong>An ultra-lightweight native Liquid Glass music client written in Rust — Theme Studio, Black Hole Stage, compact Mini-Widget, and 12-band shelf Equalizer.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-5A67D8?style=flat-square" alt="Platforms: Windows, Linux, macOS">
  <img src="https://img.shields.io/badge/Rust-2021-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust 2021">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/AdhaRafi/RustGlass?style=flat-square" alt="MIT license"></a>
</p>

RustGlass is an independent desktop music client built in Rust on top of `rust-glass` (wgpu Liquid Glass UI), designed for ultra-low RAM (~5 MB steady Private Working Set on Windows) and near-zero idle CPU (~0.05%).

## Features

- **Liquid Glass Theme Studio** (*Settings → Appearance*): 9 curated glass presets, 10 quick swatches, Rainbow Hue/Saturation/Brightness sliders, Artwork Blend, Glass Frost, Glass Blur, Card Color Tint, and 1-click `custom.css` export.
- **Black Hole Stage Mode** (*Expand `⤢` or `F11`*):
  - Centered date & digital clock header,
  - **Standard** 5-card coverflow carousel (click flanking cards or use `←`/`→`),
  - **Lyric Focus** (`L`) with kinetic synced lyrics and `Other songs: Shown | Dimmed`,
  - Floating **`PLAYER STYLE`** popover (`Classic`, `Cinematic`, `Stage`, theme swatches, album photo backdrop).
- **Compact Always-on-Top Mini-Widget** (*Minimize button*): `312×202` Liquid Glass Music Player Card with live 4-bar equalizer, Heart, track counter, scrubbable progress bar, 5 transport controls, and hover-reveal **`Up next`** queue drawer.
- **12-Band Pro / 6-Band Basic Equalizer (`±12 dB`)**: Real-time `f64` RBJ low-shelf / peaking / high-shelf DSP with Auto Preamp, peak limiter, live spectrum, 7 audio effects, auto-enable on edit, and clear `On` / `Off` status.
- **Ultra-Low Footprint**: Skips zero-damage GPU presents, evicts unused backdrop mip chains, releases GPU targets when hidden/minimized, loads slim core Windows fonts, and compacts Windows heap/working set automatically.
- **Discord Rich Presence & System Media Controls**: Built-in Discord listening status, Windows SMTC / Linux MPRIS2 / macOS Now Playing, System Tray, and local files support.

## Download & Build

### Prebuilt Binary (Windows x64)
Download the latest `RustGlass.exe` from [Releases](https://github.com/AdhaRafi/RustGlass/releases).

### Build from Source

Requires Rust (edition 2021) and platform build tools (MSVC + Windows SDK on Windows):

```sh
git clone https://github.com/AdhaRafi/RustGlass.git
cd RustGlass
cargo build --release -p rustify
```

The compiled executable is placed at `target/release/RustGlass.exe` (Windows) or `target/release/RustGlass` (Linux/macOS).

Run unit tests:

```sh
cargo test -p rust-glass --lib
cargo test -p rustify-audio
cargo test -p rustify-player
cargo test -p rustify
```

## License & Attribution

Licensed under the [MIT License](LICENSE). Based on the open-source [Rustify](https://github.com/Davidonchik/rustify) codebase (MIT) and includes clean-room PlayPlay resources from [SpotiRip-Lossless](https://github.com/mcbabel/SpotiRip-Lossless) under CC BY-NC-SA 4.0 (see `crates/rustify-core/src/playplay/data/NOTICE.md`). RustGlass is not affiliated with Spotify AB.
