<p align="center">
  <img src="assets/logo.svg" alt="FreeFX Logo" width="170" height="170" />
</p>

<h1 align="center">FreeFX — Guitar Amp &amp; FX Suite</h1>

<p align="center">
  <strong>Suite open-source de amplificadores y efectos de guitarra eléctrica en tiempo real escrita en Rust para macOS y Linux.</strong><br/>
  Standalone Desktop App + Plugins nativos <strong>VST3</strong> y <strong>CLAP</strong> para Reaper y otros DAWs.
</p>

<p align="center">
  <a href="https://github.com/sebasmodernlife/FreeFX/actions/workflows/ci.yml"><img src="https://github.com/sebasmodernlife/FreeFX/actions/workflows/ci.yml/badge.svg" alt="CI Status"/></a>
  <img src="https://img.shields.io/badge/Rust-Edition%202024-orange?logo=rust" alt="Rust"/>
  <img src="https://img.shields.io/badge/Platform-macOS%20%7C%20Linux-22D3EE" alt="Platform"/>
  <img src="https://img.shields.io/badge/Plugins-VST3%20%7C%20CLAP-F5A623" alt="VST3 CLAP"/>
  <img src="https://img.shields.io/badge/License-MIT-10B981" alt="MIT License"/>
</p>

---

## Características

- **Cadena DSP Lock-Free en Tiempo Real (`freefx-dsp`)**:
  - **Transpose (`-12` a `+12` semitonos)** estilo Neural DSP sobre la señal limpia antes del amplificador.
  - **Afinador Cromático (YIN)** con detección precisa (`50–1300 Hz`), barra de cents, calibración `A4` y modo *Mute*.
  - **Input Stage & Noise Gate** con histéresis suave y vúmetros IN/OUT.
  - **Pre-FX Stompboxes**: `Dyna Comp` (Compressor), `Green Drive` (Overdrive estilo Tube Screamer) y `Silicon Fuzz`.
  - **3 Amplificadores**: `American Clean`, `British Crunch` y `Modern High Gain` con `Gain`, `Bass`, `Mid`, `Treble`, `Presence` y `Master`.
  - **Cabinet Simulator**: `4x12 Modern V30`, `2x12 Vintage Open`, `1x12 Tweed Combo` y `4x12 British Greenback` con `Low Cut`, `High Cut` y `Mic Axis`.
  - **Ecualizador Gráfico de 9 Bandas**: `63Hz` a `16kHz`.
  - **Post-FX Estéreo**: `Dimension Chorus`, `Phase 90X` (Phaser 4 etapas), `Synth Slicer / Tremolo` sincronizado a BPM, `Chrono Delay` (Ping-Pong) y `Hall Reverb`.
- **Motor de Audio Multiplataforma (`freefx-audio` — `cpal 0.18` + `rtrb`)**:
  - Soporte nativo para **CoreAudio (macOS)** y **ALSA / PipeWire / JACK (Linux)**.
  - Selección independiente de **Input Device**, **Input Channel** (`Ch 1`, `Ch 2 Inst Hi-Z`, `Stereo Sum`), **Output Device** (todas las salidas del sistema en vivo) y **Output Channel** (`Stereo 1&2`, `Mono L`, `Mono R`, `Dual Mono`, `Stereo 3&4`).
  - Configuración de *Sample Rate* (`44.1–96 kHz`), *Buffer Size* (`64–1024` muestras), cálculo de latencia y **Demo Riff** integrado para probar presets sin guitarra conectada.
- **Plugins VST3 y CLAP para Reaper (`freefx-plugin`)**:
  - Construidos con `nih-plug` reutilizando al 100% `freefx-dsp`, con soporte **Mono→Stereo** (pistas DI) y **Stereo→Stereo**.

---

## Presets de Fábrica Incluidos

