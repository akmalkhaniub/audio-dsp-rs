pub mod ring_buffer;
pub mod resampler;
pub mod vad;
pub mod features;

pub use ring_buffer::AudioRingBuffer;
pub use resampler::AudioResampler;
pub use vad::{VoiceActivityDetector, VadState};
pub use features::SpectralFeatureExtractor;

/// Unified real-time audio pipeline combining ring buffering,
/// resampling to 16kHz, and voice activity detection.
pub struct AudioPipeline {
    resampler: AudioResampler,
    vad: VoiceActivityDetector,
    ring_buffer: AudioRingBuffer,
    resample_temp: Vec<i16>,
}

impl AudioPipeline {
    pub fn new(input_rate: u32, target_rate: u32, vad_threshold: f64) -> Self {
        Self {
            resampler: AudioResampler::new(input_rate, target_rate),
            vad: VoiceActivityDetector::new(target_rate, vad_threshold),
            ring_buffer: AudioRingBuffer::new(4096),
            resample_temp: vec![0i16; 2048],
        }
    }

    /// Feeds streaming audio from microphone or network socket.
    /// Resamples to 16kHz and runs VAD.
    /// Returns (is_speech, probability, count_of_resampled_samples).
    pub fn process_chunk(&mut self, input: &[i16]) -> (bool, f64, usize) {
        let count = self.resampler.resample(input, &mut self.resample_temp);
        if count == 0 {
            return (false, 0.0, 0);
        }

        let resampled_slice = &self.resample_temp[..count];
        self.ring_buffer.write(resampled_slice);

        let (is_speech, prob) = self.vad.process_frame(resampled_slice);
        (is_speech, prob, count)
    }

    pub fn vad_state(&self) -> VadState {
        self.vad.state()
    }

    pub fn buffered_samples(&self) -> usize {
        self.ring_buffer.len()
    }

    pub fn clear(&mut self) {
        self.ring_buffer.clear();
        self.vad.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_pipeline_end_to_end() {
        let mut pipeline = AudioPipeline::new(48000, 16000, 500.0);
        assert_eq!(pipeline.vad_state(), VadState::Silence);
        assert_eq!(pipeline.buffered_samples(), 0);

        // Empty input produces no resampled samples
        assert_eq!(pipeline.process_chunk(&[]), (false, 0.0, 0));

        // Loud 48kHz speech chunk (~20ms = 960 samples -> ~320 at 16kHz)
        let speech = vec![3000i16; 960];
        let (is_speech, prob, count) = pipeline.process_chunk(&speech);
        assert!(is_speech);
        assert!(prob > 0.5);
        assert!(count > 0);
        assert_eq!(pipeline.vad_state(), VadState::Speech);
        assert_eq!(pipeline.buffered_samples(), count);

        pipeline.clear();
        assert_eq!(pipeline.vad_state(), VadState::Silence);
        assert_eq!(pipeline.buffered_samples(), 0);
    }
}
