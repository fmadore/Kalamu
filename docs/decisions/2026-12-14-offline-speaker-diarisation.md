# 2026-12-14 · Offline and institutional speaker diarisation

*Superseded in part on 30 December 2026: RTen runs the two networks, not tract
([decision](2026-12-30-speaker-labels-by-rten.md)).*

## Context

Issue #310 asks for speaker diarisation without sending recordings to a commercial cloud: sensitive
fieldwork interviews (including special-category personal data under the GDPR) can already be
transcribed offline with **Whisper** or **Cohere Transcribe 2** and analysed with **Gemma 4** or a
researcher's own server inside a project locked to this computer (#282), but both offline speech
engines previously declared `speakers: false`. Without speaker labels, offline transcripts lacked
turns for *Analyse this interview* (#38), speaker renaming in the review, and clean hand-off to
REFI-QDA (#285) or assisted pseudonymisation (#214).

## Two paths weighed

### Path 1 — Local speaker diarisation inside `kalamu-offline` (chosen as primary path)

Run a compact neural segmentation + speaker-embedding pipeline directly in Rust on the 16 kHz PCM
audio already decoded for Whisper and Cohere Transcribe 2, with its weights downloaded on demand
from **Settings › Offline models** just like Silero VAD or EmbeddingGemma 2.

**Inference runtime considered:**

| Runtime | Language / build | Store & cross-platform fit | Licences (`deny.toml`) |
| --- | --- | --- | --- |
| **`tract-onnx` 0.23.11** (chosen) | Pure Rust + build-time SIMD assembly kernels (no C++, no `unsafe`, no native `.dll`/`.dylib`/`.so`). On Windows x64, `crates/offline/cmake/windows-x64.cmake` selects `clang-cl` for CMake builds alone so `tract-linalg` stays on MSVC's `cl.exe` + `ml64.exe` (its 0.23.11 AVX-512 VNNI probe renders MASM syntax when `CC=clang-cl` is set globally). | Identical build on Windows x64, Windows ARM64, macOS Apple Silicon (standalone + Mac App Store sandbox), Linux x86-64; no sidecar binary needed | MIT OR Apache-2.0; all 120 transitive crates pass `deny.toml` |
| `ort` (ONNX Runtime) | C++ shared/static runtime (`ort-sys` fetches prebuilt binaries or compiles C++) | Extra per-target native binaries to bundle, sign and sandbox on Windows ARM64 and Mac App Store | MIT / Apache-2.0, but adds supply-chain and packaging complexity |
| `sherpa-rs` / `pyannote-rs` | C++ / ONNX Runtime bindings | Same native bundling issues as `ort`, plus Windows ARM64 build fragility | MIT |

**Models chosen (non-gated, pinned by commit SHA and SHA-256, 32.5 MB total):**

1. **Segmentation**: `pyannote-segmentation-3.0` (MIT, 5.99 MB), converted to ONNX with dynamic
   `[N, 1, T]` input by `k2-fsa` (`csukuangfj/sherpa-onnx-pyannote-segmentation-3-0`, commit
   `9403a6902bb58e3d5ae8c7e77c3422de279db2e0`, `model.onnx`, SHA-256
   `220ad67ca923bef2fa91f2390c786097bf305bceb5e261d4af67b38e938e1079`).
2. **Speaker embeddings**: `wespeaker-voxceleb-resnet34-LM` (CC-BY-4.0, 26.53 MB), official
   WeSpeaker ONNX export (`Wespeaker/wespeaker-voxceleb-resnet34-LM`, commit
   `f0c48c298fd835726c27956a5d617bad7115627e`, `voxceleb_resnet34_LM.onnx`, SHA-256
   `7bb2f06e9df17cdf1ef14ee8a15ab08ed28e8d0ef5054ee135741560df2ec068`).

This is the exact segmentation + embedding pair used by `pyannote/speaker-diarization-3.1` and
`sherpa-onnx`, downloaded together as one paired `ModelFile` (`speaker-diarisation`, 32.5 MB) into
`data/diarisation-models/`.

**Spike verification on `samples/interview-two-speakers.wav` (90.23 s, two French voices, Windows ARM64 CPU):**

- Both models load and optimise in `tract-onnx 0.23.11` in **0.66 s**.
- Segmentation (18 × 10 s windows at 5 s shift) runs in **3.64 s** (~25× real-time).
- 31 WeSpeaker ResNet34-LM embeddings run in **28.5 s** on a single core (and scale across CPU
  cores via `std::thread::scope` capped by `cpu::threads`, bringing a 90 s interview down to ~8 s
  on multi-core machines).
- Agglomerative Hierarchical Clustering (average linkage, cosine distance) cleanly separated the two
  speakers with intra-speaker merge distance ≤ 0.621 and inter-speaker distance 0.784, recovering
  all 11 turns of the interview with zero speaker swaps at threshold `0.70`.

### Path 2 — Institutional transcription and diarisation server (already complementary)

PR #468 (`feat/local-audio-complete`) already added OpenAI-compatible `/audio/transcriptions`
support to `OwnServer` (`crates/providers/src/own/transcribe.rs`), trialling audio models with a
bundled 0.5 s WAV clip, sending `response_format=verbose_json`, and parsing `speaker` /
`speaker_id` fields through `speaker_label` and `join_turns` whenever the server returns them.

Because a 0.5 s generated tone contains no human voices, the automatic trial cannot prove whether
an arbitrary server actually performs diarisation, so `OwnModel` continues not to claim
`speakers: true` in the catalogue (`AGENTS.md`: a server earns capabilities in its trial, never by
assumption). However, any institutional WhisperX, `speaches`, or university gateway that includes
`speaker` / `speaker_id` in its `verbose_json` segments automatically delivers labelled turns into
Kalamu's review, speaker renaming, snapshots, and exports — including inside a project locked to
that named server (#282).

## Decisions

### Pipeline (`crates/offline/src/diarize/`)

1. **Segmentation (`mod.rs`)**: 10 s windows (160,000 samples at 16 kHz) with a 5 s shift (50%
   overlap). Each chunk yields 589 frames × 7 powerset classes (`silence`, `s0`, `s1`, `s2`,
   `s0+s1`, `s0+s2`, `s1+s2`), mapped to per-frame multi-label local speaker activity using
   pyannote's exact receptive field (`size = 991`, `shift = 270`).
2. **Kaldi Mel filterbank (`fbank.rs`)**: pure-Rust 80-bin log-Mel filterbank via `rustfft`
   (already a transitive dependency of `tract-onnx`, so zero extra crates): 25 ms frame (400
   samples), 10 ms shift (160 samples), Povey window (`hann^0.85`), DC removal, 0.97 pre-emphasis,
   `32768.0` amplitude scaling matching `torchaudio.compliance.kaldi.fbank`, and per-utterance
   cepstral mean normalisation (CMN).
3. **Embeddings (`mod.rs`)**: for each active local speaker in a chunk (preferring non-overlapping
   speech, capped at 5 s per chunk-speaker, skipping spans shorter than 0.35 s), extract a
   256-dim L2-normalised WeSpeaker embedding. Embeddings run across worker threads bounded by
   `cpu::threads` (leaving a core for the interface) and check `StopSignal` between items so
   *Stop now* / *Cancel* ends within ~1 s.
4. **Clustering (`cluster.rs`)**: average-linkage (UPGMA) Agglomerative Hierarchical Clustering
   on cosine distance over the entire recording piece at once (preventing drift within a 20-minute
   piece). Uses `SetupOptions::speakers` when explicitly given, or stops at cosine distance
   threshold `0.70` automatically.
5. **Alignment & turn joining (`align.rs`)**: maps each ASR segment from Whisper or Cohere
   Transcribe 2 to the diarisation speaker with maximum temporal overlap (falling back to the
   nearest turn within 1.5 s when a short segment sits on a boundary), renumbers speakers in order
   of first appearance (`Speaker 1`, `Speaker 2`, …), and joins consecutive same-speaker clauses
   into turns (max 2 s pause, max 30 s turn, never merging across overlapping speakers — matching
   `crates/providers/src/turns.rs`).

### Shared by Whisper and Cohere Transcribe 2

- One `Arc<Diarizer>` is constructed in `headless::providers::offline` and shared by both
  `Whisper` and `CohereTranscribe`, with the same idle-unload janitor (`IDLE_UNLOAD`) and
  `Release` callback on model removal.
- `crates/catalog/catalog.json` sets `"speakers": true` on all four Whisper models and both
  Cohere Transcribe 2 models.
- `Provider::check_ready_with_options` (defaulting to `check_ready`) lets `Whisper` and
  `CohereTranscribe` verify `speaker-diarisation` is installed only when `options.diarize` is true.
  Missing diarisation models pause a job with `JobHold::NotDownloaded` (naming *Speaker
  labelling*), and **New job** disables **Start** with a clear notice and a **Download in
  Settings** button until the researcher either downloads the 32.5 MB model or turns off
  *Label speakers*.
- Provenance (`sent_settings`) records `diarize = true`,
  `diarisation_model = "pyannote-segmentation-3.0 + wespeaker-voxceleb-resnet34-LM"`,
  `diarisation_device = "cpu"`, and `speakers` when explicitly set.

### Honest limits on field audio

- **Overlapping speech and noise**: pyannote-segmentation-3.0 detects up to two simultaneous
  speakers per frame, and embeddings prefer non-overlapping spans, but heavy crosstalk, courtyard
  or market noise, and very brief backchannels still cause occasional mis-attributions compared to
  large cloud models.
- **Recordings longer than 20 minutes**: Kalamu splits long recordings into 20-minute pieces;
  diarisation clusters across each piece whole, so speaker labels stay consistent within a piece
  but may swap numbers across a 20-minute split boundary (the same limit as cloud diarisation).
- **CPU only**: diarisation runs on the processor on every system; on a 20-minute piece this adds
  roughly 1–3 minutes depending on core count and speech density.

## Architecture checkpoint

- **Dependencies still point inwards.** `tract-onnx` and `rustfft` live only inside `kalamu-offline`
  (workspace dependency), never in `core` or `engine`.
- **Single-point OS separation preserved.** Pure Rust with no platform `cfg` branches.
- **Privacy.** Downloads come from `huggingface.co`, already listed in `docs/privacy.md`; audio
  never leaves the computer.
