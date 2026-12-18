use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, SampleFormat, SampleRate, Stream, StreamConfig};
use freefx_dsp::{GuitarChain, MeterSnapshot, RigParams};
use rtrb::RingBuffer;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("No input audio device found")]
    NoInputDevice,
    #[error("No output audio device found")]
    NoOutputDevice,
    #[error("Audio device error: {0}")]
    Device(String),
    #[error("Stream build error: {0}")]
    BuildStream(String),
    #[error("Stream play error: {0}")]
    PlayStream(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputChannelMode {
    /// Channel 1 (e.g., Mic/Line 1 on Behringer UM2)
    Channel1,
    /// Channel 2 (e.g., Inst 2 Hi-Z guitar input on Behringer UM2)
    Channel2,
    /// Mono sum of Channel 1 + Channel 2
    StereoSum,
}

impl InputChannelMode {
    pub const ALL: [InputChannelMode; 3] = [
        InputChannelMode::Channel1,
        InputChannelMode::Channel2,
        InputChannelMode::StereoSum,
    ];

    pub fn label(self) -> &'static str {
        match self {
            InputChannelMode::Channel1 => "Channel 1 (Left / Mic-Line)",
            InputChannelMode::Channel2 => "Channel 2 (Right / Inst Hi-Z)",
            InputChannelMode::StereoSum => "Stereo Sum (Ch 1 + Ch 2)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutputChannelMode {
    /// Standard Stereo Out (Ch 1 = Left, Ch 2 = Right)
    Stereo12,
    /// Mono sum sent only to Output 1 (Left)
    MonoCh1,
    /// Mono sum sent only to Output 2 (Right)
    MonoCh2,
    /// Mono sum duplicated to both Output 1 & 2
    DualMono,
    /// Stereo Out on Channels 3 & 4 (for 4+ channel audio interfaces)
    Stereo34,
}

impl OutputChannelMode {
    pub const ALL: [OutputChannelMode; 5] = [
        OutputChannelMode::Stereo12,
        OutputChannelMode::MonoCh1,
        OutputChannelMode::MonoCh2,
        OutputChannelMode::DualMono,
        OutputChannelMode::Stereo34,
    ];

    pub fn label(self) -> &'static str {
        match self {
            OutputChannelMode::Stereo12 => "Stereo (Output 1 & 2)",
            OutputChannelMode::MonoCh1 => "Mono Left (Output 1 only)",
            OutputChannelMode::MonoCh2 => "Mono Right (Output 2 only)",
            OutputChannelMode::DualMono => "Dual Mono (Sum to Out 1 & 2)",
            OutputChannelMode::Stereo34 => "Stereo (Output 3 & 4)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioConfig {
    pub input_device: Option<String>,
    pub output_device: Option<String>,
    pub input_channel: InputChannelMode,
    pub output_channel: OutputChannelMode,
    pub sample_rate: u32,
    pub buffer_size: u32,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            input_device: None,
            output_device: None,
            // Default to Channel 2 if available, or falls back gracefully to Ch 1 on mono devices
            input_channel: InputChannelMode::Channel2,
            output_channel: OutputChannelMode::Stereo12,
            sample_rate: 48_000,
            buffer_size: 128,
        }
    }
}

impl AudioConfig {
    /// Estimated round-trip latency in milliseconds (input buffer + output buffer).
    pub fn estimated_latency_ms(&self) -> f32 {
        if self.sample_rate == 0 {
            return 0.0;
        }
        (self.buffer_size as f32 * 2.0) / (self.sample_rate as f32) * 1000.0
    }
}

#[derive(Debug, Clone)]
pub struct AudioDeviceInfo {
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Default)]
pub struct AvailableDevices {
    pub inputs: Vec<AudioDeviceInfo>,
    pub outputs: Vec<AudioDeviceInfo>,
}

