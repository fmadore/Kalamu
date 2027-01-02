---
title: Search a project and check quotations
nav: Search and quotations
lede: Find a word with its context, an article printed twice, a passage by its meaning, or the source of every quotation in your draft.
description: Search your documents' text by words or by meaning, see words in context and reused passages, get answers with their passages, and check your draft's quotations.
---

[Français](fr/search.md)

**Search**, in a project's side panel, reads the text as you corrected it. It has five ways of asking.

| Choose | To | Sends something? |
| --- | --- | --- |
| **Words** | Find the passages that hold your words | Never |
| **Words in context** | See every place a word stands, line by line, and count it | Never |
| **Quotations** | Check that what you quote is what the source says | Never |
| **Reused passages** | See what a document shares with the others: a reprint, an abridgement, a communiqué several papers printed | Never |
| **Meaning** | Find the passages that speak of your subject in other words | Only if you choose an online model |

Every search says what it read and what it did not (documents not read yet, pages that failed), so that an empty result is never taken for proof
of absence.

## Find a passage

Under **Words**, type what you are looking for. Capitals, accents and Arabic vowel marks do not matter, nor does the way a letter is
drawn: `XIXe` finds `XIXᵉ`, `الإسلام` finds `الإســلام`, and Arabic is found in the shapes some PDFs store it in. Click a match to open its source at that very
passage, and **Back** to return to the list.

**Filters** narrows the search to a collection, a tag, a task or a review status, and asks for the words anywhere on a page or within a few words of each other.
Tick **Also search what models wrote about them: analyses and tables of contents** to look in those as well. What a model wrote is marked **Written by a
model**, and what you added to it **Written by you**.

If the search ever seems out of date, expand **How Kalamu prepares the text for search** to rebuild its index.

## A word in context

**Words in context** lists every place a word stands, one line each, with the words before and after it. It answers questions of use: who is called an *imam*, and
when does *laïcité* appear?

1. Type the word and press **List**. `*` stands for any letters (`imam*` finds *imams* and *imamat*), and `OR` in capitals between two words finds either.
2. Open **Options** to **Ignore accents**, to **Tell capitals apart**, or to look for **Words near each other**. **Early print spellings** takes *u* and *v*, *i* and
   *j*, *ſ* and *s* as one letter, and joins the words cut at the end of a line. **Dated from** reads only the documents of the years you give.
3. Click a line to read it on its page.

Here accents count, because *ou* and *où* are two words, and only whole words are listed.

| Look at | For |
| --- | --- |
| **Over time** | How often the word occurs for every 10,000 words, by year or by decade |
| **By document** | How often each document uses it |
| **Words often beside it** | What stands within five words of it more often than elsewhere on the same pages |

**Export the lines…** and **Export the counts…** write Excel workbooks, with a CSV beside each.

Before you cite a number, know what was counted. Each document counts once, in the reading you made preferred or the only one it has. Documents with several readings and none
preferred are left out, and named. **Text read**, under **Options**, counts in the translations instead, or in the text of one task alone. And a word that a model misread is not found: check a few lines against
their pages.

## Check your quotations

Before you send off a chapter, let **Quotations** compare what it quotes with your documents. Your draft is only read, on your computer.

- **One quotation**: paste it and press **Check it**. Write `[...]` where it is cut.
- **A whole draft**: press **Check a draft…** and choose the file, a `.docx` from Word, an `.odt` from LibreOffice or an `.rtf`. Kalamu checks every passage of five words or more between quotation
  marks, and every paragraph set apart as a quotation, in the text, the footnotes and the endnotes.

| Verdict | What it means |
| --- | --- |
| **Exact** | Every word, in order. Capitals, punctuation and spaces are not compared |
| **Close** | A few words differ |
| **Differs** | Clearly this passage, changed in several places |
| **Not found** | In none of the texts read. It may come from a work outside the project, or from a page not read, or misread |

For **Close** and **Differs**, your draft and the source stand one above the other, with the words that differ underlined and ▵ where words are missing. **Open in the review** shows the page: the
slip may be yours, or the model's. If your note gives a page number, Kalamu compares it with the page it found, and says when a whole document is a few pages off, as after a preface.

**Export the list and a report…** writes a workbook, a CSV and a Word report to work from. A quotation you translated yourself is not in the original: choose the translation under **Text read** to check it
against one made in Kalamu.

## Reprints and reused passages

