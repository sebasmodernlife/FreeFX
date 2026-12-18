use crate::effects::{
    AmpSim, CabSim, Compressor, Fuzz, GraphicEq9, NoiseGate, Overdrive, PitchShifter, StereoChorus,
    StereoDelay, StereoPhaser, StereoReverb, StereoSlicer, db_to_linear,
};
use crate::params::RigParams;
use crate::tuner::{Tuner, TunerReading};

#[derive(Debug, Clone, Copy, Default)]
pub struct MeterSnapshot {
    pub input_peak: f32,
    pub output_peak_l: f32,
    pub output_peak_r: f32,
    pub tuner: TunerReading,
}

/// Complete real-time guitar signal chain:
/// Input Gain -> Tuner -> Noise Gate -> Compressor -> Overdrive -> Fuzz
/// -> Amp Head -> Cab Sim -> 9-Band EQ -> Chorus -> Phaser -> Delay -> Reverb -> Output Limiter
pub struct GuitarChain {
    sample_rate: f32,
    tuner: Tuner,
    transpose: PitchShifter,
    gate: NoiseGate,
    compressor: Compressor,
    overdrive: Overdrive,
    fuzz: Fuzz,
    amp: AmpSim,
    cab: CabSim,
    eq: GraphicEq9,
    chorus: StereoChorus,
    phaser: StereoPhaser,
    slicer: StereoSlicer,
    delay: StereoDelay,
    reverb: StereoReverb,
    input_peak: f32,
    output_peak_l: f32,
    output_peak_r: f32,
}

impl GuitarChain {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        Self {
            sample_rate: sr,
            tuner: Tuner::new(sr),
            transpose: PitchShifter::new(sr),
            gate: NoiseGate::new(sr),
            compressor: Compressor::new(sr),
            overdrive: Overdrive::new(sr),
            fuzz: Fuzz::new(sr),
            amp: AmpSim::new(sr),
            cab: CabSim::new(sr),
            eq: GraphicEq9::new(sr),
            chorus: StereoChorus::new(sr),
            phaser: StereoPhaser::new(sr),
            slicer: StereoSlicer::new(sr),
            delay: StereoDelay::new(sr),
            reverb: StereoReverb::new(sr),
            input_peak: 0.0,
            output_peak_l: 0.0,
            output_peak_r: 0.0,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        let sr = sample_rate.max(8000.0);
        if (sr - self.sample_rate).abs() < 1.0 {
            return;
        }
        self.sample_rate = sr;
        self.tuner.set_sample_rate(sr);
        self.transpose.set_sample_rate(sr);
        self.gate.set_sample_rate(sr);
        self.compressor.set_sample_rate(sr);
        self.overdrive.set_sample_rate(sr);
        self.fuzz.set_sample_rate(sr);
        self.amp.set_sample_rate(sr);
        self.cab.set_sample_rate(sr);
        self.eq.set_sample_rate(sr);
        self.chorus.set_sample_rate(sr);
        self.phaser.set_sample_rate(sr);
        self.slicer.set_sample_rate(sr);
        self.delay.set_sample_rate(sr);
        self.reverb.set_sample_rate(sr);
    }

    /// Process a single mono input sample and return stereo (L, R) output.
    #[inline]
    pub fn process_sample(&mut self, input: f32, params: &RigParams) -> (f32, f32) {
        // Guard against NaN/Inf from hardware drivers
        let clean_in = if input.is_finite() { input } else { 0.0 };
        let x_in = clean_in * db_to_linear(params.input_gain_db);

        // Input peak meter decay
        let decay = 0.9995;
        self.input_peak = (self.input_peak * decay).max(x_in.abs());

        // Tuner always listens to clean input
        self.tuner.set_ref_a4(params.tuner_ref_hz);
        self.tuner.push_sample(x_in);

        if params.tuner_mute {
            self.output_peak_l *= decay;
            self.output_peak_r *= decay;
            return (0.0, 0.0);
        }

        // Mono Transpose (pre-chain like Neural DSP) -> Gate -> Pre-FX -> Amp -> Cab -> EQ
        let mut s = self.transpose.process(x_in, params.transpose_semitones);
        s = self.gate.process(s, &params.gate);
        s = self.compressor.process(s, &params.compressor);
        s = self.overdrive.process(s, &params.overdrive);
        s = self.fuzz.process(s, &params.fuzz);
        s = self.amp.process(s, &params.amp);
        s = self.cab.process(s, &params.cab);
        s = self.eq.process(s, &params.eq);

        // Stereo Post-FX
        let (mut l, mut r) = (s, s);
        (l, r) = self.chorus.process(l, r, &params.chorus);
        (l, r) = self.phaser.process(l, r, &params.phaser);
        (l, r) = self.slicer.process(l, r, &params.slicer);
        (l, r) = self.delay.process(l, r, &params.delay);
        (l, r) = self.reverb.process(l, r, &params.reverb);

        // Master output gain + soft safety limiter to prevent harsh digital clipping
        let out_gain = db_to_linear(params.output_gain_db);
        l = (l * out_gain).tanh() * 0.95;
        r = (r * out_gain).tanh() * 0.95;

        self.output_peak_l = (self.output_peak_l * decay).max(l.abs());
        self.output_peak_r = (self.output_peak_r * decay).max(r.abs());

        (l, r)
    }

    pub fn meters(&self) -> MeterSnapshot {
        MeterSnapshot {
            input_peak: self.input_peak,
            output_peak_l: self.output_peak_l,
            output_peak_r: self.output_peak_r,
            tuner: self.tuner.reading(),
        }
    }
}
