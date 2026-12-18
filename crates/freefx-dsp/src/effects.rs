use std::f32::consts::TAU;

use crate::biquad::Biquad;
use crate::params::{
    AmpModel, AmpParams, CabModel, CabParams, ChorusParams, CompressorParams, DelayParams,
    EQ_BAND_FREQS, EqParams, FuzzParams, GateParams, OverdriveParams, PhaserParams, ReverbParams,
    SlicerParams,
};

#[inline]
pub fn db_to_linear(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

#[inline]
fn soft_clip(x: f32) -> f32 {
    x.tanh()
}

#[inline]
fn asym_tube_clip(x: f32, bias: f32) -> f32 {
    // Asymmetric triode-style saturation (introduces warm even harmonics)
    let shifted = x + bias;
    let shaped = if shifted >= 0.0 {
        shifted.tanh()
    } else {
        (shifted * 0.82).tanh() / 0.82
    };
    shaped - bias.tanh()
}

// ============================================================================
// Noise Gate
// ============================================================================
pub struct NoiseGate {
    sample_rate: f32,
    envelope: f32,
    gain: f32,
}

impl NoiseGate {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            envelope: 0.0,
            gain: 1.0,
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
    }

    #[inline]
    pub fn process(&mut self, x: f32, params: &GateParams) -> f32 {
        if !params.enabled {
            return x;
        }
        let abs_x = x.abs();
        let env_attack = (-1.0 / (0.002 * self.sample_rate)).exp();
        let env_release = (-1.0 / (0.080 * self.sample_rate)).exp();
        let coeff = if abs_x > self.envelope {
            env_attack
        } else {
            env_release
        };
        self.envelope = coeff * self.envelope + (1.0 - coeff) * abs_x;

        let open_thresh = db_to_linear(params.threshold_db);
        let close_thresh = db_to_linear(params.threshold_db - 4.0); // 4 dB hysteresis

        let target_gain = if self.envelope >= open_thresh {
            1.0
        } else if self.envelope <= close_thresh {
            0.0
        } else {
            (self.envelope - close_thresh) / (open_thresh - close_thresh)
        };

        let smooth = if target_gain > self.gain {
            (-1.0 / (0.0015 * self.sample_rate)).exp()
        } else {
            (-1.0 / (0.045 * self.sample_rate)).exp()
        };
        self.gain = smooth * self.gain + (1.0 - smooth) * target_gain;
        x * self.gain
    }
}

// ============================================================================
// Compressor
// ============================================================================
pub struct Compressor {
    sample_rate: f32,
    env: f32,
}

impl Compressor {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            env: 0.0,
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
    }

    #[inline]
    pub fn process(&mut self, x: f32, params: &CompressorParams) -> f32 {
        if !params.enabled {
            return x;
        }
        let attack_sec = 0.002 + params.attack * 0.045;
        let release_sec = 0.08 + params.sustain * 0.25;
        let atk_c = (-1.0 / (attack_sec * self.sample_rate)).exp();
        let rel_c = (-1.0 / (release_sec * self.sample_rate)).exp();

        let level_in = x.abs();
        let c = if level_in > self.env { atk_c } else { rel_c };
        self.env = c * self.env + (1.0 - c) * level_in;

        let thresh = db_to_linear(-8.0 - params.sustain * 26.0);
        let ratio = 2.0 + params.sustain * 6.0;

        let gain_reduction = if self.env > thresh {
            let over = self.env / thresh;
            over.powf(1.0 / ratio - 1.0)
        } else {
            1.0
        };

        let makeup = 1.0 + params.sustain * 1.6;
        let wet = x * gain_reduction * makeup;
        let blended = x * (1.0 - params.mix) + wet * params.mix;
        blended * (0.4 + params.level * 1.2)
    }
}

// ============================================================================
// Overdrive (Tube Screamer style)
// ============================================================================
pub struct Overdrive {
    sample_rate: f32,
    pre_hp: Biquad,
    mid_bump: Biquad,
    tone_lp: Biquad,
    last_tone: f32,
}

