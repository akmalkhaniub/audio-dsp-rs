# SPEC-02: Voice Activity Detection (VAD) & Spectral Features

## 1. Zero-Crossing & RMS Energy Formulation
Voice Activity Detection classifies 10ms–30ms audio windows into Speech vs. Silence using dual-feature heuristics:
1. **Root-Mean-Square Energy:**
   $$E = \sqrt{\frac{1}{N} \sum_{i=0}^{N-1} x[i]^2}$$
2. **Zero-Crossing Rate (ZCR):**
   $$ZCR = \frac{1}{2(N-1)} \sum_{i=1}^{N-1} |\text{sgn}(x[i]) - \text{sgn}(x[i-1])|$$

### State Machine & Hangover Filter
To prevent clipped syllables at speech endings:
- **Speech Threshold:** $E > \theta_{speech}$ triggers instant `SpeechStart`.
- **Hangover Counter:** When energy drops below $\theta_{silence}$, state persists in `Speech` for $H = 250\text{ms}$ before transitioning to `Silence`.

---

## 2. VAD State Machine

```mermaid
stateDiagram-v2
    direction LR
    [*] --> Silence
    Silence --> Speech: Energy > Threshold (Instant)
    Speech --> Hangover: Energy < Threshold
    Hangover --> Speech: Energy > Threshold
    Hangover --> Silence: Timer > 250ms (Clean End)
```
