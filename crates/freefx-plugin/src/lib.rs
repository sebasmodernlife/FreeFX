use std::num::NonZeroU32;
use std::sync::Arc;

use freefx_dsp::{
    AmpModel, AmpParams, CabModel, CabParams, ChorusParams, CompressorParams, DelayParams,
    EqParams, FuzzParams, GateParams, GuitarChain, OverdriveParams, PhaserParams, ReverbParams,
    RigParams, SlicerParams,
};
use nih_plug::prelude::*;

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginAmpModel {
    #[name = "American Clean"]
    Clean,
    #[name = "British Crunch"]
    Crunch,
    #[name = "Modern High Gain"]
    HighGain,
}

impl From<PluginAmpModel> for AmpModel {
    fn from(m: PluginAmpModel) -> Self {
        match m {
            PluginAmpModel::Clean => AmpModel::Clean,
            PluginAmpModel::Crunch => AmpModel::Crunch,
            PluginAmpModel::HighGain => AmpModel::HighGain,
        }
    }
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginCabModel {
    #[name = "4x12 Modern V30"]
    Modern4x12V30,
    #[name = "2x12 Vintage Open"]
    Vintage2x12Open,
    #[name = "1x12 Tweed Combo"]
    Tweed1x12,
    #[name = "4x12 Greenback"]
    Greenback4x12,
}

impl From<PluginCabModel> for CabModel {
    fn from(m: PluginCabModel) -> Self {
        match m {
            PluginCabModel::Modern4x12V30 => CabModel::Modern4x12V30,
            PluginCabModel::Vintage2x12Open => CabModel::Vintage2x12Open,
            PluginCabModel::Tweed1x12 => CabModel::Tweed1x12,
            PluginCabModel::Greenback4x12 => CabModel::Greenback4x12,
        }
    }
}

#[derive(Params)]
pub struct FreeFxPluginParams {
    // Master / Input / Transpose
    #[id = "in_gain"]
    pub input_gain_db: FloatParam,
    #[id = "out_gain"]
    pub output_gain_db: FloatParam,
    #[id = "transpose"]
    pub transpose: IntParam,

    // Noise Gate
    #[id = "gate_on"]
    pub gate_enabled: BoolParam,
    #[id = "gate_thr"]
    pub gate_threshold_db: FloatParam,

    // Pre-FX: Compressor
    #[id = "comp_on"]
    pub comp_enabled: BoolParam,
    #[id = "comp_sus"]
    pub comp_sustain: FloatParam,
    #[id = "comp_mix"]
    pub comp_mix: FloatParam,

    // Pre-FX: Overdrive
    #[id = "od_on"]
    pub od_enabled: BoolParam,
    #[id = "od_drv"]
    pub od_drive: FloatParam,
    #[id = "od_tone"]
    pub od_tone: FloatParam,
    #[id = "od_lvl"]
    pub od_level: FloatParam,

    // Pre-FX: Fuzz
    #[id = "fuzz_on"]
    pub fuzz_enabled: BoolParam,
    #[id = "fuzz_gn"]
    pub fuzz_gain: FloatParam,
    #[id = "fuzz_tn"]
    pub fuzz_tone: FloatParam,
    #[id = "fuzz_lv"]
    pub fuzz_level: FloatParam,

    // Amp Head
    #[id = "amp_on"]
    pub amp_enabled: BoolParam,
    #[id = "amp_mdl"]
    pub amp_model: EnumParam<PluginAmpModel>,
    #[id = "amp_gn"]
    pub amp_gain: FloatParam,
    #[id = "amp_bas"]
    pub amp_bass: FloatParam,
    #[id = "amp_mid"]
    pub amp_mid: FloatParam,
    #[id = "amp_trb"]
    pub amp_treble: FloatParam,
    #[id = "amp_prs"]
    pub amp_presence: FloatParam,
    #[id = "amp_mst"]
    pub amp_master: FloatParam,

    // Cabinet Sim
    #[id = "cab_on"]
    pub cab_enabled: BoolParam,
    #[id = "cab_mdl"]
    pub cab_model: EnumParam<PluginCabModel>,
    #[id = "cab_lc"]
    pub cab_low_cut_hz: FloatParam,
    #[id = "cab_hc"]
    pub cab_high_cut_hz: FloatParam,
    #[id = "cab_mic"]
    pub cab_mic_axis: FloatParam,
    #[id = "cab_lvl"]
    pub cab_level: FloatParam,

