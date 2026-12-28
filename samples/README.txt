Kalamu sample files

Nine files to try Kalamu with, in particular for the store review teams. Three are historical
documents in the public domain; six were made for Kalamu and may be used freely (CC0).

Works with no account and no key
--------------------------------
interview.wav         A 20-second spoken passage in English, read by Windows' own speech
                      synthesis. In Settings > Offline, download the Whisper Base model (about 60 MB,
                      once), then New job > Transcribe audio > Whisper (on this computer) > Start.
interview-two-speakers.wav
                      A 90-second interview in French between two people, invented and read
                      by two of Windows' French voices (Julie asks, Paul answers): a retired
                      typesetter remembers a weekly paper in Ouagadougou. Offline, download
                      Speaker labelling (33 MB) alongside Whisper or Cohere Transcribe 2 to
                      label speakers without sending audio anywhere; or use Gemini or another
                      cloud model, then give the speakers names in the review. Choose French.
bulletin-page.jpg     Also offline: in Settings > Offline, under Text extraction with Tesseract,
                      download French (4 MB, once), then New job > Extract text > Tesseract
                      (on this computer) > French > Start. Formats include ALTO XML.
                      Or, slower, with an OCR model: under Text extraction with OCR models,
                      download LightOnOCR-3 1B (1.1 GB, once), then choose OCR models (on
                      this computer) instead of Tesseract. No language to choose.

Need a Gemini, OpenAI, Claude or Mistral API key, saved in Settings
-------------------------------------------------------------------
dodington-1755.jpg    A handwritten French report on the rocks where the East India Company
                      ship Dodington was wrecked off South Africa on 17 July 1755, with a key
                      to the map it accompanied. New job > Extract text: the hand and the
                      spelling of the time are what handwritten text recognition is for.
                      Gemini 4 Hydrogen, Claude and Mistral read it (Gemini refused it
                      without a reason before December 2026).
                      Bibliothèque nationale de France (btv1b53168804x), via Wikimedia
                      Commons. Public domain.

daily-nebraskan-1911.pdf
                      The Daily Nebraskan (University of Nebraska, Lincoln), 5 April 1911,
                      page 1: the students' daily, with the machine-read text layer
                      libraries supply, full of errors. New job > Correct existing text, to
                      correct that text; or Extract text, to read the columns again.
                      Library of Congress, Chronicling America (LCCN sn96080312), through
                      the University of Nebraska-Lincoln. Public domain (published in the
                      United States in 1911).

daily-nebraskan-1911-issue.pdf
                      The Daily Nebraskan, 24 May 1911: a whole four-page issue, scans only.
                      New job > Detailed table of contents: one entry per article or item,
                      with its pages, its authors and a summary. Its machine-read text
                      layer was removed, so the pages are read from the scans. Same source
                      and rights as above.

bulletin-page.jpg     An invented newspaper page in French, made for Kalamu. New job >
                      Extract text.
bulletin.txt          The same page as text. New job > Analyse texts (for example People,
                      places and organisations).

cited-article.pdf     An invented article of four pages. New job > Extract bibliographic
                      references > Find their pages: its reference list is on pages 2 to 4, one
                      reference cut by a page break, two in Arabic.
cited-scan.jpg        The scan of a page of numbered references in two columns, in French, for the
                      same task. The works both cite are invented too; one is cited by both.

Kalamu: https://github.com/fmadore/Kalamu
