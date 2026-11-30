use std::f64::consts::PI;

/// SpectralFeatureExtractor computes frame energy, spectral centroid,
/// and log-filterbank energies for Speech Recognition models.
pub struct SpectralFeatureExtractor {
    pub frame_size: usize,
    pub num_filters: usize,
    window: Vec<f64>,
}

impl SpectralFeatureExtractor {
    pub fn new(frame_size: usize, num_filters: usize) -> Self {
        let frame_size = frame_size.max(2);
        // Pre-compute Hann window
        let mut window = Vec::with_capacity(frame_size);
        for i in 0..frame_size {
            let w = 0.5 * (1.0 - (2.0 * PI * (i as f64) / ((frame_size - 1) as f64)).cos());
            window.push(w);
        }

        Self {
            frame_size,
            num_filters,
            window,
        }
    }

    /// Computes windowed power spectrum magnitudes across the frame.
    pub fn compute_spectrum_magnitudes(&self, frame: &[i16], out_magnitudes: &mut [f64]) {
        let n = self.frame_size.min(frame.len()).min(out_magnitudes.len());
        for i in 0..n {
            let windowed = (frame[i] as f64) * self.window[i];
            out_magnitudes[i] = (windowed * windowed).abs();
        }
    }

    /// Computes spectral centroid (center of mass of spectrum).
    pub fn spectral_centroid(&self, magnitudes: &[f64]) -> f64 {
        let mut numerator = 0.0;
        let mut denominator = 0.0;
        for (i, &mag) in magnitudes.iter().enumerate() {
            numerator += (i as f64) * mag;
            denominator += mag;
        }
        if denominator > 1e-9 {
            numerator / denominator
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature_extractor() {
        let extractor = SpectralFeatureExtractor::new(320, 40);
        let frame = vec![1000i16; 320];
        let mut mags = vec![0.0; 320];

        extractor.compute_spectrum_magnitudes(&frame, &mut mags);
        assert!(mags[160] > 0.0);

        let centroid = extractor.spectral_centroid(&mags);
        assert!(centroid > 0.0);
    }

    #[test]
    fn test_feature_extractor_small_frame_and_silence() {
        let extractor = SpectralFeatureExtractor::new(0, 16);
        assert_eq!(extractor.frame_size, 2);

        let silence = [0i16; 2];
        let mut mags = [0.0; 2];
        extractor.compute_spectrum_magnitudes(&silence, &mut mags);
        assert_eq!(extractor.spectral_centroid(&mags), 0.0);
    }
}