impl Overdrive {
    pub fn new(sample_rate: f32) -> Self {
        let mut s = Self {
            sample_rate,
            pre_hp: Biquad::new(),
            mid_bump: Biquad::new(),
            tone_lp: Biquad::new(),
            last_tone: -1.0,
        };
        s.update_static();
        s
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
        self.last_tone = -1.0;
        self.update_static();
    }

    fn update_static(&mut self) {
        self.pre_hp.set_highpass(self.sample_rate, 160.0, 0.707);
        self.mid_bump
            .set_peaking(self.sample_rate, 720.0, 0.9, 4.5);
    }

    #[inline]
    pub fn process(&mut self, x: f32, params: &OverdriveParams) -> f32 {
        if !params.enabled {
            return x;
        }
        if (params.tone - self.last_tone).abs() > 1e-4 {
            let cutoff = 1200.0 + params.tone * 5200.0;
            self.tone_lp.set_lowpass(self.sample_rate, cutoff, 0.707);
            self.last_tone = params.tone;
        }
        let filtered = self.mid_bump.process(self.pre_hp.process(x));
        let drive_gain = 1.8 + params.drive * 22.0;
        let clipped = soft_clip(filtered * drive_gain) * 0.65;
        let toned = self.tone_lp.process(clipped);
        toned * (0.4 + params.level * 1.5)
    }
}

// ============================================================================
// Fuzz / Distortion
// ============================================================================
pub struct Fuzz {
    sample_rate: f32,
    tone_lp: Biquad,
    tone_hp: Biquad,
    last_tone: f32,
}

impl Fuzz {
    pub fn new(sample_rate: f32) -> Self {
        let mut s = Self {
            sample_rate,
            tone_lp: Biquad::new(),
            tone_hp: Biquad::new(),
            last_tone: -1.0,
        };
        s.tone_hp.set_highpass(sample_rate, 60.0, 0.707);
        s
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
        self.last_tone = -1.0;
        self.tone_hp.set_highpass(sr, 60.0, 0.707);
    }

    #[inline]
    pub fn process(&mut self, x: f32, params: &FuzzParams) -> f32 {
        if !params.enabled {
            return x;
        }
        if (params.tone - self.last_tone).abs() > 1e-4 {
            let cutoff = 900.0 + params.tone * 5800.0;
            self.tone_lp.set_lowpass(self.sample_rate, cutoff, 0.85);
            self.last_tone = params.tone;
        }
        let pre = self.tone_hp.process(x);
        let gain = 4.0 + params.gain * 45.0;
        let driven = pre * gain;
        // Hard-ish asymmetric fuzz clipping
        let clipped = (driven + 0.18).clamp(-1.0, 1.0).tanh() * 0.8 + asym_tube_clip(driven * 0.5, 0.25) * 0.2;
        self.tone_lp.process(clipped) * (0.35 + params.level * 1.2)
    }
}

// ============================================================================
// Amp Simulator (Clean / Crunch / High Gain)
// ============================================================================
pub struct AmpSim {
    sample_rate: f32,
    tight_hp: Biquad,
    inter_lp: Biquad,
    bass_filter: Biquad,
    mid_filter: Biquad,
    treble_filter: Biquad,
    presence_filter: Biquad,
    dc_block: Biquad,
    last_params: Option<AmpParams>,
}

impl AmpSim {
    pub fn new(sample_rate: f32) -> Self {
        let mut s = Self {
            sample_rate,
            tight_hp: Biquad::new(),
            inter_lp: Biquad::new(),
            bass_filter: Biquad::new(),
            mid_filter: Biquad::new(),
            treble_filter: Biquad::new(),
            presence_filter: Biquad::new(),
            dc_block: Biquad::new(),
            last_params: None,
        };
        s.dc_block.set_highpass(sample_rate, 25.0, 0.707);
        s
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
        self.dc_block.set_highpass(sr, 25.0, 0.707);
        self.last_params = None;
    }

