pub mod biquad;
pub mod chain;
pub mod effects;
pub mod params;
pub mod tuner;

pub use chain::{GuitarChain, MeterSnapshot};
pub use params::{
    AmpModel, AmpParams, CabModel, CabParams, ChorusParams, CompressorParams, DelayParams,
    EQ_BAND_FREQS, EQ_BAND_LABELS, EqParams, FuzzParams, GateParams, OverdriveParams,
    PhaserParams, Preset, ReverbParams, RigParams, SlicerParams, factory_presets,
};
pub use tuner::{Tuner, TunerReading};

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn tuner_detects_a4_440hz() {
        let sr = 48_000.0;
        let mut tuner = Tuner::new(sr);
        for i in 0..4096 {
            let s = (TAU * 440.0 * (i as f32) / sr).sin() * 0.5;
            tuner.push_sample(s);
        }
        let r = tuner.reading();
        assert!(r.detected, "A4 should be detected");
        assert_eq!(r.note_name, "A");
        assert_eq!(r.octave, 4);
        assert!(r.cents.abs() < 3.0, "cents off: {}", r.cents);
    }

    #[test]
    fn tuner_detects_low_e2_guitar_string() {
        let sr = 48_000.0;
        let mut tuner = Tuner::new(sr);
        for i in 0..4096 {
            let s = (TAU * 82.41 * (i as f32) / sr).sin() * 0.5;
            tuner.push_sample(s);
        }
        let r = tuner.reading();
        assert!(r.detected, "Low E2 should be detected");
        assert_eq!(r.note_name, "E");
        assert_eq!(r.octave, 2);
        assert!(r.cents.abs() < 5.0, "cents off: {}", r.cents);
    }

    #[test]
    fn all_factory_presets_process_cleanly_without_nan() {
        let sr = 48_000.0;
        let mut chain = GuitarChain::new(sr);
        for preset in factory_presets() {
            for i in 0..2048 {
                let x = (TAU * 220.0 * (i as f32) / sr).sin() * 0.3;
                let (l, r) = chain.process_sample(x, &preset.params);
                assert!(l.is_finite(), "NaN/Inf in left for {}", preset.name);
                assert!(r.is_finite(), "NaN/Inf in right for {}", preset.name);
                assert!(l.abs() <= 1.0 && r.abs() <= 1.0);
            }
        }
    }

    #[test]
    fn preset_json_roundtrip() {
        let presets = factory_presets();
        let json = serde_json::to_string_pretty(&presets[0]).unwrap();
        let decoded: Preset = serde_json::from_str(&json).unwrap();
        assert_eq!(presets[0], decoded);
    }

    #[test]
    fn transpose_shifts_pitch_cleanly() {
        let sr = 48_000.0;
        let mut shifter = effects::PitchShifter::new(sr);
        let mut tuner = Tuner::new(sr);
        // Feed 220 Hz (A3) transposed +12 semitones -> should detect ~440 Hz (A4)
        for i in 0..8192 {
            let x = (TAU * 220.0 * (i as f32) / sr).sin() * 0.5;
            let y = shifter.process(x, 12);
            assert!(y.is_finite());
            if i >= 2048 {
                tuner.push_sample(y);
            }
        }
        let r = tuner.reading();
        assert!(r.detected, "Transposed pitch should be detected");
        assert_eq!(r.note_name, "A");
        assert_eq!(r.octave, 4);
    }
}