    // 9-Band EQ
    #[id = "eq_on"]
    pub eq_enabled: BoolParam,
    #[id = "eq_63"]
    pub eq_63: FloatParam,
    #[id = "eq_125"]
    pub eq_125: FloatParam,
    #[id = "eq_250"]
    pub eq_250: FloatParam,
    #[id = "eq_500"]
    pub eq_500: FloatParam,
    #[id = "eq_1k"]
    pub eq_1k: FloatParam,
    #[id = "eq_2k"]
    pub eq_2k: FloatParam,
    #[id = "eq_4k"]
    pub eq_4k: FloatParam,
    #[id = "eq_8k"]
    pub eq_8k: FloatParam,
    #[id = "eq_16k"]
    pub eq_16k: FloatParam,

    // Post-FX: Chorus
    #[id = "chr_on"]
    pub chorus_enabled: BoolParam,
    #[id = "chr_rt"]
    pub chorus_rate: FloatParam,
    #[id = "chr_dp"]
    pub chorus_depth: FloatParam,
    #[id = "chr_mx"]
    pub chorus_mix: FloatParam,

    // Post-FX: Phaser
    #[id = "phs_on"]
    pub phaser_enabled: BoolParam,
    #[id = "phs_rt"]
    pub phaser_rate: FloatParam,
    #[id = "phs_dp"]
    pub phaser_depth: FloatParam,
    #[id = "phs_fb"]
    pub phaser_feedback: FloatParam,
    #[id = "phs_mx"]
    pub phaser_mix: FloatParam,

    // Post-FX: Rhythmic Slicer / Tremolo
    #[id = "slc_on"]
    pub slicer_enabled: BoolParam,
    #[id = "slc_bpm"]
    pub slicer_bpm: FloatParam,
    #[id = "slc_dp"]
    pub slicer_depth: FloatParam,
    #[id = "slc_shp"]
    pub slicer_shape: FloatParam,

    // Post-FX: Stereo Delay
    #[id = "dly_on"]
    pub delay_enabled: BoolParam,
    #[id = "dly_ms"]
    pub delay_time_ms: FloatParam,
    #[id = "dly_fb"]
    pub delay_feedback: FloatParam,
    #[id = "dly_tn"]
    pub delay_tone: FloatParam,
    #[id = "dly_mx"]
    pub delay_mix: FloatParam,
    #[id = "dly_pp"]
    pub delay_ping_pong: BoolParam,

    // Post-FX: Stereo Reverb
    #[id = "rvb_on"]
    pub reverb_enabled: BoolParam,
    #[id = "rvb_dec"]
    pub reverb_decay: FloatParam,
    #[id = "rvb_dmp"]
    pub reverb_damping: FloatParam,
    #[id = "rvb_mx"]
    pub reverb_mix: FloatParam,
}

fn eq_band_param(name: &str) -> FloatParam {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -12.0, max: 12.0 }).with_unit(" dB")
}

