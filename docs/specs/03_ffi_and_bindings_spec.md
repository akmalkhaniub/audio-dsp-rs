# SPEC-03: FFI, Foreign Language Bindings, & CLI Interface

## 1. C-FFI Export Interface
`audio-dsp-rs` provides stable C-ABI symbols (`#[no_mangle] extern "C"`) for zero-overhead embedding in Go, Python, and C/C++:
- `audio_dsp_create_vad(sample_rate: u32, threshold_rms: f32) -> *mut VadContext`
- `audio_dsp_process_frame(ctx: *mut VadContext, samples: *const i16, len: usize) -> u8`
- `audio_dsp_resample_48k_to_16k(src: *const i16, src_len: usize, dst: *mut i16, dst_capacity: usize) -> usize`
- `audio_dsp_destroy_vad(ctx: *mut VadContext)`

---

## 2. CLI Benchmark Architecture
A standalone command-line executable (`cargo run --release`) executes deterministic synthetic audio sweeps:
- Evaluates raw resampling throughput in Megasamples/sec.
- Calculates Real-Time Factor (RTF). Target: RTF $< 0.005$ (200x faster than real-time on CPU).