| Preset | Categoría | Afinación / Transpose | Descripción |
| :--- | :--- | :--- | :--- |
| **Crystal Clean** | Clean | `0 st` | Clean americano brillante con compresor, chorus, delay y reverb. |
| **British Crunch** | Crunch | `0 st` | Plexi con overdrive suave, medios presentes y gabinete Greenback. |
| **Modern High Gain** | Metal | `0 st` | High Gain apretado con boost OD, gate rápido y 4x12 V30. |
| **Ambient Shimmer** | Ambient | `0 st` | Texturas amplias con chorus, phaser, ping-pong delay y reverb larga. |
| **Stoner Fuzz** | Fuzz | `0 st` | Fuzz de silicio asimétrico + phaser lento sobre Crunch. |
| **Muse - Map of the Problematique** | Artist | `-2 st` (Drop C) | Fuzz + High Gain + **Synth Slicer a 125 BPM** + Delay corchea `240 ms`. |
| **Death - Symbolic Distortion** | Artist | `-2 st` (D Std) | Tono Chuck Schuldiner estilo Valvestate 8100 / X2N, seco y afilado. |
| **Death - Voice of the Soul Clean** | Artist | `-2 st` (D Std) | Clean cristalino y melancólico con chorus 90s, delay y hall reverb. |

---

## Configuración Recomendada para Behringer U-Phoria UM2

1. Conecta la guitarra en la entrada **INST 2** (1/4" Hi-Z) de la Behringer UM2.
2. Abre **⚙ Audio** en la barra superior de FreeFX:
   - **Input Device**: `USB Audio CODEC`
   - **Input Channel**: `Channel 2 (Right / Inst Hi-Z)`
   - **Output Device**: elige cualquiera de tus salidas (`USB Audio CODEC`, `Mac mini Speakers`, audífonos, monitor HDMI, etc.)
   - **Sample Rate**: `48000 Hz` | **Buffer Size**: `128` muestras (~5.3 ms) o `64` muestras (~2.7 ms).
3. Pulsa **Apply & Restart Engine**.

---

## Compilar, Probar e Instalar en Reaper

```bash
# 1. Ejecutar la aplicación standalone (modo release para baja latencia)
cargo run --release -p freefx-app

# 2. Compilar y empaquetar plugins VST3 y CLAP
cargo run -p xtask -- bundle freefx-plugin --release

# 3. Instalar en Reaper (macOS)
mkdir -p ~/Library/Audio/Plug-Ins/VST3 ~/Library/Audio/Plug-Ins/CLAP
cp -R target/bundled/FreeFX.vst3 ~/Library/Audio/Plug-Ins/VST3/
cp -R target/bundled/FreeFX.clap ~/Library/Audio/Plug-Ins/CLAP/

# 4. Instalar en Reaper (Linux)
mkdir -p ~/.vst3 ~/.clap
cp -R target/bundled/FreeFX.vst3 ~/.vst3/
cp -R target/bundled/FreeFX.clap ~/.clap/

# 5. Ejecutar pruebas unitarias del motor DSP
cargo test --workspace
```

### Dependencias en Linux (Ubuntu / Debian)
```bash
sudo apt-get update && sudo apt-get install -y \
  libasound2-dev libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev pkg-config
```

---

## Desarrollo Asistido por IA (`GEMINI.md`)

Este repositorio incluye [GEMINI.md](GEMINI.md) con toda la arquitectura, reglas de tiempo real y recetas paso a paso. Puedes compartir este repo y pedirle a tu agente de IA instrucciones directas como:
- *"Agrega un preset de Gojira en Drop C con distorsión apretada"*
- *"Agrega un pedal de Octaver en Pre-FX y expón sus parámetros en el VST3"*

---

## Releases Automáticos (GitHub Actions)

Al crear y subir un tag de versión (por ejemplo `git tag v0.1.0 && git push origin v0.1.0`), el workflow [.github/workflows/release.yml](.github/workflows/release.yml) compila y publica automáticamente los binarios standalone + `FreeFX.vst3` + `FreeFX.clap` para **macOS (Apple Silicon)** y **Linux (x86_64)**.
