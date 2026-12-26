# Contributing to Kalamu

Thank you for helping. Kalamu is a desktop app for researchers, built for Windows, macOS and
Linux alike. Three files say how it is made, and all apply to every change, whoever writes it:

- [docs/architecture.md](docs/architecture.md): which module of each crate holds what.
- [AGENTS.md](AGENTS.md): each crate's job, the rules that keep the code modular, testing, and pull
  requests. It is written for coding agents and binds people just as much.
- [docs/development.md](docs/development.md): what to install, how to run the app and its
  checks, and how releases are made.

What the app must do is in [docs/specification.md](docs/specification.md). Everyone taking part
follows the [code of conduct](CODE_OF_CONDUCT.md). Report security problems privately, as
[SECURITY.md](SECURITY.md) explains, never in a public issue.

## Contributions that are especially welcome

Each of these stays in one place, as the architecture promises. If yours needs edits across
several crates, say so in an issue first: the design may need to change before the code does.

- **A translation.** The interface's text lives in one folder per language, `src/lib/i18n/en/`
  and `src/lib/i18n/fr/`, one file per part of the app with the same names in each; a new
  language is a new folder beside them, registered in `src/lib/i18n/index.ts`, without changing
  any component. The guide has a folder per language
  (`docs/guide/`, `docs/guide/fr/`). Corrections to the French are welcome too.
- **A prompt.** Each default prompt is a Markdown file in `crates/prompts/defaults/`, registered
  in `crates/prompts/src/defaults.rs`. Say what material it is for and show what it gave on a
  few pages, with the model used. Researchers can also share their own presets as files, with
  no change to Kalamu at all.
- **A model's entry.** Models are entries in `crates/catalog/catalog.json`, which every installed
  copy reads from `main`. A new model is a new entry (with a `successor` on the one it
  replaces, never a removal), and every change raises `revision` by one
  ([the model list](docs/development.md#the-model-list)).
- **A report from a real archive.** How Kalamu did on your own material: the kind of documents
  or recordings, their language and script, the task, the model, what it read well and where it
  failed, and what it cost. Open an issue with it. Describe, and quote only what is safe to make
  public: never confidential material, never an API key. A report like this changes prompts and
  defaults more than anything else.

Bugs and harmful output each have an issue form. For anything larger than a small fix, open an
issue before a pull request, so the work is agreed first.

## Pull requests

Every pull request targets `main`. The template asks what AGENTS.md asks: whether the change
works on both systems, what has not been tried on a real Mac, whether the guide (in English and
French), the privacy policy and the store listing follow, and which screenshots need retaking. Before you push, run the checks in
[docs/development.md](docs/development.md#checks): `cargo fmt`, Clippy, the tests, and the
front end's format, type, lint and test checks. CI builds and tests Windows x64, Windows ARM64
and macOS; a change is finished when all three pass.

By contributing, you agree that your contribution is licensed under the
[MIT licence](LICENSE), as Kalamu is.
