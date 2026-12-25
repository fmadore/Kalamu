# Documentation

## What the app does

| Document | What it covers |
| --- | --- |
| Website | [kalamu.frederickmadore.com](https://kalamu.frederickmadore.com/), in English and French, made from [`site/`](../site) with the guide, the release notes, the privacy policy and the output formats; [how to change it](development.md#the-website) |
| [Guide](guide/index.md) | How to use Kalamu, chapter by chapter; published at [kalamu.frederickmadore.com/guide](https://kalamu.frederickmadore.com/guide/), in French at [kalamu.frederickmadore.com/guide/fr](https://kalamu.frederickmadore.com/guide/fr/) ([its Markdown](guide/fr/index.md)), quoting the interface's own labels in each language |
| [Release notes](releases.md) | The public history of versions, at [kalamu.frederickmadore.com/releases.html](https://kalamu.frederickmadore.com/releases.html), each linked to its page on GitHub for the downloads and checksums |
| [Specification](specification.md) | What the app must do, and why: tasks, review, comparison, resuming, privacy |
| [Output formats](formats.md) | Every export format and `provenance.json`; published at [kalamu.frederickmadore.com/formats.html](https://kalamu.frederickmadore.com/formats.html) |
| [Privacy policy](privacy.md) | What the app sends, to whom, and what it keeps; published at [kalamu.frederickmadore.com/privacy](https://kalamu.frederickmadore.com/privacy), the address the store listings give |

## Plans and decisions

| Document | What it covers |
| --- | --- |
| [Roadmap](roadmap.md) | What is next, what is still open and which version is where |
| [Decisions](decisions/) | Dated records of what was decided and why |

## Building

| Document | What it covers |
| --- | --- |
| [Development](development.md) | Building, checks, live runs, the browser preview with sample data |
| [A server of one's own, by hand](own-server-checks.md) | What to try against a real Ollama or OpenAI-style server |
| [AGENTS.md](../AGENTS.md) | The rules for coding agents, and each crate's job in a line |
| [Architecture](architecture.md) | Crate by crate, which module holds what |
| [Contributing](../CONTRIBUTING.md) | The contributions welcome and where each lives; the [code of conduct](../CODE_OF_CONDUCT.md) |
| [Product](../PRODUCT.md) | Target users, product positioning and principles |
| [Design](../DESIGN.md) | The Graphite and highlighter design system |
| [FFmpeg](ffmpeg.md) | The bundled LGPL build and how its licence is met |
| [llama.cpp](llama.md) | The bundled llama.cpp programs (CPU, Vulkan and OpenCL) for offline OCR, language and embedding models |
| [Icon options](design/icon-options.html) | Earlier icon concepts, kept for the record |

## Releasing

| Document | What it covers |
| --- | --- |
| [Microsoft Store](microsoft-store.md) | Status, the policies that apply, what is done, the acceptance checklist and the Partner Center steps |
| [MSIX packaging](packaging-msix.md) | The Store package: what is committed, the icons, building and installing it locally, what CI does |
| [Development: releases](development.md#releases) | Version files, release notes and the tag that builds the installers and packages |
| [Citing Kalamu](development.md#citing-kalamu) | `CITATION.cff`, and the maintainer's steps for a DOI from Zenodo |
| [winget and Homebrew](development.md#kalamu-through-winget-and-homebrew) | The Store copy through winget, and the Homebrew cask for the disk image |
| [Checking a download](checking-downloads.md) | Verifying SHA-256 checksums and GitHub build attestations (appended to release notes) |
| Release notes, in full | `release-<version>.md`, one file a version: the body of its GitHub release |
| [Mac App Store](mac-app-store.md) | The Apple setup, GitHub secrets, App Store Connect answers and the steps for each version |
| [What to try by hand](hand-test.md) | The short list of what the next version adds, for a Windows PC and a Mac, written again for each version |
| [A day on a rented Mac](mac-test-day.md) | The checklist for a day on real Apple hardware, which Claude can run there: the disk image, what was written since 1.6.0, the keyboard and VoiceOver, a crash, and the TestFlight build |
| [A test pass on Windows](windows-test-pass.md) | The checklist for the packaged app before a version is tagged, which Claude can run on the PC: what is left to try by hand and the live runs on the researcher's accounts |
| [Store listing](store-listing.md) | Paste-ready listing text, certification and review notes and screenshot captions, for both stores |
| [Store licence terms](store-license-terms.md) | The terms shown on the Store listing, replacing Microsoft's standard ones |
| [Security policy](../SECURITY.md) | Reporting vulnerabilities, credentials, installer signing |
| [Repository statistics](repository-statistics.md) | Downloads per version and visits to the repository, recorded daily on the `stats` branch |
