# RTF, EPUB and saved web pages

**Date:** 2 January 2027
**Issue:** [#590](https://github.com/fmadore/Kalamu/issues/590)

## Context

LibreOffice (`.odt`) files were added in December 2026 as the first step of `#590`, leaving three other
formats researchers frequently keep in their folders: Rich Text Format (`.rtf`) from older word processors,
Scrivener and reference managers; EPUB books (`.epub`) from publishers and open-access repositories; and
saved web pages (`.html`, `.htm`) from blogs, online press and institutional sites.

## Decision

- **RTF (`.rtf`) joins Word and LibreOffice in `media`'s `written`.** A single in-memory parser handles
  RTF 1.x codepages (`\ansicpgN`, including Arabic Windows-1256, `\mac`, `\ansi` and UTF-8), Unicode
  escapes (`\uN` + `\ucN`, with UTF-16 surrogate pairs), paragraphs, tables, footnotes and endnotes
  (`\ftnalt`), indented block quotes, and unread pictures/annotations. Because it feeds `written`, `.rtf`
  works both as a job input and as a draft in *Check a draft…* (`kalamu-cli projects check-draft`).
- **EPUB (`.epub`) is read chapter by chapter in spine order.** The existing zip and XML readers (`zip`,
  `quick-xml`) inspect `META-INF/encryption.xml` (permitting IDPF/Adobe font obfuscation, refusing real
  DRM encryption), resolve the OPF manifest and spine, and take chapter titles from EPUB 3 `<nav
  epub:type="toc">` or EPUB 2 NCX with a heading fallback. A new piece variant, `PieceRef::Chapter`, lets
  chunked tasks (correction, translation, references) process chapter by chapter, lets cited analyses record
  the chapter on each quotation (`Evidence.page`), and lets exports emit chapter markers.
- **Saved web pages (`.html`, `.htm`) keep the main article and drop site chrome.** A tolerant in-memory
  HTML/XHTML parser (shared with EPUB chapter documents) sniffs charset from BOM, `<meta charset>` and
  `http-equiv` via `encoding_rs` (already in the dependency tree), strips scripts, styles, navigation,
  headers, footers, forms and cookie/share boilerplate, prefers `<article>` / `<main>` or the densest
  prose container, and preserves headings, tables, blockquotes and notes.
- **Unread pictures and comments are counted on every format**, through the existing `WarningKind::OnlyWords`
  notice on the file's row and in `kalamu-cli`.
- **Provenance records each reader** (`rtf`, `epub`, `html` in `TextReading`), so cache keys and
  `provenance.json` stay explicit and distinct.

## Consequences

- `encoding_rs` is added as a direct dependency of `kalamu-media` (already present in `Cargo.lock` with a
  permitted licence). No external HTML/EPUB/RTF crates are introduced.
- Older Kalamu versions cannot open a project file containing a job that records `TextReading::Rtf`,
  `TextReading::Epub`, `TextReading::Html` or `PieceRef::Chapter`, which they already report cleanly.
