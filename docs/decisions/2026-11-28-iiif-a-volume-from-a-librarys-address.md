# 2026-11-28 · A volume read from a library's IIIF manifest address

## Context

Much of what a historian reads is already digitised by a library or an archive and served
through IIIF: Gallica, the Bodleian, the Internet Archive, many national and university
libraries. Until now the researcher downloaded the page images one by one, or a PDF of lower
quality, before Kalamu could read them
([#286](https://github.com/fmadore/Kalamu/issues/286), from the review of 25 November). A
manifest's address gives the pages in order, their labels and the item's description.

Kalamu already had the two halves this needs: a document of image files read as its pages, in
an order and with labels, one result, the pages in provenance
([#52](2026-11-11-ordered-image-documents.md)); and a source's description, typed by the
researcher, each value saying where it came from
([#55](2026-11-03-source-descriptions.md)). The one place Kalamu took an address as a source
was a YouTube link, which Gemini fetches itself
([27 October](2026-10-27-youtube-links.md)).

The reference projects (`iwac-ai-pipelines`, `zmo-ai-pipelines`, `Live-translation`) read files
on disk or in Omeka S and never a IIIF manifest: there was nothing to port. The shapes followed
are the IIIF Presentation API 2.1 and 3.0 and the Image API 1.1, 2.1 and 3.0 as published at
iiif.io (read on 28 November 2026).

## Decisions

### The four points the issue left

- **Privacy and consent.** A request now goes to a library's server, which is new. It sends
  nothing of the researcher's: no file, no text, no key, only the addresses the manifest gives.
  What it does reveal, as any browser would, is the computer's address and what is read. Kalamu
  does not ask a consent of its own, as it does not for YouTube's title lookup, the model list
  or the offline models' downloads, which also only bring something in: the dialog says this in
  plain words above the address field, before the first request, and pressing **Read the
  address** is the researcher's act. The privacy policy has a section of its own. Nothing goes
  to the developer. Kalamu's requests name it (`Kalamu/<version> (IIIF; +repository address)`),
  as a polite client should, and carry nothing of the researcher's.
- **A project kept on this computer.** Fetching from a library is allowed in a kept project,
  New job opened from one included. The lock says where a project's documents are *read*
  ([28 November](2026-11-28-a-project-kept-on-this-computer.md)); fetching sends none of them
  and brings a new one in, as a model download does. The volume fetched becomes a document of
  the project and, like every other, is read only by engines on this computer. What the library
  learns, that someone at this address looked at this volume, is what visiting its site would
  tell it; a researcher for whom that matters should not fetch, and the dialog says so before
  anything is asked.
- **Rights before anything is fetched.** Once the manifest is read, and before any page image
  is asked, the dialog shows its rights: version 3's `rights` and `requiredStatement`, version
  2's `license` and `attribution`, or, when the manifest gives none, a sentence saying so and
  pointing to the library's terms. Beneath it: *You remain responsible for using these images
  within the library's terms.* Kalamu does not interpret a licence or refuse a volume for one.
  The rights are also offered for the source description (below).
- **Cloud models that fetch an address themselves: not now.** Gemini could read an image at an
  address, as it reads a YouTube link. Kalamu sends the image it fetched instead, so the cache
  key is that image's fingerprint, a page read once is never read again, the result stays the
  same if the library changes its images, and an offline engine reads the same file. It also
  sends the library's image to no one Kalamu did not choose.
- **Regions later.** IIIF's coordinates (a canvas's `xywh`) would let ALTO and PAGE XML point at
  the library's own image, with [#84](https://github.com/fmadore/Kalamu/issues/84). The canvas
  and the image address are recorded for each page now, so that can come without fetching
  again.

### Where each part lives

- **A new crate, `kalamu-iiif`**, depending on `core` only, added to the table in `AGENTS.md`
  and to `crates/core/tests/architecture.rs`. It has two parts with one job between them, a
  volume from a library's address: reading (`manifest`, `image`, `text`, `described`, no I/O)
  and fetching (`address`, `fetch`, `volume`, HTTP and files). Reading could have gone into
  `core`, but it is a parser of an outside standard of several hundred lines, which `core`, the
  domain, should not hold; `media` converts files and has no HTTP, and giving it a client would
  give its one job a second. `providers` has an HTTP client but its job is AI providers behind
  `Provider`, which a library is not. A crate of its own keeps the parser beside the only code
  that uses it, testable without the network, and the client's rules in one place.
- **`core` records where a page came from**: `PageFile.origin` (`PageOrigin`: the manifest, the
  canvas, its place in the manifest, the image address asked, when it was fetched), `serde`
  default and skipped when empty. A document's pages already live in its job's row and in the
  project document's row as JSON, so **no migration** and no stored record that older versions
  cannot read: an older Kalamu reads such a page as a page without an origin.
  `SourceFile::library_manifest()` and `from_library()` answer the two questions the engine and
  the interface ask.
- **The engine makes the document**: `Engine::library_document(name, pages)` keeps the
  manifest's order, the canvas's label and the origin; everything else is
  `SourceFile::image_document` as for photographs. The engine never fetches: fetching is not a
  call to a provider, nothing is billed, and its resume is the files themselves (below).
- **The shell wires it**: `commands/library.rs`, four commands (`read_library_address`,
  `library_thumbnail`, `fetch_library_pages`, `stop_library_fetch`) and the
  `library-progress` event. One client for the whole app, so its limit of requests at a time
  holds across the dialog's thumbnails and a fetch.

### Reading a manifest

- **Presentation 2.1 and 3.0**, told apart by `@context`, else by `type` against `@type`. A
  manifest gives a volume; a collection (`sc:Collection` with `manifests`, `members` or
  `collections`; a version 3 `Collection` with `items`) gives its volumes and collections to
  choose from, each once, in order: that is how libraries serve a work in several volumes.
  Version 2's first sequence is the order; version 3's `items` that are canvases are the pages
  (a range among them is not).
- **Labels in several languages**: a version 2 string, `{"@value", "@language"}` or a list of
  either; a version 3 language map. The interface's language first (its base, `fr` for
  `fr-CA`), then text in no language (`none`, `@none`), then English, then whatever there is.
  The HTML values may carry is taken out, inline tags without a space, line and block tags with
  one, entities decoded. A canvas without a label is called by its place.
- **A canvas's images**: of the painting annotations (version 3's `motivation: painting`,
  version 2's `images`), the first covering the whole canvas is read, else the first; one that
  paints a part (`#xywh=` in its target, or a selector) is a detail laid over the page. A choice
  gives its default (version 2) or first item. How many images a canvas paints is shown, so a
  page in pieces is not mistaken for a whole.
- **The Image API's size**: each page is asked with a long edge of about 3,000 pixels
  (`READING_EDGE`), enough for small print and far less than a master, never more than the
  image (the service's size, else the image's, else the canvas's), and within `maxWidth`,
  `maxHeight` and `maxArea`. The size is asked in the form the level must support: `w,` from
  level 1 (unknown levels are taken for 1), at level 0 the largest size `sizes` lists within
  the bound, else the whole image (`full` in 1.1 and 2, `max` in 3); quality `native` in 1.1,
  `default` after. A size the server refuses (an error, a missing image, something that is not
  an image) falls back once: to the whole image, or, when the whole image was what was asked, to
  the file the manifest names. Before a
  fetch, the first page's `info.json` is read once, and its level and limits apply to every
  service on the same host; without it the manifest's say is enough.
- **The description offered** (#55): the metadata labels libraries use for the shelfmark, the
  repository, the creator and the date (in English, French, German, Spanish, Italian and Latin
  forms; `Shelfmark`, `Holding Institution`, `call number`, `Cote`, `Signatur`, `Date`…), the
  provider as the repository when no label names one, the rights (statement then licence), and
  the manifest's address as the web address. Each value says where it came from: the
  manifest's own label, *its provider*, *its rights*, *its address*. In a project, the values
  are ticked by default and the researcher unticks what they do not want; ticked values fill
  only the parts the document leaves empty, so nothing the researcher typed is overwritten. The
  description stays the researcher's: they chose to take each value, as they might copy it from
  the library's page. New job, which has no description, does not offer them; the title names
  the document.

### Fetching politely and safely

- **A few requests at a time**: three for the whole app (`AT_ONCE`).
- **A wait when asked**: a 429 or 503 is waited for as long as `Retry-After` says, in seconds or
  as a date, then asked again; a 500, 502 or 504 or a lost connection after 2, then 4, then 8
  seconds; four tries in all. A server asking for more than two minutes is left for later with
  a plain sentence, and what was fetched is kept.
- **A plain message when a server refuses**: 401 and 403 say the volume may be restricted or
  need a sign-in Kalamu does not do; 404 and 410 that nothing is there any more; any other
  failure, that the server failed. A page that fails is listed with its label and why; the
  others are kept and the document can be added with them, or fetched again.
- **Bounds**: a manifest of at most 30 MB and 10,000 canvases; a page of at most 40 MB; a
  thumbnail or `info.json` of at most 2 MB; each read up to the bound and no further. More than
  300 pages chosen are fetched only once the researcher ticks a confirmation, which the shell
  asks for, not the interface.
- **Untrusted addresses**: whatever the manifest names, Kalamu asks only `https` addresses on a
  public host. An `http://` address is asked in `https` instead, same host and path, never sent
  unencrypted: an unencrypted request would show anyone on the network what is read, could be
  altered on the way, and macOS's App Transport Security refuses it anyway; many older
  manifests name their images in `http` while serving them in `https`. A library that serves
  only `http` cannot be read, and the message says to check that it answers in `https`. File
  paths, `data:` and other schemes are refused, and so are this computer and the local network:
  `localhost`, names without a dot, `.local`, `.lan`, `.internal`, `.home.arpa` and the like,
  and loopback, private, link-local, shared and reserved addresses. A public name that resolves
  to such an address is refused when it is resolved (the client's resolver keeps only public
  addresses), and every redirect is checked by the same rule. This is the opposite of
  `core`'s `address` rule for a server of the researcher's own, where this computer is
  expected; the two are kept apart on purpose. Through a system proxy, names are resolved by
  the proxy, so the resolver's check does not apply there; the address rule still does.
- **Resumable**: each manifest's pages go to a folder of their own in the data folder,
  `libraries/<first 16 hex of the address's SHA-256>/`, one file per canvas named by its place
  in the manifest (`p0001.jpg`), so files sort in the manifest's order and a range chosen later
  finds its pages already there. `volume.json` beside them records each page fetched: its
  canvas, the address asked, its fingerprint. A page whose file is there with that fingerprint
  is not asked again, so a fetch stopped, cut by a restart or failed part-way goes on with the
  pages still missing when it is started again. A page is written under a temporary name and
  renamed once whole. **Stop** asks no new page; the pages being fetched finish. (Amended on
  [26 December 2026](2026-12-26-eight-faults-a-second-audit-found.md): a page is known by its canvas
  and its image, and one fetched is never replaced when the library changes its manifest.)
- **The files kept**: an image Kalamu reads, recognised by its first bytes (JPEG, PNG, WebP,
  TIFF); anything else (an HTML page instead of an image, a JPEG 2000) fails its page.

### What the researcher sees

- **In New job**, below the files, when the task reads documents of pages (an extraction, a
  table of contents): **Add from a library's address**. **In a project**, beside **Add a
  folder**. Both open the same dialog: the address, then a collection's volumes or the volume's
  rights, its description (in a project), its pages with their labels and thumbnails, **All
  pages** or **Pages** from one to another, and **Fetch N pages**, with the progress and
  **Stop**. Thumbnails are fetched by Rust as each row comes into view and shown as `data:`
  addresses, so the window itself never contacts a library and the content security policy is
  unchanged.
- In New job the pages join the files read as one document, in the manifest's order, named
  after the volume, each page's label shown beside its file in the order. Its results need a
  folder of the researcher's (`job.link_needs_folder`, now worded for both cases), since its
  files are in the data folder. In a project the document is added as one, its title the
  volume's.
- `provenance.json` records the manifest's address as the source's `url`, and under each page,
  beside its file, hash and label, its `origin`: the manifest, the canvas, its place, the image
  address and when it was fetched.

## Consequences

- The specification (*Tasks*, *Privacy*), the guide in both languages (*Your first job*,
  *Projects*), the privacy policy (a section and a new effective date), the store listing, and
  `AGENTS.md`'s table.
- No store migration, no new stored record: the job's and the document's rows already hold the
  pages as JSON.
- The images stay in the data folder until removed by hand; a way to see and clear them is left
  to the storage work under way (#288).
- A document of one page fetched is an image of its own, without an origin, since New job reads
  one image alone; its provenance then names the file only.
- Tests: recorded manifests written by hand to the standards' shapes (`crates/iiif/fixtures/`),
  no descriptive text of a real manifest and no request to a library: Presentation 2.1 as a
  national library serves a manuscript (Image API 1.1 services named in `http`, HTML in values,
  a detail laid over a canvas, a choice), 3.0 as a university library serves one (labels in two
  languages, a version 2 service inside a version 3 manifest, a required statement, a provider,
  a canvas without a label, a selector, a comment, a range), 3.0 as a digital archive serves a
  printed item (lower-case labels, services whose address carries encoded slashes, a page given
  only as a file, a level 0 service listing its sizes), and a work in several volumes as a
  collection in each version. Fetching is tested against a stand-in server on this computer
  (a wait asked, a refusal, a server still busy, a bound passed, a fallback, something that is
  not an image, a resume that asks only what is missing, a page changed on disk, a stop); the
  engine test reads a fetched volume in the manifest's order and checks its provenance.
- **Library quirks covered from documentation only**, not from a real answer: Gallica's Image
  API 1.1 services and `native` quality, its French-language metadata labels and HTML in values;
  the Bodleian's version 3 manifests with version 2 image services and `requiredStatement`; the
  Internet Archive's encoded slashes in image addresses, its collections for items of several
  volumes, lower-case metadata labels. Gallica is known to answer 429 to fast clients, which the
  waits are for.

## Untried

- The shell's part was written against the crates but not compiled here (no WebKitGTK in the
  container); CI compiles it on Windows and macOS.
- No real library has been read: the dialog, the thumbnails, the waits and the sizes asked are
  untried against a real server, on either system, as are the Mac App Store build's sandbox
  (it has the network client entitlement: `Entitlements.plist`, `Sandbox.plist`) and a system
  proxy.
- **A real volume read by hand from two libraries** is the maintainer's. Steps, on Windows and
  on a Mac:
  1. In New job, choose **Extract text**, then **Add from a library's address**. Paste a
     Gallica manuscript's manifest (`https://gallica.bnf.fr/iiif/ark:/12148/<ark>/manifest.json`)
     and press **Read the address**. Check the rights shown, the labels (`NP`, `f. 1r`…), the
     thumbnails, then choose **Pages** 1 to 5 and **Fetch 5 pages**.
  2. Check the document in the order, named after the volume, each label beside its file;
     choose a folder; run with a cheap model or an offline engine. Open the folder's
     `provenance.json`: the manifest's address as `source.url`, each page's `origin.canvas`.
  3. Fetch pages 1 to 10 of the same volume: the first five are not asked again (they appear
     at once). Press **Stop** during a fetch of a long volume, quit Kalamu, open it again and
     fetch the same range: only the missing pages are asked.
  4. In a project, **Add from a library's address** with a Bodleian manifest
     (`https://iiif.bodleian.ox.ac.uk/iiif/manifest/<uuid>.json`, version 3): check the
     description offered, each value saying where it came from, and the document's description
     after adding it.
  5. An Internet Archive item of several volumes
     (`https://iiif.archive.org/iiif/3/<identifier>/manifest.json` or its collection): choose a
     volume from the list, fetch a few pages.
  6. Paste `http://` and `https://localhost/…` addresses: the first is asked in https, the
     second refused with its sentence. Disconnect the network and read an address: the plain
     message.
  7. Note in the pull request what the data folder's `libraries` folder holds afterwards.
- Later: regions with IIIF coordinates (#84); sign-in to restricted collections and annotations
  published back (out of scope); a way to see and clear the images kept; ranges and structures
  (a volume's table of contents given by the library); a label typed for a page.

## Architecture checkpoint

A new crate is a checkpoint. Dependencies still point inwards: `iiif` depends on `core`; the
shell on `iiif`; the engine does not, and gained only `library_document`, which knows nothing of
IIIF but a page's origin. `core` gained a type and two questions of `SourceFile`, no I/O.
Resuming holds through the files' fingerprints and `volume.json`; caching through each page's
fingerprint, as for any image; progress through `library-progress` for the fetch and the
engine's events for the job; provenance through `PageFile.origin`. No file passes 500 lines
(`manifest.rs` is the largest at about 380, its tests in a file of their own).

## Added 30 November, rc2

From the test pass of 1.12.0-rc1 (H16, H17):

- **Stop did nothing.** Every page of a fetch is a task from the start, each waiting for its
  turn among the few requests at a time (`AT_ONCE`); the stop was looked at before that wait,
  when nobody had pressed it yet, so the whole volume was fetched. `Library::get_unless_stopped`
  looks at it again once a page has its turn, and while it waits as a server asked: a page
  already sent finishes and is kept, no other is asked. The shell takes the fetch's stop at the
  start of `fetch_library_pages`, so Stop pressed while the manifest or `info.json` is read
  counts too. As before, a stopped fetch adds no document until **Add the … pages fetched** is
  pressed, and fetching again asks only the pages missing. The dialog says *Stopping…* until the
  pages already asked come back. Tests: `volume/tests.rs`
  (`a_stop_during_the_fetch_asks_no_page_waiting_its_turn_and_a_second_fetch_goes_on`) and
  `e2e/library.spec.ts`.
- **The dialog's errors ran out of sight.** A chip holding an error sentence (`.chip` with
  `role="alert"`, app-wide) now wraps within its place; the dialog no longer scrolls sideways,
  at 100% and at 150% from the smallest window (`e2e/library.spec.ts`).
  Nor does it repeat itself: the error's detail was its whole message, so the dialog read *The
  library refused the request. The volume may … (The library refused the request (HTTP 403))*.
  `IiifError::detail` gives only the technical part, once and short (`HTTP 403`, a size, the
  type answered, the system's words), and nothing where the sentence says it all; the shell's
  `AppError` and a page's failure in a fetch both take it.
- **The control is renamed** *Add from a digital library (IIIF)* (French: *Ajouter depuis une
  bibliothèque numérique (IIIF)*), button and dialog title alike, since "a library's address"
  did not say what kind of address. The dialog's lede, which explains the manifest and the IIIF
  logo, is unchanged. In New job it moved into the Files step's header, beside **Add files**
  and **Add a folder**, the other ways of adding sources, where it had sat under the files
  with its left edge in the steps' numbers' gutter; the project's page already had it in its
  header beside **Add files**.
- **Gallica answered 403** to the manifest asked, and to a plain `curl` from the same computer.
  Kalamu already sends an honest identifying agent, `Kalamu/<version> (IIIF;
  +https://github.com/fmadore/Kalamu)`, never a browser's, so nothing was changed there; why
  Gallica refused (its protection against automated clients, or that ark) is not settled, and
  has not been tried again against Gallica. Known limitation for 1.12.0.
- An `http://` address is read in `https` by design (the address rule above); the test pass's
  step expected a refusal and was corrected.