    fn update_filters(&mut self, params: &AmpParams) {
        let bass_db = (params.bass - 5.0) * 2.2;
        let mid_db = (params.mid - 5.0) * 2.2;
        let treble_db = (params.treble - 5.0) * 2.2;
        let pres_db = (params.presence - 5.0) * 2.0;

        match params.model {
            AmpModel::Clean => {
                self.tight_hp.set_highpass(self.sample_rate, 60.0, 0.707);
                self.inter_lp.set_lowpass(self.sample_rate, 9500.0, 0.707);
                self.bass_filter
                    .set_lowshelf(self.sample_rate, 140.0, 0.707, bass_db);
                self.mid_filter
                    .set_peaking(self.sample_rate, 550.0, 0.8, mid_db - 1.5);
                self.treble_filter
                    .set_highshelf(self.sample_rate, 2600.0, 0.707, treble_db);
                self.presence_filter
                    .set_peaking(self.sample_rate, 4800.0, 1.0, pres_db);
            }
            AmpModel::Crunch => {
                self.tight_hp.set_highpass(self.sample_rate, 105.0, 0.707);
                self.inter_lp.set_lowpass(self.sample_rate, 6800.0, 0.707);
                self.bass_filter
                    .set_lowshelf(self.sample_rate, 130.0, 0.707, bass_db);
                self.mid_filter
                    .set_peaking(self.sample_rate, 750.0, 0.85, mid_db + 1.5);
                self.treble_filter
                    .set_highshelf(self.sample_rate, 2400.0, 0.707, treble_db);
                self.presence_filter
                    .set_peaking(self.sample_rate, 4200.0, 1.1, pres_db);
            }
            AmpModel::HighGain => {
                self.tight_hp.set_highpass(self.sample_rate, 155.0, 0.75);
                self.inter_lp.set_lowpass(self.sample_rate, 5600.0, 0.75);
                self.bass_filter
                    .set_lowshelf(self.sample_rate, 110.0, 0.8, bass_db + 1.0);
                self.mid_filter
                    .set_peaking(self.sample_rate, 680.0, 1.0, mid_db);
                self.treble_filter
                    .set_highshelf(self.sample_rate, 2800.0, 0.707, treble_db + 1.0);
                self.presence_filter
                    .set_peaking(self.sample_rate, 4500.0, 1.1, pres_db + 1.0);
            }
        }
        self.last_params = Some(params.clone());
    }

    #[inline]
    pub fn process(&mut self, x: f32, params: &AmpParams) -> f32 {
        if !params.enabled {
            return x;
        }
        if self.last_params.as_ref() != Some(params) {
            self.update_filters(params);
        }

        let norm_gain = (params.gain / 10.0).clamp(0.0, 1.0);
        let norm_master = (params.master / 10.0).clamp(0.0, 1.0);

        let pre = self.tight_hp.process(x);

        let saturated = match params.model {
            AmpModel::Clean => {
                let g = 1.0 + norm_gain * 5.5;
                asym_tube_clip(pre * g, 0.08) * 0.85
            }
            AmpModel::Crunch => {
                let g1 = 2.0 + norm_gain * 14.0;
                let s1 = asym_tube_clip(pre * g1, 0.14);
                let s1_f = self.inter_lp.process(s1);
                let g2 = 1.5 + norm_gain * 4.5;
                asym_tube_clip(s1_f * g2, -0.10) * 0.75
            }
            AmpModel::HighGain => {
                let g1 = 3.5 + norm_gain * 24.0;
                let s1 = asym_tube_clip(pre * g1, 0.18);
                let s2 = asym_tube_clip(self.inter_lp.process(s1) * (2.5 + norm_gain * 8.0), -0.15);
                let s3 = soft_clip(s2 * (1.8 + norm_gain * 3.5));
                s3 * 0.68
            }
        };

        // Tone Stack + Power Amp Presence & Master Saturation
        let mut y = self.dc_block.process(saturated);
        y = self.bass_filter.process(y);
        y = self.mid_filter.process(y);
        y = self.treble_filter.process(y);
        y = self.presence_filter.process(y);

        let power_drive = 0.6 + norm_master * 1.8;
        soft_clip(y * power_drive) * (0.45 + norm_master * 0.75)
    }
}

