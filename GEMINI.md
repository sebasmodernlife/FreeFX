# GEMINI.md — FreeFX AI & Contributor Guide

This file provides complete context, architecture, conventions, and step-by-step recipes so any AI assistant (Gemini / Antigravity) or contributor can extend **FreeFX** cleanly, safely, and idiomatically — even from short prompts like *"add a Metallica Ride the Lightning preset"* or *"add a stereo tremolo pedal"*.

---

## 1. Project Overview

**FreeFX** is a low-latency, cross-platform (**macOS & Linux**) electric guitar amplifier and effects suite written in **Rust**, inspired by Neural DSP Archetype suites. It ships as:
- A **standalone desktop app** (`freefx-app`) with a dark studio UI (`eframe`/`egui`) and real-time audio (`cpal 0.18` + `rtrb`).
- Native **VST3 and CLAP DAW plugins** (`freefx-plugin`, powered by `nih-plug`) for **Reaper**, Ableton Live, Bitwig, Ardour, etc.

---

## 2. Workspace Architecture

```
FreeFX/
├── Cargo.toml                     # Workspace root (edition 2024, shared deps)
├── bundler.toml                   # nih-plug bundle config (outputs FreeFX.vst3 & FreeFX.clap)
├── assets/logo.svg                # Cat + Electric Guitar SVG repo logo
├── crates/
│   ├── freefx-dsp/                # Pure, zero-alloc-per-sample real-time DSP engine
│   │   └── src/
│   │       ├── biquad.rs          # RBJ Biquad filters (LPF, HPF, Peak, Shelf, AllPass)
│   │       ├── params.rs          # RigParams, Preset structs, and all factory_presets()
│   │       ├── tuner.rs           # Real-time YIN pitch detector (50–1300 Hz)
│   │       ├── effects.rs         # PitchShifter, NoiseGate, Comp, OD, Fuzz, Amp, Cab, EQ, Chorus, Phaser, Slicer, Delay, Reverb
│   │       ├── chain.rs           # GuitarChain signal path + peak meters + safety limiter
│   │       └── lib.rs             # Public exports & unit tests
│   ├── freefx-audio/              # Cross-platform real-time audio engine (cpal 0.18 + rtrb)
│   │   ├── src/lib.rs             # Device listing, Input/Output channel routing, DemoPluck synth
│   │   └── examples/list_devices.rs
│   ├── freefx-gui/                # Neural DSP-inspired dark studio UI (eframe/egui)
│   │   └── src/
│   │       ├── theme.rs           # Dark obsidian palette & studio accent colors
│   │       ├── widgets.rs         # Custom rotary_knob, led_toggle, peak_meter
│   │       ├── app.rs             # Main layout, tabs, Tuner modal, Audio Settings modal, JSON presets
│   │       └── lib.rs
│   ├── freefx-app/                # Standalone desktop binary (`freefx`)
│   │   └── src/main.rs
│   └── freefx-plugin/             # DAW plugin (`cdylib` -> VST3 & CLAP via nih-plug)
│       └── src/lib.rs
└── xtask/                         # nih_plug_xtask bundler (`cargo run -p xtask -- bundle freefx-plugin --release`)
```

---

## 3. Signal Chain Order (`freefx-dsp/src/chain.rs`)

```
Mono Input → Input Gain → [Tuner Tap] → Transpose (-12..+12 st) → Noise Gate
  → Compressor → Overdrive → Fuzz → Amp Head (Clean / Crunch / HighGain)
  → Cab Sim (4x12 V30 / 2x12 Open / 1x12 Tweed / 4x12 Greenback) → 9-Band EQ
  → [Mono→Stereo] → Stereo Chorus → Stereo Phaser → Synth Slicer (BPM)
  → Stereo Delay (Ping-Pong) → Stereo Reverb → Output Gain + Soft Limiter
```

---

## 4. Real-Time Audio Rules (CRITICAL)

When modifying `freefx-dsp`, `freefx-audio`, or `freefx-plugin`:
1. **No heap allocations on the audio thread**: Allocate all delay lines and buffers in `new()` / `set_sample_rate()`, never inside `process()` / `process_sample()`.
2. **No blocking locks on the audio thread**: Use lock-free `rtrb` ring buffers or `try_lock()` only.
3. **Numerical safety**: Always guard against NaN/Inf and keep outputs bounded (soft limiter `.tanh()`).
4. **Keep `freefx-dsp` 100% UI- and OS-agnostic**: Both `freefx-app` and `freefx-plugin` depend on it directly.
5. **macOS CoreAudio compatibility**: Keep `cpal >= 0.18` (older `cpal 0.15` fails to list non-default output devices on modern macOS). Always keep fallback stream configs for output devices with non-standard buffer sizes/sample rates (e.g., Bluetooth headphones, HDMI monitors).

---

## 5. Skill Recipe: How to Add a New Preset

When asked to *"add a preset for \<Band / Song / Style\>"*:

