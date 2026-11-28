# 2026-11-28 · A provider's limits and a lost connection, handled for the whole job

## Context

The review of 25 November found that the engine met a provider's limits and a lost
connection piece by piece (#284). A 429 delayed only its own piece while the other calls kept
sending into the same limit; without a stated wait, a piece gave up after four tries in about
35 seconds, and the job ended with errors although a minute's wait would have read every page.
After the network dropped or the laptop woke, every remaining piece spent its four tries and
failed. Nothing kept the computer awake while a job ran. A request had one total limit of 900
seconds and nothing for a connection gone silent. A proxy's own refusal was read as a refused
key. 1.11.0 already waits on a stated `Retry-After` of up to five minutes and holds *Pages sent
at the same time* for the whole job (#269, #270,
[decision](2026-11-25-fixes-of-the-review.md)).

## Decision

- **One pace per provider** (`engine/src/gate.rs`), shared by everything the engine sends to
  it: every job's pieces, a passage asked about or a region read again from the review (both go
  through `Engine::call`), the search by meaning's calls. A provider is told apart by its id
  alone, never by its name; a server of the researcher's own is one provider per server. The
  pace is a *hold* (nothing is sent before a time: a stated wait plus a second, or, none
  stated, the current spacing), a *spacing* between two calls (doubled by a refusal for the
  rate or a passing failure such as an overload, from a fifth of the base delay up to a
  minute, and cut by a fifth by each call that passes, so the pace recovers), and a *floor*
  under the spacing from the researcher's limit. The limit on calls at the same time is
  unchanged.
- **A refusal for the rate spends no attempt.** It is waited out at the gate, for up to a
  quarter of an hour per piece; past that it counts as a passing failure. An exhausted account
  still stops the job as before.
- **Requests a minute per provider** in Settings › API keys, under *More choices* on each cloud
  provider: *Requests a minute, at most*, empty for none, kept in `settings.json`
  (`requests_per_minute`) and given to the engine at launch and at each save, so a running job
  takes it at once. A server of the researcher's own keeps its *Requests at the same time*
  only: a limit a minute is rarely what a machine of one's own needs.
- **A connection not made is its own failure**, `ProviderError::Unreachable`: reqwest's
  connection error, for the four providers and a server of the researcher's own. The request
  never reached the provider, so retrying it pays nothing twice; it spends no attempt. Three
  in a row to one provider, across all its calls, pause the job: the engine sets a *hold* on
  the run's control, pauses it as the researcher's Pause does (pieces in flight back to
  pending), and the run ends as `Paused`. A call outside a job's run (a passage asked from the
  review) fails instead, saying why; the check is that the call carries the run's own stop
  signal.
- **A hold says why Kalamu paused a job** (`JobHold`, in `core`), and the interface words it:
  `JobSummary.hold`, filled by `Engine::jobs` from memory. For a lost connection, a watch
  resumes the job once a request to the provider passes again: another call's, or a request
  for the provider's list of models, free and without a file, asked after three base delays (15
  seconds), then twice as long each time, at most every two minutes. Resuming it, pausing it,
  cancelling or deleting it ends the watch; pausing it is the researcher's word to keep it
  paused. A hold lives as long as the app: after a restart the job is an ordinary paused one,
  as nothing watches for the connection then. Resumed by the watch, the job is started as
  Start starts it, with the consent given when it was first started.
- **A waiting economy batch is not paused.** A poll that cannot connect is asked again at the
  next poll and never counts towards giving the batch up, however long the computer stays
  offline: the batch is with the provider and loses nothing by waiting. Batch submissions and
  polls are not paced either; their limits are the batch service's own.
- **A connection gone silent is found by TCP keep-alive**, not a read timeout: reqwest's read
  timeout also runs while the model thinks before its first byte, minutes on a long handwritten
  page, whereas the provider's computer answers keep-alive probes all the while. Idle 30
  seconds, then three probes ten seconds apart (Windows fixes the count at ten), the request
  fails and is tried again. The total of 900 seconds stays, and a batch's upload keeps its own
  allowance.
- **The computer is kept awake while work runs at once.** The engine counts the work that
  needs it (a job's run until it waits for its batches, the search by meaning's preparation)
  and the shell keeps the computer awake while the count is above zero, through
  `platform::keep_awake`: a power request (`PowerCreateRequest`, `PowerRequestSystemRequired`)
  on Windows, an IOKit assertion (`PreventUserIdleSystemSleep`) on macOS, each naming Kalamu.
  The screen may still turn off. The system's own calls rather than a crate: `keepawake`
  0.6.1, the latest, would bring `windows` 0.62 beside the `windows-sys` already built, and
  `objc2-io-kit`; here `windows-sys` gains two features, and macOS links IOKit and passes an
  `NSString` for the `CFString`.
- **A proxy's answer is the proxy's**, `ProviderError::Proxy`: a 407; a failure whose headers
  name a proxy (`Proxy-Authenticate`, Squid's `X-Squid-Error`); a 401 or 403 written as a web
  page from the address of one of the four providers, which all answer in JSON; or a proxy's
  tunnel that would not open (reqwest's cause names it). The message names the provider not
  reached and says the key was not checked. It stops the job as a refused key does, since every
  further call would be stopped the same way.
- **No proxy setting yet.** The system's proxy is followed, as before. A screen for a proxy
  typed by hand, a configuration script or a name and password would need the password in the
  keychain, a second client, and a way to try it, for a need nobody has reported; the message
  that names the proxy now tells the researcher what stands in the way. It is worth its screen
  once a researcher reports a proxy that asks for a password.

## Consequences

- A burst of 429s ends with every piece read, and a stated wait holds every call to the
  provider (engine tests with a stand-in provider, in paused Tokio time:
  `tests/pace.rs`). A connection cut mid-job pauses it with its hold, nothing failed and
  nothing paid twice, and the job resumes on its own when the provider answers again.
- **For a ceiling on spending (#281)**: a hold is the general way for the engine to pause a job
  itself with a reason. A ceiling adds a `JobHold` variant (say `Ceiling { limit_usd }`) whose
  `resumes_itself` is false, calls `Engine::hold_job` from where the cost is added (with the
  run's stop signal), and the interface words it; nothing else changes. If it must survive a
  restart, the hold then needs a column in the job database, which this one does not.
- `ProviderError` has two new variants and codes (`provider.unreachable`, `provider.proxy`),
  worded in English and French.
- A job waiting for its batches lets the computer sleep; it picks the wait up on waking.
- Not tried: a real lost connection or a laptop woken mid-job, on Windows and on a Mac;
  `powercfg /requests` and `pmset -g assertions` listing Kalamu while a job runs, and nothing
  once it ends; a real proxy that refuses or asks for a password. `platform/macos.rs` was not
  compiled here; the Windows code was type-checked alone against `windows-sys` 0.61.2. The
  shell does not build on Linux, so CI is the first to compile the rest of `src-tauri`.
