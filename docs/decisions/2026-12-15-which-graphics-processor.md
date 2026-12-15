# 2026-12-15 · Which graphics processor, when there are several

## Context

The offline engines that use a graphics processor on Windows and Linux (Whisper through its
helper, the OCR vision models and the small language models through llama.cpp's Vulkan build)
pick one device at start-up
([OCR models](2026-11-06-ocr-graphics-processor.md), [Whisper](2026-11-08-whisper-graphics-processor.md)):
a discrete card before integrated graphics, a translation layer last, never a software
renderer, Snapdragon's Adreno through Vulkan or a device under 2 GB; among equals, the first
listed. Settings › Offline models offered only on or off, naming that device.

A tester's computer has two cards: an AMD Radeon that drives the screens and a more capable
NVIDIA card meant for models. Both rank as cards, so the first listed won, which was the Radeon.
Nothing in Kalamu let the tester move the models to the other card, and nothing in the listing's
order says which card a researcher would want.

## Decision

- **Memory breaks ties.** Among devices of the same rank, Kalamu takes the one with the most
  memory, then the first listed. A driver that does not report its memory counts as having
  least. On the tester's computer the NVIDIA card has more and is taken without any setting.
- **The researcher may choose.** When more than one usable device is found, Settings › Offline
  models shows *Graphics processor to use* under the checkbox, its first option Kalamu's own
  choice, then each device, best first. The setting `graphics_processor` holds the device's
  name, `None` for Kalamu's own choice. Only the devices Kalamu would use are offered: software
  renderers, Adreno through Vulkan and devices under 2 GB stay excluded. With one device or none
  nothing new is shown; a Mac has only Metal and nothing to choose.
- **A name, not an index or a Vulkan id.** llama.cpp's build and Whisper's helper each list the
  devices, in orders and with ids that need not agree, and either can change between sessions
  (a driver update, an external card plugged in). The name is what both report alike. Two
  identical cards share a name; the first is taken, and Settings lists the name once.
- **The same name goes to every engine.** llama.cpp's builds receive the device chosen with
  `--device`, as the automatic one was passed before; Whisper's helper receives its name in the
  load request and picks it from its own listing. If the card named is no longer found, each
  falls back to Kalamu's own choice, and Settings shows the automatic option.
- **Applies without restarting.** A change takes effect from the next page, recording or
  request. A failure on one device, after which the session keeps to the processor, is forgotten
  when the researcher chooses another device: that failure says nothing of the other card.
- **Unchanged.** The OpenCL build, used on the Adreno for GLM-OCR's image encoder only, keeps
  its one device and is not affected. Provenance already records the device's name
  (`device_name`), so a result says which card read it; the device is still not part of the
  cache key, for the reasons given on 6 November. A server of the researcher's own (Ollama, or
  any OpenAI-style server) chooses its own card, and Kalamu has no say there.

## Consequences

- A computer with two cards uses the one with more memory by default, and the researcher can
  keep either free for other work.
- The diagnostics file lists the devices found and the one chosen.
- A page, recording or request already running when the choice changes finishes where it began;
  if it fails there, that failure is not held against the device chosen since.
- The name is the driver's, so it differs between systems: Linux's drivers add their own words
  (`AMD Radeon RX 6600 (RADV NAVI23)`). A data folder moved from Windows to Linux, or to a Mac,
  carries a name no device there has, and Kalamu's own choice is used, without an error.
- If llama.cpp's build and Whisper's helper ever named one card differently, the engine that
  does not know the name chosen would keep its own choice; both read the name from the same
  Vulkan driver, so this is not expected.
- Untested on real hardware: CI has no machine with two graphics cards (GitHub's runners have
  none), so the ranking and the choice are covered by unit tests on device listings and by the
  interface's tests against sample data. The tester's computer is the first real check.
