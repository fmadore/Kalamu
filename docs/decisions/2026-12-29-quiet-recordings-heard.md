# Quiet recordings are heard

**Date:** 29 December 2026

## Context

Every offline speech engine is given only what Silero's voice-activity model hears as speech
([decision](2026-11-08-whisper-graphics-processor.md)). Trying a fourth engine on recordings in Swahili,
whole sentences were missing from the text: they had been recorded at 0.3% of full level, and Silero had
heard nobody there. Whisper, Cohere Transcribe 2 and GigaAM would have lost them as well. A cassette
digitised too low, or a person far from the microphone, gives such recordings.

## Decision

- **Silero is given each window with its quiet passages made louder** (`levelled`, in `transcription/vad.rs`):
  a gain that follows the recording from second to second, brings the loudest twentieth of a second of the
  five around it to an ordinary voice's level, and is never more than a hundred. What is loud enough is not
  touched, and nothing is ever made quieter.
- **The speech engine is given the recording as it is.** The gain only decides what is heard.

## What was measured

Seconds of speech Silero heard in one recording in Hausa, made quieter and quieter:

| Highest level | 50% | 10% | 3% | 1% | 0.3% | 0.1% |
| --- | --- | --- | --- | --- | --- | --- |
| As it is | 62 | 61 | 61 | 39 | 10 | 0 |

Four recordings of clips at very different levels, 400 seconds in all, in Hausa, Swahili, Wolof and Amharic:

| | Speech heard |
| --- | --- |
| As they are | 218 s |
| One gain for a window of 30 s | 221 s |
| A gain that follows the recording, 2 s each way | 250 s |
| Each clip raised by itself, the best that could be done | 252 s |

- **Ordinary recordings give the same speech**: 996 seconds either way, in 96 clips in twelve languages.
- **What is not speech does not become speech**: 75 excerpts of hiss, hum, rumble and musical notes, amplified
  alike, gave 3 seconds, the ends of words left in them, against 0.3.
- In the Swahili recording, the two sentences that were missing came out almost without a mistake.

## Consequences

A job on a very quiet recording transcribes what earlier versions left out. The results kept from those
versions do not change: such a recording has to be transcribed again. With the same model and settings, a new
job would have been given the earlier answer from the cache: since 30 December the parts of it with no word for
ten seconds or more are not served, and are heard again
([decision](2026-12-30-architecture-checkpoint.md)).