// ============================================================================
// Cabinet Simulator (Multi-Resonance Speaker + Mic Voicing)
// ============================================================================
pub struct CabSim {
    sample_rate: f32,
    low_cut: Biquad,
    high_cut: Biquad,
    high_cut2: Biquad,
    res_low: Biquad,
    res_mid_dip: Biquad,
    res_upper: Biquad,
    mic_shelf: Biquad,
    last_params: Option<CabParams>,
}

impl CabSim {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            low_cut: Biquad::new(),
            high_cut: Biquad::new(),
            high_cut2: Biquad::new(),
            res_low: Biquad::new(),
            res_mid_dip: Biquad::new(),
            res_upper: Biquad::new(),
            mic_shelf: Biquad::new(),
            last_params: None,
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
        self.last_params = None;
    }

    fn update_filters(&mut self, params: &CabParams) {
        self.low_cut
            .set_highpass(self.sample_rate, params.low_cut_hz, 0.8);
        // Steep 24dB/oct speaker cone rolloff (2 cascaded 2nd-order LPFs)
        self.high_cut
            .set_lowpass(self.sample_rate, params.high_cut_hz, 0.75);
        self.high_cut2
            .set_lowpass(self.sample_rate, params.high_cut_hz * 0.92, 0.707);

        match params.model {
            CabModel::Modern4x12V30 => {
                // Tight 110Hz thump, slight 400Hz boxiness dip, iconic V30 2.5kHz bite
                self.res_low
                    .set_peaking(self.sample_rate, 110.0, 1.4, 4.0);
                self.res_mid_dip
                    .set_peaking(self.sample_rate, 420.0, 1.2, -3.5);
                self.res_upper
                    .set_peaking(self.sample_rate, 2500.0, 1.5, 4.5);
            }
            CabModel::Vintage2x12Open => {
                // Airy open-back response
                self.res_low
                    .set_peaking(self.sample_rate, 130.0, 1.1, 2.0);
                self.res_mid_dip
                    .set_peaking(self.sample_rate, 500.0, 1.0, -2.0);
                self.res_upper
                    .set_peaking(self.sample_rate, 3200.0, 1.1, 3.0);
            }
            CabModel::Tweed1x12 => {
                // Warm midrange bark
                self.res_low
                    .set_peaking(self.sample_rate, 155.0, 1.2, 2.5);
                self.res_mid_dip
                    .set_peaking(self.sample_rate, 900.0, 1.1, 2.5);
                self.res_upper
                    .set_peaking(self.sample_rate, 2100.0, 1.3, 2.0);
            }
            CabModel::Greenback4x12 => {
                // Classic Woody British midrange & smooth top end
                self.res_low
                    .set_peaking(self.sample_rate, 105.0, 1.3, 3.5);
                self.res_mid_dip
                    .set_peaking(self.sample_rate, 350.0, 1.1, -2.5);
                self.res_upper
                    .set_peaking(self.sample_rate, 1850.0, 1.3, 3.5);
            }
        }

        // Mic axis: on-axis (+1) is brighter, off-axis (-1) is darker/warmer
        self.mic_shelf
            .set_highshelf(self.sample_rate, 2200.0, 0.707, params.mic_axis * 5.0);
        self.last_params = Some(params.clone());
    }

    #[inline]
    pub fn process(&mut self, x: f32, params: &CabParams) -> f32 {
        if !params.enabled {
            return x;
        }
        if self.last_params.as_ref() != Some(params) {
            self.update_filters(params);
        }
        let mut y = self.low_cut.process(x);
        y = self.res_low.process(y);
        y = self.res_mid_dip.process(y);
        y = self.res_upper.process(y);
        y = self.mic_shelf.process(y);
        y = self.high_cut.process(y);
        y = self.high_cut2.process(y);
        y * (params.level * 1.25)
    }
}

