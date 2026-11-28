# 2026-11-28 · Signing the Windows installers, and the Store first meanwhile

## Context

The installers on the releases page are unsigned (`--no-sign` in
`.github/actions/windows-packages/action.yml`). `SECURITY.md`, the README, the guide and the
website told researchers to choose **More info**, then **Run anyway** when SmartScreen warns:
what a careful person is taught never to do, and what a university's managed PC may forbid
(#290). The Mac disk image is signed and notarised, and the Store copy is signed by Microsoft
when it certifies the package, for the Store only, so that signature cannot be reused for the
installers.

Kalamu's maintainer is an individual in Germany, with no company. Each option's terms were read
on 28 November 2026; what could not be confirmed is said so.

## The options, as their own pages state them

**Azure Artifact Signing** (formerly Trusted Signing), Microsoft's managed service.

- Verified on [the quickstart](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart)
  (updated 20 November 2026): "Public Trust certificates are available to organizations in the
  United States, Canada, the European Union, the United Kingdom, Australia, New Zealand, Japan,
  South Korea, Singapore, Switzerland, Norway, and Israel. Individual developers must be located
  in the United States or Canada." An individual in Germany is therefore **not eligible today**.
  An organisation in the European Union is, with a legal business entity, a business identifier,
  a website of its own and an email address on its domain; validation takes 1 to 30 business
  days.
- Verified on [the FAQ](https://learn.microsoft.com/en-us/azure/artifact-signing/faq) (17
  November 2026): a paid Azure subscription is required (no free, trial or sponsored one); the
  certificate's name must be the validated legal name, with no custom CN or O; certificates are
  never handed over, only used at signing; no EV certificates; SmartScreen reputation still
  builds up with downloads.
- The price: [the pricing page](https://azure.microsoft.com/en-us/pricing/details/artifact-signing/)
  confirms the quotas (Basic 5,000 signatures a month, Premium 100,000) but showed no amounts
  when read. An Azure product page found by search gave USD 9.99 a month for Basic and USD 99.99
  for Premium, USD 0.005 for each signature beyond the quota, "unchanged from Trusted Signing".
  Not confirmed on the pricing page itself.

**SignPath Foundation**, free certificates for open-source projects.

- Verified on [its terms](https://signpath.org/terms) (no date; its code of conduct is marked
  draft) and [its home page](https://signpath.org/): free for qualifying open-source projects.
  The certificate is issued to **SignPath Foundation**, which is shown as the publisher and
  vouches that the binary was built from the project's repository. Conditions: an OSI-approved
  licence, with no commercial dual licensing and no proprietary components (system libraries
  allowed); the team that signs also develops the code and owns the repository; roles of
  authors, reviewers and approvers, each signing request approved by hand; multi-factor
  authentication for everyone on SignPath and on the repository; signed files built
  automatically from the repository's source, verifiably; the project actively maintained and
  already released in the form to be signed; product name and version set in the signed files;
  and a *Code signing policy* section on the project's home page that names the provider, lists
  the roles and states a privacy policy.
- Not found on the pages read: how an application is judged (the apply page showed only a
  title), any threshold of popularity or age, and how long the review takes. The GitHub Actions
  integration is mentioned only as "simple".

**Certum's Open Source Code Signing** (Asseco, Poland), a certificate in the developer's own
name, considered because neither option above puts the maintainer's name in the prompt. Only a
search was made: the shop lists it from €69 gross, the certificate reads "Open Source
Developer" and the person's name, and the cloud form keeps the key in Certum's SimplySign
service; from 2026 a code-signing certificate lasts at most 459 days. Whether SimplySign can sign
unattended on a GitHub runner, as the release needs, was not verified.

## Decision

- **Apply to SignPath Foundation.** It is the one option open to an individual in Germany that
  costs nothing and is made for signing on CI: the signing request goes from the workflow, with
  the run as its proof of origin, and is approved by hand, which matches the `release`
  environment's approval. Kalamu appears to meet the conditions read above: MIT, the programs
  it bundles are open source (FFmpeg under the LGPL, built from source; llama.cpp and
  whisper.cpp under MIT), every asset is built by the release workflow, and it has been released
  since October 2026. SignPath decides. The prompt will name
  **SignPath Foundation**, not the maintainer: the acceptance of #290 asks for the publisher's
  name, and this is a publisher's name, verified by a third party, in place of "Unknown
  publisher".
- **If SignPath declines, or the maintainer wants his own name in the prompt**, Certum's open
  source certificate is the fallback, once its unattended signing on a runner is tried. Artifact
  Signing waits until it accepts individuals outside North America, or until Kalamu has a legal
  entity of its own.
- **The signing step goes where notarisation went**: a job that holds the secrets and compiles
  nothing, after `windows` and before `checksums`, so `SHA256SUMS` and the attestations cover
  the signed files. The compiling jobs keep their read-only token. Nothing in the release
  workflow changes now: no certificate or secret exists yet.
- **Meanwhile, the Store first.** The README, `SECURITY.md`, the guide (English and French) and
  the website (English and French) send Windows users to the Microsoft Store, signed by
  Microsoft and updated by it, and say it can be installed from a terminal with winget's
  `msstore` source: `winget install 9MXT5555BZ1H -s msstore` (the id of the Store's listing,
  which the README links; the syntax is
  [winget's](https://learn.microsoft.com/en-us/windows/package-manager/winget/install), which
  gives `-s msstore` with a Store id as its example). The installers stay, for a PC without the
  Store or where it is blocked, presented with the checksums and the build attestation of
  [checking-downloads.md](../checking-downloads.md) as the way to know a file is Kalamu's. The
  SmartScreen warning is still described, since a researcher will meet it, but no longer as a
  step to follow without checking the file first.
- **winget's community repository waits for the signature.** A manifest for an unsigned
  installer would carry the same warning into one more place.
- **Homebrew through a tap of the maintainer's own.** Homebrew's collection
  ([acceptance policy](https://docs.brew.sh/Package-Acceptance-Policy)) normally refuses a
  repository less than 30 days old and asks a self-submission for at least 90 forks, 90 watchers
  or 225 stars; Kalamu's repository dates from 23 October 2026 and had none of these when read.
  The notarised disk image passes the Gatekeeper check
  [its cask rules](https://docs.brew.sh/Acceptable-Casks) require. The cask's text and the
  steps are in [development.md](../development.md#kalamu-through-winget-and-homebrew), with the
  1.11.0 disk image's SHA-256.

## What the maintainer must do

1. Apply at [signpath.org/apply](https://signpath.org/apply) for Kalamu, with multi-factor
   authentication on GitHub and SignPath.
2. Once accepted: add the *Code signing policy* section SignPath asks for to the website (and a
   line in the README), naming SignPath Foundation, the roles (the maintainer as author,
   reviewer and approver until others join) and the privacy policy.
3. Then a pull request: the SignPath organisation and project ids and the API token as
   repository secrets for the `release` environment only, a signing job as above, `--no-sign`
   kept in the compiling jobs, and a check that the signed installer still installs over the
   unsigned one (an upgrade test on Windows x64 and ARM64). The release notes of that version
   say the installers are signed, and `SECURITY.md`, the README, the guide, the website and
   `checking-downloads.md` drop the warning.
4. A winget manifest for the signed installers (`wingetcreate new` with the release's URLs).
5. The Homebrew tap, by the steps in development.md, and at each release its `version` and
   `sha256`.

## Consequences

- Until a certificate exists, a researcher who uses the installer still meets SmartScreen; the
  documents now tell them how to check the file before choosing **Run anyway**, and point
  everyone else to the Store.
- With SignPath, the prompt's publisher is SignPath Foundation. SmartScreen's reputation then
  builds on its certificate rather than a new one of Kalamu's; whether that clears the warning
  at once was not verified.
- Untried: SignPath's application and its integration with the release workflow; Certum's
  unattended signing; `winget install 9MXT5555BZ1H -s msstore` was not run here (no Windows in
  this environment); the cask was not run through `brew style` or installed, and its `zap` paths
  under `~/Library/Caches` and `~/Library/WebKit` follow Tauri's usual places, to be checked on a
  Mac.
