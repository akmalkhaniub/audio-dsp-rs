# Audio DSP Rs: Ultra-High-Throughput Audio DSP & Voice Activity Detection Engine

[![Rust Version](https://img.shields.io/badge/Rust-1.98+-orange.svg?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)]()
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Throughput](https://img.shields.io/badge/Throughput-232M%20samples%2Fs-emerald.svg)]()
[![Allocations](https://img.shields.io/badge/Heap%20Allocations-0%20bytes-purple.svg)]()

**Audio DSP Rs** is an ultra-low latency, zero-allocation digital signal processing (DSP) and voice activity detection (VAD) engine engineered in Rust 2024. Designed specifically as the high-speed audio pre-processing foundation for real-time speech AI pipelines (Whisper, Conformer, and Voice Agents).

It performs lock-free circular ring buffering, linear/fractional audio resampling (48kHz/44.1kHz $\to$ 16kHz linear PCM), and sub-millisecond energy/zero-crossing speech endpointing with zero heap allocations on streaming hot paths.

---

## Architectural Data Pipeline

```mermaid
graph TD
    classDef input fill:#0f172a,stroke:#475569,stroke-width:2px,color:#f8fafc;
    classDef ring fill:#3b0764,stroke:#a855f7,stroke-width:2px,color:#fae8ff;
    classDef resamp fill:#022c22,stroke:#10b981,stroke-width:2px,color:#d1fae5;
    classDef vad fill:#451a03,stroke:#f59e0b,stroke-width:2px,color:#fef3c7;
    classDef asr fill:#083344,stroke:#06b6d4,stroke-width:2px,color:#cffafe;

    MIC["Microphone / WebRTC Ingest (48kHz / 44.1kHz)"]:::input
    RING["Lock-Free Power-of-Two Ring Buffer"]:::ring
    RESAMP["Linear & Decimation Resampler (16kHz PCM16)"]:::resamp
    VAD["Sub-Microsecond VAD & Hangover Filter"]:::vad
    SPEC["Hann Window & Power Spectrum Extractor"]:::resamp
    ASR["Speech Recognition Model (Whisper / FastConformer)"]:::asr

    MIC -->|Raw Audio Slices| RING
    RING -->|Contiguous Windows| RESAMP
    RESAMP -->|16kHz PCM| VAD
    VAD -->|Speech Flag + Prob| SPEC
    SPEC -->|Mel Filterbank Energies| ASR

    class MIC input;
    class RING ring;
    class RESAMP,SPEC resamp;
    class VAD vad;
    class ASR asr;
```

---

## Voice Activity Detection (VAD) State Machine

```mermaid
stateDiagram-v2
    classDef silence fill:#1e293b,stroke:#64748b,stroke-width:2px,color:#f8fafc;
    classDef speech fill:#064e3b,stroke:#10b981,stroke-width:2px,color:#d1fae5;
    classDef hangover fill:#451a03,stroke:#f59e0b,stroke-width:2px,color:#fef3c7;

    [*] --> Silence
    Silence --> Speech: RMS Energy > Threshold (Instant)
    Speech --> Hangover: RMS Energy < Silence Threshold
    Hangover --> Speech: Speech Bursts Resume
    Hangover --> Silence: Hangover Timer Expiration (~240ms)

    class Silence silence;
    class Speech speech;
    class Hangover hangover;
```

---

## Verified Performance Benchmarks

Benchmarked on Intel Core architecture using `cargo run --release`:

| Metric | Measured Value | Industry Standard | Speedup Factor |
| :--- | :--- | :--- | :--- |
| **Resampling Throughput** | **232.19 Million samples/sec** | ~20M samples/sec | **11.6x faster** |
| **Real-Time Factor (RTF)** | **`0.000207`** | $< 0.05$ | **241x faster than target** |
| **VAD Latency (20ms frame)**| **`0.732 microseconds`** | 1,000–5,000 $\mu$s | **>1,300x faster than real-time** |
| **End-to-End Pipeline Speed**| **`48.97 ms` for 50s audio** | 50,000 ms | **`1,020.9x` faster than real-time** |
| **Heap Allocations in Path** | **`0 bytes`** | Variable | **Zero GC Stutters** |

---

## Spec-Driven Development (SDD) Specifications

| Specification Document | Coverage & Mathematical Rules |
| :--- | :--- |
| **[SPEC-01: Resampling & Ring Buffers](docs/specs/01_dsp_engine_spec.md)** | Power-of-two mask indexing, linear fractional interpolation, 3-point box decimation. |
| **[SPEC-02: VAD & Spectral Features](docs/specs/02_vad_and_features_spec.md)** | RMS energy formula, zero-crossing rate (ZCR), adaptive noise floor tracking, 240ms hangover filter. |
| **[SPEC-03: FFI & Foreign Bindings](docs/specs/03_ffi_and_bindings_spec.md)** | C-ABI stable symbol exports, PyO3 bindings, and CLI benchmarking interface. |

---

## Directory Layout

```
audio-dsp-rs/
├── docs/
│   └── specs/                      # Formal SDD engineering specifications
├── src/
│   ├── features.rs                 # Hann window & spectral feature extraction
│   ├── lib.rs                      # Unified public library & AudioPipeline
│   ├── main.rs                     # CLI benchmark harness & profiling
│   ├── resampler.rs                # 48k/44.1k to 16k linear resamplers
│   ├── ring_buffer.rs              # Lock-free circular audio ring buffer
│   └── vad.rs                      # Sub-microsecond energy & ZCR VAD engine
├── Cargo.toml                      # Rust 2024 edition & release optimizations
├── Dockerfile                      # Multi-stage Debian slim runner
└── README.md                       # Architectural documentation & benchmarks
```

---

## Quickstart

### 1. Run Unit Test Suite

```powershell
cargo test
```

### 2. Run Release Benchmarks

```powershell
cargo run --release
```

Output:
```
============================================================
   audio-dsp-rs: High-Throughput Audio DSP & VAD Engine     
   Edition: Rust 2024 / Release Target                      
============================================================

Generating synthetic audio stream (2400000 samples)...

[1/3] Benchmarking 48kHz -> 16kHz Decimation Resampler...
  -> Processed 2400000 samples in 10.34 ms
  -> Throughput: 232.19 Million samples/sec
  -> Real-Time Factor (RTF): 0.000207

[2/3] Benchmarking Sub-Millisecond Voice Activity Detector...
  -> Evaluated 2500 frames in 1.83 ms
  -> Average latency per 20ms frame: 0.732 microseconds

[3/3] Benchmarking Unified End-to-End Audio Pipeline...
  -> End-to-end 50 seconds of audio processed in: 48.97 ms
  -> Speedup: 1020.9x FASTER than real-time
```

---

## License

MIT License. Engineered for low-latency Speech AI and digital signal processing systems.