impl Default for FreeFxPluginParams {
    fn default() -> Self {
        Self {
            input_gain_db: FloatParam::new(
                "Input Gain",
                0.0,
                FloatRange::Linear { min: -24.0, max: 24.0 },
            )
            .with_unit(" dB"),
            output_gain_db: FloatParam::new(
                "Output Gain",
                0.0,
                FloatRange::Linear { min: -24.0, max: 12.0 },
            )
            .with_unit(" dB"),
            transpose: IntParam::new("Transpose", 0, IntRange::Linear { min: -12, max: 12 })
                .with_unit(" st"),

            gate_enabled: BoolParam::new("Gate Active", true),
            gate_threshold_db: FloatParam::new(
                "Gate Threshold",
                -58.0,
                FloatRange::Linear { min: -90.0, max: -10.0 },
            )
            .with_unit(" dB"),

            comp_enabled: BoolParam::new("Compressor Active", false),
            comp_sustain: FloatParam::new("Comp Sustain", 0.4, FloatRange::Linear { min: 0.0, max: 1.0 }),
            comp_mix: FloatParam::new("Comp Mix", 0.75, FloatRange::Linear { min: 0.0, max: 1.0 }),

            od_enabled: BoolParam::new("Overdrive Active", true),
            od_drive: FloatParam::new("OD Drive", 0.35, FloatRange::Linear { min: 0.0, max: 1.0 }),
            od_tone: FloatParam::new("OD Tone", 0.62, FloatRange::Linear { min: 0.0, max: 1.0 }),
            od_level: FloatParam::new("OD Level", 0.72, FloatRange::Linear { min: 0.0, max: 1.0 }),

            fuzz_enabled: BoolParam::new("Fuzz Active", false),
            fuzz_gain: FloatParam::new("Fuzz Gain", 0.65, FloatRange::Linear { min: 0.0, max: 1.0 }),
            fuzz_tone: FloatParam::new("Fuzz Tone", 0.55, FloatRange::Linear { min: 0.0, max: 1.0 }),
            fuzz_level: FloatParam::new("Fuzz Level", 0.62, FloatRange::Linear { min: 0.0, max: 1.0 }),

            amp_enabled: BoolParam::new("Amp Active", true),
            amp_model: EnumParam::new("Amp Model", PluginAmpModel::Crunch),
            amp_gain: FloatParam::new("Amp Gain", 5.8, FloatRange::Linear { min: 0.0, max: 10.0 }),
            amp_bass: FloatParam::new("Amp Bass", 5.6, FloatRange::Linear { min: 0.0, max: 10.0 }),
            amp_mid: FloatParam::new("Amp Mid", 6.8, FloatRange::Linear { min: 0.0, max: 10.0 }),
            amp_treble: FloatParam::new("Amp Treble", 6.2, FloatRange::Linear { min: 0.0, max: 10.0 }),
            amp_presence: FloatParam::new("Amp Presence", 6.0, FloatRange::Linear { min: 0.0, max: 10.0 }),
            amp_master: FloatParam::new("Amp Master", 6.2, FloatRange::Linear { min: 0.0, max: 10.0 }),

            cab_enabled: BoolParam::new("Cab Active", true),
            cab_model: EnumParam::new("Cab Model", PluginCabModel::Greenback4x12),
            cab_low_cut_hz: FloatParam::new(
                "Cab Low Cut",
                80.0,
                FloatRange::Skewed {
                    min: 40.0,
                    max: 250.0,
                    factor: FloatRange::skew_factor(-1.0),
                },
            )
            .with_unit(" Hz"),
            cab_high_cut_hz: FloatParam::new(
                "Cab High Cut",
                7800.0,
                FloatRange::Skewed {
                    min: 3500.0,
                    max: 12000.0,
                    factor: FloatRange::skew_factor(-1.0),
                },
            )
            .with_unit(" Hz"),
            cab_mic_axis: FloatParam::new(
                "Cab Mic Axis",
                0.2,
                FloatRange::Linear { min: -1.0, max: 1.0 },
            ),
            cab_level: FloatParam::new("Cab Level", 0.75, FloatRange::Linear { min: 0.0, max: 1.0 }),

            eq_enabled: BoolParam::new("EQ Active", true),
            eq_63: eq_band_param("EQ 63 Hz"),
            eq_125: eq_band_param("EQ 125 Hz"),
            eq_250: eq_band_param("EQ 250 Hz"),
            eq_500: eq_band_param("EQ 500 Hz"),
            eq_1k: eq_band_param("EQ 1 kHz"),
            eq_2k: eq_band_param("EQ 2 kHz"),
            eq_4k: eq_band_param("EQ 4 kHz"),
            eq_8k: eq_band_param("EQ 8 kHz"),
            eq_16k: eq_band_param("EQ 16 kHz"),

            chorus_enabled: BoolParam::new("Chorus Active", false),
            chorus_rate: FloatParam::new("Chorus Rate", 0.8, FloatRange::Linear { min: 0.1, max: 6.0 })
                .with_unit(" Hz"),
            chorus_depth: FloatParam::new("Chorus Depth", 0.35, FloatRange::Linear { min: 0.0, max: 1.0 }),
            chorus_mix: FloatParam::new("Chorus Mix", 0.28, FloatRange::Linear { min: 0.0, max: 1.0 }),

            phaser_enabled: BoolParam::new("Phaser Active", false),
            phaser_rate: FloatParam::new("Phaser Rate", 0.5, FloatRange::Linear { min: 0.1, max: 5.0 })
                .with_unit(" Hz"),
            phaser_depth: FloatParam::new("Phaser Depth", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 }),
            phaser_feedback: FloatParam::new("Phaser Feedback", 0.35, FloatRange::Linear { min: 0.0, max: 0.85 }),
            phaser_mix: FloatParam::new("Phaser Mix", 0.3, FloatRange::Linear { min: 0.0, max: 1.0 }),

            slicer_enabled: BoolParam::new("Slicer Active", false),
            slicer_bpm: FloatParam::new("Slicer BPM", 125.0, FloatRange::Linear { min: 60.0, max: 220.0 })
                .with_unit(" BPM"),
            slicer_depth: FloatParam::new("Slicer Depth", 0.85, FloatRange::Linear { min: 0.0, max: 1.0 }),
            slicer_shape: FloatParam::new("Slicer Shape", 0.85, FloatRange::Linear { min: 0.0, max: 1.0 }),

            delay_enabled: BoolParam::new("Delay Active", false),
            delay_time_ms: FloatParam::new(
                "Delay Time",
                360.0,
                FloatRange::Linear { min: 40.0, max: 1500.0 },
            )
            .with_unit(" ms"),
            delay_feedback: FloatParam::new("Delay Feedback", 0.3, FloatRange::Linear { min: 0.0, max: 0.88 }),
            delay_tone: FloatParam::new("Delay Tone", 0.55, FloatRange::Linear { min: 0.0, max: 1.0 }),
            delay_mix: FloatParam::new("Delay Mix", 0.22, FloatRange::Linear { min: 0.0, max: 1.0 }),
            delay_ping_pong: BoolParam::new("Delay Ping-Pong", true),

            reverb_enabled: BoolParam::new("Reverb Active", true),
            reverb_decay: FloatParam::new("Reverb Decay", 0.45, FloatRange::Linear { min: 0.0, max: 1.0 }),
            reverb_damping: FloatParam::new("Reverb Damping", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 }),
            reverb_mix: FloatParam::new("Reverb Mix", 0.18, FloatRange::Linear { min: 0.0, max: 1.0 }),
        }
    }
}