One newspaper printed the same communiqué as another, or shortened its article. **Reused passages** takes one document and shows what it shares with the others, word for word or nearly.

![A paragraph of a bulletin beside the newspaper that printed it, with the words that differ marked in both, and the buttons to say what it is](images/en/reused-passages.png)
*One text, printed twice: the words that differ are marked in both.*

1. Choose **Reused passages**, then the document. The menu of a document has **Find its reused passages** too. For one paragraph only, select its words in the review and press **Find elsewhere**.
2. Read each passage beside its twin. The words that differ are marked in both texts, and ▵ stands where the other has words this one lacks. **Open in the review** leads to the page of either.
3. Say what it is: **Likely reuse**, **Boilerplate**, **Unrelated** or **Undecided**, with a note if you like. What you called boilerplate comes last in the searches that follow.

**Options** keeps to a collection, a tag or some years, and sets the **Fewest words in common**. Kalamu asks for 25: with fewer, most of what it finds is titles, formulas and names of institutions.

**Export the list…** writes what was found. **Export the decisions…**, shown while no document is chosen, writes all you said. Each line has both documents with their dates, citation keys and pages, both wordings, and your decision.

> **Kalamu never says who took from whom.** The oldest copy in your project may not be the first that was printed, and two papers may have used a third. When you correct one of the two texts after deciding, the passage says so: look at it again.

## Search by meaning, and the map

**Meaning** finds the passages that speak of your subject in words you did not think of. *Disputes over land* can bring up *the quarrel about the plot beside the market*.

![A search by meaning: a question in plain words, and the closest documents with their passages](../store/screenshots/windows/en/05-search.png)
*A question in your own words finds passages that say it in theirs, each with how close it is.*

It rests on figures (embeddings) that a model works out from your text, so each project is prepared once:

1. Choose **Meaning**, then a model. **EmbeddingGemma 2** works on your computer after a download in **Settings › Offline models**: nothing is sent and nothing is paid. Gemini, OpenAI and Mistral
   are faster and cost little. Kalamu asks first, because the text of the documents, then each question you type, goes to them. A model on
   [a server of your own](other-servers.md#for-the-search-by-meaning) can do it too.
2. Look at the estimated cost and start. You can pause, and go on later.
3. Type a question or a description. Each document is ranked by its closest passage, however long it is.

When you correct a text, Kalamu says how many pages changed and offers to update them. It never does so by itself with a model you pay for.

### The map

![The map of a project grouped by collection, one document chosen with its nearest documents](images/en/map.png)
*The map: a document chosen, and the documents nearest to it.*

**Map** draws each document as a point, near those it resembles, grouped by collection or by tag. Choose a point to list its nearest neighbours.

Take it as a way in, not as a result. The places are approximate, the axes mean nothing, and the point of a long document is an average of all it holds. Documents that would lie on top of each other are
drawn a little apart; zoom in to see them where they are.

### Pictures, recordings and videos

EmbeddingGemma 2 can also place photographs, PDF pages, recordings and videos beside your texts, on your computer. Download **EmbeddingGemma 2 — images, audio & video** in **Settings › Offline models**, choose
**Prepare images, audio & video**, then tick **Include images, audio & video** in the filters. Each match says what it is, with its page or its time.

## An answer from the passages found

Under the results of a search by meaning, **Write an answer from these passages** asks a model for a few sentences that draw them together.

- **Every sentence carries its quotations.** Kalamu checks that each one stands word for word in its passage. A sentence whose quotations cannot be found is taken out of the answer, and listed under
  **Sentences that could not be checked**. Do not rely on those.
- **You see what is sent, and what it costs, first.** Your question and the twelve closest passages at most, to the model you choose. No title, file name or project name goes with them. A model on this computer
  sends nothing.
- **The model may say that the passages do not answer.** That is its judgement on these passages. It does not mean that your documents never speak of it: try other words, or have every document read with
  [Which of these speak of my question?](projects.md#which-of-these-speak-of-my-question)
- **Copy the answer** takes the sentences, their passages, the document and page of each, and which model wrote it, and when.

> The answer draws only on the passages listed, not on all your documents, nor on what the model knows. It is not kept with the project, and searching again or changing a filter closes it: copy it if you need it.

From a terminal, `kalamu-cli projects` runs the same searches, with the same index and the same questions of consent: see [Searching a project](command-line-projects.md#searching-a-project).
