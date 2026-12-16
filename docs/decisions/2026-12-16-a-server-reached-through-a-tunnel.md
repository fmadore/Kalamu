# 2026-12-16 · A server reached through a tunnel: one box says where an address leads

## Context

A researcher reaches Ollama running on another computer (a server at the institution, a
workstation behind a VPN) through an SSH tunnel, `ssh -L 11435:127.0.0.1:11434 <server>`, and
gives Kalamu `http://localhost:11435` ([#502](https://github.com/fmadore/Kalamu/issues/502)).
Until now Kalamu decided "on this computer" from the address alone
(`kalamu_core::address::on_this_computer`, [26 November](2026-11-26-a-server-of-the-researchers-own.md)),
so such a server:

- answered `Reach::ThisComputer`, and the engine's kept check
  ([28 November](2026-11-28-a-project-kept-on-this-computer.md)) let a project kept on this
  computer send its pages through the tunnel to another machine: the serious part;
- had its embedding models marked `local`, so the search by meaning asked no consent;
- was said to be *on this computer* in the server form, which suggested models by this
  computer's memory and worded a download as kept on this computer.

A tunnel is the safer way to reach such a server: setting `OLLAMA_HOST=0.0.0.0` opens Ollama to
the whole network with no login, while a tunnel needs an SSH account and carries the traffic
encrypted. Kalamu should support it, not punish it.

## Decision

- **Kalamu cannot detect a tunnel and does not guess from the port.** Nothing in an address or
  in what Ollama answers tells a tunnel's end from Ollama running here, and a port other than
  11434 proves nothing. So the researcher says it: one box on the saved server,
  `another_computer` (*This address leads to another computer (for example an SSH tunnel)*),
  `false` by default, `#[serde(default)]` so `servers.json` files written earlier read unchanged.
  The form shows it only for an address whose host is this computer; for a network address it
  would mean nothing. A researcher who never ticks it is still told *on this computer*, as before.
- **One rule.** `kalamu_core::address::server_on_this_computer(address, another_computer)`: the
  address is on this computer and the box is not ticked. `OwnServer::on_this_computer()` in
  `catalog` and `ServerConfig::on_this_computer()` in `providers` call it, and every place that
  asks the question of a server does: `reach()`, the catalogue's `OwnInfo` and embedding models'
  `local`, keeping a model loaded (`keep_alive`: a server through a tunnel may be shared, so it
  keeps its own setting, as one on the network does), the diagnostics file and the command
  line's listing. With the box ticked, `reach()` is `Reach::Network`, so every rule that already
  asks follows without change: consent before files are sent, the kept check for jobs and for
  the search by meaning, the words.
- **Left on the address alone:** the connection itself (no proxy for an address of this
  computer, since the connection really is to this computer), `same_server`, and whether a
  download may be asked (below).
- **Consent follows the box.** Ticking or unticking it withdraws every project's consent to the
  search by meaning for that server and the consent to send files, by the path a changed address
  takes (`Saved::consent_lapses`).
- **Downloads stay offered for a ticked server**, by the maintainer's decision: someone who can
  reach the remote server, typically over a VPN, may download a model to it. The pull is allowed
  when the address is on this computer by the address alone, ticked or not; a plain network
  address keeps the earlier refusal exactly. For a ticked server the words say the model is
  downloaded by the server and kept on the server's disk, and no room is checked on this
  computer: the room is the server's, and unknown.
- **The server's memory is typed, because Ollama's API does not report it.** An optional
  `memory_gb` on the saved server, kept only with the box ticked (dropped when it is unticked),
  from 1 to 4,096 GB, a worded error otherwise. The suggested models are marked as fitting it or
  not by one rule, `kalamu_catalog::fits_memory(model, memory_gb)`; empty, none is recommended
  and the form says the memory is unknown. Kalamu never read this computer's memory either: for
  Ollama here the form still names each model's memory and says where the system shows its own.
  Changing only the memory withdraws no consent: it changes nothing of where files go.
- **Pull failures in plain words.** When the server's Ollama cannot look up or reach
  ollama.com, the failure is said to be on the server's side (*The server could not reach
  ollama.com: its name lookup failed. This is on the server's side.*), or this computer's for
  Ollama on it, with Ollama's own words kept under the details.
- **Kalamu never opens the tunnel nor runs anything on the server.** The connection is the
  researcher's; the guide says how to make it, and why it is safer than opening Ollama.
- **The command line, by the same code.** `kalamu-cli servers add --another-computer
  [--memory <GB>]`, `servers try --another-computer | --this-computer | --memory <GB> |
  --no-memory`, the place listed by `servers`; `kalamu-cli ollama --server <SERVER>` asks a
  saved Ollama server at an address of this computer, through the same `headless/ollama.rs`.

## Consequences

- A project kept on this computer is refused a ticked server, for jobs and the search by
  meaning, tested in the engine (`tests/kept.rs`), in the provider and in `kalamu-cli`.
- A researcher who forgets the box is told *on this computer* and nothing protects a kept
  project from the tunnel: the guide's SSH section says to tick it, and the form's hint says
  what it changes.
- `servers.json` gains two fields that older versions ignore when reading; a server saved with
  them and opened in an older Kalamu is treated as on this computer again, as it was before.