impl FreeFxPluginParams {
    fn snapshot(&self) -> RigParams {
        RigParams {
            input_gain_db: self.input_gain_db.value(),
            output_gain_db: self.output_gain_db.value(),
            transpose_semitones: self.transpose.value(),
            tuner_mute: false,
            tuner_ref_hz: 440.0,
            gate: GateParams {
                enabled: self.gate_enabled.value(),
                threshold_db: self.gate_threshold_db.value(),
            },
            compressor: CompressorParams {
                enabled: self.comp_enabled.value(),
                sustain: self.comp_sustain.value(),
                attack: 0.35,
                mix: self.comp_mix.value(),
                level: 0.65,
            },
            overdrive: OverdriveParams {
                enabled: self.od_enabled.value(),
                drive: self.od_drive.value(),
                tone: self.od_tone.value(),
                level: self.od_level.value(),
            },
            fuzz: FuzzParams {
                enabled: self.fuzz_enabled.value(),
                gain: self.fuzz_gain.value(),
                tone: self.fuzz_tone.value(),
                level: self.fuzz_level.value(),
            },
            amp: AmpParams {
                enabled: self.amp_enabled.value(),
                model: self.amp_model.value().into(),
                gain: self.amp_gain.value(),
                bass: self.amp_bass.value(),
                mid: self.amp_mid.value(),
                treble: self.amp_treble.value(),
                presence: self.amp_presence.value(),
                master: self.amp_master.value(),
            },
            cab: CabParams {
                enabled: self.cab_enabled.value(),
                model: self.cab_model.value().into(),
                low_cut_hz: self.cab_low_cut_hz.value(),
                high_cut_hz: self.cab_high_cut_hz.value(),
                mic_axis: self.cab_mic_axis.value(),
                level: self.cab_level.value(),
            },
            eq: EqParams {
                enabled: self.eq_enabled.value(),
                bands_db: [
                    self.eq_63.value(),
                    self.eq_125.value(),
                    self.eq_250.value(),
                    self.eq_500.value(),
                    self.eq_1k.value(),
                    self.eq_2k.value(),
                    self.eq_4k.value(),
                    self.eq_8k.value(),
                    self.eq_16k.value(),
                ],
            },
            chorus: ChorusParams {
                enabled: self.chorus_enabled.value(),
                rate_hz: self.chorus_rate.value(),
                depth: self.chorus_depth.value(),
                mix: self.chorus_mix.value(),
            },
            phaser: PhaserParams {
                enabled: self.phaser_enabled.value(),
                rate_hz: self.phaser_rate.value(),
                depth: self.phaser_depth.value(),
                feedback: self.phaser_feedback.value(),
                mix: self.phaser_mix.value(),
            },
            slicer: SlicerParams {
                enabled: self.slicer_enabled.value(),
                bpm: self.slicer_bpm.value(),
                depth: self.slicer_depth.value(),
                shape: self.slicer_shape.value(),
            },
            delay: DelayParams {
                enabled: self.delay_enabled.value(),
                time_ms: self.delay_time_ms.value(),
                feedback: self.delay_feedback.value(),
                tone: self.delay_tone.value(),
                mix: self.delay_mix.value(),
                ping_pong: self.delay_ping_pong.value(),
            },
            reverb: ReverbParams {
                enabled: self.reverb_enabled.value(),
                decay: self.reverb_decay.value(),
                damping: self.reverb_damping.value(),
                mix: self.reverb_mix.value(),
            },
        }
    }
}

