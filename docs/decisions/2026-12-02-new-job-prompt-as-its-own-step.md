# 2026-12-02 · New job: the model, then the prompt, as two steps

## Context

New job's third step, *Model and prompt*, put four lists of the same size in one card: the
provider, the model, the prompt (called *Analysis* for an analysis and *Kind of document* for a
table of contents) and the level of thinking. A researcher who used the app said that a lot was
decided in little space, and that people take the size of a thing for its importance: he missed
the prompt several times, and asked for what each prompt does to be said where it is chosen,
the model and the prompt apart. He also found it hard to come back to the form after opening
Prompts to change one.

What the code showed:

- The prompt decides what the job does, yet it weighed as much as *Thinking*, and nothing under
  it said what the chosen prompt does, while the model had a line of explanation under the card.
- Every prompt carries a one-sentence `description`, the defaults' already shown in the
  interface's language by `localisePreset` (French texts in `fr.ts`, beside the names and the
  fields of [the default fields' decision](2026-11-20-default-fields-interface-language.md)). New
  job did not show it.
- The only way from the form to Prompts was in the glossary's popover, and for an analysis a
  link under its fields; both opened Prompts with no prompt chosen. Prompts had no way back. The
  form, files included, was kept when one came back through the sidebar (`formToOpen`), but
  nothing said so.

## Decision

- **Two steps, the model first.** *Which model should do the work?* holds what the card held
  but the prompt: provider, model, thinking, the tier switch, the model's explanation, the
  transcription's and the table of contents' own settings, and *Compare with another model*.
  The prompt's step follows, since some models take none (`acceptsPrompt`: Tesseract, an OCR
  service, Whisper): the step then says so in one sentence, naming the model, instead of
  showing a list that cannot be opened. The steps after them are renumbered, as the CSS counter
  already does.
- **The prompt's step reads as a question in the task's word**: *Which prompt should the model
  follow?*, *Which analysis should the model make?* for an analysis, *What kind of document is
  it?* for a table of contents. The glossary's button stays beside it.
- **The choices are shown, each with its description**, in the manner of the tasks in the first
  step: a group of radio buttons (arrow keys, read as one group), each card the prompt's name and
  its one sentence. Up to **ten** prompts are cards: an analysis ships nine, and it is the task
  where the choice matters most, so it should not fall back for one prompt of the researcher's
  own. Past ten, a list, with the chosen prompt's description under it. An analysis's or a
  table of contents' fields stay listed under the choice.
- **A visible link under the choice**, *Read or change these instructions in Prompts*, opens
  Prompts on the chosen prompt, followed by *This form stays as you left it, files included.*
  It replaces *Change the fields in Prompts*, which opened Prompts on no prompt.
- **Prompts has a Back button when there is a screen to go back to**: *Back to New job* when it
  was opened from the form, *Back* otherwise. It goes back as the sidebar's history does
  (`back`), so the form comes back as it was left, and an unsaved prompt is asked about first
  (`leaveThen`). Coming back, New job reads the task's prompts again, so the prompt just edited
  shows its new name and description. Each screen draws its own masthead; no shared one exists
  to carry Back for every screen, so only Prompts gains it here, as the review has its own.
- **A comparison chooses the prompt once.** While the set-ups share one prompt (as *Compare with
  another model* starts them), the step shows one choice and says that every model compared gets
  the same instructions; *Choose separately for each model* shows one list per set-up, named by
  its letter and model, each with its description. When the set-ups' prompts differ (a saved
  pipeline, or a choice made so), the step opens that way, and *Choose once for every model*
  gives them all the first one's. A model compared that takes no prompt is named, and left out.
- **Nothing sent changes.** The default prompt stays chosen as before, every set-up keeps a
  prompt of its own (`Draft.presetId`), and `toRequest` is untouched: a test starts a job from a
  form left at its defaults and compares the request with the one made before this change.

## Consequences

- The model's card is lighter: its fields share a row as before (`fitFields`), the prompt no
  longer among them.
- Other screens that choose a model and prompt (the passage and region dialogs' `ModelPickers`,
  the interview and screening dialogs, workflows' steps, a sample's page, a saved pipeline) do
  not use the set-up card and are unchanged; `m.newJob.prompt` keeps its word for them.
- The guide's New job pages describe the two steps, and the screenshots of New job no longer
  match.

## Left for later

- A prompt duplicated or written anew in Prompts is not chosen in the form on coming back: the
  researcher picks it in the step, where it is now listed.
- Back in every screen's masthead, for any screen opened from another, if the history proves
  useful elsewhere.
