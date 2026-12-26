# A translation that comes back empty, or as it was

**Date:** 26 December 2026
**Context:** trying [AfriqueQwen 8B](2026-12-26-afriqueqwen-8b-offline.md) on 18 stories of 150 words,
two came back as `{"text": ""}`: valid JSON, with nothing in it. Kalamu kept them, wrote empty files and
said *done*. Three came back untranslated, word for word, and nothing said so. Only an analysis was
looked at for an empty answer ([decision](2026-11-22-empty-answer-more-thinking.md)). Any model could
lose a page this way, those of a provider included.

## Decision

- **An answer with nothing in it fails the page**, corrected or translated, when the text sent has at
  least 100 letters (`correction::refuse_empty`, `SOME_LETTERS`), in the cheaper mode as in a call of
  its own. The page says that the model returned no text, and the job ends with errors.
- **It is not asked again at once.** As for any answer with no text (`ProviderError::Unusable`), the
  same request would most often give the same answer and be billed again. *Retry failed pages* asks
  again when the researcher chooses to.
- **A translation that gives its text back word for word is kept and pointed out**
  (`correction::given_back`, `ResultWarning::Untranslated`), above the text in the review and as
  `untranslated` in `kalamu-cli`. It cannot be refused: a page already in the language asked for is
  rightly left as it is. For a correction, the same text back is a good answer.
- **Fewer than 100 letters are left alone.** The correction prompts let a model drop the dots and
  strokes of a scanner, and a name and a date read the same in two languages. Letters are counted, not
  words, as Chinese, Japanese and Thai put no space between theirs.

## Consequences

- What an empty answer cost is counted, as for every answer billed and refused.
- Pages kept empty by earlier versions stay as they are, and a new job with the same model and
  settings finds that empty answer again. *Compare with another model* reads them with another.
- The sign is worked out when it is asked for, from the text the page was made from (`before.rs`), and
  never stored: no record changes, and the jobs of earlier versions show it too.
- A text translated in part, or with a sentence left out, is still for the review to show.
- Tests: `core` (`correction::tests`) and `engine`
  (`a_page_with_a_text_that_comes_back_with_nothing_fails`, for both tasks and both paces, and
  `given_back.rs`, for a text and for a transcript's lines).
