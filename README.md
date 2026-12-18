# FreeFX — Guitar Amp & FX Suite (Rust)

**FreeFX** es una suite de amplificadores y efectos de guitarra eléctrica de baja latencia escrita en **Rust** para **macOS** y **Linux**, inspirada en suites modernas como *Neural DSP Archetype*.

## Características Principales

- **Cadena de señal en tiempo real (DSP lock-free)**:
  - **Input Stage, Transpose & Noise Gate**: Ganancia de entrada, **Transpose (-12 a +12 semitonos)** estilo Neural DSP para cambiar de afinación al vuelo, puerta de ruido suave y selector de canal de entrada (**Ch 1 / Ch 2 / Stereo**) y de salida (**Stereo 1&2 / Mono L / Mono R / Dual Mono / Stereo 3&4**).
  - **Afinador Cromático (Tuner)**: Detección de pitch en tiempo real (algoritmo YIN), indicador visual de afinación en cents, modo *Mute* y calibración de referencia (`A4 = 440 Hz`).
  - **Pre-FX (Stompboxes)**:
    - **Compressor** (Sustain, Attack, Mix, Level)
    - **Overdrive** estilo Tube Screamer (Drive, Tone, Level)
    - **Fuzz / Distortion** asimétrico (Gain, Tone, Level)
  - **Amplificadores (3 modelos)**:
    - **Clean** (American Clean / Twin — alto headroom, compresión cálida)
    - **Crunch** (British Plexi — medios presentes y saturación dinámica)
    - **High Gain** (Modern Lead / 5150 — múltiples etapas de ganancia, graves ajustados)
    - Controles completos: `Gain`, `Bass`, `Mid`, `Treble`, `Presence`, `Master`.
  - **Simulador de Gabinete (Cab Sim)**:
    - 4 modelos de gabinete (`4x12 Modern V30`, `2x12 Vintage Open`, `1x12 Tweed`, `4x12 Greenback`), control de micrófono/brillo (`Mic Position / Air`) y filtros `Low Cut` / `High Cut`.
  - **Ecualizador Gráfico de 9 Bandas**: `63Hz`, `125Hz`, `250Hz`, `500Hz`, `1kHz`, `2kHz`, `4kHz`, `8kHz`, `16kHz`.
  - **Post-FX (Modulación y Tiempo)**:
    - **Chorus** estéreo (Rate, Depth, Mix)
    - **Phaser** de 4 etapas (Rate, Depth, Feedback, Mix)
    - **Synth Slicer / Tremolo** sincronizado a BPM en semicorcheas (ideal para *Map of the Problematique*)
    - **Stereo Delay** con Ping-Pong (Time ms, Feedback, Tone, Mix)
    - **Stereo Reverb** (Decay, Damping, Mix)
  - **Presets**: 6 presets de fábrica (incluyendo **Muse - Map of the Problematique**) + guardado/carga en JSON.
- **Plugin DAW nativo (VST3 y CLAP para Reaper / Ableton / Bitwig / Ardour)**:
  - Crate `freefx-plugin` construido con `nih-plug` reutilizando 100% el motor `freefx-dsp`, listo para empaquetar como `.vst3` y `.clap`.
- **Motor de Audio Multiplataforma (`cpal` + `rtrb`)**:
  - Soporte nativo para **CoreAudio (macOS)** y **ALSA / JACK / PipeWire (Linux)**.
  - Selección independiente de dispositivo de entrada y salida, tamaño de buffer (`64`, `128`, `256`, `512`, `1024`), frecuencia de muestreo (`44.1 kHz`, `48 kHz`, `96 kHz`) y cálculo de latencia estimada en milisegundos.
- **Interfaz Gráfica Dark / Studio (`egui` / `eframe`)**:
  - Perillas rotativas interactivas con arrastre vertical y doble clic para resetear, LEDs de estado, vúmetros de entrada/salida, vista por secciones (Pre-FX, Amp, Cab, EQ, Post-FX), barra de presets, afinador modal y configuración de audio.

## Configuración Recomendada para Behringer U-Phoria UM2 (macOS)

1. Conecta tu guitarra en la entrada **INST 2** (jack 1/4") de la Behringer UM2.
2. En FreeFX, abre **Audio Settings** (ícono de engranaje en la barra superior):
   - **Input Device**: `USB Audio CODEC` (nombre estándar de la UM2 en macOS CoreAudio).
   - **Input Channel**: `Channel 2 (Inst / Hi-Z)`.
   - **Output Device**: `USB Audio CODEC` (si usas auriculares/monitores conectados a la UM2) o la salida de tu Mac Mini.
   - **Sample Rate**: `48000 Hz` (nativo de la UM2).
   - **Buffer Size**: `128` muestras (~5.3 ms round-trip) o `64` muestras (~2.7 ms) para latencia ultra baja.

## Arquitectura del Workspace

```
FreeFX/
├── crates/
│   ├── freefx-dsp/     # Motor DSP puro (Transpose, efectos, amps, cab sim, EQ, tuner, presets)
│   ├── freefx-audio/   # Motor de audio real-time (cpal + ring buffer lock-free)
│   ├── freefx-gui/     # Interfaz gráfica estilo Neural DSP (eframe/egui)
│   ├── freefx-app/     # Aplicación standalone de escritorio (Mac/Linux)
│   └── freefx-plugin/  # Plugin VST3 y CLAP para Reaper y otros DAWs (nih-plug)
├── xtask/              # Empaquetador automático de bundles .vst3 y .clap
├── bundler.toml
└── Cargo.toml
```

## Compilar y Ejecutar

```bash
# 1. Aplicación Standalone (modo release recomendado para baja latencia)
cargo run --release -p freefx-app

# 2. Compilar y empaquetar plugins VST3 y CLAP para Reaper
cargo run -p xtask -- bundle freefx-plugin --release

# 3. Instalar en Reaper (macOS)
cp -R target/bundled/FreeFX.vst3 ~/Library/Audio/Plug-Ins/VST3/
cp -R target/bundled/FreeFX.clap ~/Library/Audio/Plug-Ins/CLAP/

# 4. Instalar en Reaper (Linux)
mkdir -p ~/.vst3 ~/.clap
cp -R target/bundled/FreeFX.vst3 ~/.vst3/
cp -R target/bundled/FreeFX.clap ~/.clap/

# 5. Ejecutar pruebas unitarias del motor DSP
cargo test
```

### Dependencias en Linux
En Linux (Ubuntu/Debian), asegúrate de tener las librerías de desarrollo de ALSA y OpenGL:
```bash
sudo apt install libasound2-dev libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

## Roadmap

- [x] Arquitectura modular en Cargo Workspace
- [x] Motor DSP completo (Gate, Tuner YIN, Comp, OD, Fuzz, 3 Amps, Cab Sim, 9-Band EQ, Chorus, Phaser, Delay, Reverb)
- [x] Motor de audio CoreAudio/ALSA con selección de dispositivo, canal (UM2 Inst 2), buffer y sample rate
- [x] Interfaz gráfica estilo Neural DSP con perillas rotativas, vúmetros, afinador y gestor de presets
- [x] Exportación como plugin DAW (**CLAP / VST3**) reutilizando `freefx-dsp` con `nih-plug` para Reaper
- [x] Transpose (-12 a +12 semitonos), Slicer rítmico y preset *Muse - Map of the Problematique*
- [ ] Carga de Impulse Responses (`.wav`) externos mediante convolución FFT
- [ ] GUI embebida dentro del plugin VST3/CLAP (actualmente usa los controles nativos automatizables del DAW)
- [ ] Soporte MIDI (cambio de presets y control de pedal de expresión/wah)
