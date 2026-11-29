<!-- What AGENTS.md asks of every pull request. Delete a line only when it cannot apply, and
     say why. -->

## What and why

<!-- What changes, for whom, and the issue it closes (Closes #…). -->

## Both systems

- [ ] Nothing assumes Windows: paths through `Path`/`PathBuf`, what differs in
      `src-tauri/src/platform/`, `src/lib/platform.ts` or `tauri.<system>.conf.json`.
- [ ] Tried on Windows:
- [ ] Not yet tried on a real Mac (CI compiles `platform/macos.rs`, but runs no window):

## Documents that follow the change

- [ ] The guide, in English (`docs/guide/`) and French (`docs/guide/fr/`), with labels quoted as
      `src/lib/i18n/en.ts` and `fr.ts` write them, or nothing a researcher sees changed.
- [ ] `docs/privacy.md`, with a new effective date, or nothing sent, to whom, or kept changed.
- [ ] `docs/store-listing.md`, or nothing advertised changed.
- [ ] The specification, the roadmap, the README or a decision in `docs/decisions/`, where a
      decision changed.
- [ ] Guide screenshots now out of date, for the next screenshot session:

## Checks

- [ ] `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and
      `cargo test --workspace`.
- [ ] `npm run format:check && npm run check && npm run lint && npm test`.
- [ ] A changed schema or stored record adds its release's database to the fixtures
      (`crates/store/fixtures/make.sh <tag>`), or none changed.
- [ ] This pull request targets `main`.
