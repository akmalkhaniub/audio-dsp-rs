# SPEC-01: Audio Resampling & Circular Ring Buffer Architecture

## 1. Scope & Mathematical Formulation
`audio-dsp-rs` provides high-throughput, deterministic audio pre-processing for Speech AI ingest pipelines. Browser WebRTC microphones typically capture at 44.1kHz or 48kHz, whereas Automatic Speech Recognition (ASR) models (Whisper, Conformer) require 16kHz linear PCM.

### Resampling Invariants
- Input rate $F_{in} \in \{44100, 48000\}$, Output rate $F_{out} = 16000$.
- Resampling Ratio $\rho = \frac{F_{in}}{F_{out}}$ (e.g. $3.0$ for 48kHz $\to$ 16kHz).
- High-efficiency interpolation:
  $$y[n] = (1 - \alpha) \cdot x[\lfloor n \cdot \rho \rfloor] + \alpha \cdot x[\lfloor n \cdot \rho \rfloor + 1]$$
  where $\alpha = (n \cdot \rho) - \lfloor n \cdot \rho \rfloor$.

---

## 2. Lock-Free Circular Ring Buffer

```mermaid
graph TD
    classDef stream fill:#083344,stroke:#06b6d4,stroke-width:2px,color:#cffafe;
    classDef buffer fill:#3b0764,stroke:#a855f7,stroke-width:2px,color:#fae8ff;
    classDef dsp fill:#022c22,stroke:#10b981,stroke-width:2px,color:#d1fae5;
    classDef asr fill:#451a03,stroke:#f59e0b,stroke-width:2px,color:#fef3c7;

    IN["Streaming Audio Frames (48kHz)"]:::stream --> WRITE["Atomic Write Head"]:::buffer
    WRITE --> RING["Contiguous Circular Ring (2^N Power of Two)"]:::buffer
    RING --> READ["Atomic Read Head (Windowed Chunks)"]:::buffer
    READ --> RESAMP["Zero-Copy Resampler (16kHz)"]:::dsp
    RESAMP --> ASR["Whisper / ASR Ingestion Queue"]:::asr

    class IN stream;
    class WRITE,RING,READ buffer;
    class RESAMP dsp;
    class ASR asr;
```
