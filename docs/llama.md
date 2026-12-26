# llama.cpp, bundled for the offline OCR and language models

Kalamu runs its offline OCR models in llama.cpp's multimodal program,
`llama-mtmd-cli`, shipped next to the app's executable as FFmpeg is and started once per page.
Its offline language models read texts and page images in llama.cpp's server, `llama-server`,
kept warm between requests
([decision](decisions/2026-12-19-offline-language-models-server-and-tiers.md)), as the OCR models
now do wherever a build has a server. That server is told to keep no earlier prompt in memory
(`--cache-ram 0`, [decision](decisions/2026-12-26-afriqueqwen-8b-offline.md)). llama.cpp's text and
embedding programs (`llama-completion`, `llama-embedding`) ran some of these models once and are not shipped any
more: the pinned archives still hold them, and `scripts/fetch-llama.mjs` leaves them there. Both engines share the programs and take turns
(`crates/offline/src/host.rs`). The offline search by meaning
runs Google's EmbeddingGemma 2 (its text model, Q8_0) in the processor build's `llama-server` too,
kept loaded between two calls: each text is a request of its own (`POST /embedding`), with the
task's prefix the model was trained with, and gets the vector `llama-embedding` gave it alone
(`crates/offline/src/embed/`, [decision](decisions/2026-12-22-text-embeddings-in-the-warm-server.md)).
It takes turns with the other two. Quick decisions on this
computer run Liquid AI's d1-2B (Q8_0, with its image encoder) in llama.cpp's server,
`llama-server`, also shipped beside the processor build only: the only one of llama.cpp's
programs that answers System One's questions (`POST /v1/systemone`) with probabilities. It is
started for a job's first piece and kept with its model loaded for the pieces after it, on
`127.0.0.1` alone, on a port the system chooses and with a key made for each start, and ends
when nothing has asked it for three minutes, when its model is removed, and with Kalamu
(`crates/offline/src/decide/`). Each request takes its turn with the other programs.
It is never linked into the app: whisper.cpp already links a copy of ggml, and llama.cpp's own
copy would clash with it ([decision](decisions/2026-11-06-ocr-vision-models.md)). llama.cpp is
MIT licensed; its licence, those of the libraries it builds in and the exact build line are
installed in the app's licences folder.

On Windows and Linux a second build, `llama-mtmd-cli-vulkan` with `llama-server-vulkan`, runs on the
graphics processor through Vulkan ([decision](decisions/2026-11-06-ocr-graphics-processor.md)), and on Windows ARM64 a
third, `llama-mtmd-cli-opencl`, runs GLM-OCR's image encoder on Snapdragon's Adreno through
OpenCL ([decision](decisions/2026-11-06-ocr-opencl-adreno.md)). On a Mac the one build already
uses the graphics processor through Metal.

## Where the app looks

Next to the executable (Tauri's sidecar layout), and in release builds nowhere else, so no
environment variable chooses the program run on a researcher's pages. Development builds also
look in `KALAMU_LLAMA_DIR` first and on `PATH` last. Without it, Settings › Offline models says this copy has no engine for OCR
models, and New job's readiness check refuses them; everything else works. Each build's server
is looked for beside its multimodal program, with the same suffix; without the processor
build's, the language and decision models are refused the same way.

The Vulkan build is looked for in the same places. At start-up the app asks it, off the
interface's thread, which devices it finds (`--list-devices`, given half a minute), and keeps
one with at least 2 GB of memory, a discrete card before integrated graphics and, among cards,
the one with the most memory, software renderers and Snapdragon's Adreno, which reads wrongly
through Vulkan, never (`crates/offline/src/device.rs`). When more than one device qualifies,
Settings › Offline models lets the researcher choose one by its name (`graphics_processor` in
the settings); a name no longer found falls back to the app's own choice
([decision](decisions/2026-12-15-which-graphics-processor.md)). It then reads every page there,
passing that device with `--device`, unless Settings › Offline models turns it off. When the program does not start (no Vulkan
loader on this PC) or finds nothing usable, the processor build reads instead. When a page or a
request fails there, it is sent again to the processor: if the processor answers, the device was
the cause and the rest of the session runs on the processor; if it fails there too, the request
was, and the device is used again. A run that hangs there gives the device up at once
([decision](decisions/2026-11-10-offline-robustness.md)).

The OpenCL build is asked the same way and keeps the Adreno only. Each model lists the graphics
builds it runs with (`graphics` in `crates/offline/src/vision/models.rs` and `llm/models.rs`; its
decision says whether it was measured there): GLM-OCR the Vulkan and OpenCL builds, the others the
Vulkan build. The OCR models put every layer on the device (`-ngl 99`); the language models,
several times larger, as many as its memory holds beside their fixed context, the rest on the
processor (`-ngl auto --fit on`), so a card with little memory of its own still speeds them up.
On a Mac both run on Metal. A device given up after a failure sends both engines back to the
processor for the rest of the session. Through OpenCL only the image encoder
runs on the Adreno (`--device GPUOpenCL -ngl 0`), the language model on the processor. Its
compiled kernels are kept in the models' folder (`ocr-models/opencl-kernels`, through
`GGML_OPENCL_KERNEL_CACHE_DIR`), so only the first page compiles them.