// ============================================================================
// 9-Band Graphic EQ
// ============================================================================
pub struct GraphicEq9 {
    sample_rate: f32,
    filters: [Biquad; 9],
    last_bands: [f32; 9],
}

impl GraphicEq9 {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            filters: [Biquad::new(); 9],
            last_bands: [f32::NAN; 9],
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
        self.last_bands = [f32::NAN; 9];
    }

    #[inline]
    pub fn process(&mut self, mut x: f32, params: &EqParams) -> f32 {
        if !params.enabled {
            return x;
        }
        for i in 0..9 {
            let db = params.bands_db[i].clamp(-12.0, 12.0);
            if (db - self.last_bands[i]).abs() > 1e-3 || self.last_bands[i].is_nan() {
                self.filters[i].set_peaking(self.sample_rate, EQ_BAND_FREQS[i], 1.4, db);
                self.last_bands[i] = db;
            }
            if db.abs() > 0.05 {
                x = self.filters[i].process(x);
            }
        }
        x
    }
}

// ============================================================================
// Stereo Chorus
// ============================================================================
pub struct StereoChorus {
    sample_rate: f32,
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    write_pos: usize,
    phase: f32,
}

impl StereoChorus {
    pub fn new(sample_rate: f32) -> Self {
        let max_len = ((sample_rate * 0.06) as usize).max(2048);
        Self {
            sample_rate,
            buf_l: vec![0.0; max_len],
            buf_r: vec![0.0; max_len],
            write_pos: 0,
            phase: 0.0,
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
        let max_len = ((sr * 0.06) as usize).max(2048);
        self.buf_l = vec![0.0; max_len];
        self.buf_r = vec![0.0; max_len];
        self.write_pos = 0;
    }

    #[inline]
    fn read_frac(buf: &[f32], write_pos: usize, delay_samples: f32) -> f32 {
        let len = buf.len();
        let read_pos = (write_pos as f32 - delay_samples).rem_euclid(len as f32);
        let i0 = read_pos.floor() as usize % len;
        let i1 = (i0 + 1) % len;
        let frac = read_pos - read_pos.floor();
        buf[i0] * (1.0 - frac) + buf[i1] * frac
    }

    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32, params: &ChorusParams) -> (f32, f32) {
        let len = self.buf_l.len();
        self.buf_l[self.write_pos] = in_l;
        self.buf_r[self.write_pos] = in_r;

        if !params.enabled {
            self.write_pos = (self.write_pos + 1) % len;
            return (in_l, in_r);
        }

        self.phase = (self.phase + params.rate_hz / self.sample_rate).fract();
        let lfo_l = (self.phase * TAU).sin();
        let lfo_r = ((self.phase + 0.25) * TAU).sin(); // 90 deg stereo quadrature

        let base_ms = 12.0;
        let mod_ms = 6.5 * params.depth;
        let delay_l = ((base_ms + lfo_l * mod_ms) * 0.001 * self.sample_rate)
            .clamp(1.0, (len - 2) as f32);
        let delay_r = ((base_ms + lfo_r * mod_ms) * 0.001 * self.sample_rate)
            .clamp(1.0, (len - 2) as f32);

        let wet_l = Self::read_frac(&self.buf_l, self.write_pos, delay_l);
        let wet_r = Self::read_frac(&self.buf_r, self.write_pos, delay_r);
        self.write_pos = (self.write_pos + 1) % len;

        let mix = params.mix.clamp(0.0, 1.0);
        (
            in_l * (1.0 - mix) + wet_l * mix,
            in_r * (1.0 - mix) + wet_r * mix,
        )
    }
}

