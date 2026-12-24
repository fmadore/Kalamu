---
title: Names, translations and pseudonyms
nav: Names and pseudonyms
lede: Gather the spellings of a name into one entry, choose its translation, or replace it in the copies you share.
description: Reconcile the spellings of people, places and organisations across a corpus, keep one translation for each, and write pseudonymised copies.
---

[Français](fr/dictionary.md)

## The dictionary

The people, places, organisations and terms your analyses listed are gathered in the project's
**Dictionary**. The same person is often spelled several ways (a transliteration, initials,
surname first); the dictionary lets you gather those spellings into one entry under the label
you choose.

![A project's dictionary of names, with proposed merges](images/en/dictionary.png)
*The dictionary: spellings gathered into entries, with merges a model proposed.*

- You can merge entries by hand, or use **Ask a model to propose merges**. A proposal is only ever
  a proposal: you accept it, change it or turn it down, and two names you decided to keep
  apart are not proposed again.
- Exports can give analysis answers as the model wrote them or under your dictionary's labels.
- A new analysis can be given the names already in the dictionary, so it spells them your way.

### Translations for a glossary

A row can carry the translation you want for it, one per language. Open its details, choose the
**Language** under **Translations**, type the **Translation** and press **Save**. When you then
translate documents of the project, New job's [Glossary](correct.md#translate-a-text) takes them
all at once, each with every spelling of its entry. They are kept with the dictionary, so they are
in its export and in a [project file](projects.md#save-a-project-to-a-file). Writing them sends nothing.

### Pseudonyms

An ethics board, a data repository or a publisher may ask for interview transcripts with the
names replaced. The dictionary can do the search and replace for you, name by name, and show you
every place it did so.

1. In the dictionary, click **Pseudonyms**. A column **Replace with** appears. Click **Pseudonyms**
   again to hide it; nothing you set is lost.
2. Click a name to open its details, type its **Replacement** (*Person 1*, *Town 2*) and click
   **Save**. **Suggest** fills in the kind of name and the next free number; nothing is sent
   anywhere. Every spelling gathered in the entry is replaced, and its label too. **Remove the
   replacement** takes it away.
3. On the page of a document of the project, the card **Pseudonymised copy** appears once the
   dictionary has a replacement. Click **Show the pseudonymised copy**: the copy is made from the
   text the project reads the document in (the reading you made preferred, your corrections and
   the speakers' names included), and every name it replaced is marked where it stands and listed
   under *What was replaced*. Click a marked name to leave it as written at that place (a person
   called Rose, and a rose in the garden); click it again to replace it. In a language written
   without spaces, such as Chinese, Japanese or Thai, a short name can also stand inside a longer
   word: look at what was replaced. Kalamu keeps these
   choices for the document's text, so the copy shows them again the next time you open it.
4. Click **Export the pseudonymised copy…** to save it as a text file. The file holds the copy's
   text and nothing else.

The document, its text and your corrections are never changed: the copy is made again each time
you open it, from the text and the dictionary as they are.

The file you export is always the copy you read. If the dictionary changed after the copy was
shown (a name given a replacement, two entries merged, a spelling taken out, a replacement
changed or removed, a name left as written from another window), the export is refused: the copy
is shown again, as the file would hold it, for you to read before you export it. A name you left
as written holds only on the text you chose it on: once the text is corrected, or the dictionary
reads that name another way, it is replaced again and the card says so (*A name you had left as
written is replaced again…*), so look at the copy again.

> **A pseudonymised copy is not anonymous.** Kalamu replaces only the names you gave a
> replacement, and only where the text writes them as the dictionary does (capitals, accents,
> apostrophes and line breaks aside). It does not find a name written another way, a name the
> dictionary does not hold, or the details that point to someone without naming them: a job, a
> village, a relative, a date. Read the whole copy before you share it. A recording still carries
> the voices: shared beside its transcript, it tells who is speaking.

The replacements, and the names you left as written, are kept on this computer, in Kalamu's job
database. They are not in the dictionary's export, nor in a project saved to a file; deleting the
project or the document deletes them. **Save the replacement table…**, shown
with the pseudonyms, writes them out on request (an Excel workbook and a CSV beside it): that file links
every pseudonym to the real name, so keep it apart from the copies you share.

Now on a document's **Pseudonymised copy**, you can also choose **Analyse this pseudonymised
copy…** or **Check for indirect identifiers…** (to check professions, offices, kin links or dates
that may still point to someone). Kalamu freezes only the pseudonymised text shown—never the
original file path or replaced names—and sends it to the analysis model you pick. A project kept
on this computer still stays kept: its copies and pseudonymised snapshots can be made and
exported locally, and can only be analysed with an offline model or local server on this
computer.