## How a run is watched

Each run goes through `media`'s program runner, as FFmpeg's do (`kalamu_media::program`): both
pipes read as it runs, a pause or a cancel ending it within a tenth of a second, and a run that
writes nothing on either pipe for ten minutes ended as hung (`llama::SILENCE`): a step of
computation (encoding a page image, a batch of a text's tokens) is the longest the programs stay
silent, a few minutes at most on a weak processor, and the answer comes token by token. There is
no limit on a whole run. `--version` and `--list-devices` are given 30 s in all. The page image,
or the text with its instructions and schema, is written in a folder of its own inside
`offline-scratch` in the app's data folder, deleted after the run; what a crash left there is
deleted at the next start. When a run fails or hangs, the last lines of its standard error that
read as the program's own messages go to the log at `warn`; its answer never does.

## The builds

`.github/workflows/llama.yml` builds the programs from the source archive of a pinned llama.cpp
release (`LLAMA_TAG`, checked against `LLAMA_SHA256`), unpacked outside the repository's
checkout, as a release build (`LLAMA_BUILD_IS_DEV` off) given llama.cpp's own build number and
commit (`LLAMA_BUILD_NUMBER`, `LLAMA_BUILD_COMMIT`): the programs print them
(`version: 1.2.0 (build 13368, commit 7b923e6)`) and each result's provenance records them, so
they must be llama.cpp's and not, as the build would otherwise take from git, Kalamu's. The
build number is the one in llama.cpp's own `b<number>` tag on the release's commit.

- the processor build for Windows x64, Windows ARM64, macOS on Apple Silicon and Linux x86-64,
  and the Vulkan build for Windows x64 and ARM64 and Linux x86-64, with LunarG's Vulkan SDK
  (`VULKAN_SDK_VERSION`, each installer checked against the SHA-256 LunarG publishes) for its
  headers and the loader to link against;
- in the Vulkan build, since llama.cpp 1.2.0, Shaderc, glslang and SPIRV-Tools, which llama.cpp's
  build downloads at configure time (each archive pinned by SHA-256 in its
  `ggml/src/ggml-vulkan/cmake/shaderc/sources.json`), builds and links in statically
  (`GGML_VULKAN_SHADERC_SHARED` stays off). The program carries its shaders as source and
  compiles each the first time a run needs it, kept in memory only: as Kalamu starts the
  program for each page, every page pays for compiling the shaders it uses
  ([decision](decisions/2026-12-17-llama-cpp-1-2-0.md)). Their licences go in the archive's
  `licenses/Shaderc-glslang-SPIRV.txt`;
- in the processor builds also the embedding program, built from llama.cpp's examples (the only
  target built from them, `LLAMA_BUILD_EXAMPLES` on for these builds alone), checked on each
  runner by embedding two passages and a question with the app's arguments;
- each the multimodal and the text program, static executables, the C runtime included, with
  nothing shipped beside them; the workflow fails if one needs a library the system lacks. The Vulkan build needs only the Vulkan
  loader (`vulkan-1.dll`), which graphics drivers install;
- no OpenMP, no networking but plain HTTP on this computer for the server (`LLAMA_OPENSSL` off;
  the app downloads the models), no programs started by the programs (`LLAMA_SUBPROCESS` off),
  no tests or examples;
- in the processor builds also llama.cpp's server, `llama-server`, without its chat page
  (`LLAMA_BUILD_UI` and `LLAMA_USE_PREBUILT_UI` off, so nothing is built or downloaded for it),
  checked on each runner by starting it with Gemma 4 E2B and asking its health. The app runs
  the offline decision model in it: `npm run fetch:llama` installs it in `src-tauri/binaries/`
  and every package carries it, signed as the other programs are;
