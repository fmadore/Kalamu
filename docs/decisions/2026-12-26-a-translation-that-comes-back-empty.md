# A translation or a correction that comes back empty fails

**Date:** 26 December 2026
**Context:** trying [AfriqueQwen 8B](2026-12-26-afriqueqwen-8b-offline.md), a story of 150 words in
Igbo came back as `{"text": ""}`: valid JSON, with nothing in it. Kalamu kept it, wrote an empty file
and said *done*. Only an analysis was looked at for an empty answer
([decision](2026-11-22-empty-answer-more-thinking.md)). Any model could lose a page this way,
those of a provider included.

## Decision

- **An answer with nothing in it fails the page** when the text sent has at least 100 letters
  (`correction::refuse_empty`, `SOME_LETTERS`), in the cheaper mode as in a call of its own. The page
  says that the model returned no text, and the job ends with errors.
- **It is not asked again at once.** As for any answer with no text (`ProviderError::Unusable`), the
  same request would most often give the same answer and be billed again. *Retry failed pages* asks
  again when the researcher chooses to.
- **A page with fewer letters may come back empty.** The correction prompts let a model drop the dots
  and strokes of a scanner. Letters are counted, not words, as Chinese, Japanese and Thai put no space
  between theirs.

## Consequences

- What it cost is counted, as for every answer billed and refused.
- Pages kept empty by earlier versions stay as they are, and a new job with the same model and
  settings finds that empty answer again. *Compare with another model* reads them with another.
- Only an empty answer is caught. A text returned untranslated, or with a sentence left out, is
  still for the review to show.
- Tests: `core` (`correction::tests`) and `engine`
  (`a_page_with_a_text_that_comes_back_with_nothing_fails`, for both tasks and both paces).