pub fn list_audio_devices() -> AvailableDevices {
    let host = cpal::default_host();
    let default_in = host
        .default_input_device()
        .and_then(|d| d.name().ok());
    let default_out = host
        .default_output_device()
        .and_then(|d| d.name().ok());

    let inputs = host
        .input_devices()
        .map(|devs| {
            devs.filter_map(|d| d.name().ok())
                .map(|name| AudioDeviceInfo {
                    is_default: default_in.as_deref() == Some(name.as_str()),
                    name,
                })
                .collect()
        })
        .unwrap_or_default();

    let outputs = host
        .output_devices()
        .map(|devs| {
            devs.filter_map(|d| d.name().ok())
                .map(|name| AudioDeviceInfo {
                    is_default: default_out.as_deref() == Some(name.as_str()),
                    name,
                })
                .collect()
        })
        .unwrap_or_default();

    AvailableDevices { inputs, outputs }
}

/// Simple Karplus-Strong plucked guitar string synth for testing presets without a guitar plugged in.
struct DemoPluck {
    buf: Vec<f32>,
    idx: usize,
    countdown: usize,
    note_idx: usize,
    sample_rate: f32,
    rng: u32,
}

impl DemoPluck {
    fn new(sample_rate: f32) -> Self {
        Self {
            buf: vec![0.0; 1024],
            idx: 0,
            countdown: 0,
            note_idx: 0,
            sample_rate,
            rng: 0x1234_5678,
        }
    }