// ============================================================================
// Stereo 4-Stage Phaser
// ============================================================================
pub struct StereoPhaser {
    sample_rate: f32,
    stages_l: [Biquad; 4],
    stages_r: [Biquad; 4],
    fb_l: f32,
    fb_r: f32,
    phase: f32,
    update_counter: u32,
}

impl StereoPhaser {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            stages_l: [Biquad::new(); 4],
            stages_r: [Biquad::new(); 4],
            fb_l: 0.0,
            fb_r: 0.0,
            phase: 0.0,
            update_counter: 0,
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
    }

    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32, params: &PhaserParams) -> (f32, f32) {
        if !params.enabled {
            return (in_l, in_r);
        }
        self.phase = (self.phase + params.rate_hz / self.sample_rate).fract();

        // Update allpass coefficients every 16 samples (negligible CPU, smooth sweep)
        if self.update_counter == 0 {
            let lfo_l = 0.5 + 0.5 * (self.phase * TAU).sin();
            let lfo_r = 0.5 + 0.5 * ((self.phase + 0.25) * TAU).sin();
            let min_f = 220.0;
            let max_f = 220.0 + params.depth * 2400.0;
            let freq_l = min_f + lfo_l * (max_f - min_f);
            let freq_r = min_f + lfo_r * (max_f - min_f);
            for i in 0..4 {
                self.stages_l[i].set_allpass(self.sample_rate, freq_l, 0.707);
                self.stages_r[i].set_allpass(self.sample_rate, freq_r, 0.707);
            }
        }
        self.update_counter = (self.update_counter + 1) & 15;

        let fb = params.feedback.clamp(0.0, 0.85);
        let mut xl = in_l + self.fb_l * fb;
        let mut xr = in_r + self.fb_r * fb;
        for i in 0..4 {
            xl = self.stages_l[i].process(xl);
            xr = self.stages_r[i].process(xr);
        }
        self.fb_l = xl.clamp(-2.0, 2.0);
        self.fb_r = xr.clamp(-2.0, 2.0);

        let mix = params.mix.clamp(0.0, 1.0);
        (
            in_l * (1.0 - mix * 0.5) + xl * (mix * 0.5),
            in_r * (1.0 - mix * 0.5) + xr * (mix * 0.5),
        )
    }
}

// ============================================================================
// Stereo Delay (with Ping-Pong & Analog Feedback Tone)
// ============================================================================
pub struct StereoDelay {
    sample_rate: f32,
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    write_pos: usize,
    lp_l: f32,
    lp_r: f32,
}

impl StereoDelay {
    pub fn new(sample_rate: f32) -> Self {
        let max_len = ((sample_rate * 2.0) as usize).max(96000);
        Self {
            sample_rate,
            buf_l: vec![0.0; max_len],
            buf_r: vec![0.0; max_len],
            write_pos: 0,
            lp_l: 0.0,
            lp_r: 0.0,
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
        let max_len = ((sr * 2.0) as usize).max(96000);
        self.buf_l = vec![0.0; max_len];
        self.buf_r = vec![0.0; max_len];
        self.write_pos = 0;
        self.lp_l = 0.0;
        self.lp_r = 0.0;
    }

    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32, params: &DelayParams) -> (f32, f32) {
        if !params.enabled {
            return (in_l, in_r);
        }
        let len = self.buf_l.len();
        let delay_samples = ((params.time_ms * 0.001 * self.sample_rate) as usize).clamp(1, len - 1);
        let read_pos = (self.write_pos + len - delay_samples) % len;

        let tap_l = self.buf_l[read_pos];
        let tap_r = self.buf_r[read_pos];

        // One-pole tone damping in feedback path
        let alpha = 0.12 + params.tone.clamp(0.0, 1.0) * 0.85;
        self.lp_l += alpha * (tap_l - self.lp_l);
        self.lp_r += alpha * (tap_r - self.lp_r);

        let fb = params.feedback.clamp(0.0, 0.88);
        if params.ping_pong {
            let mono_in = 0.5 * (in_l + in_r);
            self.buf_l[self.write_pos] = mono_in + self.lp_r * fb;
            self.buf_r[self.write_pos] = self.lp_l * fb;
        } else {
            self.buf_l[self.write_pos] = in_l + self.lp_l * fb;
            self.buf_r[self.write_pos] = in_r + self.lp_r * fb;
        }
        self.write_pos = (self.write_pos + 1) % len;

        let mix = params.mix.clamp(0.0, 1.0);
        (
            in_l * (1.0 - mix * 0.5) + tap_l * mix,
            in_r * (1.0 - mix * 0.5) + tap_r * mix,
        )
    }
}

