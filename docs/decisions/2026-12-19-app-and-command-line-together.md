# 2026-12-19 · The app and the command line together

## Context

[#345](https://github.com/fmadore/Kalamu/issues/345) launched `kalamu-cli` with strict mutual
exclusion on the data folder ([decision](2026-12-12-a-command-line-beside-the-app.md)): while
the Kalamu desktop window holds `kalamu.lock`, `kalamu-cli` exited with code 3 unless given a
separate `--data-dir`. That kept one engine per folder, but meant a researcher who keeps Kalamu
open on screen could not script `kalamu-cli` against their projects, cache or saved pipelines
without closing the window first.

## Decision

- **One live engine, reached over a local loopback channel.** When the desktop app starts on a
  data folder, it binds a loopback TCP listener on `127.0.0.1:0` (ephemeral port, never
  reachable off the computer) and writes `<data_dir>/kalamu-ipc.json` atomically (`0600` on
  Unix; inside the user-private data folder on Windows) holding the protocol version, port,
  process id and a per-launch 244-bit random hex token. On exit, the listener stops and
  `kalamu-ipc.json` is deleted.
- **Transparent delegation when the app holds `kalamu.lock`.** When `kalamu-cli` runs:
  - If `kalamu.lock` is free, it takes the folder locks, removes any stale `kalamu-ipc.json`
    left by a crash, and runs standalone exactly as before.
  - If `kalamu.lock` is held by another `kalamu-cli`, it refuses with exit code 3 as before.
  - If `kalamu.lock` is held by the desktop app, `kalamu-cli` connects to `127.0.0.1:<port>`,
    authenticates with the session token (constant-time check), sends its command-line arguments,
    terminal working directory (`cwd`), TTY flags and any piped stdin (`-` or `keys save`),
    streams stdout, stderr and interactive prompts back and forth, and forwards `Ctrl+C` as a
    cancellation signal (first: graceful pause; second: stop now).
- **Zero command duplication.** `crates/cli` exposes a library target (`kalamu_cli`) beside the
  `kalamu-cli` binary; the desktop app (`kalamu`) depends on it solely for the IPC server and
  runner. Commands execute against the running app's live `Arc<Engine>`, `Arc<SqliteStore>`,
  `Arc<Search>` and `Arc<Meaning>` inside a `tokio::task_local!` `Session` that redirects stdout,
  stderr, prompts, stdin, `cwd` and cancellation per connection. Every CLI subcommand therefore
  works while the app is open, jobs started in a terminal appear live in the app's job list via
  the same progress broadcast, and provider rate gates, spending ceilings, result cache and
  offline model memory stay unified.
- **In-memory state reload.** When a delegated CLI command mutates `settings.json`,
  `servers.json`, `catalog.json`, offline models, pipelines, workflows, export profiles or
  question sets on disk, the app reloads those in-memory libraries and notifies its webview.
- **`--no-keychain` stays explicit.** Passing `--no-keychain` while the desktop app is open on
  the same data folder is refused with a clear usage error rather than silently ignored, because
  the running app's engine uses its own keychain. Researchers who want environment-only keys
  close Kalamu or pass `--data-dir`.

## Consequences

- `crates/core/tests/architecture.rs` and `AGENTS.md` allow `kalamu` to depend on `kalamu-cli`;
  nothing else may depend on `kalamu-cli`, and `kalamu-cli` never depends on `kalamu`.
- Nothing leaves the computer: the channel binds `127.0.0.1` only and authenticates every
  connection with a per-launch random token. Documented in `docs/privacy.md`.
- An older Kalamu release without `kalamu-ipc.json` still fails cleanly with exit code 3 when
  `kalamu-cli` runs against its folder.

## Amended 2026-12-20 · the app's own state, and the handshake

The release checkpoint's review found that a handed command still went behind the app's back for
everything but the engine: it read `settings.json` and `servers.json` from the disk and wrote
them back, wrote the keychain directly, and made a second set of offline engines.

- **A handed command changes the app's own state.** `LiveApp` carries a `Host`
  (`crates/cli/src/host.rs`), which the app implements over its state (`src-tauri/src/ipc.rs`):
  the settings changed in a turn of `settings_writes` under their lock and saved by the function
  the window's save calls; the servers published in a turn of `server_edits` and handed to the
  engine, refused when the window changed them meanwhile; keys read, saved and removed through
  the keys the app holds in memory; the app's offline engines, its embedders as they are now, and
  the job database's protection. Nothing of these is read again afterwards: `Changed` keeps only
  what a command still writes to the disk itself (the libraries, the model list, offline models).
  The list of exported files is read from its file before each use instead of being shared.
- **Keys in the terminal's environment are not forwarded.** `KALAMU_<PROVIDER>_API_KEY` is read
  only when `kalamu-cli` runs standalone. Handing a command over, it names the variables it found
  set in one line on the standard error and says the app's keys are used: a key never crosses
  the channel for a command's use.
- **Each end proves itself first** (protocol version 2, `crates/cli/src/handshake.rs`): the
  client's `Hello` with a nonce, the app's `Welcome` with its nonce and an HMAC-SHA-256 of both
  under the token, the client's `Auth` with its own, then `Run`. The token never crosses the
  channel, and the arguments, the working directory and anything piped (a key, for `keys save`)
  go only to the Kalamu that wrote this launch's token. Before a client is proved the app reads
  two lines of at most 4 KiB within two seconds, from at most eight connections at once.
- **The app removes a stale `kalamu-ipc.json` as soon as it holds `kalamu.lock`**, and writes its
  version in the new one: `kalamu-cli` says in one line when the open app is another version.
- **A handed command runs on a thread of its own** with the command line's 16 MiB stack, and its
  output waits in a queue of 1024 messages, past which the command waits for the terminal.
- **The test build (`test-overrides`) starts no channel.**

## Amended 2026-12-21 · user-only Windows access list on `kalamu-ipc.json`

On Windows, the default `%LOCALAPPDATA%\Kalamu` data folder already inherits user-only NTFS
permissions, but a researcher can move the data folder to another drive or shared folder
(Settings › Storage). Before writing the session token to the temporary file that becomes
`kalamu-ipc.json`, `AppHost::restrict_endpoint_file` calls
`platform::restrict_to_current_user` (`src-tauri/src/platform/windows.rs`), which sets a
protected DACL (`PROTECTED_DACL_SECURITY_INFORMATION`, blocking inherited ACEs) granting
`FILE_ALL_ACCESS` to the current Windows user SID alone. Volumes without NTFS ACLs (FAT32,
exFAT) log a warning and keep inherited permissions so external drives remain usable.
