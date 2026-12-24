# The website leaves Jekyll

**Date:** 24 December 2026

## Context

The maintainer asked for a thorough review of the website and guide: a site that looks refined, that
search engines find, and that says everything the app does, Jekyll being open to question. The
review found:

- **One page carried the whole app.** The home page, 2,300 lines written by hand in one file and
  again in French, listed features in cards. No page answered someone who searches for a way to
  read letters or old newspapers, or to transcribe interviews.
- **The guide was long and could not be searched.** Its projects chapter ran to 7,000 words. The
  models, their prices, the ready-made prompts, the shortcuts and the glossary were in the app only.
- **Everything was kept in copies.** The header, the footer, the inks and the script were written
  in the English home page, the French one and Jekyll's layouts, to be changed together by hand.
- **The developers' 274 documents were published beside the guide**, since Jekyll serves every
  Markdown file under `docs/`.
- **Nothing checked the result**: a link, an anchor or a page missing in French went unseen.

## Decision

- **Astro makes the site, in `site/`, as plain HTML files.** It reads TypeScript, so the site takes
  the app's own catalogue, labels, glossary and prompts, with their types. No framework runs in the
  page. Starlight, Astro's theme for documentation, was left aside: the look is
  [DESIGN.md](../../DESIGN.md)'s, and the guide's addresses had to stay.
- **GitHub Pages still serves it.** It is free, it holds the domain, and no further company sees
  the visitors. A workflow publishes it (`site.yml`), where a branch did.
- **The Markdown stays in `docs/`**, read on GitHub and changed in the same pull request as the app.
- **What the app already says is read, not repeated**: models, prices, prompts, glossary,
  shortcuts, version to download. The guide's reference pages cannot fall behind the app.
- **The guide's long chapters are divided**, one subject each, 17 becoming 33, with a search that
  runs in the browser (Pagefind). A link to a section that moved still arrives.
- **A page for each kind of source** (handwriting, newspapers, interviews, articles and books), one
  for the features, one for the downloads, one about Kalamu, each in both languages.
- **The figures are results, not decoration.** What the pages show on the letter of 1755 and the
  newspaper of 1911 is what models answered in Kalamu, mistakes included. The interview is invented,
  and says so.
- **Every address the app or a store opens is kept**, and a test holds them.
- **Nothing is asked of another host, no cookie is set and no visit is counted.** A test holds that
  too.

## Consequences

- **Before this reaches `main`, the repository's Pages source must be GitHub Actions** (Settings →
  Pages). `docs/CNAME` stays only for that moment: while the source is the branch, removing it takes
  the domain away. It can go once the workflow has published.
- The developers' documents are read on GitHub. An old link to one of them reaches a page that says
  where they are.
- A change of the app that breaks what the site reads stops the site's build, in that pull request.
- The release gate still lets the site change between a candidate and its release, as when it was
  under `docs/`: nothing in it goes into the app.
- A second set of npm packages is kept up to date, by Dependabot and the weekly audit.
- The drawing that stood on the home page is the Store's only.
