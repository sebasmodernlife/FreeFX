use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AmpModel {
    Clean,
    Crunch,
    HighGain,
}

impl AmpModel {
    pub const ALL: [AmpModel; 3] = [AmpModel::Clean, AmpModel::Crunch, AmpModel::HighGain];

    pub fn label(self) -> &'static str {
        match self {
            AmpModel::Clean => "American Clean",
            AmpModel::Crunch => "British Crunch",
            AmpModel::HighGain => "Modern High Gain",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            AmpModel::Clean => "PRISTINE HEADROOM & WARM BREAKUP",
            AmpModel::Crunch => "PLEXI MID-RANGE PUNCH & DYNAMICS",
            AmpModel::HighGain => "5150 / MODERN TIGHT SATURATION",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CabModel {
    Modern4x12V30,
    Vintage2x12Open,
    Tweed1x12,
    Greenback4x12,
}

impl CabModel {
    pub const ALL: [CabModel; 4] = [
        CabModel::Modern4x12V30,
        CabModel::Vintage2x12Open,
        CabModel::Tweed1x12,
        CabModel::Greenback4x12,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CabModel::Modern4x12V30 => "4x12 Modern V30",
            CabModel::Vintage2x12Open => "2x12 Vintage Open",
            CabModel::Tweed1x12 => "1x12 Tweed Combo",
            CabModel::Greenback4x12 => "4x12 British Greenback",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GateParams {
    pub enabled: bool,
    /// Threshold in dB (-90.0 to -10.0)
    pub threshold_db: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompressorParams {
    pub enabled: bool,
    /// 0.0 to 1.0
    pub sustain: f32,
    /// 0.0 to 1.0 (fast to slow)
    pub attack: f32,
    /// 0.0 to 1.0
    pub mix: f32,
    /// 0.0 to 1.0
    pub level: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OverdriveParams {
    pub enabled: bool,
    /// 0.0 to 1.0
    pub drive: f32,
    /// 0.0 to 1.0
    pub tone: f32,
    /// 0.0 to 1.0
    pub level: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuzzParams {
    pub enabled: bool,
    /// 0.0 to 1.0
    pub gain: f32,
    /// 0.0 to 1.0
    pub tone: f32,
    /// 0.0 to 1.0
    pub level: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmpParams {
    pub enabled: bool,
    pub model: AmpModel,
    /// All knobs 0.0 to 10.0 (like real amp faceplates)
    pub gain: f32,
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    pub presence: f32,
    pub master: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CabParams {
    pub enabled: bool,
    pub model: CabModel,
    /// Low cut in Hz (40.0 to 250.0)
    pub low_cut_hz: f32,
    /// High cut in Hz (3500.0 to 12000.0)
    pub high_cut_hz: f32,
    /// Mic axis brightness (-1.0 dark/off-axis to +1.0 bright/on-axis)
    pub mic_axis: f32,
    /// Output level 0.0 to 1.0
    pub level: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EqParams {
    pub enabled: bool,
    /// 9 bands in dB (-12.0 to +12.0): 63, 125, 250, 500, 1k, 2k, 4k, 8k, 16k
    pub bands_db: [f32; 9],
}

pub const EQ_BAND_FREQS: [f32; 9] = [
    63.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

pub const EQ_BAND_LABELS: [&str; 9] = [
    "63", "125", "250", "500", "1K", "2K", "4K", "8K", "16K",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChorusParams {
    pub enabled: bool,
    /// Rate in Hz (0.1 to 6.0)
    pub rate_hz: f32,
    /// Depth 0.0 to 1.0
    pub depth: f32,
    /// Mix 0.0 to 1.0
    pub mix: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhaserParams {
    pub enabled: bool,
    /// Rate in Hz (0.1 to 5.0)
    pub rate_hz: f32,
    /// Depth 0.0 to 1.0
    pub depth: f32,
    /// Feedback 0.0 to 0.85
    pub feedback: f32,
    /// Mix 0.0 to 1.0
    pub mix: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DelayParams {
    pub enabled: bool,
    /// Delay time in ms (40.0 to 1500.0)
    pub time_ms: f32,
    /// Feedback 0.0 to 0.88
    pub feedback: f32,
    /// Tone/Damping 0.0 (dark tape) to 1.0 (digital bright)
    pub tone: f32,
    /// Mix 0.0 to 1.0
    pub mix: f32,
    /// Ping-Pong stereo bouncing
    pub ping_pong: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReverbParams {
    pub enabled: bool,
    /// Room size / decay 0.0 to 1.0
    pub decay: f32,
    /// High-frequency damping 0.0 to 1.0
    pub damping: f32,
    /// Wet/Dry mix 0.0 to 1.0
    pub mix: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlicerParams {
    pub enabled: bool,
    /// Tempo in BPM (60.0 to 220.0), triggers 16th-note rhythmic gate/tremolo
    pub bpm: f32,
    /// Modulation depth 0.0 to 1.0
    pub depth: f32,
    /// Wave shape: 0.0 = smooth sine tremolo, 1.0 = sharp rhythmic synth slicer
    pub shape: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigParams {
    pub input_gain_db: f32,
    pub output_gain_db: f32,
    /// Neural DSP-style Transpose pitch shift in semitones (-12 to +12)
    pub transpose_semitones: i32,
    pub tuner_mute: bool,
    pub tuner_ref_hz: f32,
    pub gate: GateParams,
    pub compressor: CompressorParams,
    pub overdrive: OverdriveParams,
    pub fuzz: FuzzParams,
    pub amp: AmpParams,
    pub cab: CabParams,
    pub eq: EqParams,
    pub chorus: ChorusParams,
    pub phaser: PhaserParams,
    pub slicer: SlicerParams,
    pub delay: DelayParams,
    pub reverb: ReverbParams,
}

impl Default for RigParams {
    fn default() -> Self {
        Self::preset_british_crunch()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub category: String,
    pub params: RigParams,
}

impl RigParams {
    pub fn preset_crystal_clean() -> Self {
        Self {
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            transpose_semitones: 0,
            tuner_mute: false,
            tuner_ref_hz: 440.0,
            gate: GateParams {
                enabled: true,
                threshold_db: -65.0,
            },
            compressor: CompressorParams {
                enabled: true,
                sustain: 0.35,
                attack: 0.4,
                mix: 0.7,
                level: 0.6,
            },
            overdrive: OverdriveParams {
                enabled: false,
                drive: 0.25,
                tone: 0.55,
                level: 0.65,
            },
            fuzz: FuzzParams {
                enabled: false,
                gain: 0.6,
                tone: 0.5,
                level: 0.5,
            },
            amp: AmpParams {
                enabled: true,
                model: AmpModel::Clean,
                gain: 3.2,
                bass: 5.5,
                mid: 4.8,
                treble: 6.4,
                presence: 5.8,
                master: 6.5,
            },
            cab: CabParams {
                enabled: true,
                model: CabModel::Vintage2x12Open,
                low_cut_hz: 70.0,
                high_cut_hz: 9500.0,
                mic_axis: 0.15,
                level: 0.75,
            },
            eq: EqParams {
                enabled: true,
                bands_db: [0.0, 1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 1.0, 0.0],
            },
            chorus: ChorusParams {
                enabled: true,
                rate_hz: 0.8,
                depth: 0.35,
                mix: 0.28,
            },
            phaser: PhaserParams {
                enabled: false,
                rate_hz: 0.6,
                depth: 0.5,
                feedback: 0.35,
                mix: 0.3,
            },
            slicer: SlicerParams {
                enabled: false,
                bpm: 120.0,
                depth: 0.7,
                shape: 0.5,
            },
            delay: DelayParams {
                enabled: true,
                time_ms: 420.0,
                feedback: 0.28,
                tone: 0.55,
                mix: 0.22,
                ping_pong: true,
            },
            reverb: ReverbParams {
                enabled: true,
                decay: 0.58,
                damping: 0.45,
                mix: 0.26,
            },
        }
    }

    pub fn preset_british_crunch() -> Self {
        Self {
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            transpose_semitones: 0,
            tuner_mute: false,
            tuner_ref_hz: 440.0,
            gate: GateParams {
                enabled: true,
                threshold_db: -58.0,
            },
            compressor: CompressorParams {
                enabled: false,
                sustain: 0.4,
                attack: 0.35,
                mix: 0.8,
                level: 0.6,
            },
            overdrive: OverdriveParams {
                enabled: true,
                drive: 0.35,
                tone: 0.62,
                level: 0.72,
            },
            fuzz: FuzzParams {
                enabled: false,
                gain: 0.7,
                tone: 0.5,
                level: 0.5,
            },
            amp: AmpParams {
                enabled: true,
                model: AmpModel::Crunch,
                gain: 5.8,
                bass: 5.6,
                mid: 6.8,
                treble: 6.2,
                presence: 6.0,
                master: 6.2,
            },
            cab: CabParams {
                enabled: true,
                model: CabModel::Greenback4x12,
                low_cut_hz: 80.0,
                high_cut_hz: 7800.0,
                mic_axis: 0.2,
                level: 0.75,
            },
            eq: EqParams {
                enabled: true,
                bands_db: [-1.0, 0.5, 0.0, 1.0, 1.5, 1.0, 0.5, 0.0, -1.0],
            },
            chorus: ChorusParams {
                enabled: false,
                rate_hz: 1.0,
                depth: 0.3,
                mix: 0.25,
            },
            phaser: PhaserParams {
                enabled: false,
                rate_hz: 0.5,
                depth: 0.5,
                feedback: 0.4,
                mix: 0.35,
            },
            slicer: SlicerParams {
                enabled: false,
                bpm: 120.0,
                depth: 0.7,
                shape: 0.5,
            },
            delay: DelayParams {
                enabled: false,
                time_ms: 360.0,
                feedback: 0.25,
                tone: 0.5,
                mix: 0.18,
                ping_pong: false,
            },
            reverb: ReverbParams {
                enabled: true,
                decay: 0.42,
                damping: 0.55,
                mix: 0.18,
            },
        }
    }

    pub fn preset_modern_high_gain() -> Self {
        Self {
            input_gain_db: 1.5,
            output_gain_db: -1.0,
            transpose_semitones: 0,
            tuner_mute: false,
            tuner_ref_hz: 440.0,
            gate: GateParams {
                enabled: true,
                threshold_db: -46.0,
            },
            compressor: CompressorParams {
                enabled: false,
                sustain: 0.3,
                attack: 0.3,
                mix: 0.6,
                level: 0.6,
            },
            overdrive: OverdriveParams {
                enabled: true,
                drive: 0.12,
                tone: 0.72,
                level: 0.85,
            },
            fuzz: FuzzParams {
                enabled: false,
                gain: 0.7,
                tone: 0.5,
                level: 0.5,
            },
            amp: AmpParams {
                enabled: true,
                model: AmpModel::HighGain,
                gain: 7.4,
                bass: 5.8,
                mid: 4.5,
                treble: 6.8,
                presence: 7.2,
                master: 5.8,
            },
            cab: CabParams {
                enabled: true,
                model: CabModel::Modern4x12V30,
                low_cut_hz: 95.0,
                high_cut_hz: 7200.0,
                mic_axis: 0.35,
                level: 0.72,
            },
            eq: EqParams {
                enabled: true,
                bands_db: [-2.0, 1.5, -1.5, -1.0, 0.5, 2.0, 1.5, 0.5, -1.5],
            },
            chorus: ChorusParams {
                enabled: false,
                rate_hz: 0.7,
                depth: 0.3,
                mix: 0.2,
            },
            phaser: PhaserParams {
                enabled: false,
                rate_hz: 0.5,
                depth: 0.4,
                feedback: 0.3,
                mix: 0.25,
            },
            slicer: SlicerParams {
                enabled: false,
                bpm: 120.0,
                depth: 0.7,
                shape: 0.5,
            },
            delay: DelayParams {
                enabled: false,
                time_ms: 380.0,
                feedback: 0.25,
                tone: 0.45,
                mix: 0.16,
                ping_pong: true,
            },
            reverb: ReverbParams {
                enabled: true,
                decay: 0.3,
                damping: 0.65,
                mix: 0.10,
            },
        }
    }

    pub fn preset_ambient_shimmer() -> Self {
        Self {
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            transpose_semitones: 0,
            tuner_mute: false,
            tuner_ref_hz: 440.0,
            gate: GateParams {
                enabled: true,
                threshold_db: -68.0,
            },
            compressor: CompressorParams {
                enabled: true,
                sustain: 0.55,
                attack: 0.25,
                mix: 0.85,
                level: 0.65,
            },
            overdrive: OverdriveParams {
                enabled: false,
                drive: 0.2,
                tone: 0.5,
                level: 0.6,
            },
            fuzz: FuzzParams {
                enabled: false,
                gain: 0.5,
                tone: 0.5,
                level: 0.5,
            },
            amp: AmpParams {
                enabled: true,
                model: AmpModel::Clean,
                gain: 4.0,
                bass: 5.0,
                mid: 5.2,
                treble: 7.0,
                presence: 6.8,
                master: 6.5,
            },
            cab: CabParams {
                enabled: true,
                model: CabModel::Tweed1x12,
                low_cut_hz: 75.0,
                high_cut_hz: 10500.0,
                mic_axis: 0.25,
                level: 0.75,
            },
            eq: EqParams {
                enabled: true,
                bands_db: [-1.0, 0.0, 0.0, 0.5, 0.5, 1.5, 2.0, 2.5, 1.5],
            },
            chorus: ChorusParams {
                enabled: true,
                rate_hz: 0.45,
                depth: 0.55,
                mix: 0.42,
            },
            phaser: PhaserParams {
                enabled: true,
                rate_hz: 0.25,
                depth: 0.45,
                feedback: 0.35,
                mix: 0.25,
            },
            slicer: SlicerParams {
                enabled: false,
                bpm: 110.0,
                depth: 0.5,
                shape: 0.2,
            },
            delay: DelayParams {
                enabled: true,
                time_ms: 520.0,
                feedback: 0.52,
                tone: 0.6,
                mix: 0.38,
                ping_pong: true,
            },
            reverb: ReverbParams {
                enabled: true,
                decay: 0.86,
                damping: 0.32,
                mix: 0.48,
            },
        }
    }

    pub fn preset_fuzzy_stoner() -> Self {
        Self {
            input_gain_db: 0.5,
            output_gain_db: -0.5,
            transpose_semitones: 0,
            tuner_mute: false,
            tuner_ref_hz: 440.0,
            gate: GateParams {
                enabled: true,
                threshold_db: -52.0,
            },
            compressor: CompressorParams {
                enabled: false,
                sustain: 0.3,
                attack: 0.3,
                mix: 0.5,
                level: 0.6,
            },
            overdrive: OverdriveParams {
                enabled: false,
                drive: 0.3,
                tone: 0.5,
                level: 0.6,
            },
            fuzz: FuzzParams {
                enabled: true,
                gain: 0.78,
                tone: 0.48,
                level: 0.68,
            },
            amp: AmpParams {
                enabled: true,
                model: AmpModel::Crunch,
                gain: 5.2,
                bass: 6.8,
                mid: 6.2,
                treble: 5.4,
                presence: 5.0,
                master: 6.0,
            },
            cab: CabParams {
                enabled: true,
                model: CabModel::Greenback4x12,
                low_cut_hz: 65.0,
                high_cut_hz: 6500.0,
                mic_axis: -0.15,
                level: 0.72,
            },
            eq: EqParams {
                enabled: true,
                bands_db: [1.5, 2.0, 0.5, -1.0, 1.0, 1.5, 0.0, -1.0, -2.0],
            },
            chorus: ChorusParams {
                enabled: false,
                rate_hz: 0.8,
                depth: 0.3,
                mix: 0.2,
            },
            phaser: PhaserParams {
                enabled: true,
                rate_hz: 0.35,
                depth: 0.6,
                feedback: 0.45,
                mix: 0.32,
            },
            slicer: SlicerParams {
                enabled: false,
                bpm: 120.0,
                depth: 0.7,
                shape: 0.5,
            },
            delay: DelayParams {
                enabled: true,
                time_ms: 340.0,
                feedback: 0.30,
                tone: 0.35,
                mix: 0.20,
                ping_pong: false,
            },
            reverb: ReverbParams {
                enabled: true,
                decay: 0.5,
                damping: 0.5,
                mix: 0.22,
            },
        }
    }

    /// Muse — "Map of the Problematique" (Black Holes and Revelations, 2006)
    /// Signature Matt Bellamy tone: Drop C (-2 st from Drop D), tight Fuzz + Diezel-style High Gain,
    /// 125 BPM 16th-note rhythmic synth slicer/chopper, synced 1/8th ping-pong delay (240 ms) & dark hall reverb.
    pub fn preset_muse_map_of_the_problematique() -> Self {
        Self {
            input_gain_db: 1.0,
            output_gain_db: -0.5,
            transpose_semitones: -2,
            tuner_mute: false,
            tuner_ref_hz: 440.0,
            gate: GateParams {
                enabled: true,
                threshold_db: -48.0,
            },
            compressor: CompressorParams {
                enabled: true,
                sustain: 0.45,
                attack: 0.25,
                mix: 0.65,
                level: 0.65,
            },
            overdrive: OverdriveParams {
                enabled: false,
                drive: 0.2,
                tone: 0.65,
                level: 0.7,
            },
            fuzz: FuzzParams {
                enabled: true,
                gain: 0.58,
                tone: 0.60,
                level: 0.62,
            },
            amp: AmpParams {
                enabled: true,
                model: AmpModel::HighGain,
                gain: 6.8,
                bass: 6.2,
                mid: 5.4,
                treble: 6.8,
                presence: 6.6,
                master: 6.0,
            },
            cab: CabParams {
                enabled: true,
                model: CabModel::Modern4x12V30,
                low_cut_hz: 85.0,
                high_cut_hz: 7600.0,
                mic_axis: 0.25,
                level: 0.74,
            },
            eq: EqParams {
                enabled: true,
                bands_db: [-1.5, 2.0, -1.0, 0.5, 1.0, 2.0, 1.5, 1.0, -1.0],
            },
            chorus: ChorusParams {
                enabled: true,
                rate_hz: 0.55,
                depth: 0.35,
                mix: 0.22,
            },
            phaser: PhaserParams {
                enabled: false,
                rate_hz: 0.4,
                depth: 0.45,
                feedback: 0.35,
                mix: 0.25,
            },
            slicer: SlicerParams {
                enabled: true,
                bpm: 125.0,
                depth: 0.85,
                shape: 0.85,
            },
            delay: DelayParams {
                enabled: true,
                time_ms: 240.0,
                feedback: 0.34,
                tone: 0.52,
                mix: 0.24,
                ping_pong: true,
            },
            reverb: ReverbParams {
                enabled: true,
                decay: 0.68,
                damping: 0.42,
                mix: 0.30,
            },
        }
    }

    /// Death — "Symbolic / Crystal Mountain" Distortion (Chuck Schuldiner)
    /// D Standard (-2 st from E Standard), DiMarzio X2N-style input push + tight OD boost
    /// into sharp, mid-present Marshall Valvestate 8100-inspired High Gain & 4x12 V30 cab.
    pub fn preset_death_distortion() -> Self {
        Self {
            input_gain_db: 2.0,
            output_gain_db: -1.0,
            transpose_semitones: -2,
            tuner_mute: false,
            tuner_ref_hz: 440.0,
            gate: GateParams {
                enabled: true,
                threshold_db: -44.0,
            },
            compressor: CompressorParams {
                enabled: false,
                sustain: 0.3,
                attack: 0.25,
                mix: 0.5,
                level: 0.6,
            },
            overdrive: OverdriveParams {
                enabled: true,
                drive: 0.18,
                tone: 0.78,
                level: 0.88,
            },
            fuzz: FuzzParams {
                enabled: false,
                gain: 0.6,
                tone: 0.55,
                level: 0.6,
            },
            amp: AmpParams {
                enabled: true,
                model: AmpModel::HighGain,
                gain: 7.8,
                bass: 4.8,
                mid: 6.4,
                treble: 7.6,
                presence: 7.8,
                master: 6.2,
            },
            cab: CabParams {
                enabled: true,
                model: CabModel::Modern4x12V30,
                low_cut_hz: 110.0,
                high_cut_hz: 8200.0,
                mic_axis: 0.45,
                level: 0.74,
            },
            eq: EqParams {
                enabled: true,
                bands_db: [-3.0, 1.0, -1.5, 1.5, 2.0, 2.5, 2.0, 1.0, -1.0],
            },
            chorus: ChorusParams {
                enabled: false,
                rate_hz: 0.7,
                depth: 0.3,
                mix: 0.2,
            },
            phaser: PhaserParams {
                enabled: false,
                rate_hz: 0.4,
                depth: 0.4,
                feedback: 0.3,
                mix: 0.2,
            },
            slicer: SlicerParams {
                enabled: false,
                bpm: 130.0,
                depth: 0.7,
                shape: 0.5,
            },
            delay: DelayParams {
                enabled: false,
                time_ms: 340.0,
                feedback: 0.22,
                tone: 0.5,
                mix: 0.14,
                ping_pong: false,
            },
            reverb: ReverbParams {
                enabled: true,
                decay: 0.25,
                damping: 0.65,
                mix: 0.08,
            },
        }
    }

    /// Death — "Voice of the Soul / Perennial Quest" Clean (Chuck Schuldiner)
    /// D Standard (-2 st from E Standard), crystalline compressed clean amp, 2x12 open-back cab,
    /// lush 90s stereo chorus, ping-pong delay and atmospheric hall reverb.
    pub fn preset_death_clean() -> Self {
        Self {
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            transpose_semitones: -2,
            tuner_mute: false,
            tuner_ref_hz: 440.0,
            gate: GateParams {
                enabled: true,
                threshold_db: -68.0,
            },
            compressor: CompressorParams {
                enabled: true,
                sustain: 0.42,
                attack: 0.35,
                mix: 0.72,
                level: 0.65,
            },
            overdrive: OverdriveParams {
                enabled: false,
                drive: 0.2,
                tone: 0.55,
                level: 0.65,
            },
            fuzz: FuzzParams {
                enabled: false,
                gain: 0.5,
                tone: 0.5,
                level: 0.5,
            },
            amp: AmpParams {
                enabled: true,
                model: AmpModel::Clean,
                gain: 2.8,
                bass: 5.2,
                mid: 5.8,
                treble: 6.8,
                presence: 6.4,
                master: 6.8,
            },
            cab: CabParams {
                enabled: true,
                model: CabModel::Vintage2x12Open,
                low_cut_hz: 75.0,
                high_cut_hz: 10200.0,
                mic_axis: 0.20,
                level: 0.76,
            },
            eq: EqParams {
                enabled: true,
                bands_db: [-1.0, 0.5, -0.5, 0.5, 1.0, 1.5, 2.0, 1.5, 0.5],
            },
            chorus: ChorusParams {
                enabled: true,
                rate_hz: 0.65,
                depth: 0.38,
                mix: 0.30,
            },
            phaser: PhaserParams {
                enabled: false,
                rate_hz: 0.4,
                depth: 0.4,
                feedback: 0.3,
                mix: 0.25,
            },
            slicer: SlicerParams {
                enabled: false,
                bpm: 120.0,
                depth: 0.6,
                shape: 0.4,
            },
            delay: DelayParams {
                enabled: true,
                time_ms: 410.0,
                feedback: 0.32,
                tone: 0.58,
                mix: 0.24,
                ping_pong: true,
            },
            reverb: ReverbParams {
                enabled: true,
                decay: 0.68,
                damping: 0.40,
                mix: 0.32,
            },
        }
    }
}

pub fn factory_presets() -> Vec<Preset> {
    vec![
        Preset {
            name: "Crystal Clean".into(),
            category: "Clean".into(),
            params: RigParams::preset_crystal_clean(),
        },
        Preset {
            name: "British Crunch".into(),
            category: "Crunch".into(),
            params: RigParams::preset_british_crunch(),
        },
        Preset {
            name: "Modern High Gain".into(),
            category: "Metal".into(),
            params: RigParams::preset_modern_high_gain(),
        },
        Preset {
            name: "Ambient Shimmer".into(),
            category: "Ambient".into(),
            params: RigParams::preset_ambient_shimmer(),
        },
        Preset {
            name: "Stoner Fuzz".into(),
            category: "Fuzz".into(),
            params: RigParams::preset_fuzzy_stoner(),
        },
        Preset {
            name: "Muse - Map of the Problematique".into(),
            category: "Artist".into(),
            params: RigParams::preset_muse_map_of_the_problematique(),
        },
        Preset {
            name: "Death - Symbolic Distortion".into(),
            category: "Artist".into(),
            params: RigParams::preset_death_distortion(),
        },
        Preset {
            name: "Death - Voice of the Soul Clean".into(),
            category: "Artist".into(),
            params: RigParams::preset_death_clean(),
        },
    ]
}
