/// AudioResampler provides fast linear interpolation audio resampling
/// converting browser 48kHz or 44.1kHz capture audio to 16kHz ASR standard audio.
pub struct AudioResampler {
    pub input_rate: u32,
    pub output_rate: u32,
    ratio: f64,
}

impl AudioResampler {
    pub fn new(input_rate: u32, output_rate: u32) -> Self {
        assert!(input_rate > 0 && output_rate > 0, "sample rates must be positive");
        Self {
            input_rate,
            output_rate,
            ratio: input_rate as f64 / output_rate as f64,
        }
    }

    /// Resamples an input slice of 16-bit PCM samples into the destination slice.
    /// Returns the number of output samples generated.
    pub fn resample(&self, src: &[i16], dst: &mut [i16]) -> usize {
        if src.is_empty() || dst.is_empty() {
            return 0;
        }

        let expected_out = ((src.len() as f64) / self.ratio).floor() as usize;
        let out_count = expected_out.min(dst.len());

        for (i, slot) in dst.iter_mut().enumerate().take(out_count) {
            let src_idx = (i as f64) * self.ratio;
            let idx_floor = src_idx.floor() as usize;
            let alpha = src_idx - (idx_floor as f64);

            if idx_floor + 1 < src.len() {
                let s0 = src[idx_floor] as f64;
                let s1 = src[idx_floor + 1] as f64;
                let interpolated = s0 * (1.0 - alpha) + s1 * alpha;
                *slot = interpolated.clamp(-32768.0, 32767.0) as i16;
            } else if idx_floor < src.len() {
                *slot = src[idx_floor];
            } else {
                break;
            }
        }

        out_count
    }

    /// Optimized 3:1 integer decimation path specifically for 48kHz -> 16kHz.
    pub fn resample_48k_to_16k(src: &[i16], dst: &mut [i16]) -> usize {
        let out_len = (src.len() / 3).min(dst.len());
        for (i, slot) in dst.iter_mut().enumerate().take(out_len) {
            let base = i * 3;
            // 3-point box filter anti-aliasing
            let avg = ((src[base] as i32) + (src[base + 1] as i32) + (src[base + 2] as i32)) / 3;
            *slot = avg as i16;
        }
        out_len
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resample_48k_to_16k_box() {
        let input = [300i16, 300, 300, 600, 600, 600];
        let mut output = [0i16; 2];

        let count = AudioResampler::resample_48k_to_16k(&input, &mut output);
        assert_eq!(count, 2);
        assert_eq!(output[0], 300);
        assert_eq!(output[1], 600);
    }

    #[test]
    fn test_resample_arbitrary() {
        let resampler = AudioResampler::new(44100, 16000);
        let input = vec![1000i16; 4410];
        let mut output = vec![0i16; 2000];

        let count = resampler.resample(&input, &mut output);
        assert_eq!(count, 1600);
        for &sample in &output[..count] {
            assert_eq!(sample, 1000);
        }
    }
}
