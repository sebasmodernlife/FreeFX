#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TunerReading {
    pub detected: bool,
    pub frequency_hz: f32,
    pub note_name: &'static str,
    pub octave: i32,
    /// Deviation from nearest semitone in cents (-50.0 to +50.0)
    pub cents: f32,
}

impl Default for TunerReading {
    fn default() -> Self {
        Self {
            detected: false,
            frequency_hz: 0.0,
            note_name: "--",
            octave: 0,
            cents: 0.0,
        }
    }
}

const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

const WINDOW_SIZE: usize = 2048;
const HALF_WINDOW: usize = WINDOW_SIZE / 2;

/// Real-time YIN pitch detector for guitar (supports down to ~55 Hz Drop A / bass up to ~1200 Hz).
pub struct Tuner {
    sample_rate: f32,
    ref_a4_hz: f32,
    ring: Vec<f32>,
    write_pos: usize,
    samples_since_update: usize,
    diff: Vec<f32>,
    cmndf: Vec<f32>,
    last_reading: TunerReading,
}

impl Tuner {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate: sample_rate.max(8000.0),
            ref_a4_hz: 440.0,
            ring: vec![0.0; WINDOW_SIZE],
            write_pos: 0,
            samples_since_update: 0,
            diff: vec![0.0; HALF_WINDOW],
            cmndf: vec![0.0; HALF_WINDOW],
            last_reading: TunerReading::default(),
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate.max(8000.0);
    }

    pub fn set_ref_a4(&mut self, ref_hz: f32) {
        self.ref_a4_hz = ref_hz.clamp(415.0, 465.0);
    }

    pub fn reading(&self) -> TunerReading {
        self.last_reading
    }

    #[inline]
    pub fn push_sample(&mut self, sample: f32) {
        self.ring[self.write_pos] = sample;
        self.write_pos = (self.write_pos + 1) % WINDOW_SIZE;
        self.samples_since_update += 1;

        if self.samples_since_update >= 1024 {
            self.samples_since_update = 0;
            self.analyze();
        }
    }

    fn analyze(&mut self) {
        // Compute RMS to ignore noise floor
        let mut energy = 0.0_f32;
        for &s in &self.ring {
            energy += s * s;
        }
        let rms = (energy / WINDOW_SIZE as f32).sqrt();
        if rms < 0.008 {
            self.last_reading.detected = false;
            return;
        }

        // Min/max lag for guitar range (~50 Hz to ~1300 Hz)
        let min_tau = ((self.sample_rate / 1300.0) as usize).max(2);
        let max_tau = ((self.sample_rate / 50.0) as usize).min(HALF_WINDOW - 1);
        if min_tau >= max_tau {
            self.last_reading.detected = false;
            return;
        }

        // Step 1 & 2: Difference function + Cumulative Mean Normalized Difference Function (CMNDF)
        self.diff[0] = 0.0;
        self.cmndf[0] = 1.0;
        let mut running_sum = 0.0_f32;
        let start = self.write_pos; // oldest sample in circular buffer

        for tau in 1..=max_tau {
            let mut sum = 0.0_f32;
            for j in 0..HALF_WINDOW {
                let idx1 = (start + j) & (WINDOW_SIZE - 1);
                let idx2 = (start + j + tau) & (WINDOW_SIZE - 1);
                let d = self.ring[idx1] - self.ring[idx2];
                sum += d * d;
            }
            self.diff[tau] = sum;
            running_sum += sum;
            self.cmndf[tau] = if running_sum > 1e-12 {
                sum * (tau as f32) / running_sum
            } else {
                1.0
            };
        }

        // Step 3: Absolute threshold (0.15)
        let threshold = 0.15_f32;
        let mut tau_estimate = None;
        let mut tau = min_tau;
        while tau <= max_tau {
            if self.cmndf[tau] < threshold {
                while tau + 1 <= max_tau && self.cmndf[tau + 1] < self.cmndf[tau] {
                    tau += 1;
                }
                tau_estimate = Some(tau);
                break;
            }
            tau += 1;
        }

        let Some(best_tau) = tau_estimate else {
            self.last_reading.detected = false;
            return;
        };

        // Step 4: Parabolic interpolation for sub-sample precision
        let refined_tau = if best_tau > 1 && best_tau + 1 <= max_tau {
            let s0 = self.cmndf[best_tau - 1];
            let s1 = self.cmndf[best_tau];
            let s2 = self.cmndf[best_tau + 1];
            let denom = 2.0 * (2.0 * s1 - s2 - s0);
            if denom.abs() > 1e-12 {
                best_tau as f32 + (s2 - s0) / denom
            } else {
                best_tau as f32
            }
        } else {
            best_tau as f32
        };

        let freq = self.sample_rate / refined_tau;
        if !(50.0..=1300.0).contains(&freq) {
            self.last_reading.detected = false;
            return;
        }

        // Convert frequency to MIDI note + cents
        let midi_float = 69.0 + 12.0 * (freq / self.ref_a4_hz).log2();
        let midi_round = midi_float.round() as i32;
        let cents = (midi_float - midi_round as f32) * 100.0;
        let note_idx = midi_round.rem_euclid(12) as usize;
        let octave = (midi_round / 12) - 1;

        self.last_reading = TunerReading {
            detected: true,
            frequency_hz: freq,
            note_name: NOTE_NAMES[note_idx],
            octave,
            cents,
        };
    }
}
