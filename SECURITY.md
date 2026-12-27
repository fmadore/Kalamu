# Security policy

## Supported versions

Only the latest tagged release receives security fixes. Installers
are published per tag on the [releases page](https://github.com/fmadore/Kalamu/releases).

## Reporting a vulnerability

Report privately through
[GitHub's private vulnerability reporting](https://github.com/fmadore/Kalamu/security/advisories/new)
rather than opening a public issue. Expect an acknowledgement within a week.

Dependabot security alerts are on, and `cargo audit`, `cargo deny` and `npm audit` run in CI; a
security alert takes priority over feature work.

## How the app handles credentials

- Provider API keys (Gemini, OpenAI, Anthropic, Mistral) and any API key for a server of your own
  (**Settings › Other servers**) are stored in the system's keychain (Windows Credential Manager,
  the macOS Keychain) and read only by the Rust core, into the request that needs them. A server's
  key is sent only to the address it was saved for and forgotten if the address changes. Keys are
  never written to the front end's storage, the settings, the job database, `provenance.json` or
  the logs.
- The interface runs under a restrictive content security policy (`connect-src 'self' ipc:
  http://ipc.localhost`): every call to a provider or server is made by the Rust core, not the
  webview. The only frame allowed is YouTube's privacy-enhanced player, loaded on Windows when the
  user plays a video (on macOS, YouTube videos open in the browser instead).

## What leaves the machine

Files the user adds to a job go directly to the provider or server the user chose, under its
terms; offline Whisper, Tesseract, the OCR vision models (LightOnOCR-3, GLM-OCR), the small
language models (Gemma 4 E4B and E2B) and the embedding model (EmbeddingGemma 2) keep recordings
and documents on the computer. A project marked **Keep on this computer** is locked in the engine
to local engines and local-address servers only. A server of your own added over plain `http://`
on a network warns before sending anything.

User-requested downloads (Whisper, OCR, language and embedding models from Hugging Face, and
Tesseract's language data from GitHub, each at a pinned revision) are checked against their size
and SHA-256 before use. The OCR, language and embedding models run in llama.cpp's programs, and
Windows GPU Whisper runs in its bundled Vulkan helper, all built by this repository's workflows
from pinned, hash-checked source releases and shipped with the app. When a user adds a digital
library volume by IIIF manifest address, Kalamu connects only to `https` addresses on the public
internet and refuses localhost or local-network addresses across redirects. Safety copies in a
second folder stay on local or user-synced drives and are refused while any project is kept on
this computer. The app also fetches the public model catalogue from this repository, and video
titles from YouTube's oEmbed service. The developer receives no files, results or keys. See the
[privacy policy](docs/privacy.md).

## Files from other people

A project file (`.kalamu`) is read as a file from elsewhere: it is refused when it carries anything
but the kinds of file Kalamu reads or its database is not one Kalamu makes, nothing in it is run,
and what its records name is settled for this computer before it is used
([formats](docs/formats.md#what-opening-settles)): a network folder it names is left alone until the
user points to it, and results go only beside the originals, in a folder where Kalamu already wrote
some, or in the project's own. The models' answers it holds serve the jobs that came with it: any
other job asks its own model. The review opens an original outside Kalamu only when it is of a kind
Kalamu reads. A pipeline or a workflow opened from a file writes its results beside the files read,
never in a folder the file names.

## Installer signing

On Windows, install Kalamu from the
[Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H) (from version 1.0.0), whose copy
is signed by Microsoft and updated automatically ([docs/microsoft-store.md](docs/microsoft-store.md));
`winget install 9MXT5555BZ1H -s msstore` installs the same copy from a terminal. The installers
on GitHub Releases are **not yet code-signed**
([decision](docs/decisions/2026-11-28-windows-signing.md)) and are meant for PCs that cannot use
the Store. Download them only from the releases page linked above, and check them before running
them: every release lists each file's SHA-256 in `SHA256SUMS` and carries a build attestation,
kept by GitHub, that the file was built by Kalamu's release workflow from the tagged commit
([docs/checking-downloads.md](docs/checking-downloads.md)). Windows SmartScreen still warns on
the first launch ("Windows protected your PC"); choose **More info**, then **Run anyway**, only
for a file that checked out. The `.msix` and `.msixbundle` files on a
release are the unsigned Store submission, for testing; they do not install as they are.

From version 1.4.0 the macOS disk image is **signed with an Apple Developer ID** (team
3HMSG8WB7K) **and notarised by Apple**, so Gatekeeper checks it before it opens. Versions up to
1.3.0 were signed ad hoc only. Download it only from the releases page
([docs/decisions/2026-11-04-macos-notarisation.md](docs/decisions/2026-11-04-macos-notarisation.md)).