- the processors Whisper is built for (`.cargo/config.toml`): AVX2 with FMA and F16C on x64,
  `armv8.2-a+dotprod+fp16` on ARM64, which `crates/offline/src/cpu.rs` checks before a page is
  read; the Vulkan build keeps them, so what it leaves to the processor runs the same;
- on macOS, Metal with its shaders built in, for macOS 13 and later.

It also builds, for Windows ARM64 only, the OpenCL build for Snapdragon's Adreno
(`llama-mtmd-cli-opencl`, with Qualcomm's own kernels and Khronos's OpenCL headers, version
`OPENCL_TAG`). It needs only the OpenCL loader Qualcomm's driver installs (`OpenCL.dll`); the
loader built from Khronos's source is used for its import library and to start the program on
the runner, and is not shipped.

Each run then times both models on `samples/bulletin-page.jpg` with the processor builds and
the arguments the app gives (`scripts/measure-run.py`), and writes to the job's summary the
seconds, the peak memory and the start of each answer, beside the same build of
the release `scripts/llama.json` pins on `main` (its archive checked against that pin), and
whether the two texts are the same. The processor builds also read a larger page
(`samples/dodington-1755.jpg`) for one token with each, for the seconds its image takes to
encode: an image made smaller would take fewer. GitHub's runners have no graphics processor: the Vulkan and OpenCL builds list the
devices they find and read the page once with GLM-OCR, on the processor, to show they work.
The processor builds also ask Gemma 4 E2B for a short analysis through the text program, with
the app's arguments, and fail if its answer is not the schema's JSON. The release's
`scripts/llama.json` lists the programs its archives hold (`programs`); a pin without one of
them is built again.

## Updating it

1. Set `LLAMA_TAG` and `LLAMA_SHA256` in the workflow to the new release and its source
   archive's SHA-256, and run it: through a pull request that changes it, or by hand. A new
   Vulkan SDK means a new `VULKAN_SDK_VERSION`, both installers' SHA-256, and
   `VULKAN_HEADERS_TAG` with the commit it names in `VULKAN_HEADERS_COMMIT`. A new `OPENCL_TAG`
   also moves `OPENCL_HEADERS_COMMIT` and `OPENCL_ICD_LOADER_COMMIT` to the commits it names in
   each repository (`git ls-remote https://github.com/KhronosGroup/<repo> <tag>`, the peeled
   `^{}` line for an annotated tag): the workflow fetches those commits, never the tag.
2. When the builds and their timings pass, its `publish` job does the rest: it publishes the
   four `llama-<tag>-<target>.zip`, the three `llama-vulkan-<tag>-<target>.zip` and the
   `llama-opencl-<tag>-aarch64-pc-windows-msvc.zip` archives as a
   GitHub pre-release named `llama-<tag>-<n>` (the next free number, never marked as the app's
   latest release), writes the release name, the tag and each archive's SHA-256 into
   `scripts/llama.json`, commits that to the branch that ran it, and runs the Mac App Store
   sandbox check again on that commit. It does nothing when `scripts/llama.json` already pins
   the tag with every archive, and never runs for a pull request from a fork.
3. `npm run fetch:llama -- <target>` then installs exactly those archives into
   `src-tauri/binaries/` (the Vulkan build on Windows, the OpenCL build on Windows ARM64), and
   refuses one whose hash differs.
4. Release builds add `--config src-tauri/tauri.ffmpeg.conf.json` on a Mac and
   `--config src-tauri/tauri.ffmpeg.windows-x64.conf.json` or `windows-arm64` on Windows, which
   list the programs
   among the external binaries; the Mac App Store build signs its one to inherit the app's
   sandbox (`scripts/sign-app-store.sh`).

A new llama.cpp may read a page differently. The cache keys results by model, not by engine
build or device, so when an update changes what a model writes, give the model a new id in the
catalogue and in `crates/offline/src/vision/mod.rs`, as for Tesseract. Check in particular how
the new release sizes a page image: Kalamu gives each OCR model the most image tokens it may
take (`--image-max-tokens`, `image_max_tokens` in each recipe), because llama.cpp 1.2.0 began to
cap images below what these models read at
([decision](decisions/2026-12-17-llama-cpp-1-2-0.md)). `scripts/bench-ocr-devices.ps1` reads a
page on this computer's devices with the pinned release, or with the one pinned at another
commit (`-Ref`), to compare two.
