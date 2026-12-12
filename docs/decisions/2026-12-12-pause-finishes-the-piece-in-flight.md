# 2026-12-12 · A pause finishes the piece in flight

## Context

On the Mac test day of 6 December 2026 (D1, issue #388), **Pause** on a running job read by an
offline OCR model stopped the page in progress at once: on a slow Mac up to two minutes of work
thrown away on every pause, the page read again from its start on resuming.

Until now a pause and a cancel did the same thing to the pieces in flight. Both raised the job's
one `StopSignal`, which reached every wait and everything about to start, and also the work
already under way wherever a provider could stop it: llama.cpp's program ended
([2026-11-10](2026-11-10-offline-robustness.md)), Whisper stopped between windows and inside
them ([2026-10-24](2026-10-24-offline-and-audio.md)), Ollama's connection closed
([2026-11-26](2026-11-26-a-server-of-the-researchers-own.md): "*Stop* ends the request, as a
job's pause does"). A cloud call could not be stopped and always finished and was kept, since
it is paid once sent; quitting already waited for those
([2026-10-29](2026-10-29-cost-and-quitting.md)).

The reason given for stopping Ollama at once was "rather than leaving your computer busy with a
page no one will read". That holds for a cancel, and for a researcher who wants the computer
back now; it does not hold for a pause, whose page is read on resuming anyway, from its start.

## Decision

- **One rule for every provider: a pause starts nothing new and lets every piece in flight
  finish and be stored.** No piece is sent or started, no retry waited for, no source opened or
  planned, every wait of the engine ends; the page an offline model reads, the answer Ollama
  writes and the cloud call already sent are all finished and kept. For a cloud call nothing
  changes; for work on this computer or a server of the researcher's own nothing is thrown away.
- **A stop at once stays available, and is what Cancel, quitting and Pause pressed again do.**
  While the job is pausing it says so ("Pausing: the pages in progress finish first, and are
  kept…") and Pause reads *Stop now*: the work on this computer or on a server of the
  researcher's own stops at once, goes back to pending and is done again from its start on
  resuming, as every pause did before. A cloud call already sent still finishes, being paid
  for. Issue #144's rule, work that can always be stopped, holds.
- **The signal has two levels.** `StopSignal` (now in `core/src/stop.rs`) is raised either to
  *finishing* (`finish_in_flight`, a pause) or *now* (`stop`). Everything that would start
  something, and every wait, looks at the signal itself, raised by both, so none of those
  places changed. A provider, once it has started a piece (after its turn, after its last look
  at the signal), looks at `in_flight()`, a view raised only by a stop at once: the OCR and
  language models' llama.cpp run, Whisper's windows, Ollama's streamed answer. Tesseract reads
  a page in one call it cannot stop, and an OpenAI-style server's answer is not streamed, so
  neither changed.
- **A pause Kalamu makes itself is a pause like the researcher's** (a ceiling, the margin past
  an estimate, the month's ceiling, a lost connection): it finishes the pieces in flight too, and
  the job says it is pausing. A full disk ends the run through its error as before, and an
  engine error still stops at once (`halt`).
- **The interface learns it from the engine**, through a new event, `JobPausing`, sent when a
  pause (the researcher's, the notification area's *Pause all jobs*, or Kalamu's) first reaches
  a running job; the job page keeps it until the run ends or starts again, so the button and its
  line are right after leaving the page and coming back, and for a pause from the notification
  area. Pause pressed again reaches `Engine::pause`, which stops at once when the job is already
  pausing; quitting calls `Engine::stop_now`. No new command.

## Consequences

- A pause can take as long as the slowest piece in flight: a page of an offline model on a slow
  computer, or up to a recording's piece of 20 minutes for Whisper on the processor. The job says
  so and offers *Stop now*; a long wait is the researcher's choice, never imposed.
- Quitting keeps its behaviour: work on this computer stops at once, cloud calls already sent
  are waited for and stored, "Quit now" exits.
- Tests: `engine/src/tests/pausing.rs` pauses a job of an offline-like provider mid-page (the
  page finishes and is stored, nothing else starts, resuming reads the two other pages once
  each), and checks that Cancel, Pause pressed again and quitting stop the page at once;
  `tests/streamed.rs` checks that a pause leaves Ollama's connection open and Pause pressed
  again closes it.
- Not tried on a real Mac yet: the timing of a pause on a slow Mac with LightOnOCR-3.