// ============================================================================
// Stereo Reverb (Freeverb / Schroeder-Moorer Topology)
// ============================================================================
struct CombFilter {
    buf: Vec<f32>,
    idx: usize,
    filter_store: f32,
}

impl CombFilter {
    fn new(size: usize) -> Self {
        Self {
            buf: vec![0.0; size.max(1)],
            idx: 0,
            filter_store: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, input: f32, feedback: f32, damp: f32) -> f32 {
        let output = self.buf[self.idx];
        self.filter_store = output * (1.0 - damp) + self.filter_store * damp;
        self.buf[self.idx] = input + self.filter_store * feedback;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        output
    }
}

struct AllpassFilter {
    buf: Vec<f32>,
    idx: usize,
}

impl AllpassFilter {
    fn new(size: usize) -> Self {
        Self {
            buf: vec![0.0; size.max(1)],
            idx: 0,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let buf_out = self.buf[self.idx];
        let output = -input + buf_out;
        self.buf[self.idx] = input + buf_out * 0.5;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        output
    }
}

const COMB_TUNINGS: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
const ALLPASS_TUNINGS: [usize; 4] = [556, 441, 341, 225];
const STEREO_SPREAD: usize = 23;

pub struct StereoReverb {
    combs_l: Vec<CombFilter>,
    combs_r: Vec<CombFilter>,
    allpasses_l: Vec<AllpassFilter>,
    allpasses_r: Vec<AllpassFilter>,
}

impl StereoReverb {
    pub fn new(sample_rate: f32) -> Self {
        let scale = sample_rate / 44100.0;
        let combs_l = COMB_TUNINGS
            .iter()
            .map(|&n| CombFilter::new((n as f32 * scale) as usize))
            .collect();
        let combs_r = COMB_TUNINGS
            .iter()
            .map(|&n| CombFilter::new(((n + STEREO_SPREAD) as f32 * scale) as usize))
            .collect();
        let allpasses_l = ALLPASS_TUNINGS
            .iter()
            .map(|&n| AllpassFilter::new((n as f32 * scale) as usize))
            .collect();
        let allpasses_r = ALLPASS_TUNINGS
            .iter()
            .map(|&n| AllpassFilter::new(((n + STEREO_SPREAD) as f32 * scale) as usize))
            .collect();
        Self {
            combs_l,
            combs_r,
            allpasses_l,
            allpasses_r,
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        *self = Self::new(sr);
    }

    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32, params: &ReverbParams) -> (f32, f32) {
        if !params.enabled {
            return (in_l, in_r);
        }
        let mono_in = (in_l + in_r) * 0.015;
        let feedback = 0.65 + params.decay.clamp(0.0, 1.0) * 0.31;
        let damp = 0.1 + params.damping.clamp(0.0, 1.0) * 0.7;

        let mut out_l = 0.0;
        let mut out_r = 0.0;
        for i in 0..8 {
            out_l += self.combs_l[i].process(mono_in, feedback, damp);
            out_r += self.combs_r[i].process(mono_in, feedback, damp);
        }
        for i in 0..4 {
            out_l = self.allpasses_l[i].process(out_l);
            out_r = self.allpasses_r[i].process(out_r);
        }

        let mix = params.mix.clamp(0.0, 1.0);
        (
            in_l * (1.0 - mix * 0.4) + out_l * mix,
            in_r * (1.0 - mix * 0.4) + out_r * mix,
        )
    }
}

// ============================================================================
// Real-Time Pitch Shifter / Transpose (-12 to +12 semitones, Neural DSP-style)
// ============================================================================
pub struct PitchShifter {
    buf: Vec<f32>,
    write_pos: usize,
    phasor: f32,
    window_samples: f32,
}

impl PitchShifter {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        // ~38 ms grain window balances tight transient response and low-note tracking
        let window_samples = (sr * 0.038).clamp(512.0, 4096.0);
        let buf_len = (window_samples as usize * 4).next_power_of_two().max(4096);
        Self {
            buf: vec![0.0; buf_len],
            write_pos: 0,
            phasor: 0.0,
            window_samples,
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        *self = Self::new(sr);
    }

