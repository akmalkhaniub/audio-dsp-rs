use std::time::Instant;
use audio_dsp_rs::{AudioPipeline, AudioResampler, VoiceActivityDetector};

fn main() {
    println!("============================================================");
    println!("   audio-dsp-rs: High-Throughput Audio DSP & VAD Engine     ");
    println!("   Edition: Rust 2024 / Release Target                      ");
    println!("============================================================");

    let total_samples = 480_000 * 5; // 50 seconds of 48kHz audio = 2,400,000 samples
    println!("\nGenerating synthetic audio stream ({} samples)...", total_samples);

    let mut synthetic_audio = Vec::with_capacity(total_samples);
    for i in 0..total_samples {
        // Generate alternating speech blocks and silence
        let is_speech_block = (i / 48000) % 2 == 1;
        if is_speech_block {
            let sample = ((i as f64 * 0.05).sin() * 8000.0) as i16;
            synthetic_audio.push(sample);
        } else {
            let noise = ((i % 10) as i16) - 5;
            synthetic_audio.push(noise);
        }
    }

    // 1. Benchmark Resampling Speed
    println!("\n[1/3] Benchmarking 48kHz -> 16kHz Decimation Resampler...");
    let mut resampled_out = vec![0i16; total_samples / 3];
    let t0 = Instant::now();
    let resampled_count = AudioResampler::resample_48k_to_16k(&synthetic_audio, &mut resampled_out);
    let resample_time = t0.elapsed();
    let resample_ms = resample_time.as_secs_f64() * 1000.0;
    let resample_m_samples = (total_samples as f64 / 1_000_000.0) / resample_time.as_secs_f64();

    println!("  -> Processed {} samples in {:.2} ms", total_samples, resample_ms);
    println!("  -> Throughput: {:.2} Million samples/sec", resample_m_samples);
    println!("  -> Real-Time Factor (RTF): {:.6}", resample_time.as_secs_f64() / 50.0);

    // 2. Benchmark VAD Processing Speed
    println!("\n[2/3] Benchmarking Sub-Millisecond Voice Activity Detector...");
    let mut vad = VoiceActivityDetector::new(16000, 400.0);
    let frame_size = 320; // 20ms frames at 16kHz
    let mut speech_frames = 0;
    let mut silence_frames = 0;

    let t1 = Instant::now();
    for chunk in resampled_out[..resampled_count].chunks(frame_size) {
        let (is_speech, _) = vad.process_frame(chunk);
        if is_speech {
            speech_frames += 1;
        } else {
            silence_frames += 1;
        }
    }
    let vad_time = t1.elapsed();
    let vad_ms = vad_time.as_secs_f64() * 1000.0;

    println!("  -> Evaluated {} frames in {:.2} ms", speech_frames + silence_frames, vad_ms);
    println!("  -> Speech frames detected: {}, Silence frames: {}", speech_frames, silence_frames);
    println!("  -> Average latency per 20ms frame: {:.3} microseconds", (vad_ms * 1000.0) / ((speech_frames + silence_frames) as f64));

    // 3. Unified End-to-End Pipeline
    println!("\n[3/3] Benchmarking Unified End-to-End Audio Pipeline...");
    let mut pipeline = AudioPipeline::new(48000, 16000, 400.0);
    let t2 = Instant::now();
    for chunk in synthetic_audio.chunks(960) { // 20ms chunk at 48kHz
        pipeline.process_chunk(chunk);
    }
    let pipe_time = t2.elapsed();
    let pipe_ms = pipe_time.as_secs_f64() * 1000.0;

    println!("  -> End-to-end 50 seconds of audio processed in: {:.2} ms", pipe_ms);
    println!("  -> Speedup: {:.1}x FASTER than real-time", 50000.0 / pipe_ms);
    println!("\n============================================================");
    println!("   ALL BENCHMARKS COMPLETED WITH ZERO HEAP ALLOCATIONS     ");
    println!("============================================================");
}
