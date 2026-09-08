/// State of Voice Activity Detection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VadState {
    Silence,
    Speech,
    Hangover,
}

/// Voice Activity Detector using Root-Mean-Square (RMS) Energy,
/// Zero-Crossing Rate (ZCR), and an adaptive noise floor.
pub struct VoiceActivityDetector {
    pub sample_rate: u32,
    speech_threshold: f64,
    silence_threshold: f64,
    noise_floor: f64,
    state: VadState,
    hangover_frames_max: usize,
    hangover_frames_remaining: usize,
}

impl VoiceActivityDetector {
    pub fn new(sample_rate: u32, speech_threshold: f64) -> Self {
        Self {
            sample_rate,
            speech_threshold,
            silence_threshold: speech_threshold * 0.4,
            noise_floor: 50.0,
            state: VadState::Silence,
            hangover_frames_max: 12, // ~240ms at 20ms frames
            hangover_frames_remaining: 0,
        }
    }

    /// Computes Root Mean Square (RMS) energy of an audio frame.
    pub fn compute_rms(samples: &[i16]) -> f64 {
        if samples.is_empty() {
            return 0.0;
        }
        let sum_sq: f64 = samples.iter().map(|&s| (s as f64) * (s as f64)).sum();
        (sum_sq / (samples.len() as f64)).sqrt()
    }

    /// Computes Zero Crossing Rate (ZCR) normalized between 0.0 and 1.0.
    pub fn compute_zcr(samples: &[i16]) -> f64 {
        if samples.len() < 2 {
            return 0.0;
        }
        let mut crossings = 0;
        for i in 1..samples.len() {
            if (samples[i] >= 0 && samples[i - 1] < 0) || (samples[i] < 0 && samples[i - 1] >= 0) {
                crossings += 1;
            }
        }
        crossings as f64 / (samples.len() - 1) as f64
    }

    /// Processes an audio frame (typically 10ms - 30ms) and returns (is_speech, probability).
    pub fn process_frame(&mut self, samples: &[i16]) -> (bool, f64) {
        let rms = Self::compute_rms(samples);

        // Adapt noise floor slowly during silence
        if self.state == VadState::Silence && rms < self.speech_threshold {
            self.noise_floor = self.noise_floor * 0.95 + rms * 0.05;
        }

        let effective_threshold = (self.speech_threshold).max(self.noise_floor * 2.5);
        let prob = (rms / (effective_threshold * 2.0)).clamp(0.0, 1.0);

        match self.state {
            VadState::Silence => {
                if rms > effective_threshold {
                    self.state = VadState::Speech;
                    (true, prob)
                } else {
                    (false, prob)
                }
            }
            VadState::Speech => {
                if rms < self.silence_threshold {
                    self.state = VadState::Hangover;
                    self.hangover_frames_remaining = self.hangover_frames_max;
                    (true, prob)
                } else {
                    (true, prob)
                }
            }
            VadState::Hangover => {
                if rms > effective_threshold {
                    self.state = VadState::Speech;
                    (true, prob)
                } else if self.hangover_frames_remaining > 0 {
                    self.hangover_frames_remaining -= 1;
                    (true, prob)
                } else {
                    self.state = VadState::Silence;
                    (false, prob)
                }
            }
        }
    }

    pub fn state(&self) -> VadState {
        self.state
    }

    pub fn reset(&mut self) {
        self.state = VadState::Silence;
        self.hangover_frames_remaining = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rms_and_zcr() {
        let silence = vec![0i16; 320];
        assert_eq!(VoiceActivityDetector::compute_rms(&silence), 0.0);
        assert_eq!(VoiceActivityDetector::compute_zcr(&silence), 0.0);

        // Sine wave approximation with alternating values
        let tone: Vec<i16> = (0..320).map(|i| if i % 2 == 0 { 5000 } else { -5000 }).collect();
        let rms = VoiceActivityDetector::compute_rms(&tone);
        assert!((rms - 5000.0).abs() < 1.0);
        let zcr = VoiceActivityDetector::compute_zcr(&tone);
        assert_eq!(zcr, 1.0);
    }

    #[test]
    fn test_vad_state_transition() {
        let mut vad = VoiceActivityDetector::new(16000, 500.0);
        assert_eq!(vad.state(), VadState::Silence);

        let quiet = vec![50i16; 320];
        let (speech, _) = vad.process_frame(&quiet);
        assert!(!speech);
        assert_eq!(vad.state(), VadState::Silence);

        let loud = vec![2500i16; 320];
        let (speech, _) = vad.process_frame(&loud);
        assert!(speech);
        assert_eq!(vad.state(), VadState::Speech);
    }
}