    #[inline]
    fn read_frac(&self, delay_samples: f32) -> f32 {
        let len = self.buf.len();
        let mask = len - 1;
        let read_pos = (self.write_pos as f32 - delay_samples).rem_euclid(len as f32);
        let i0 = read_pos.floor() as usize & mask;
        let i1 = (i0 + 1) & mask;
        let frac = read_pos - read_pos.floor();
        self.buf[i0] * (1.0 - frac) + self.buf[i1] * frac
    }

    #[inline]
    pub fn process(&mut self, x: f32, semitones: i32) -> f32 {
        let mask = self.buf.len() - 1;
        self.buf[self.write_pos] = x;

        let out = if semitones == 0 {
            x
        } else {
            let st = semitones.clamp(-12, 12) as f32;
            let ratio = 2.0_f32.powf(st / 12.0);
            // Rate of delay change to achieve pitch ratio
            let freq = (1.0 - ratio) / self.window_samples;
            self.phasor = (self.phasor + freq).rem_euclid(1.0);

            let p1 = self.phasor;
            let p2 = (self.phasor + 0.5).rem_euclid(1.0);

            // Smooth raised-cosine (Hann) crossfade between the two overlapping delay taps
            let w1 = 0.5 - 0.5 * (p1 * TAU).cos();
            let w2 = 0.5 - 0.5 * (p2 * TAU).cos();

            let d1 = 2.0 + p1 * self.window_samples;
            let d2 = 2.0 + p2 * self.window_samples;

            self.read_frac(d1) * w1 + self.read_frac(d2) * w2
        };

        self.write_pos = (self.write_pos + 1) & mask;
        out
    }
}

// ============================================================================
// Rhythmic Slicer / Tremolo (16th-note BPM synced chopper, great for Muse!)
// ============================================================================
pub struct StereoSlicer {
    sample_rate: f32,
    phase: f32,
}

impl StereoSlicer {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate: sample_rate.max(8000.0),
            phase: 0.0,
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr.max(8000.0);
    }

    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32, params: &SlicerParams) -> (f32, f32) {
        if !params.enabled {
            return (in_l, in_r);
        }
        // 16th-note pulse rate = (BPM / 60) * 4 Hz
        let rate_hz = (params.bpm.clamp(60.0, 220.0) / 60.0) * 4.0;
        self.phase = (self.phase + rate_hz / self.sample_rate).fract();

        let sine = 0.5 + 0.5 * (self.phase * TAU).sin();
        // Morph from smooth sine to punchy rounded-square slicer
        let hardness = 1.0 + params.shape.clamp(0.0, 1.0) * 14.0;
        let shaped = 0.5 + 0.5 * (((self.phase * TAU).sin()) * hardness).tanh();
        let lfo = sine * (1.0 - params.shape) + shaped * params.shape;

        let depth = params.depth.clamp(0.0, 1.0);
        let gain = 1.0 - depth * (1.0 - lfo);
        (in_l * gain, in_r * gain)
    }
}
