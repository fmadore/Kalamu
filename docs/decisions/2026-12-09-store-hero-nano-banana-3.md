# 2026-12-09 · The Store hero in the brand's colours, edited with Nano Banana 3

## Context

The Store hero (`docs/store/hero-1920x1080.png`, also the website's `assets/home/hero.jpg`)
was rendered with OpenAI GPT Image on 28 October ([decision](2026-10-28-kalamu.md)). Two things
in it had drifted from DESIGN.md: its highlighter was a lime yellow (#eff53b) rather than the
brand's warm highlighter (#ffd84d), and a large open laptop at the top drew the eye away from
the newspaper, the letter and the cassette recorder, the sources the image is about.

Google released Nano Banana 3 (`gemini-nano-banana-3`) on 8 December. It edits an image from an
instruction while keeping the rest, and follows colours given as hex codes. On 9 December it was
given the existing hero and asked to change only those things.

## Decision

- **The hero is the Nano Banana 3 edit of the October image**, not a new render: the newspaper,
  the handwritten letter, the cassette recorder, the white sheet, the composition and the paper
  grain stay where they were. The highlighter-yellow ribbons and line are now #ffd654 (measured),
  within a few values of #ffd84d; the blue lines are the hand's ink blue (#2456d6); a smaller
  closed notebook with a dark cover takes the laptop's place. The right side stays calm cream for
  the Store's title, and that cream still matches the website band (`--band: #f2eada`).
- **A new render from the same brief was set aside.** It was softer and well balanced, but its
  letter drew near-legible pseudo-words, which the October decision ruled out (no script the
  image cannot read).
- **One image, two sizes.** The 2720 × 1530 edit is resized (Lanczos) to 1920 × 1080 for the
  Store and to 1600 × 900 (JPEG) for the home page, which the guide and privacy pages also give
  as their `og:image` through `_includes/seo.html`.
- **Provenance**: the `.json` beside the Store image keeps the edit's prompt and model, and the
  October prompt and model under `derived_from`. Gemini images carry Google's SynthID watermark.
- **The icon is unchanged.** Edits of the "two witnesses" master with brand-yellow highlights
  were close to the current one, and a new render drew pseudo-words on the handwritten sheet;
  neither was worth replacing `source.png` and the icon set.

## Consequences

- The Store listing's hero art has to be uploaded again in Partner Center (and in App Store
  Connect if it is used there) with the next submission.
- The home page's alt text, in English and French, names the notebook.
