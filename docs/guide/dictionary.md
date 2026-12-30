---
title: Names, translations and pseudonyms
nav: Names and pseudonyms
lede: Gather the spellings of a name into one entry, choose its translation, or replace it in the copies you share.
description: Reconcile the spellings of people, places and organisations across a corpus, keep one translation for each, and write pseudonymised copies.
---

[Français](fr/dictionary.md)

One person can be *Amadou Diallo*, *A. Diallo* and *Diallo (Amadou)* in the same archive, and *Dialo* where the model misread. A project's
**Dictionary** gathers the names and terms your analyses listed, and lets you say which ones are the same.

![A project's dictionary of names, with proposed merges](images/en/dictionary.png)
*The dictionary: spellings gathered into entries, with merges a model proposed.*

## Gather the spellings of a name

It fills up as you analyse: any list field, such as people, places or keywords, adds its names. Each row says how many documents hold the name. Open
one to see every spelling, and where it was found.

- **Merge them yourself.** Tick the spellings and choose **Merge into one entry**, under the label you prefer. The filter **Possible variants** shows names
  spelled alike once capitals, accents, punctuation and word order are set aside, and names of several words that sound alike, such as *Aboubacar Cissé*
  and *Aboubakar Cissé*. It sends nothing and costs nothing: start there.
- **Or ask a model.** **Ask a model to propose merges** sends the names, with a few document titles, and comes back with proposals marked **Certain**,
  **Likely** or **Possible**. That is the model's own word, not a probability. Nothing is merged until you accept it. An offline model can do it
  too, about eighty names at a time, which takes longer. Be wary of what a small one calls **Possible**: in our trial of Gemma 4 E4B, nine in ten of those
  were two people who shared a first name or a surname, and nothing else.
- **Say when two are different.** Two brothers may share a surname. **Keep apart** settles it, and the pair is not proposed again.

Once gathered, the names serve elsewhere. Exports can give the answers of your analyses under your labels. A new transcription can be given them, with
**Add the names in this project's dictionary** under **Names and words to spell**, and spells them your way. In [Themes](themes.md), themes gathered into one entry become one row.

The answers themselves never change: the dictionary stands beside them.

## Translations for a glossary

Open an entry, choose a **Language** under **Translations**, type the **Translation** and press **Save**. When you translate documents of the project, New job's
[Glossary](correct.md#a-glossary-of-your-own-terms) takes them all at once, each with every spelling of its entry. They are kept with the dictionary, in its export and
in the [project file](project-files.md).

## Pseudonyms

An ethics board, a data repository or a publisher may ask for transcripts without the names. Kalamu makes the copy, and shows you every place where it changed something.

1. In the dictionary, press **Pseudonyms**. A column, **Replace with**, appears.
2. Open a name, type its **Replacement** (*Person 1*, *Town 2*) and press **Save**. **Suggest** proposes the kind of name and the next free number. Every spelling in the entry
   is replaced.
3. On a document's page, press **Show the pseudonymised copy**. Each replaced name is marked where it stands, and listed under *What was replaced*.
4. Read the copy. Click a marked name to leave it as written in that place: Rose the person, and a rose in the garden. Click again to replace it.
5. Look at *Parts of a replaced name still in the copy*: the surnames and first names that stand there on their own, underlined in the text. Kalamu leaves them, since someone
   else may bear the same name. **Replace with Person 1** makes one a spelling of that name, in every document of the project.
6. Press **Export the pseudonymised copy…**. The file holds the text of the copy, and nothing else.

> **A pseudonymised copy is not anonymous.** Kalamu replaces only the names you gave a replacement, and only where the text writes them as the dictionary does, even cut by a
> hyphen at the end of a line or touched by a note's number. It cannot find a name written another way, or the details that point to someone without naming them: a job, a
> village, a relative, a date. Read the whole copy before you share it. And a recording still carries the voices.

### Look for what still identifies someone

On the pseudonymised copy, **Check for indirect identifiers…** asks a model to point out professions, offices, family ties and dates that could still lead to a person.
**Analyse this pseudonymised copy…** runs any other analysis on it. Only the copy is sent, under the document's title with its names replaced: never the original file's name or
place, nor a name you replaced. The results take that same name, beside the original, and their `provenance.json` names neither the original nor its project.

### What Kalamu keeps

- **The document does not change.** The copy is made again each time from your text and your dictionary, as they stand.
- **You export what you have read.** If the dictionary changed while the copy was open, Kalamu refuses to export, shows the new copy, and lets you read it first. If the text was
  corrected, a name you had left as written is replaced again, and the card says so.
- **The replacements stay on this computer.** They are not in the dictionary's export, nor in a project file. **Save the replacement table…** writes them out when you ask. That
  table links every pseudonym to the real name: keep it apart from the copies you share.

In Chinese, Japanese, Thai and other languages written without spaces, a short name may also stand inside a longer word. Look closely at what was replaced.