    fn next_rand(&mut self) -> f32 {
        // Xorshift32
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        ((x as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }

    fn trigger(&mut self, freq_hz: f32) {
        let len = ((self.sample_rate / freq_hz) as usize).clamp(32, 2048);
        self.buf.resize(len, 0.0);
        for i in 0..len {
            self.buf[i] = self.next_rand() * 0.45;
        }
        self.idx = 0;
    }

    fn next_sample(&mut self) -> f32 {
        const RIFF_FREQS: [f32; 8] = [
            82.41,  // E2
            110.00, // A2
            146.83, // D3
            196.00, // G3
            164.81, // E3
            146.83, // D3
            123.47, // B2
            110.00, // A2
        ];
        if self.countdown == 0 {
            let freq = RIFF_FREQS[self.note_idx % RIFF_FREQS.len()];
            self.note_idx = self.note_idx.wrapping_add(1);
            self.trigger(freq);
            self.countdown = (self.sample_rate * 0.55) as usize;
        }
        self.countdown -= 1;

        let len = self.buf.len();
        let next_idx = (self.idx + 1) % len;
        let out = self.buf[self.idx];
        // Classic KS low-pass averaging
        self.buf[self.idx] = 0.996 * 0.5 * (out + self.buf[next_idx]);
        self.idx = next_idx;
        out
    }
}

pub struct AudioEngine {
    config: AudioConfig,
    params: Arc<Mutex<RigParams>>,
    meters: Arc<Mutex<MeterSnapshot>>,
    demo_mode: Arc<AtomicBool>,
    _in_stream: Option<Stream>,
    _out_stream: Option<Stream>,
    active_sample_rate: u32,
    status_message: String,
    is_running: bool,
}

impl AudioEngine {
    pub fn new(initial_params: RigParams, config: AudioConfig) -> Self {
        let mut engine = Self {
            config,
            params: Arc::new(Mutex::new(initial_params)),
            meters: Arc::new(Mutex::new(MeterSnapshot::default())),
            demo_mode: Arc::new(AtomicBool::new(false)),
            _in_stream: None,
            _out_stream: None,
            active_sample_rate: 48_000,
            status_message: "Stopped".into(),
            is_running: false,
        };
        if let Err(err) = engine.restart() {
            engine.status_message = format!("Audio inactive: {err}");
        }
        engine
    }

    pub fn config(&self) -> &AudioConfig {
        &self.config
    }

    pub fn active_sample_rate(&self) -> u32 {
        self.active_sample_rate
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    pub fn status_message(&self) -> &str {
        &self.status_message
    }

    pub fn set_demo_mode(&self, enabled: bool) {
        self.demo_mode.store(enabled, Ordering::Relaxed);
    }

    pub fn demo_mode(&self) -> bool {
        self.demo_mode.load(Ordering::Relaxed)
    }

    pub fn update_params(&self, new_params: &RigParams) {
        if let Ok(mut guard) = self.params.lock() {
            *guard = new_params.clone();
        }
    }

    pub fn meters(&self) -> MeterSnapshot {
        self.meters
            .lock()
            .map(|g| *g)
            .unwrap_or_default()
    }

    pub fn apply_config(&mut self, config: AudioConfig) -> Result<(), AudioError> {
        self.config = config;
        self.restart()
    }

    pub fn restart(&mut self) -> Result<(), AudioError> {
        // Drop existing streams cleanly first
        self._in_stream = None;
        self._out_stream = None;
        self.is_running = false;

        let host = cpal::default_host();

        let in_device = if let Some(ref name) = self.config.input_device {
            host.input_devices()
                .map_err(|e| AudioError::Device(e.to_string()))?
                .find(|d| d.name().ok().as_deref() == Some(name.as_str()))
                .or_else(|| host.default_input_device())
        } else {
            host.default_input_device()
        };

        let out_device = if let Some(ref name) = self.config.output_device {
            host.output_devices()
                .map_err(|e| AudioError::Device(e.to_string()))?
                .find(|d| d.name().ok().as_deref() == Some(name.as_str()))
                .or_else(|| host.default_output_device())
        } else {
            host.default_output_device()
        }
        .ok_or(AudioError::NoOutputDevice)?;

        let out_default = out_device
            .default_output_config()
            .map_err(|e| AudioError::Device(e.to_string()))?;

        // Choose requested sample rate if supported, else fallback to device default
        let desired_sr = SampleRate(self.config.sample_rate);
        let out_supported = out_device
            .supported_output_configs()
            .ok()
            .and_then(|mut configs| {
                configs.find(|c| {
                    c.sample_format() == SampleFormat::F32
                        && desired_sr >= c.min_sample_rate()
                        && desired_sr <= c.max_sample_rate()
                })
            });

        let sample_rate = if out_supported.is_some() {
            self.config.sample_rate
        } else {
            out_default.sample_rate().0
        };
        self.active_sample_rate = sample_rate;

        let out_channels = out_default.channels().max(1);
        let out_config = StreamConfig {
            channels: out_channels,
            sample_rate: SampleRate(sample_rate),
            buffer_size: BufferSize::Fixed(self.config.buffer_size),
        };

        // Lock-free ring buffer between input callback and output callback
        let ring_capacity = (self.config.buffer_size as usize * 8).max(4096);
        let mut consumer_opt: Option<rtrb::Consumer<f32>> = None;

        // Input stream (optional so demo mode still works even if no mic/interface is attached)
        let mut in_name = String::from("None");
        if let Some(in_dev) = in_device {
            in_name = in_dev.name().unwrap_or_else(|_| "Input".into());
            if let Ok(in_default) = in_dev.default_input_config() {
                let in_channels = in_default.channels() as usize;
                let primary_cfg = StreamConfig {
                    channels: in_default.channels(),
                    sample_rate: SampleRate(sample_rate),
                    buffer_size: BufferSize::Fixed(self.config.buffer_size),
                };
                let fallback_cfg: StreamConfig = in_default.into();
                let ch_mode = self.config.input_channel;

                let try_build_input = |cfg: &StreamConfig| {
                    let (mut producer, consumer) = RingBuffer::<f32>::new(ring_capacity);
                    let err_fn = |err| log::error!("Input stream error: {err}");
                    let stream = in_dev.build_input_stream(
                        cfg,
                        move |data: &[f32], _: &cpal::InputCallbackInfo| {
                            for frame in data.chunks(in_channels.max(1)) {
                                let sample = match ch_mode {
                                    InputChannelMode::Channel1 => frame[0],
                                    InputChannelMode::Channel2 => {
                                        if frame.len() > 1 {
                                            frame[1]
                                        } else {
                                            frame[0]
                                        }
                                    }
                                    InputChannelMode::StereoSum => {
                                        if frame.len() > 1 {
                                            0.5 * (frame[0] + frame[1])
                                        } else {
                                            frame[0]
                                        }
                                    }
                                };
                                let _ = producer.push(sample);
                            }
                        },
                        err_fn,
                        None,
                    );
                    stream.map(|s| (s, consumer))
                };

                let built = try_build_input(&primary_cfg).or_else(|e| {
                    log::warn!("Primary input config failed ({e}), retrying device default");
                    try_build_input(&fallback_cfg)
                });

                match built {
                    Ok((stream, consumer)) => {
                        if let Err(e) = stream.play() {
                            log::warn!("Could not start input stream: {e}");
                        } else {
                            self._in_stream = Some(stream);
                            consumer_opt = Some(consumer);
                        }
                    }
                    Err(e) => {
                        log::warn!("Could not build input stream: {e}");
                    }
                }
            }
        }

        let (_, dummy_consumer) = RingBuffer::<f32>::new(16);
        let mut consumer = consumer_opt.unwrap_or(dummy_consumer);

        // Output stream + DSP Processing
        let params_arc = Arc::clone(&self.params);
        let meters_arc = Arc::clone(&self.meters);
        let demo_arc = Arc::clone(&self.demo_mode);
        let mut chain = GuitarChain::new(sample_rate as f32);
        let mut local_params = params_arc
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();
        let mut demo_pluck = DemoPluck::new(sample_rate as f32);
        let out_ch = out_channels as usize;
        let out_mode = self.config.output_channel;

        let err_fn = |err| log::error!("Output stream error: {err}");
        let out_stream = out_device
            .build_output_stream(
                &out_config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    // Non-blocking parameter sync on audio thread
                    if let Ok(guard) = params_arc.try_lock() {
                        local_params = guard.clone();
                    }

                    let use_demo = demo_arc.load(Ordering::Relaxed);

                    // Prevent excessive ring buffer drift (keep latency low)
                    let max_queued = (sample_rate as usize / 25).max(512);
                    while consumer.slots() > max_queued {
                        let _ = consumer.pop();
                    }

                    for frame in data.chunks_mut(out_ch) {
                        let mono_in = if use_demo {
                            // Drain live input so ring doesn't stall
                            let _ = consumer.pop();
                            demo_pluck.next_sample()
                        } else {
                            consumer.pop().unwrap_or(0.0)
                        };

                        let (l, r) = chain.process_sample(mono_in, &local_params);
                        for s in frame.iter_mut() {
                            *s = 0.0;
                        }
                        let mono = 0.5 * (l + r);
                        match out_mode {
                            OutputChannelMode::Stereo12 => {
                                if frame.len() >= 2 {
                                    frame[0] = l;
                                    frame[1] = r;
                                } else if !frame.is_empty() {
                                    frame[0] = mono;
                                }
                            }
                            OutputChannelMode::MonoCh1 => {
                                if !frame.is_empty() {
                                    frame[0] = mono;
                                }
                            }
                            OutputChannelMode::MonoCh2 => {
                                if frame.len() >= 2 {
                                    frame[1] = mono;
                                } else if !frame.is_empty() {
                                    frame[0] = mono;
                                }
                            }
                            OutputChannelMode::DualMono => {
                                if frame.len() >= 2 {
                                    frame[0] = mono;
                                    frame[1] = mono;
                                } else if !frame.is_empty() {
                                    frame[0] = mono;
                                }
                            }
                            OutputChannelMode::Stereo34 => {
                                if frame.len() >= 4 {
                                    frame[2] = l;
                                    frame[3] = r;
                                } else if frame.len() >= 2 {
                                    frame[0] = l;
                                    frame[1] = r;
                                } else if !frame.is_empty() {
                                    frame[0] = mono;
                                }
                            }
                        }
                    }

                    // Non-blocking meter/tuner snapshot publish
                    if let Ok(mut m) = meters_arc.try_lock() {
                        *m = chain.meters();
                    }
                },
                err_fn,
                None,
            )
            .map_err(|e| AudioError::BuildStream(e.to_string()))?;

        out_stream
            .play()
            .map_err(|e| AudioError::PlayStream(e.to_string()))?;

        let out_name = out_device.name().unwrap_or_else(|_| "Output".into());
        self._out_stream = Some(out_stream);
        self.is_running = true;
        self.status_message = format!(
            "Active • In: {in_name} → Out: {out_name} • {} Hz / {} smp (~{:.1} ms)",
            sample_rate,
            self.config.buffer_size,
            self.config.estimated_latency_ms()
        );

        Ok(())
    }
}