1. Open `crates/freefx-dsp/src/params.rs`.
2. Add a constructor method `pub fn preset_<slug>() -> Self` inside `impl RigParams`.
3. Set musical parameters matching the target tone:
   - **`transpose_semitones`**: `-12..=12` (e.g. `0` = E Standard, `-1` = Eb, `-2` = D Standard / Drop C from Drop D, `-3` = C# Standard, `-4` = C Standard).
   - **`input_gain_db`**: `-24.0..=24.0` (`+1.5` to `+2.5` simulates high-output active/ceramic pickups).
   - **`gate`**: `threshold_db` (`-68.0` for cleans, `-55.0` crunch, `-46.0` to `-42.0` tight metal).
   - **`compressor`**: `sustain`, `attack`, `mix`, `level` (`0.0..=1.0`).
   - **`overdrive`**: Tube Screamer-style mid-hump boost (`drive` low `0.1–0.2` + high `tone`/`level` tightens metal amps).
   - **`fuzz`**: Asymmetric silicon fuzz (`gain`, `tone`, `level` `0.0..=1.0`).
   - **`amp`**:
     - `model`: `AmpModel::Clean` | `AmpModel::Crunch` | `AmpModel::HighGain`
     - `gain`, `bass`, `mid`, `treble`, `presence`, `master`: `0.0..=10.0`
   - **`cab`**:
     - `model`: `CabModel::Modern4x12V30` | `Vintage2x12Open` | `Tweed1x12` | `Greenback4x12`
     - `low_cut_hz` (`40.0..=250.0`), `high_cut_hz` (`3500.0..=12000.0`), `mic_axis` (`-1.0` dark to `+1.0` bright), `level` (`0.0..=1.0`).
   - **`eq`**: `bands_db: [f32; 9]` (`-12.0..=12.0`) for `[63, 125, 250, 500, 1k, 2k, 4k, 8k, 16k]` Hz.
   - **`chorus`**: `rate_hz` (`0.1..=6.0`), `depth`, `mix`.
   - **`phaser`**: `rate_hz` (`0.1..=5.0`), `depth`, `feedback` (`0.0..=0.85`), `mix`.
   - **`slicer`**: `bpm` (`60.0..=220.0`, 16th-note chopper), `depth`, `shape` (`0.0` sine → `1.0` square).
   - **`delay`**: `time_ms` (`40.0..=1500.0`), `feedback` (`0.0..=0.88`), `tone`, `mix`, `ping_pong`.
   - **`reverb`**: `decay`, `damping`, `mix` (`0.0..=1.0`).
4. Register the preset in `pub fn factory_presets() -> Vec<Preset>` with an appropriate category (`"Clean"`, `"Crunch"`, `"Metal"`, `"Ambient"`, `"Fuzz"`, `"Artist"`).
5. Run `cargo test --workspace` — the existing test `all_factory_presets_process_cleanly_without_nan` automatically validates every preset in `factory_presets()`.

---

## 6. Skill Recipe: How to Add a New Effect / Pedal

1. **Params**: Add `<Effect>Params` (with `Serialize, Deserialize, Debug, Clone, PartialEq`) in `crates/freefx-dsp/src/params.rs`, add field to `RigParams`, update all presets, and re-export in `crates/freefx-dsp/src/lib.rs`.
2. **DSP**: Implement `<Effect>` struct with `new(sr)`, `set_sample_rate(sr)`, and `#[inline] pub fn process(...)` in `crates/freefx-dsp/src/effects.rs`.
3. **Chain**: Add field + wire into `GuitarChain::new`, `set_sample_rate`, and `process_sample` in `crates/freefx-dsp/src/chain.rs`.
4. **GUI**: Add a `pedal_frame(...)` with `rotary_knob(...)` controls in `crates/freefx-gui/src/app.rs` (`render_pre_fx` or `render_post_fx`) and update the tab's active LED condition in `render_signal_chain_tabs`.
5. **Plugin (VST3/CLAP)**: Expose matching `nih_plug` parameters in `FreeFxPluginParams` and `snapshot()` in `crates/freefx-plugin/src/lib.rs`.
6. **Verify**: Run `cargo test --workspace` and `cargo run -p xtask -- bundle freefx-plugin --release`.

---

## 7. Build, Test & Packaging Commands

```bash
# Run standalone app (release mode for low latency)
cargo run --release -p freefx-app

# Run all unit tests (DSP stability, tuner pitch accuracy, transpose, preset JSON)
cargo test --workspace

# Bundle VST3 & CLAP plugins for Reaper / DAWs -> target/bundled/FreeFX.{vst3,clap}
cargo run -p xtask -- bundle freefx-plugin --release

# Diagnose detected audio interfaces on macOS/Linux
cargo run -p freefx-audio --example list_devices
```

### Linux System Dependencies (Ubuntu/Debian)
```bash
sudo apt-get update && sudo apt-get install -y \
  libasound2-dev libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev pkg-config
```

### Behringer U-Phoria UM2 Reference Setup
- Plug guitar into **INST 2** (1/4" Hi-Z input).
- In FreeFX **⚙ Audio**: Input Device = `USB Audio CODEC`, Input Channel = `Channel 2 (Right / Inst Hi-Z)`, Sample Rate = `48000 Hz`, Buffer Size = `128` samples (~5.3 ms).