pub struct FreeFxPlugin {
    params: Arc<FreeFxPluginParams>,
    chain: GuitarChain,
}

impl Default for FreeFxPlugin {
    fn default() -> Self {
        Self {
            params: Arc::new(FreeFxPluginParams::default()),
            chain: GuitarChain::new(48_000.0),
        }
    }
}

impl Plugin for FreeFxPlugin {
    const NAME: &'static str = "FreeFX Guitar Suite";
    const VENDOR: &'static str = "FreeFX Audio";
    const URL: &'static str = "https://github.com/sebasmodernlife/FreeFX";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        // Stereo in -> Stereo out (standard DAW track)
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        // Mono in -> Stereo out (guitar DI track in Reaper!)
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
    ];

    const SAMPLE_ACCURATE_AUTOMATION: bool = false;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.chain.set_sample_rate(buffer_config.sample_rate);
        true
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let rig = self.params.snapshot();
        for mut channel_samples in buffer.iter_samples() {
            let num_ch = channel_samples.len();
            if num_ch == 0 {
                continue;
            }
            let mono_in = if num_ch >= 2 {
                let l = *channel_samples.get_mut(0).unwrap();
                let r = *channel_samples.get_mut(1).unwrap();
                0.5 * (l + r)
            } else {
                *channel_samples.get_mut(0).unwrap()
            };

            let (out_l, out_r) = self.chain.process_sample(mono_in, &rig);
            if num_ch >= 2 {
                *channel_samples.get_mut(0).unwrap() = out_l;
                *channel_samples.get_mut(1).unwrap() = out_r;
            } else {
                *channel_samples.get_mut(0).unwrap() = 0.5 * (out_l + out_r);
            }
        }

        ProcessStatus::Normal
    }
}

impl ClapPlugin for FreeFxPlugin {
    const CLAP_ID: &'static str = "com.freefx.guitar-suite";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Open-source Guitar Amp & FX Suite in Rust");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Stereo,
        ClapFeature::Distortion,
        ClapFeature::MultiEffects,
    ];
}

impl Vst3Plugin for FreeFxPlugin {
    const VST3_CLASS_ID: [u8; 16] = *b"FreeFXGuitarSuit";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Fx,
        Vst3SubCategory::Distortion,
        Vst3SubCategory::Stereo,
    ];
}

nih_export_clap!(FreeFxPlugin);
nih_export_vst3!(FreeFxPlugin);
