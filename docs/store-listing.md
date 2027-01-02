# Store listing text

Paste-ready text for Kalamu's two store listings. The Microsoft Store (Partner Center) comes
first, where 2.2.0 is live and 2.3.0 is submitted (as of 28 December 2026; the first version,
1.0.0, was certified on 2 November 2026), in
[English](#english-united-states), [French](#french-france) and
[German](#german-germany). The
[Mac App Store](#mac-app-store-app-store-connect) (App Store Connect) follows, where no
version is published yet and 2.2.0 was submitted on 23 December 2026. The
submission and update steps are in [microsoft-store.md](microsoft-store.md) and
[mac-app-store.md](mac-app-store.md). Check every block against the app as packaged before
pasting: a listing that promises what a reviewer cannot find fails certification.

Every paragraph inside a block is one unwrapped line, because Partner Center keeps line breaks;
blank lines separate paragraphs. Keep it that way when editing, and do not let a formatter
re-wrap the blocks.

Microsoft's [listing field documentation](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/add-and-edit-store-listing-info)
allows 10,000 characters for Description, 1,500 for What's new, and 20 features of 200
characters each. Short description accepts 1,000 characters, but only the first 270 show in
some views; the one below fits. Keywords allow up to 7 entries of at most 40 characters, with
no more than 21 words across all of them.

**Languages.** English (United States) (`en-us`), French (`fr`) and German (`de`), all three
declared in `src-tauri/gen/windows/AppxManifest.xml.template` so Partner Center lists them under
*Languages supported in packages*, with the French screenshots in
[store/screenshots/windows/fr/](store/screenshots/windows/fr/), the French text under
[French (France)](#french-france), and the German text under
[German (Germany)](#german-germany) below (German screenshots go in
`store/screenshots/windows/de/` via `npm run screenshots:store -- --lang de`).

*What's new* holds two texts. 2.4.0's covers what came since 2.3.0. 2.3.0's leaves this page once
that version is live. If 2.4.0 is submitted before then, paste both, cut to 1,500 characters.

**If 2.3.0 has to be submitted again, paste its blocks as they are at the `v2.3.0` tag**: those
here name what comes with 2.4.0.

**Before pasting**, replace the provider model names if the catalogue has changed, and check
that the features listed still match the app.

## English (United States)

### Description — full text

```text
Kalamu is a free desktop app for researchers who work with scanned archives, handwritten manuscripts, oral-history interviews, and large text collections. Run your sources through Google Gemini, OpenAI, Anthropic Claude, or Mistral using your own API key (or work completely offline), then verify every line side by side against the original. Kalamu shows an estimated cost before sending anything; cloud usage is billed directly by your chosen provider. After a one-time download, you can also transcribe recordings with Whisper, read printed pages with Tesseract or local OCR models, and analyse texts with small language models on your PC at no cost.

Extract text from printed or handwritten PDFs and images: newspapers, archival reports, letters, registers, and manuscripts. Keep original line breaks to check line by line against the scan, or join them into running text for reading and searching. Read a folder of photographed pages from the same letter or file as a single document, in natural filename order or your own order, or paste a digital library's IIIF manifest address to read a digitised volume page by page, with the library's page labels. Before a job runs, Kalamu inspects your files and flags double-page spreads, pages lying on their side, low-resolution scans, duplicate or blurred photographs, and quiet recordings, with suggested fixes. For long documents, test three pages first, with one model or two, before paying for the rest.

Transcribe audio and video with speaker labels and timestamps, then replace generic labels with real names. Long recordings are split automatically at pauses. Offline, Whisper (GPU-accelerated where supported), Cohere Transcribe 2 (fourteen languages), GigaAM (Central Asia, the Caucasus and Russian) and Omnilingual ASR (the languages of West Africa and many others, as a draft to correct) transcribe directly on your PC with no account, API key, or internet connection, skipping silence and music, with optional offline speaker labelling. Give Whisper a list of proper names and terms to spell accurately, or have it translate speech into English. With Gemini, you can also transcribe public YouTube videos straight from their link without downloading them. Subtitle files you already have (SRT or WebVTT) come in as transcripts, with their recording if you have it.

Build detailed tables of contents for long documents such as newspaper issues, multi-item archival files, books, or reports: one model reads each page, and a second, cheaper model merges them into one entry per article or item with page numbers and your chosen fields. Clean up noisy OCR from digital libraries or earlier extractions page by page (optionally sending each page's image and keeping word and block positions for searchable PDF, ALTO XML, and PAGE XML) with every edit tracked against the original, or translate a text side by side with its source: Kalamu points out the paragraphs left out and the numbers changed. Offline, Sunflower 9B translates between English and 67 African languages, on a PC with 16 GB of memory.

Analyse texts using structured fields you define, much like briefing a research assistant: summaries, named people, places, and organisations, tone with justifications, or themes from your own codebook. Built-in presets cover common scholarly tasks, including extracting a publication's research question, argument, methods, and findings for a literature review, or describing photographs, posters, and maps with keywords. Ask for the passages, and each answer comes with the words it rests on and their page. A comparison table sets your publications side by side, and their bibliographies become references for Zotero, EndNote or LaTeX. On interview transcripts, Kalamu identifies themes and quotable passages backed by verbatim quotes with speaker labels and timestamps; long interviews are processed in sections and can follow your own interview guide. Export answers directly to a spreadsheet with one column per field. Offline, Google's small language models (Gemma 4 E4B and E2B) run analyses, tables of contents, and text corrections locally; they are much weaker than cloud models, so check their output carefully. To sort thousands of scans before reading any, a quick decision asks each file your own closed questions (Is this page handwritten? What kind of document is it?) and Google's Gemini Decision 2 answers with a probability for each, at a fraction of the cost of reading the pages.

Verify every result beside its original source, page by page or line by line. Your edits are stored separately so raw AI output is never overwritten, and you mark each page as reviewed. Display detected text regions over a scan, draw your own box around a marginal note or faint line, and have a model re-read just that passage as a suggestion you can accept or discard. Search across every page of a document or transcript (including your corrections) and jump straight to each match. Compare two or more models on the same documents with inline diff highlighting and error rates measured against your corrected pages.

Large jobs stay safe and affordable. Results are saved piece by piece: if you close the app, lose your connection, or hit a crash, the job resumes where it stopped without sending or paying for anything twice. Long runs continue in the background from the notification area when the window is closed. For large collections, switch on cheaper mode to use your provider's batch service at roughly half the standard price (answered within 24 hours), and Kalamu collects the results when you next open it.

Export to plain text, Markdown, Word, JSON, CSV, Excel workbooks, subtitles (SRT and WebVTT), and, with Tesseract, Mistral OCR, or LightOnOCR-3, searchable PDF, ALTO XML, and PAGE XML; and TEI XML for scholarly editions. Every export includes a provenance.json file recording the model, prompt, and settings so your workflow is transparent and reproducible. Save any job's setup as a pipeline to rerun in one click or export with its full prompts for a methods section, and chain pipelines into multi-step workflows (such as extraction followed by analysis) that pause for your review between steps.

Organise entire research projects in one place: group documents with collections and tags, keep every result produced from a source across all jobs, and mark your preferred version. Search corrected text across your whole project by keywords or by meaning (using a cloud embedding model or a local one on your PC), explore similar documents on a 2D map, and find the reprints, abridged articles and communiqués that several newspapers printed. A project dictionary collects the people, places, and terms extracted by your analyses so you can merge spelling variants under canonical labels, separate distinct names, and review merges proposed by a model. Screen documents against your research question: a model flags relevant items, explains why, and cites verbatim passages with page numbers, while you decide what to keep or set aside. What you kept goes on to a saved analysis, with a record of each decision. Save an entire project as a single file (with or without its originals) to move between computers or share with a colleague.

Before your first job with any cloud provider, Kalamu explains what will be sent and asks for your confirmation. Files travel directly from your PC to the provider you choose; in offline mode, nothing leaves your machine. Mark a sensitive project "Keep on this computer" and Kalamu refuses every cloud provider for it. Set a spending ceiling for any job or month, and see what your work cost each month by provider and project. API keys stay in Windows Credential Manager. The developer receives no files, results, keys, or telemetry, and Kalamu sells no subscriptions, credits, or API access. Every result is AI-generated and can sound fluent while being wrong, so always check a sample against the original source; use "Report a problem" in the review screen or Settings to report inappropriate output. An optional Buy Me a Coffee link supports development and does not unlock additional features.

Requires Windows 11 with the Microsoft Edge WebView2 Runtime (native x64 and ARM64 packages). The interface is available in English, French and German (user guide in English and French); documents and recordings can be in any language your chosen model reads. Free and open source under the MIT licence.

Google Gemini and YouTube are trademarks of Google LLC; OpenAI is a trademark of OpenAI OpCo, LLC; Claude is a trademark of Anthropic, PBC; Mistral AI is a trademark of Mistral AI; Microsoft Word is a trademark of the Microsoft group of companies. Other names belong to their owners. Kalamu is an independent project, not affiliated with or endorsed by any of them.
```

### What's new in this version — 2.4.0

```text
Follow a literature review from the first screening to the bibliography, find reprinted articles, bring in transcripts you already have, and work offline in African languages.

Answers with their passages: in your own analyses, each answer can come with the words it rests on and their page. One that no passage supports is set apart.

Comparison table: a project's documents side by side, one column for each question. Every answer leads back to the text.

References: read the works a publication cites, check each beside its page, and write them for Zotero, EndNote or LaTeX.

Reused passages: find the reprints, abridged articles and shared communiqués of a project.

Reviewed selection: give the documents you kept to a saved pipeline, with a record of what was read.

Transcripts: import SRT and WebVTT files, with their recording if you have it.

Offline: Omnilingual ASR drafts recordings in Swahili, Hausa, Wolof, Yoruba and many more. Sunflower 9B translates between English and 67 African languages.

Also: which model reads your documents best, what a translation left out, sorting by several questions, LibreOffice files, and a warning for pages lying on their side.

Fixed: a document kept on this computer is kept in every project. Corrected transcripts keep their times. The text inside a PDF is read in order, Arabic included. A job keeps the spending ceiling you typed.
```

### What's new in this version — 2.3.0

```text
Read a project's texts as a whole, translate with your own glossary, export TEI, and work offline in more languages and scripts.

Words in context: list every place a word stands in a project, with the words around it, and see how often it occurs over time and in each document.

Quotations: check one passage, or every quotation of a Word draft, against your documents. Each is marked Exact, Close, Differs or Not found, with its page.

Timeline: see your documents placed in time, and compare collections or tags.

Translation: write the terms whose translation you want to choose, or take them from the project's dictionary. Each page is sent only the terms it holds.

Export: TEI XML for scholarly editions, and your Zotero citation keys in tables.

Quick decision: decide a few files yourself and see how far to trust the model's answers.

Offline: transcribe Kazakh, Kyrgyz, Uzbek, Tajik and Turkmen; read print from Central Asia, handwritten German of the 19th century, printed Arabic and Urdu, and older Hebrew print; translate texts in Yoruba, Swahili and other African languages. Every offline model now says what it is good for, and its licence.

Fixed: Kalamu asks before downloading any model too large for your computer.
```

### Features — one feature per line

```text
Extract text from printed and handwritten PDFs and images with Gemini, OpenAI, Claude, Mistral, or a server of your own such as Ollama
Transcribe audio and video with timestamps and speaker labels, in the cloud or offline, or import the subtitle files you already have
Work offline at zero cost with no account or key: Whisper, Tesseract, local OCR and language models, and models for African languages
Transcribe, describe or summarise public YouTube videos from their link with Gemini, sound and picture, without downloading them
Analyse texts and images with custom or built-in fields: people, places, tone, interview themes and quotes, or image descriptions
Build detailed tables of contents for newspaper issues, archival files, and books, then extract or analyse individual articles
Carry out a literature review: answers with their supporting passages, a comparison table, and references for Zotero, EndNote or LaTeX
Correct noisy OCR text page by page with every edit tracked against the original, or translate texts side by side
Verify every result beside its source, page by page or line by line; your corrections never overwrite raw AI output
Search a document, a recording or a whole project by keywords or by meaning, find reprinted passages, and jump straight to the source
Organise projects with collections and tags, screen documents against your research question, and save whole projects as one portable file
Reconcile people, places, and terms in a project dictionary, with merge suggestions proposed by a model and approved by you
Compare two or more models on the same documents with inline diff highlighting and error rates against your corrected pages
See estimated costs before sending anything, test long documents on three pages, and save roughly half with your provider's 24-hour batch service
Interrupted jobs resume where they stopped so you never pay twice; long jobs keep running in the background when closed
Save job settings as reusable pipelines, or chain pipelines into multi-step workflows that pause for your review
Export to text, Markdown, Word, JSON, CSV, Excel, SRT, WebVTT, searchable PDF, ALTO XML, PAGE XML, and TEI, each with provenance.json
Pre-flight file checks flag double-page spreads, sideways pages, low resolution, duplicate or blurred photos, and quiet audio, with suggested fixes
API keys stay in Windows Credential Manager and files go straight to your chosen provider, with no telemetry or developer server
Light and dark themes, native Windows x64 and ARM64 support, free and open source under the MIT licence
```

### Short description

```text
Read scanned and handwritten documents, transcribe interviews, and analyse texts with Gemini, OpenAI, Claude, or Mistral under your own API key, or offline with Whisper, Tesseract, and local OCR models. Check every result beside its source without overwriting AI output.
```

### Keywords — up to 7

```text
handwritten text recognition
OCR
interview transcription
speech to text
qualitative research
digital humanities
historical documents
```

## Additional system requirements

Enter each line as a separate requirement (under 200 characters):

```text
Windows 11 with the Microsoft Edge WebView2 Runtime; native x64 and ARM64 packages
Cloud features: internet and your own Gemini, OpenAI, Anthropic or Mistral account and API key; the provider bills usage
Offline transcription: internet once to download a Whisper model (about 60 MB to 1.1 GB), then runs on the CPU, faster on a graphics processor
Offline text extraction: internet once to download each language for Tesseract (about 3 to 15 MB; 100 MB for languages in Latin letters without their own model), then runs on the CPU
Offline OCR models: internet once to download a model (about 1.1 or 1.4 GB), then runs on the CPU, from tens of seconds to over a minute a page
Offline language models: internet once to download a model (about 4.3 or 6.1 GB) and 5 to 8 GB of free memory, then run on the CPU, faster on a graphics processor
```

Recommended memory: 8 GB; Whisper's larger models, the OCR models and the language models need
more (Gemma 4 E4B about 8 GB free while it runs), and their speed depends on the processor and
the graphics processor.

## French (France)

The same listing in French, for Partner Center's French (France) entry. Names in the text are
those of the French interface (*Nouveau traitement*, *Chaînes de traitement*, *Signaler un
problème*), so the listing and the app use the same words. The limits are those of the English
fields; the text here fits them.

### Description — texte complet

```text
Kalamu est une application de bureau gratuite conçue pour les chercheurs qui travaillent sur des archives numérisées, des manuscrits, des entretiens d’histoire orale et des corpus textuels. Confiez vos sources à Google Gemini, OpenAI, Anthropic Claude ou Mistral avec votre propre clé d’API (ou travaillez entièrement hors ligne), puis vérifiez chaque résultat ligne par ligne face à l’original. L’application affiche une estimation du coût avant tout envoi, et l’utilisation en ligne est facturée directement par le fournisseur choisi. Après un téléchargement unique, vous pouvez aussi transcrire des enregistrements avec Whisper, lire des pages imprimées avec Tesseract ou de petits modèles OCR, et analyser des textes avec de petits modèles de langue sur votre PC, gratuitement.

Extrayez le texte de PDF et d’images, imprimés ou manuscrits : journaux, rapports d’archives, lettres, registres et manuscrits. Conservez les retours à la ligne tels quels pour vérifier sur le scan, ou fusionnez-les en texte continu pour la lecture et la recherche. Un dossier de photographies d’une même lettre, d’un registre ou d’une chemise peut être lu comme un seul document, dans l’ordre que vous voulez ; collez l’adresse du manifeste IIIF d’une bibliothèque numérique pour lire un volume page par page, avec ses numéros de page. Avant le lancement, Kalamu inspecte vos fichiers et signale les doubles pages à séparer, les pages couchées, les scans de trop faible résolution, les photographies floues ou en double et les enregistrements trop faibles, avec des corrections proposées. Pour un long document, testez d’abord trois pages, avec un modèle ou deux, avant de payer pour le reste.

Transcrivez des enregistrements audio et vidéo avec l’identification des locuteurs et l’horodatage, puis remplacez les étiquettes génériques par les vrais noms. Les longs enregistrements sont découpés automatiquement aux silences. Hors ligne, Whisper (accéléré sur le processeur graphique lorsqu’il convient), Cohere Transcribe 2 (quatorze langues), GigaAM (Asie centrale, Caucase et russe) et Omnilingual ASR (les langues d’Afrique de l’Ouest et bien d’autres, comme brouillon à corriger) transcrivent directement sur votre PC sans compte, clé ni connexion internet, en ignorant les silences et la musique, avec une identification des locuteurs hors ligne en option. Indiquez à Whisper les noms propres et termes à orthographier correctement, ou demandez-lui de traduire les propos en anglais. Avec Gemini, vous pouvez aussi transcrire des vidéos YouTube publiques directement à partir de leur lien, sans les télécharger. Vos fichiers de sous-titres (SRT ou WebVTT) deviennent des transcriptions, avec leur enregistrement si vous l’avez.

Dressez la table des matières détaillée d’un long document : numéro de journal ou de revue, dossier d’archives numérisé d’un seul tenant, livre ou rapport. Un modèle lit chaque page, puis un second modèle, moins coûteux, les assemble en une entrée par article ou par pièce avec ses pages et vos propres champs. Nettoyez page par page l’OCR bruité fourni par les bibliothèques numériques ou une extraction précédente (les mots gardent leur place pour le PDF interrogeable, ALTO XML et PAGE XML) en visualisant chaque modification face à l’original, ou traduisez un texte en regard de sa source : Kalamu signale les paragraphes oubliés et les nombres changés. Hors ligne, Sunflower 9B traduit entre l’anglais et 67 langues africaines, sur un PC de 16 Go de mémoire.

Analysez des textes à l’aide des champs que vous définissez : résumé, personnes, lieux et organisations nommés dans le document, tonalité justifiée, ou thèmes issus de votre propre grille. Des analyses prêtes à l’emploi relèvent la question de recherche, l’argument, les méthodes et les résultats d’une publication pour une revue de littérature, ou décrivent une photographie, une affiche ou une carte avec des mots-clés. Demandez les passages : chaque réponse vient avec les mots sur lesquels elle repose et leur page. Un tableau comparatif met vos publications côte à côte, et leurs bibliographies deviennent des références pour Zotero, EndNote ou LaTeX. À partir d’une transcription d’entretien, Kalamu dégage les thèmes et les passages à citer, chacun appuyé sur des citations exactes avec le locuteur et l’horodatage ; les longs entretiens sont traités par sections et peuvent suivre votre propre grille d’entretien. Les réponses s’exportent en tableur, une colonne par champ. Hors ligne, deux petits modèles de langue de Google (Gemma 4 E4B et E2B) remplissent vos champs, dressent des tables des matières et corrigent des textes sur votre PC sans rien envoyer ; ils sont nettement plus limités que les modèles en ligne, vérifiez donc leurs réponses. Pour trier des milliers de numérisations avant d’en lire une seule, une décision rapide pose à chaque fichier vos propres questions fermées (Cette page est-elle manuscrite ?) et Gemini Decision 2, de Google, répond par une probabilité, pour une fraction du coût d’une lecture.

Vérifiez chaque résultat face à sa source, page par page ou ligne par ligne. Vos corrections sont enregistrées dans une couche distincte : le texte brut de l’IA n’est jamais écrasé, et vous marquez chaque page comme relue. Affichez sur le scan les zones de texte détectées, tracez votre propre cadre autour d’une note marginale ou d’une ligne pâle, et faites relire ce seul passage comme une proposition que vous acceptez ou écartez. Cherchez dans toutes les pages d’un document ou d’une transcription (corrections comprises) et accédez directement à chaque occurrence. Comparez deux modèles ou plus sur les mêmes documents avec leurs divergences surlignées et les taux d’erreur calculés sur vos pages corrigées.

Les gros traitements restent sûrs et maîtrisés. Le travail est enregistré morceau par morceau : si l’application ferme, plante ou perd sa connexion, le traitement reprend là où il s’est arrêté sans rien envoyer ni payer deux fois. Les longs traitements continuent en arrière-plan depuis la zone de notification une fois la fenêtre fermée. Pour les grandes collections, activez le mode économique : le service par lots du fournisseur répond sous 24 heures pour environ la moitié du tarif habituel, et Kalamu récupère les résultats à votre prochaine ouverture.

Exportez en texte brut, Markdown, Word, JSON, CSV, classeurs Excel, sous-titres (SRT et WebVTT), ainsi qu’en PDF interrogeable, ALTO XML et PAGE XML avec Tesseract, Mistral OCR ou LightOnOCR-3, et en TEI XML pour les éditions savantes. Chaque export s’accompagne d’un fichier provenance.json consignant le modèle, le prompt et les réglages, afin que votre méthode reste transparente et reproductible. Enregistrez les réglages d’un traitement comme configuration pour relancer un lot en un clic ou l’exporter avec ses prompts complets pour une section de méthodologie, et enchaînez des configurations dans une chaîne de traitement (par exemple l’extraction suivie de l’analyse) qui s’arrête pour votre relecture entre les étapes.

Rassemblez tout un projet de recherche au même endroit : organisez vos documents par collections et par étiquettes, conservez tous les résultats produits pour chaque source quel que soit le traitement, et marquez votre version de référence. Interrogez le texte corrigé de tout un projet par mots-clés ou par le sens (avec un modèle en ligne ou un modèle local sur votre PC), explorez les documents proches sur une carte, et retrouvez les articles et les communiqués repris d’un journal à l’autre. Un dictionnaire de projet rassemble les personnes, lieux et termes relevés par vos analyses : fusionnez les variantes orthographiques sous votre libellé de référence, séparez les homonymes et validez les fusions proposées par un modèle. Triez vos documents selon votre question de recherche : un modèle indique lesquels sont pertinents, explique pourquoi et cite les passages exacts avec leur page ; vous décidez de garder ou d’écarter chacun. Les documents gardés passent à une analyse enregistrée, décisions consignées. Enregistrez un projet entier dans un seul fichier (avec ou sans les originaux) pour changer d’ordinateur ou le partager avec un collègue.

Avant votre premier traitement chez un fournisseur en ligne, Kalamu indique ce qui sera envoyé et vous demande confirmation. Vos fichiers vont directement de votre PC au fournisseur choisi ; hors ligne, rien ne quitte votre ordinateur. Marquez un projet sensible « Garder sur cet ordinateur » et Kalamu y refuse tout fournisseur en ligne. Fixez un plafond de dépense à un traitement ou pour le mois, et voyez ce qu’a coûté votre travail chaque mois, par fournisseur et par projet. Les clés d’API restent dans le Gestionnaire d’identification de Windows. Le développeur ne reçoit aucun fichier, résultat, clé ni donnée de télémétrie, et l’application ne vend aucun abonnement, crédit ou accès API. Chaque résultat est généré par le modèle d’IA choisi et peut sembler fluide tout en étant erroné : vérifiez toujours un échantillon face à l’original, et utilisez « Signaler un problème » (dans la relecture ou dans les Paramètres) pour signaler un résultat inapproprié. Un lien facultatif, pour offrir un café, soutient le développement sans débloquer de fonctionnalité supplémentaire.

Nécessite Windows 11 avec Microsoft Edge WebView2 Runtime (versions natives x64 et ARM64). L’interface est disponible en français, en anglais et en allemand (guide en français et en anglais) ; les documents et enregistrements peuvent être dans toute langue que lit le modèle choisi. Gratuit et open source sous licence MIT.

Google Gemini et YouTube sont des marques de Google LLC ; OpenAI est une marque d’OpenAI OpCo, LLC ; Claude est une marque d’Anthropic, PBC ; Mistral AI est une marque de Mistral AI ; Microsoft Word est une marque du groupe Microsoft. Les autres noms appartiennent à leurs propriétaires. Kalamu est un projet indépendant, sans affiliation ni approbation de ces sociétés.
```

### Nouveautés de cette version — 2.4.0

```text
Menez une revue de littérature du premier tri à la bibliographie, retrouvez les articles repris, importez vos transcriptions et travaillez hors ligne dans des langues africaines.

Réponses et passages à l’appui : dans vos analyses, chaque réponse peut venir avec les mots sur lesquels elle repose et leur page. Celle que rien n’appuie est mise à part.

Tableau comparatif : les documents d’un projet côte à côte, une colonne par question. Chaque réponse ramène au texte.

Références : relevez les travaux que cite une publication, vérifiez chacun à côté de sa page, puis écrivez-les pour Zotero, EndNote ou LaTeX.

Passages repris : retrouvez les articles et les communiqués repris d’un journal à l’autre.

Sélection vérifiée : confiez les documents gardés à une configuration enregistrée, avec la trace de ce qui a été lu.

Transcriptions : importez des fichiers SRT et WebVTT, avec leur enregistrement si vous l’avez.

Hors ligne : Omnilingual ASR transcrit, en brouillon, le swahili, le haoussa, le wolof, le yoruba et bien d’autres langues. Sunflower 9B traduit entre l’anglais et 67 langues africaines.

Aussi : quel modèle lit le mieux vos documents, ce qu’une traduction a perdu, le tri par plusieurs questions, LibreOffice et les pages couchées.

Corrigé : un document gardé sur cet ordinateur l’est dans tous les projets. Une transcription corrigée garde ses minutages. Le texte d’un PDF est lu dans l’ordre, arabe compris. Le plafond de dépense saisi est gardé.
```

### Nouveautés de cette version — 2.3.0

```text
Lisez les textes d’un projet comme un ensemble, traduisez avec votre glossaire, exportez en TEI et travaillez hors ligne dans plus de langues et d’écritures.

Mots en contexte : chaque emploi d’un mot dans un projet, avec les mots qui l’entourent, et sa fréquence dans le temps et par document.

Citations : vérifiez un passage, ou toutes les citations d’un brouillon Word, dans vos documents. Chacune reçoit un verdict et sa page.

Chronologie : vos documents placés dans le temps, collections et étiquettes comparées.

Traduction : fixez la traduction de vos termes, ou prenez-les dans le dictionnaire du projet. Chaque page n’est envoyée qu’avec les termes qu’elle contient.

Export : TEI XML pour les éditions savantes, et vos clés de citation Zotero dans les tableaux.

Décision rapide : décidez vous-même de quelques fichiers pour savoir jusqu’où croire le modèle.

Hors ligne : transcrivez le kazakh, le kirghize, l’ouzbek, le tadjik et le turkmène ; lisez les imprimés d’Asie centrale, les manuscrits allemands du XIXe siècle, l’arabe et l’ourdou imprimés, et l’hébreu imprimé ancien ; traduisez des textes en yoruba, en swahili et dans d’autres langues africaines. Chaque modèle dit à quoi il convient et sa licence.

Corrigé : Kalamu demande confirmation avant de télécharger tout modèle trop grand pour votre ordinateur.
```

### Fonctionnalités — une par ligne

```text
Extraire le texte de PDF et d’images imprimés ou manuscrits avec Gemini, OpenAI, Claude, Mistral ou un serveur à vous comme Ollama
Transcrire des enregistrements audio et vidéo avec horodatage et locuteurs, en ligne ou hors ligne, ou importer vos fichiers de sous-titres
Travailler hors ligne gratuitement, sans compte ni clé : Whisper, Tesseract, petits modèles OCR et de langue, modèles pour les langues africaines
Transcrire, décrire ou résumer des vidéos YouTube publiques à partir de leur lien avec Gemini, son et image, sans les télécharger
Analyser des textes et des images avec vos propres champs ou des modèles prêts à l’emploi : personnes, lieux, tonalité, entretiens, images
Dresser la table des matières détaillée de journaux, dossiers d’archives et livres, puis extraire ou analyser chaque article à part
Mener une revue de littérature : réponses et passages à l’appui, tableau comparatif, références pour Zotero, EndNote ou LaTeX
Corriger page par page un texte OCR bruité en visualisant chaque modification, ou traduire un texte en regard de sa source
Vérifier chaque résultat face à sa source, page par page ou ligne par ligne ; vos corrections n’écrasent jamais le texte de l’IA
Chercher dans un document, un enregistrement ou tout un projet par mots-clés ou par le sens, retrouver les passages repris et ouvrir la source
Organiser des projets par collections et étiquettes, trier selon votre question de recherche et enregistrer tout le projet dans un fichier
Réconcilier personnes, lieux et termes dans un dictionnaire de projet, avec des fusions proposées par un modèle et validées par vous
Comparer deux modèles ou plus sur les mêmes documents, avec les divergences surlignées et les taux d’erreur
Voir le coût estimé avant tout envoi, tester un long document sur trois pages et payer environ moitié prix avec le service par lots sous 24 heures
Les traitements interrompus reprennent là où ils se sont arrêtés sans rien payer deux fois ; les longs traitements tournent fenêtre fermée
Enregistrer les réglages d’un traitement comme configuration, ou enchaîner des étapes avec des pauses pour votre relecture
Exporter en texte, Markdown, Word, JSON, CSV, Excel, SRT, WebVTT, PDF interrogeable, ALTO XML, PAGE XML et TEI avec provenance.json
Vérifier vos fichiers avant envoi : doubles pages, pages couchées, faible résolution, photos floues ou en double et audio trop faible, avec corrections
Clés d’API stockées dans le Gestionnaire d’identification de Windows ; fichiers envoyés directement au fournisseur choisi, sans télémétrie
Thèmes clair et sombre, versions natives Windows x64 et ARM64, gratuit et open source sous licence MIT
```

### Description courte

```text
Lisez des documents numérisés et manuscrits, transcrivez des entretiens et analysez des textes avec Gemini, OpenAI, Claude ou Mistral (votre propre clé), ou hors ligne. Vérifiez chaque résultat face à sa source sans écraser le texte de l’IA.
```

### Mots-clés — 7 au plus

```text
reconnaissance d'écriture manuscrite
OCR
transcription d'entretiens
reconnaissance vocale
recherche qualitative
humanités numériques
documents historiques
```

### Configuration requise supplémentaire

```text
Windows 11 avec Microsoft Edge WebView2 Runtime ; versions natives x64 et ARM64
Fonctions en ligne : internet et votre propre compte et clé d’API Gemini, OpenAI, Anthropic ou Mistral ; le fournisseur facture l’utilisation
Transcription hors ligne : internet une fois pour télécharger un modèle Whisper (de 60 Mo à 1,1 Go environ), puis fonctionne sur le processeur, plus vite avec un processeur graphique
Extraction de texte hors ligne : internet une fois par langue de Tesseract (3 à 15 Mo ; 100 Mo pour les langues en lettres latines sans modèle propre), puis sur le processeur
Modèles OCR hors ligne : internet une fois pour télécharger un modèle (1,1 ou 1,4 Go), puis sur le processeur, de quelques dizaines de secondes à plus d’une minute par page
Modèles de langue hors ligne : internet une fois pour télécharger un modèle (4,3 ou 6,1 Go) et 5 à 8 Go de mémoire libre, puis sur le processeur, plus vite avec un processeur graphique
```

### Légendes des captures d’écran

The French set is in [store/screenshots/windows/fr/](store/screenshots/windows/fr/), under the
same names as the English one; each caption goes in the screenshot's Description field (under
200 characters).

| # | Légende |
| --- | --- |
| 1 | Vérifiez chaque page à côté de son scan. Là où deux modèles lisent différemment, les mots sont surlignés et vous choisissez la bonne version. |
| 2 | Gardez ensemble les documents d’un projet, en collections et en étiquettes, chacun avec tous les résultats qui en ont été tirés, quel que soit le traitement. |
| 3 | Lisez lettres et registres manuscrits ligne par ligne, en conservant les retours à la ligne de la page pour comparer facilement chaque ligne à l’original. |
| 4 | Enchaînez des étapes : lire les pages, les vérifier, puis analyser le texte corrigé. Rien ne continue tant que vous ne l’avez pas décidé. |
| 5 | Cherchez dans un projet par le sens : décrivez ce que vous cherchez avec vos mots et trouvez les passages qui le disent avec les leurs, chacun ouvrant sa page. |
| 6 | Transcrivez des entretiens avec les locuteurs et l’horodatage, donnez aux locuteurs leur nom et cliquez sur une ligne pour l’écouter. |
| 7 | Demandez quels documents parlent de votre question de recherche : chaque réponse vient avec sa raison et des passages retrouvés mot pour mot, et vous décidez quoi garder. |
| 8 | Choisissez vos fichiers, une tâche et un modèle, et voyez le coût estimé avant que quoi que ce soit ne soit envoyé au fournisseur. |
| 9 | Faites d’un numéro de journal ou d’un dossier d’archives une table des matières détaillée : chaque article avec ses pages, ses auteurs et son résumé. |
| 10 | Transcrivez avec Whisper et lisez les pages imprimées avec Tesseract, hors ligne : gratuit, sans compte ni clé, et rien ne quitte votre PC. |

## German (Germany)

The same listing in German, for Partner Center's German (Germany) (`de-de`) entry. Interface
names follow the German catalog (*Neuer Auftrag*, *Arbeitsabläufe*, *Problem melden*, *Auf
diesem Computer behalten*, *Einstellungen*), so the listing and the app use the same words.
Every block fits Microsoft Partner Center's limits.

### Beschreibung — vollständiger Text

```text
Kalamu ist eine kostenlose Desktop-App für Forschende, die mit gescannten Archivalien, Handschriften, Oral-History-Interviews und großen Textsammlungen arbeiten. Verarbeiten Sie Quellen mit Google Gemini, OpenAI, Anthropic Claude oder Mistral über Ihren eigenen API-Schlüssel (oder vollständig offline) und prüfen Sie jede Zeile direkt neben dem Original. Vor dem Senden zeigt Kalamu eine Kostenschätzung; Cloud-Nutzung rechnet direkt der Anbieter ab. Nach einmaligem Download transkribieren Sie Aufnahmen mit Whisper, lesen Druckseiten mit Tesseract oder lokalen OCR-Modellen und analysieren Texte mit kleinen Sprachmodellen kostenlos auf Ihrem PC.

Extrahieren Sie Text aus gedruckten oder handschriftlichen PDFs und Bildern: Zeitungen, Archivberichte, Briefe, Register und Manuskripte. Behalten Sie Zeilenumbrüche für den Abgleich am Scan bei oder fügen Sie sie zu Fließtext zum Lesen und Suchen zusammen. Lesen Sie einen Ordner fotografierter Seiten eines Briefs oder einer Akte als ein Dokument (in natürlicher Dateinamen- oder eigener Reihenfolge) oder fügen Sie die IIIF-Manifest-Adresse einer digitalen Bibliothek ein, um einen Band Seite für Seite mit seinen Seitenbezeichnungen zu erfassen. Vor dem Start prüft Kalamu Ihre Dateien und meldet Doppelseiten, querliegende Seiten, geringe Auflösung, doppelte oder unscharfe Fotos sowie zu leise Aufnahmen samt Korrekturvorschlägen. Bei langen Dokumenten testen Sie erst drei Seiten mit einem oder zwei Modellen, bevor Sie den Rest bezahlen.

Transkribieren Sie Audio- und Videodateien mit Sprechererkennung und Zeitstempeln und ersetzen Sie generische Bezeichnungen durch echte Namen. Lange Aufnahmen werden an Pausen automatisch geteilt. Offline transkribieren Whisper (mit GPU-Beschleunigung, sofern verfügbar), Cohere Transcribe 2 (vierzehn Sprachen), GigaAM (Zentralasien, Kaukasus und Russisch) und Omnilingual ASR (Sprachen Westafrikas und viele weitere, als Entwurf zur Korrektur) ohne Konto, Schlüssel oder Internet auf Ihrem PC, überspringen Stille und Musik und erkennen Sprecher auf Wunsch offline. Geben Sie Whisper Eigennamen und Fachbegriffe für die richtige Schreibung vor oder lassen Sie ins Englische übersetzen. Mit Gemini transkribieren Sie öffentliche YouTube-Videos per Link ohne Download. Vorhandene Untertiteldateien (SRT oder WebVTT) importieren Sie als Transkriptionen, auf Wunsch mit ihrer Aufnahme.

Erstellen Sie ausführliche Inhaltsverzeichnisse für Zeitungsausgaben, mehrteilige Archivakten, Bücher oder Berichte: Ein Modell liest jede Seite, ein zweites, günstigeres führt sie zu einem Eintrag pro Artikel oder Stück mit Seitenzahlen und eigenen Feldern zusammen. Bereinigen Sie fehlerhafte OCR-Texte aus digitalen Bibliotheken oder früheren Extraktionen Seite für Seite (auf Wunsch mit Seitenbild und unter Beibehaltung der Wort- und Blockpositionen für durchsuchbare PDFs, ALTO XML und PAGE XML), wobei jede Änderung sichtbar bleibt. Oder übersetzen Sie Texte Seite an Seite mit der Vorlage: Kalamu weist auf ausgelassene Absätze und geänderte Zahlen hin. Offline übersetzt Sunflower 9B zwischen Englisch und 67 afrikanischen Sprachen auf einem PC mit 16 GB Arbeitsspeicher.

Analysieren Sie Texte anhand selbst definierter Felder: Zusammenfassungen, genannte Personen, Orte und Organisationen, Tonalität mit Begründung oder Themen Ihres eigenen Kodierleitfadens. Eingebaute Vorlagen erfassen etwa Forschungsfrage, Argument, Methoden und Ergebnisse einer Publikation für eine Literaturübersicht oder beschreiben Fotografien, Plakate und Karten mit Schlagwörtern. Fordern Sie Textstellen an, enthält jede Antwort die belegenden Worte samt Seitenzahl. Eine Vergleichstabelle stellt Publikationen nebeneinander, und deren Literaturverzeichnisse werden zu Literaturangaben für Zotero, EndNote oder LaTeX. Aus Interviewtranskriptionen ermittelt Kalamu Themen und zitierfähige Textstellen mit wörtlichen Zitaten, Sprecher und Zeitstempel; lange Interviews laufen abschnittsweise und auf Wunsch nach Ihrem Leitfaden. Ergebnisse exportieren Sie direkt als Tabelle. Offline führen Googles Gemma 4 E4B und E2B Analysen, Inhaltsverzeichnisse und Korrekturen lokal aus; prüfen Sie deren Ergebnisse sorgfältig, da sie schwächer als Cloud-Modelle sind. Um Tausende Scans vorab zu sichten, stellt eine Schnellentscheidung jeder Datei geschlossene Fragen (Ist diese Seite handschriftlich?), und Gemini Decision 2 antwortet mit Wahrscheinlichkeiten zu einem Bruchteil der Kosten.

Prüfen Sie jedes Ergebnis neben seiner Quelle, Seite für Seite oder Zeile für Zeile. Ihre Korrekturen liegen getrennt, sodass die ursprüngliche KI-Ausgabe nie überschrieben wird, und Sie markieren geprüfte Seiten. Blenden Sie erkannte Textbereiche über dem Scan ein, ziehen Sie einen Rahmen um eine Randnotiz oder verblasste Zeile und lassen Sie nur diese Stelle als Vorschlag neu lesen. Durchsuchen Sie alle Seiten eines Dokuments oder einer Transkription samt Korrekturen und springen Sie direkt zu jedem Treffer. Vergleichen Sie zwei oder mehr Modelle auf denselben Dokumenten mit markierten Abweichungen und Fehlerraten gegen Ihre korrigierten Seiten.

Große Aufträge bleiben sicher und kalkulierbar. Ergebnisse werden abschnittsweise gespeichert: Schließen Sie die App, stürzt sie ab oder bricht die Verbindung ab, setzt der Auftrag ohne doppelte Kosten an derselben Stelle fort. Lange Durchläufe arbeiten bei geschlossenem Fenster im Infobereich weiter. Bei großen Beständen nutzt der Sparmodus den 24-Stunden-Stapelverarbeitungsdienst Ihres Anbieters zum etwa halben Preis; Kalamu holt die Ergebnisse beim nächsten Öffnen ab.

Exportieren Sie als reinen Text, Markdown, Word, JSON, CSV, Excel, Untertitel (SRT, WebVTT), als TEI XML für wissenschaftliche Editionen sowie (mit Tesseract, Mistral OCR oder LightOnOCR-3) als durchsuchbares PDF, ALTO XML und PAGE XML. Jeder Export enthält provenance.json mit Modell, Prompt und Einstellungen für nachvollziehbare Methoden. Speichern Sie Auftragseinstellungen als Pipeline für den Ein-Klick-Start oder den Methodenteil, und verknüpfen Sie Pipelines zu mehrstufigen Arbeitsabläufen mit Prüfpausen zwischen den Schritten.

Organisieren Sie ganze Forschungsprojekte an einem Ort: Ordnen Sie Dokumente in Sammlungen und mit Etiketten, bewahren Sie alle Ergebnisse einer Quelle auf und kennzeichnen Sie Ihre bevorzugte Fassung. Durchsuchen Sie korrigierte Projekttexte nach Wörtern oder Bedeutung (Cloud oder lokal), erkunden Sie ähnliche Dokumente auf einer Karte und finden Sie nachgedruckte, gekürzte oder gemeinsame Artikel über Zeitungen hinweg. Ein Projektwörterbuch sammelt Personen, Orte und Begriffe, damit Sie Varianten zusammenführen, Namensgleiche trennen und Modellvorschläge prüfen können. Sichten Sie Dokumente nach Ihrer Forschungsfrage: Ein Modell nennt Relevanz, Begründung und wörtliche Textstellen mit Seitenzahlen; Sie behalten jedes Stück oder stellen es zurück, und die Auswahl geht protokolliert in eine gespeicherte Pipeline weiter. Speichern Sie ganze Projekte als einzelne Datei (mit oder ohne Originale) für den Rechnerwechsel oder die Weitergabe.

Vor dem ersten Auftrag bei einem Cloud-Anbieter erklärt Kalamu, was gesendet wird, und bittet um Bestätigung. Dateien gehen direkt an Ihren Anbieter; offline verlässt nichts Ihren PC. Mit „Auf diesem Computer behalten“ sperren Sie sensible Projekte für jeden Cloud-Anbieter. Setzen Sie Ausgabenobergrenzen pro Auftrag oder Monat und verfolgen Sie Kosten nach Anbieter und Projekt. API-Schlüssel bleiben in der Windows-Anmeldeinformationsverwaltung. Der Entwickler erhält weder Dateien, Ergebnisse, Schlüssel noch Telemetrie, und Kalamu verkauft keine Abos, Guthaben oder API-Zugänge. KI-Ausgaben können flüssig klingen und dennoch falsch sein: Prüfen Sie stets eine Stichprobe am Original und nutzen Sie „Problem melden“ in der Prüfung oder den Einstellungen für unangemessene Ausgaben. Ein optionaler Buy-Me-a-Coffee-Link unterstützt die Entwicklung ohne Zusatzfunktionen.

Erfordert Windows 11 mit Microsoft Edge WebView2 Runtime (native x64- und ARM64-Pakete). Oberfläche auf Deutsch, Englisch und Französisch (Benutzerhandbuch auf Englisch und Französisch); Dokumente und Aufnahmen in jeder Sprache Ihres Modells. Kostenlos und Open Source unter MIT-Lizenz.

Google Gemini und YouTube sind Marken von Google LLC; OpenAI ist eine Marke von OpenAI OpCo, LLC; Claude ist eine Marke von Anthropic, PBC; Mistral AI ist eine Marke von Mistral AI; Microsoft Word ist eine Marke der Microsoft-Unternehmensgruppe. Weitere Namen gehören ihren jeweiligen Inhabern. Kalamu ist ein unabhängiges Projekt ohne Verbindung zu diesen Unternehmen.
```

### Neuigkeiten in dieser Version — 2.4.0

```text
Führen Sie eine Literaturübersicht von der ersten Sichtung bis zum Literaturverzeichnis, finden Sie nachgedruckte Artikel, importieren Sie Transkriptionen und arbeiten Sie offline in afrikanischen Sprachen.

Antworten mit Textstellen: In Analysen enthält jede Antwort auf Wunsch die belegenden Worte samt Seitenzahl. Unbelegte Antworten werden gesondert ausgewiesen.

Vergleichstabelle: Projektdokumente nebeneinander, eine Spalte pro Frage; jede Antwort führt zurück zur Textstelle.

Literaturangaben: Erfassen Sie zitierte Werke einer Publikation, prüfen Sie sie neben der Seite und exportieren Sie für Zotero, EndNote oder LaTeX.

Übernommene Textstellen: Finden Sie Nachdrucke, gekürzte Artikel und gemeinsame Meldungen in einem Projekt.

Geprüfte Auswahl: Übergeben Sie behaltene Dokumente protokolliert an eine Pipeline.

Transkriptionen: Importieren Sie SRT- und WebVTT-Dateien, auf Wunsch mit Aufnahme.

Offline: Omnilingual ASR transkribiert als Entwurf Swahili, Hausa, Wolof, Yoruba und viele weitere. Sunflower 9B übersetzt zwischen Englisch und 67 afrikanischen Sprachen.

Außerdem: Modellvergleich nach Fehlerrate, ausgelassene Absätze in Übersetzungen, Sortierung nach mehreren Fragen, LibreOffice-Dateien und Warnung bei querliegenden Seiten.

Behoben: Dokumente aus lokalen Projekten bleiben projektübergreifend lokal, korrigierte Transkriptionen behalten Zeitstempel, PDF-Text folgt der Lesereihenfolge (inkl. Arabisch), und die Ausgabenobergrenze bleibt erhalten.
```

### Funktionen — eine pro Zeile

```text
Text aus gedruckten und handschriftlichen PDFs und Bildern extrahieren, mit Gemini, OpenAI, Claude, Mistral oder einem eigenen Server wie Ollama
Audio und Video mit Zeitstempeln und Sprecherzuordnung in der Cloud oder offline transkribieren, oder vorhandene Untertiteldateien importieren
Kostenlos offline ohne Konto oder Schlüssel arbeiten: Whisper, Tesseract, lokale OCR- und Sprachmodelle sowie Modelle für afrikanische Sprachen
Öffentliche YouTube-Videos per Link mit Gemini transkribieren, beschreiben oder zusammenfassen (Ton und Bild, ohne Download)
Texte und Bilder mit eigenen oder eingebauten Feldern analysieren: Personen, Orte, Tonalität, Interviewthemen und Zitate oder Bildbeschreibungen
Ausführliche Inhaltsverzeichnisse für Zeitungsausgaben, Archivakten und Bücher erstellen und einzelne Artikel gezielt weiterverarbeiten
Literaturübersichten erstellen: Antworten mit Textstellen, Vergleichstabelle und Literaturangaben für Zotero, EndNote oder LaTeX
Fehlerhafte OCR-Texte Seite für Seite korrigieren mit nachvollziehbarer Änderungsansicht oder Texte Seite an Seite übersetzen
Jedes Ergebnis neben seiner Quelle prüfen, Seite für Seite oder Zeile für Zeile; Ihre Korrekturen überschreiben nie die ursprüngliche KI-Ausgabe
Dokumente, Aufnahmen oder ganze Projekte nach Wörtern oder Bedeutung durchsuchen, übernommene Textstellen finden und direkt zur Quelle springen
Projekte mit Sammlungen und Etiketten ordnen, Dokumente nach Ihrer Forschungsfrage sichten und ganze Projekte in einer portablen Datei speichern
Personen, Orte und Begriffe im Projektwörterbuch zusammenführen, mit Vorschlägen eines Modells, die Sie selbst bestätigen
Zwei oder mehr Modelle auf denselben Dokumenten vergleichen, mit markierten Abweichungen und Fehlerraten gegen Ihre korrigierten Seiten
Kostenschätzung vor dem Senden sehen, lange Dokumente auf drei Seiten testen und mit 24-Stunden-Stapelverarbeitung rund die Hälfte sparen
Unterbrochene Aufträge setzen an der Abbruchstelle fort, damit Sie nie doppelt zahlen; lange Aufträge laufen bei geschlossenem Fenster weiter
Auftragseinstellungen als wiederverwendbare Pipelines speichern oder zu mehrstufigen Arbeitsabläufen mit Prüfpausen verknüpfen
Export als Text, Markdown, Word, JSON, CSV, Excel, SRT, WebVTT, durchsuchbares PDF, ALTO XML, PAGE XML und TEI, jeweils mit provenance.json
Vorabprüfungen melden Doppelseiten, querliegende Seiten, geringe Auflösung, doppelte oder unscharfe Fotos und leisen Ton samt Korrekturvorschlägen
API-Schlüssel bleiben in der Windows-Anmeldeinformationsverwaltung; Dateien gehen direkt an Ihren Anbieter, ohne Telemetrie oder Entwicklerserver
Helles und dunkles Design, native Unterstützung für Windows x64 und ARM64, kostenlos und Open Source unter der MIT-Lizenz
```

### Kurzbeschreibung

```text
Lesen Sie Scans und Handschriften, transkribieren Sie Interviews und analysieren Sie Texte mit Gemini, OpenAI, Claude oder Mistral (eigener Schlüssel) oder offline mit Whisper, Tesseract und lokalen OCR-Modellen. Prüfen Sie jedes Ergebnis neben dem Original.
```

### Schlüsselwörter — bis zu 7

```text
Handschrifterkennung
OCR
Interviewtranskription
Spracherkennung
qualitative Forschung
Digital Humanities
historische Dokumente
```

### Zusätzliche Systemanforderungen

```text
Windows 11 mit Microsoft Edge WebView2 Runtime; native x64- und ARM64-Pakete
Cloud-Funktionen: Internetverbindung sowie eigenes Konto und eigener API-Schlüssel bei Gemini, OpenAI, Anthropic oder Mistral; Abrechnung durch den Anbieter
Offline-Transkription: Internet einmalig zum Herunterladen eines Whisper-Modells (ca. 60 MB bis 1,1 GB), läuft danach auf der CPU, schneller mit Grafikprozessor
Offline-Textextraktion: Internet einmalig je Sprache für Tesseract (ca. 3 bis 15 MB; 100 MB für lateinische Sprachen ohne eigenes Modell), läuft auf der CPU
Offline-OCR-Modelle: Internet einmalig zum Herunterladen eines Modells (ca. 1,1 oder 1,4 GB), läuft auf der CPU (einige Dutzend Sekunden bis über eine Minute pro Seite)
Offline-Sprachmodelle: Internet einmalig zum Herunterladen eines Modells (ca. 4,3 oder 6,1 GB) und 5 bis 8 GB freier Arbeitsspeicher, läuft auf CPU oder GPU
```

### Bildunterschriften der Bildschirmfotos

The German set goes in `store/screenshots/windows/de/` (captured with
`npm run screenshots:store -- --lang de`), under the same filenames as the English and French
sets; each caption goes in the screenshot's Description field (under 200 characters).

| # | Bildunterschrift |
| --- | --- |
| 1 | Prüfen Sie jede Seite neben ihrem Scan. Wo zwei Modelle unterschiedlich lesen, sind die Wörter markiert, und Sie wählen die richtige Lesart. |
| 2 | Halten Sie die Dokumente eines Projekts in Sammlungen und mit Etiketten zusammen – jedes Dokument mit sämtlichen Ergebnissen aus allen Aufträgen. |
| 3 | Lesen Sie handschriftliche Briefe und Register Zeile für Zeile mit den ursprünglichen Zeilenumbrüchen, um jede Zeile direkt am Original zu prüfen. |
| 4 | Verknüpfen Sie Schritte zu einem Arbeitsablauf: Seiten lesen, prüfen und dann den korrigierten Text analysieren. Nichts läuft ohne Ihre Freigabe weiter. |
| 5 | Durchsuchen Sie ein Projekt nach Bedeutung: Beschreiben Sie in eigenen Worten, was Sie suchen, und finden Sie passende Textstellen direkt auf ihrer Seite. |
| 6 | Transkribieren Sie Interviews mit Sprechern und Zeitstempeln, vergeben Sie echte Namen und klicken Sie auf eine Zeile, um sie anzuhören. |
| 7 | Fragen Sie, welche Dokumente Ihre Forschungsfrage betreffen: Jede Antwort enthält Begründung und wörtliche Textstellen, und Sie entscheiden, was bleibt. |
| 8 | Wählen Sie Dateien, Aufgabe und Modell und sehen Sie die geschätzten Kosten, bevor etwas an den Anbieter gesendet wird. |
| 9 | Machen Sie aus einer Zeitungsausgabe oder Archivakte ein ausführliches Inhaltsverzeichnis: jeden Artikel mit Seitenzahlen, Autoren und Zusammenfassung. |
| 10 | Transkribieren Sie mit Whisper und lesen Sie gedruckte Seiten mit Tesseract offline: kostenlos, ohne Konto oder Schlüssel, und nichts verlässt Ihren PC. |

## Notes for certification

Fill in the bracketed parts at submission. These notes are seen only by the certification
team; a test key may be given here, never in the listing.

```text
Product: Kalamu. Version: 2.4.0.0, native x64 and ARM64. Windows 11 with Edge WebView2 Runtime. Kalamu extracts text from documents, transcribes recordings and analyses texts with an AI provider the user configures with their own API key (Google Gemini, OpenAI, Anthropic Claude or Mistral), or works offline with Whisper (transcription), Cohere Transcribe 2, GigaAM and Omnilingual ASR (transcription too), Tesseract and OCR models such as LightOnOCR-3 and GLM-OCR (text extraction), language models such as Gemma 4 E4B and E2B (analyses, tables of contents, corrections, translations), a small decision model (quick decisions), and EmbeddingGemma 2 (search by meaning). The app supplies no cloud account or credits; provider usage is billed to the user's own account, as the listing states. Settings › Ollama and other servers lets a user add a model server of their own (Ollama, or an OpenAI-style service at their institution) by its address, detects Ollama at http://localhost:11434 when that tab opens, and can ask local Ollama to pull a suggested model; no such server is needed to review the app. New in 2.4.0, none needing a key: New job's Import a transcript… takes an SRT or WebVTT file; in a project, Search › Reused passages finds what two documents have in common, Models compares the error rates of the models used, Reviewed selection gives the documents kept to a saved pipeline, and Comparison table sets the answers of analyses side by side; New job's Extract bibliographic references finds the pages of a publication's bibliography on the PC, then reads them with the model chosen; Settings › Offline models adds Omnilingual ASR 1B (speech, 1.0 GB) and Sunflower 9B (translation from and into African languages, 5.7 GB). The package declares one application; kalamu-cli.exe is its command-line alias (a console program: type kalamu-cli in a terminal), not a second or hidden application.

Sample files for testing: https://github.com/fmadore/Kalamu/releases/download/v1.14.0/kalamu-samples.zip, with a README.txt: a 20-second spoken recording (interview.wav, made with Windows speech synthesis), a handwritten French report of 1755 (dodington-1755.jpg, Bibliothèque nationale de France, public domain), a 1911 university newspaper page with its machine-read text layer (daily-nebraskan-1911.pdf, Library of Congress, public domain), a whole four-page issue of the same paper, scans only, for a table of contents (daily-nebraskan-1911-issue.pdf), and an invented newspaper page with its text (bulletin-page.jpg, bulletin.txt).

Offline route, with no account or key:
1. On a first launch, with no key and nothing installed, Kalamu opens on Settings with a welcome; choose Use a model on this computer, or Settings › Offline models, and under Transcription with Whisper download Whisper Base (about 60 MB; internet needed once). The download can be cancelled.
2. Choose New job, then Transcribe audio. Add interview.wav from the sample files. Under Provider, choose Whisper (on this computer), and under Model, Whisper Base. Choose Start.
3. The job runs on the CPU and shows its progress on the job's page. When it is done, choose Review: the transcript appears beside a player; click a line to hear it. Edit a word: the correction is kept apart from the original output. Press Ctrl F and type "Mopti" to find the word in the transcript.
4. Disconnect the network and repeat with another recording to confirm it runs offline. Results are written next to the sample file, as .txt and .docx with a provenance.json.
5. Offline text extraction: in Settings › Offline models, under Text extraction with Tesseract, download French (4 MB, once). Choose New job, then Extract text, add bulletin-page.jpg, choose Tesseract (on this computer) and French, and Start. The review shows the page beside its text; the formats include ALTO XML and a searchable PDF.
6. Optional, slower: under Text extraction with OCR models, download LightOnOCR-3 1B (1.1 GB, once) and read bulletin-page.jpg with it the same way (Provider: OCR models (on this computer)). On the processor a page takes from tens of seconds to a few minutes; Settings then shows the time it took.
7. Optional, slower: under Analyses with language models, download Gemma 4 E2B (4.3 GB, once; about 5 GB of free memory while it runs). Choose New job, then Analyse texts, add bulletin.txt, choose Language models (on this computer), Gemma 4 E2B and People, places and organisations, and Start. On the processor it takes up to a few minutes.

Cloud features: text extraction (dodington-1755.jpg), correction of existing text (daily-nebraskan-1911.pdf), analyses (bulletin.txt) and cloud transcription need the user's own key, entered in Settings and kept in Windows Credential Manager. [Either: A test Gemini API key with a small spending cap is provided for certification: <key>. Paste it in Settings under Google Gemini, then run New job > Extract text on bulletin-page.jpg (Gemini Helium, Claude and Mistral all read dodington-1755.jpg as well), New job > Correct existing text on daily-nebraskan-1911.pdf, and New job > Analyse texts on bulletin.txt with People, places and organisations. Or: No test key is provided; these features need a key from the provider, as the listing says.] Before the first job sent to a provider, a dialog names it, says what is sent and links the privacy policy; Send records consent for that provider. An estimated cost is shown before each job starts. The cheaper mode sends a job to the provider's batch service, which may take up to a day to answer; it is optional and off by default.

YouTube: in Read a YouTube video, the user pastes a link to a public video; Google's Gemini API reads the video from YouTube itself. Kalamu does not download, store or convert YouTube videos. The app asks YouTube's public oEmbed endpoint for the video title, and the review plays the video in YouTube's privacy-enhanced embedded player, loaded only when the user plays it.

Generative AI (Store Policy 11.16): every result is text generated by the AI model the user chooses. The listing says so, results are always shown beside their source for checking, and Report a problem (the flag in the header of every review, and the button in Settings > About) opens GitHub’s issue forms in the default browser, among them one to report inappropriate output to the developer. The app itself sends nothing.

Voluntary support link (Store Policy 10.8.2): Buy me a coffee, at the foot of the sidebar and in Settings › About, under Support development, opens https://buymeacoffee.com/fmadore in the default browser. Buy Me a Coffee, a third-party service, takes any payment on its own site. The app has no in-app purchase, collects no payment information, and a donation unlocks, removes or changes nothing. The Product declaration "This product allows users to make purchases, but does not use the Microsoft Store commerce system" is ticked for this link.

The full-trust desktop process reads the files the user selects, converts audio with bundled FFmpeg executables (LGPL; source published with each release, licence terms in the listing), runs Whisper and Tesseract on the CPU, or Whisper on the graphics processor through a bundled helper executable (whisper-vulkan.exe, built from this app's source, started and stopped only by it) when the PC has one the app can use, keeps the PC from sleeping through a Windows power request only while a job runs, runs the OCR, language, decision and embedding models in bundled llama.cpp executables (MIT), started when such a model is used and, for its local server, listening on 127.0.0.1 only and stopped when idle or when Kalamu quits, or in their second build that uses the graphics processor through Vulkan when the PC has one the app can use, stores API keys in Windows Credential Manager and writes results where the user chooses. It connects only to the provider or user-added server the user selects (and checks http://localhost:11434 when Settings › Ollama and other servers opens, to detect local Ollama), to Hugging Face for the speech, OCR, language, decision and EmbeddingGemma 2 model downloads and the older Hebrew language data the user requests, to GitHub for the public model catalogue and Tesseract's other language data the user requests, to YouTube as described above, and to a digital library's server when the user pastes the address of a IIIF manifest (the manifest, thumbnails and the page images the user chooses, over https only; nothing of the user's is sent). There is no developer server, telemetry, driver, service or auto-start task.
```

## Hero image

[store/hero-1920x1080.png](store/hero-1920x1080.png), 1920 × 1080, for the listing's 16:9
hero art: newspapers, a letter, a notebook and a cassette recorder whose lines settle into a
clean page of text, one line in the highlighter. It is an illustration first generated with
OpenAI GPT Image (`gpt-image-2.5-flare`), then edited with Google's Nano Banana 3
(`gemini-nano-banana-3`) to bring its yellow and blue to the brand's highlighter (#ffd84d) and
ink blue (#2456d6) and to put a notebook where a laptop drew the eye
([decision](decisions/2026-12-09-store-hero-nano-banana-3.md)); both prompts and their settings
are in the `.json` beside it. It shows no real document, script or person, and carries no text,
so the Store's title and buttons can sit over its right side.

## Screenshots

One set of ten scenes for both stores, taken again for 1.10.0, where search by meaning and
screening against a question replace the dictionary and the analysis as scenes 5 and 7 (the
guide keeps those two). The set before it was 1.4.1's, taken because 1.4.0's were refused
(below). On Windows `npm run screenshots:store` takes them (below), from the test build of the
release's own commit ([decision](decisions/2026-12-22-store-screenshots-by-command.md)), in one
theme throughout (the light one, as the 1.0.0 captures); the same command takes the Mac App
Store's on a Mac ([below](#screenshots-1)). Store rules: `.png`, at least 1366 × 768,
under 50 MB; ten at most, five to eight recommended. The first one or two are what most people
see, in search results and at the top of the listing, so they carry what sets Kalamu apart:
checking AI text against its source. Keep what matters in the top two-thirds, where the Store
draws no overlay. No logo or marketing line in the image: each caption goes in the screenshot's
Description field (under 200 characters), which is also what a screen reader announces.

**How to take them on Windows.** Build the test build, then run the command on the demo data
folder ([below](#the-demo-data-folder)), on a screen of at least 1920 × 1080 pixels:

```bash
npm run build
```

```bash
cargo build -p kalamu --features custom-protocol,test-overrides
```

```bash
npm run screenshots:store -- --library "C:\Kalamu demo\data" --issues "C:\Kalamu demo\issues"
```

It opens a copy of the demo data folder, once per language, goes to each scene as a researcher
would and captures the window whole at 1920 × 1080, title bar included. No model is asked and
nothing is spent. `--lang fr` and `--scene 1,8` take some of them, and `KALAMU_STORE_LIBRARY` and
`KALAMU_STORE_ISSUES` stand for the two folders. Leave the window alone while it runs. Windows
display scaling sets how large the type is: at 150 % the window is laid out as 1280 × 720, as
most of the present set was; keep one scaling for the whole set.

The drafts go to `test-results/store-screenshots/windows/`, each with a `.txt` of the words the
interface shows. A scene is refused when it shows a personal folder, the PC's user name, a key,
the API keys tab or *File missing*. Nothing reads what a scan says, so the reading below stays
a person's. Once every image is read, keep them:

```bash
npm run screenshots:store -- --keep
```

A scene the command cannot take is captured by hand, the window alone (Win+Shift+S, window mode)
at the same size, once toasts are gone.

What the pictures hold is prepared in the demo data folder. Name the jobs as a researcher would ("Le Réveil du Dahomey, 1937",
"Interviews, Ouagadougou 2024"), and keep the sidebar open on the same short list of jobs
throughout, so the set reads as one person's work. Rename the folders first: no `C:\Users\<name>`
path, no real key, no personal data in a file name.

**Every legible word is listing content.** The Store reads the text in a screenshot as the
listing's own words: 1.4.0 was refused under policy 11.5 (offensive content, "metadata") for two
screenshots of *The Monitor* (Omaha, 1915), whose masthead names the readers it served in the
wording of its time. Historical sources carry such wording, so before a document goes into a
screenshot, read what it shows (masthead, headlines, the text pane, analysis answers, names in
the dictionary) and leave out anything on race, religion, violence or politics that a reviewer
could take out of context, as well as caricatures in its advertisements. Prefer everyday
material: a student newspaper, local news, a scientific report. Before uploading, open each
image at full size and read it once more, word by word.

**The material.** All of it was screened this way, and comes in two zips:
`kalamu-samples.zip` (the release's sample files) and `kalamu-screenshot-material.zip` (nine
whole issues of *The Daily Nebraskan* of spring 1911 and `interview-two-speakers.wav`; made on
the PC in `screenshot-material/`, which git ignores, and described in its README).

The nine issues (LCCN sn96080312, four pages each) are those of 15 February, 1, 15 and 29 March,
5, 12 and 20 April, and 10 and 24 May 1911, each a file named
`The Daily Nebraskan 1911-MM-DD.pdf`, with its machine-read text layer. The 26 April issue was
screened and left out for its wording. The sample `daily-nebraskan-1911-issue.pdf` is the 24 May
issue without that layer.

The second zip is an asset of the draft release *Screenshot material*, which only people with
write access to the repository see. Never publish that release: publishing it would also create
its tag. On any computer where `gh` is signed in to such an account:

```bash
gh release download screenshot-material --repo fmadore/Kalamu --pattern kalamu-screenshot-material.zip
```

When the material changes, make the zip again and replace the asset with
`gh release upload screenshot-material kalamu-screenshot-material.zip --repo fmadore/Kalamu --clobber`.

Each scene uses:

| # | Files |
| --- | --- |
| 1 | `The Daily Nebraskan 1911-04-05.pdf`, the whole issue of the page in `daily-nebraskan-1911.pdf`, so the strip of pages has pages to mark reviewed |
| 2 | The demo project below |
| 3 | `dodington-1755.jpg`, with Gemini Helium, Claude or Mistral |
| 4 | The *Newspapers* workflow run on the nine issues |
| 5 | The project's search by meaning, prepared with EmbeddingGemma 2 (offline), a question such as *students kept away from classes by illness* |
| 6 | `interview-two-speakers.wav`, with a cloud model that labels speakers, the two named in the review |
| 7 | *Which of these speak of my question?* on the project's documents, a question such as *How did students at the University of Nebraska take part in sport and athletics in 1911, and who organised it?*, the table filtered to *Relevant* |
| 8 | The folder of the nine issues |
| 9 | `daily-nebraskan-1911-issue.pdf` (24 May 1911, four pages) |
| 10 | Settings › Offline models, or `bulletin-page.jpg` with Tesseract |

*The Monitor* and the *Victoria Daily Times* of 1915, used before, are out of the samples and
the screenshots: the *Victoria* for its war news, and no pre-war year either, since every issue
of 1912 screened as a replacement carried the period's words on Asian immigrants and Black
Americans.

**Other material whose rights allow it**, for scenes added later. Everything in `samples/`: the recording and the invented
page (made for Kalamu, CC0), the 1755 manuscript and the 1911 newspaper (public domain, sources
in its README); more public-domain newspapers from the Library of Congress's
[Chronicling America](https://chroniclingamerica.loc.gov/) (no known restrictions), or older
issues whose rights holder agrees; a handwritten letter in the public domain on Wikimedia
Commons; your own recording, or one made with the speaker's consent for this use. Gallica and
most archives restrict commercial reuse: a Store listing is safest without them.

**A demo project** for the shots that need one (2, 4 and 5), from public-domain material only:
a project *The Daily Nebraskan, Lincoln 1911* with collections *February–March*, *April–May*,
*Correspondence* and *Interviews*; the nine issues of `kalamu-screenshot-material.zip` (spring
1911, four pages each, from Chronicling America), `dodington-1755.jpg` and
`interview-two-speakers.wav`; tags
such as *agriculture*, *athletics* and *theatre* on a few documents. Save the example *Letters: read, check, then people
and places* as a workflow *Newspapers*, its first step on the newspaper preset, and run it on the
issues from the project's selection, so the dictionary
has the same people under several forms of their names (*William Jennings Bryan*, *W. J.
Bryan*, *Mr. Bryan*, who spoke at convocation on 28 March; *Prof. E. H. Barbour*, *Professor
Barbour*) for a model to propose merging, and a pair to keep apart (*Grace Bryan*, his daughter,
whose wedding the 24 May issue announces). *Chancellor Avery* and *Dean Burnett* recur across
issues as well.

**The runs to make**, in this order, since the project, the dictionary and the analysis build on
the workflow. Eight runs; scenes 2, 8 and 10 need none, and runs 1 and 5 also make the guide's dictionary and analysis images. Name each job as a researcher would
(*Daily Nebraskan, spring 1911*, *Dodington report, 1755*, *Interview, Ouagadougou*), and check
each estimate before starting: only the first run is large (36 pages read, then analysed).

1. **Workflow *Newspapers*** (scene 4, and the guide's dictionary). In Workflows, start from the example *Letters:
   read, check, then people and places*, name it *Newspapers*, and set its first step's preset
   to *Newspaper or magazine*; the second stays *People, places and organisations*. Run it on
   the nine issues from the project's selection. Take scene 4 when it stops after the first
   step for review, *Continue* in view; correct a few words, then continue. Once the second step
   is done, open the project's dictionary, ask a model to propose merges, and take the guide's
   dictionary image with a proposal open.
2. **Extract text, two set-ups** (scene 1): `The Daily Nebraskan 1911-04-05.pdf`, for instance
   Gemini and Claude, on *Newspaper or magazine*. Mark a page or two reviewed, then open the
   column on the agricultural students or the dramatic club with one set of readings open.
3. **Extract text, handwriting** (scene 3): `dodington-1755.jpg` with Gemini Helium, Claude or
   Mistral, lines kept as on the page; correct one word.
4. **Transcribe audio** (scene 6): `interview-two-speakers.wav` in French with Gemini Transcribe 1
   or Mistral Voxtral Small Transcribe 3.1, *Label speakers* ticked (both label the two speakers
   throughout; Gemini 3.5 Transcribe had labelled none, #384); give both speakers names in the
   review.
5. **Analyse texts, two set-ups** (the guide's analysis image): from the corrected result of the 5 April issue,
   send its text into a new analysis whose prompt asks for a summary, people, places and a tone
   with its reason (in Prompts, a copy of *People, places and organisations* with a summary and
   a tone field added), on two models; point at a name the set-ups disagree on.
6. **Detailed table of contents** (scene 9): `daily-nebraskan-1911-issue.pdf` on *Newspaper or
   magazine issue*.
7. **Search by meaning** (scene 5): in the project's **Search**, choose **Meaning**, prepare it
   with EmbeddingGemma 2, on this computer (the test build that takes the screenshots cannot
   reach Gemini Embedding 2 to read the question), then ask *students kept away from classes by illness*, the closest
   document's passages in view.
8. **Screening** (scene 7): tick the documents that have been read, choose **Which of these
   speak of my question?**, ask the athletics question above, then filter the table to
   *Relevant*, one row open with its reason and passages, and **Keep** it.

Without a run: the project (scene 2), made by hand as above; New job (scene 8), Extract text on
the folder of the nine issues with Gemini and Mistral OCR, captured before *Start* and left
unstarted; Settings › Offline models (scene 10), with Whisper Base and French for Tesseract downloaded,
or Tesseract on `bulletin-page.jpg` for the $0.00 estimate.

### The demo data folder

The runs above are paid once: keep the data folder they were made in, and later sessions take
the screenshots from it again without a model call, except for a scene redone with newer models.
A project saved as a file is not enough: it leaves out workflow runs (scene 4) and the numbers of
the search by meaning (scene 5).

- Make it with the test build or an installed Kalamu whose data folder was moved there
  (**Settings › Storage**), and leave it and the originals where they are: its jobs name the
  files by their full paths. Keep it outside the repository, with a copy elsewhere.
- Quit Kalamu before running the command, which refuses a folder in use and never changes it:
  each run opens a copy, set to the language taken, the light theme and US dollars.
- Leave one run of *Newspapers*, *Daily Nebraskan, spring 1911*, stopped after its first step,
  for scene 4. Correct, mark reviewed, name the speakers and keep a document as the runs above
  say: the command changes nothing of that.
- Make one on each system: a folder made on Windows names its files by Windows paths, which a Mac
  does not find.
- Download EmbeddingGemma 2 (scene 5) and the models scene 10 shows. On Windows the test build finds
  llama.cpp and FFmpeg through `KALAMU_LLAMA_DIR` and `KALAMU_FFMPEG_DIR`: set both to the
  folder of a Kalamu installed from GitHub (`%LOCALAPPDATA%\Kalamu`), which holds the two. On a Mac both are in the app the script builds.
- The names the command looks for (the project, the jobs, the questions, the reading opened in
  scene 1, the two models of scene 8) are in `e2e-store/material.ts`. A job named otherwise, or
  models changed since, are changed there.

| # | What to show | Caption |
| --- | --- | --- |
| 1 | **Comparison in the review.** A newspaper column scanned on the left; on the right its text from set-up A, with two or three words highlighted where B reads differently, and one set of readings open over the text. The strip of pages below, a few marked reviewed. | Check every page beside its scan. Where two models read differently, the words are highlighted and you choose the right reading. |
| 2 | **A project.** *The Daily Nebraskan* project's documents: collections in the side list, tags on a few rows, the results column showing what each was read with and how much is reviewed, one row selected with the selection bar's actions. | Keep a project's documents together in collections and tags, each with every result read from it, whatever job made it. |
| 3 | **Handwriting.** `dodington-1755.jpg`, read with Gemini Helium, Claude or Mistral, beside its transcription, lines kept as on the page, one word corrected (blue). | Read handwritten letters and registers line by line, kept as on the page so each line is easy to check against the original. |
| 4 | **A workflow run.** The *Newspapers* run with its first step done and stopped for review, the next step waiting, and *Continue* in view; or the workflow's drawing of its steps in Workflows. | Chain steps into a workflow: read the pages, check them, then analyse the corrected text. Nothing goes on until you say so. |
| 5 | **Search by meaning.** The project's Search on *Meaning*: a question in plain words, the closest documents listed by their best passage, each with how close it is. | Search a project by meaning: describe what you look for in your own words and find the passages that say it in theirs, each opening its page. |
| 6 | **Transcript.** The player above the transcript, speakers given real names, timestamps, the line being spoken highlighted. | Transcribe interviews with speakers and timestamps, give the speakers their names, and click any line to hear it. |
| 7 | **Screening.** The project's documents after *Which of these speak of my question?*, filtered to *Relevant*: a row with its answer, reason and passages, and the *Kept* tag. | Ask which documents speak of your research question: each answer comes with its reason and passages found word for word in the text, and you decide what to keep. |
| 8 | **New job, ready to start.** Extract text chosen, a folder of issues added, two set-ups (Gemini and Mistral OCR), the diagram of the task, and the estimate on the right with a cost per model. | Choose your files, a task and a model, and see the estimated cost before anything is sent to the provider. |
| 9 | **Table of contents.** A *Daily Nebraskan* issue's page on the left, the entries on the right with titles, pages, authors and summaries, the entries on the page shown marked; the strip of pages below. | Turn a whole newspaper issue or archival file into a detailed table of contents: each article with its pages, authors and summary. |
| 10 | **Offline.** Settings › Offline models with a Whisper model and French for Tesseract downloaded, or New job with Tesseract (on this computer) chosen and the estimate at $0.00. | Transcribe recordings with Whisper and read printed pages with Tesseract, offline: free, no account or key, and nothing leaves your PC. |

The dictionary, the analysis, the glossary, Prompts, the job's page and the Jobs page are left
out of the ten: the description and features name them, and the guide shows the dictionary and
the analysis. Name the captures after the rows above (`01-comparison.png`, `02-project.png`,
`03-handwriting.png`, `04-workflow.png`, `05-search.png`, `06-transcript.png`,
`07-screening.png`, `08-new-job.png`, `09-contents.png`, `10-offline.png`).

The Microsoft Store set for 1.10.0 is in
[store/screenshots/windows/](store/screenshots/windows/), `en/` for the English listing and
`fr/` for the French one; the Mac App Store's go beside it in `store/screenshots/macos/`. The
Windows set: 1920 × 1080 window captures of 1.10.0-rc1 on Windows 11 ARM64, light theme, taken
in a second, empty data folder during the test pass of 21 November 2026, at 1536 × 864 at
125 % and scaled up. Scene 7 and the French scene 4 were retaken on rc2 at 1280 × 720 at 150 %,
so their type is about a fifth larger. Scenes 8 and 10 were retaken on 1.12.0-rc3 (1 December
2026) at the same 1280 × 720 at 150 %, sidebar folded, for New job's set-up cards: scene 8 the
nine issues with set-up A Gemini 4 Hydrogen on *Newspaper or magazine* and B Mistral OCR 4.1,
not started, the estimate $1.57; scene 10 Tesseract with French chosen, so *Start* is active.
Scene 8 was retaken on 1.14.0-rc2 (11 December 2026) at 1280 × 720 at 150 %, sidebar folded,
in both languages, for New job's separate model and prompt steps (`03 Which model should do the
work?` / `03 Quel modèle doit faire le travail ?`, `$1.57` / `1,57 $US`, FR `Arrêter à ($US)`);
scene 10 was retaken in the same session on **Settings › Offline models** (Whisper Small/Base
and Tesseract 5.5.2), matching the guide's `offline.md` alt text, and the guide's
`sample-first.png` was retaken in both languages on the 36-page *Daily Nebraskan* PDF.
Scene 4 shows, in English, the run stopped after its
first step with *Continue*, and in French the workflow's drawing with French step names. In
scene 1 the readings open are *Hatheway*
against *Hathawey* in the 5 April cast list, with no page reviewed yet, so its footer shows no
error rates. Scene 6's text pane shows the line on the paper's coverage of religious feasts,
as 1.4.1's did. Read each image again at full size before uploading it.

The guide's own images, from the same session, are in [guide/images/](guide/images/), `en/` and
`fr/`; the guide also shows the ten above. After 2.1.0 and the interface tidy-up of #560
(22 December 2026), Windows EN/FR scene `10-offline.png` plus the guide's `spending.png` were
retaken at 1280 × 720 at 150 % (1920 × 1080), light theme, sidebar folded, for Settings › Offline
models (RAM/GPU guidance, By task summary) and the Spending view; two new EN/FR guide image pairs
(`prepare-photo.png`, `other-servers.png`) were captured in the same session.

Windows scene `08-new-job.png` and nineteen of the guide's images come from the preview with sample
data, taken by a command ([development.md](development.md#the-website)): their names and files are
invented, their prices Kalamu's own. Scene 8 stands there until the command above takes it from
the demo data, with its two set-ups.

Leave out an image rather than show a feature that does not run as shown: certification checks
that the screenshots match the app.

# Mac App Store (App Store Connect)

Paste-ready text for the Mac App Store listing. Version 1.6.0, the first submission, was sent
with an earlier text and withdrawn from review on 24 November 2026; 1.10.1 took its place the
same day, with build 41 and the description and review notes below, the notes'
bracket answered *No test key is provided: the offline route above shows the app's features
without one.* 2.2.0 was submitted on
23 December 2026. The steps, the age rating and the App Privacy answers are in [mac-app-store.md](mac-app-store.md).
App Store Connect's limits, checked when this text was written: name and subtitle 30
characters, promotional text 170, description 4,000, keywords 100 (comma-separated, without
spaces after the commas, and no other company's trademark, Guideline 2.3.7), review notes
4,000. The text here fits: name 6, subtitle 25, promotional
text 163, description 3971, keywords 100,
review notes 3911.

Differences from the Microsoft Store text: macOS words (the Keychain, "your Mac"); no Buy Me a
Coffee line, since the store build hides that link as well as the external **Get a key** links to
provider billing portals (Guideline 3.1.1; [decision](decisions/2026-12-21-mac-app-store-api-key-links.md));
the description in short headed sections, since the App Store shows only its first lines before
*more*; and the same facts otherwise. **Languages**: English first, the primary language set in
App Store Connect being English (U.K.), which the British spelling suits; French can be added as a
localisation with its own screenshots.

## English (U.K.)

### Name

```text
Kalamu
```

If the name is taken on the store, `Kalamu for Researchers` (22 characters).

### Subtitle

```text
Read, transcribe, analyse
```

### Promotional text

Can be changed at any time without a new version.

```text
Read scanned archives and manuscripts, transcribe interviews, and analyse texts with your chosen AI provider or offline, then verify every line against its source.
```

### Description

```text
Kalamu is a free desktop app for researchers working with scanned archives, manuscripts, oral-history interviews, and text collections. Run your sources through Google Gemini, OpenAI, Anthropic Claude, or Mistral with your own API key, or work completely offline, then check every line beside its source. Kalamu estimates costs before sending anything; cloud usage is billed directly by your provider. After a one-time download, transcribing audio, reading printed pages, and analysing texts on your Mac are free.

EXTRACT AND CORRECT TEXT
Read printed or handwritten PDFs and images: newspapers, reports, letters, registers, and manuscripts. Combine photographs into a document, or read a digitised volume from a library's IIIF manifest. Checks flag double-page spreads, sideways pages, low-resolution scans, duplicate or blurred photos, and quiet audio. Test a long document on three pages first. Clean up noisy OCR, or translate a text beside its original: paragraphs left out are pointed out.

TRANSCRIBE
Transcribe audio and video with speaker labels and timestamps, then give speakers their names. Offline, Whisper (on your Mac's GPU), Cohere Transcribe 2, GigaAM (Central Asia, the Caucasus) and Omnilingual ASR (West Africa and beyond) transcribe with no account or key, with optional speaker labelling. With Gemini, transcribe public YouTube videos from their link. Subtitle files you already have come in as transcripts.

CONTENTS AND ANALYSES
Turn a newspaper issue, archival file, or book into a table of contents with one entry per article and page numbers. Analyse texts with custom fields: summaries, named people and places, tone, or themes from your own codebook. Extract themes and verbatim quotes, with speaker and time, from interviews. For a literature review, each answer comes with its passages, a table sets your publications side by side, and their bibliographies become references for Zotero. Offline, Google's Gemma 4 runs analyses on your Mac; it is weaker than cloud models, so check its output.

CHECK EVERY RESULT
Every page sits beside its text, and every recording beside its transcript. Your edits are kept apart, so raw AI output is never overwritten. Draw a box around a faint line or marginal note to re-read just that part, and compare two models on the same pages, with differences and error rates shown.

PROJECTS
Organise documents with collections and tags, every result kept with its source. Search by keywords or by meaning, and find reprinted articles. Screen documents against your research question: a model flags relevant items, explains why, and cites verbatim passages. Reconcile people, places, and terms in a project dictionary. Save a whole project as one file, and chain pipelines into workflows that pause for your review.

SAFE FOR LARGE JOBS
Interrupted jobs resume where they stopped, without paying twice. Cheaper mode uses your provider's batch service at about half the price.

OPEN FORMATS
Export to plain text, Markdown, Word, JSON, CSV, Excel, subtitles, searchable PDF, ALTO XML, PAGE XML, and TEI XML, each with a provenance.json file recording the model, prompt, and settings for your methods section.

YOUR DATA
Before your first job with a cloud provider, Kalamu says what will be sent and asks you to confirm. Files go straight from your Mac to your provider; offline, nothing leaves your Mac. API keys stay in the macOS Keychain. The developer receives no files, results, keys, or telemetry, and Kalamu sells no subscriptions or credits. AI output can sound fluent and be wrong, so check a sample against the source.

Requires macOS 14 or later on Apple Silicon. Interface and user guide in English and French; documents in any language your chosen model reads. Free and open source (MIT).

Google Gemini and YouTube are trademarks of Google LLC; OpenAI of OpenAI OpCo, LLC; Claude of Anthropic, PBC; Mistral AI of Mistral AI. Kalamu is independent and not affiliated with or endorsed by any of them.
```

### Keywords

```text
OCR,HTR,handwriting,transcription,speech to text,interview,archive,historian,digital humanities,ALTO
```

### What's New

Not asked for the first version on the store, and App Store Connect did not ask for it when
1.10.1, the first, was submitted. If it asks for 2.4.0, paste its
[text](#whats-new-in-this-version--240), then [2.3.0's](#whats-new-in-this-version--230), which was not
sent to this store: the field takes 4,000 characters. 2.2.0's, on this page at the `v2.3.0` tag, works
without its *Command line* paragraph and those words in its first sentence: the Mac App Store build does
not carry `kalamu-cli`.

### URLs and copyright

| Field | Value |
| --- | --- |
| Support URL | `https://github.com/fmadore/Kalamu/issues` |
| Marketing URL | `https://kalamu.frederickmadore.com/` |
| Privacy Policy URL | `https://kalamu.frederickmadore.com/privacy` |
| Copyright | `2026 Frédérick Madore` |
| Primary category | Productivity |
| Secondary category | Education |

## App Review Information

**Sign-in required**: no. **Contact**: the maintainer's name, telephone and email (App Store
Connect asks; they are not public). Fill in the bracketed part of the notes; a test key may be
given here, never in the listing. Notes:

```text
Kalamu extracts text from documents, transcribes recordings and analyses texts with a cloud AI provider using the user's own API key (Gemini, OpenAI, Claude or Mistral), or offline with Whisper (transcription), Tesseract and OCR models (LightOnOCR-3, GLM-OCR), Gemma 4 E4B/E2B (analyses, corrections, translations), and EmbeddingGemma 2 (search by meaning). No sign-in: the app has no account and sells nothing; provider usage is billed directly to the user's own account.

Sample files: https://github.com/fmadore/Kalamu/releases/download/v1.14.0/kalamu-samples.zip (interview.wav, bulletin-page.jpg, dodington-1755.jpg, daily-nebraskan-1911.pdf, bulletin.txt).

Offline route (no key needed):
1. From the welcome screen, choose Use a model on this computer (Settings › Offline models), then download Whisper Base (~60 MB, once).
2. New job › Transcribe audio, add interview.wav, Provider: Whisper (on this computer), Model: Whisper Base. Grant access to the file's folder when prompted, then Start.
3. Open Review: transcript beside player; click a line to play, edit a word (stored separately), press Cmd F and search "Mopti".
4. Settings › Offline models › Tesseract: download French (4 MB). New job › Extract text, bulletin-page.jpg, Tesseract, French, Start (includes ALTO XML and searchable PDF).
5. Optional: download LightOnOCR-3 1B (1.1 GB) for bulletin-page.jpg (Provider: OCR models) or Gemma 4 E2B (4.3 GB) for New job › Analyse texts on bulletin.txt (People, places and organisations).

Cloud features use the user's own key, stored in the Keychain; the Mac App Store build omits all external links to provider account/billing pages and hides the support link (3.1.1). [Either: Test Gemini key (capped): <key>. Paste in Settings › API keys › Google Gemini, then run Extract text on bulletin-page.jpg or Analyse texts on bulletin.txt. Or: No test key is provided.] Before the first job to each provider, a dialogue names it, states what is sent under the user's account and provider terms, and links the privacy policy; Send records consent, Cancel sends nothing (5.1.2(i)).

Downloads (2.4.5(iv), 2.5.2): speech, OCR, language and embedding models (Hugging Face) and Tesseract data (GitHub) are weights/data files, not code; features are built in and downloads are optional in Settings, SHA-256 verified. The model catalogue refreshed at start is a JSON price/model list from GitHub, not code. No self-updater.

Sandbox: reads only user-selected files/folders, with security-scoped bookmarks so that jobs resume across restarts and a project can say which files are new in its folders. Bundled FFmpeg, ffprobe, transcribe-helper, and llama.cpp executables (llama-mtmd-cli, llama-server) are signed to inherit the sandbox. com.apple.security.network.server is required by the bundled llama.cpp server (llama-server), which runs the offline OCR, language, decision and embedding models: Kalamu starts it when such a model is used and sends it requests over HTTP. It listens only on 127.0.0.1, on a port macOS assigns, with a random key for each start. The app also opens one authenticated 127.0.0.1 socket for its companion command-line tool, which this build does not include. Neither accepts connections from other computers. Outgoing connections only: the user's chosen provider or server (and http://localhost:11434 when Settings › Ollama and other servers opens, to detect local Ollama), Hugging Face and GitHub for requested downloads, YouTube's public oEmbed for titles of pasted links (on macOS, YouTube links open in the browser), and a library's server (https only, never localhost/LAN) for a pasted IIIF manifest and pages fetched into the container.

All outputs are AI-generated and shown beside their source for verification. Report a problem (flag in every review and Settings › About) opens GitHub issue forms in the browser. The developer receives no data, files, keys or telemetry.
```

## Screenshots

At least one, up to ten, 16:10, without transparency, `.png` or `.jpeg`, all one size: **2880 ×
1800** (a Retina Mac at its default scaling), or 2560 × 1600, 1440 × 900 or 1280 × 800. Take them
on a Mac, of the Mac App Store build, so the window's title bar, traffic lights and menu bar are
macOS's: screenshots of the Windows app would not show the app as it runs (Guideline 2.3.3).
Use the same ten scenes, captions and material as the Microsoft Store above, with "your Mac"
for "your PC" in the tenth, and screen them the same way: App Review reads screenshots as
metadata too, and asks that metadata suit all audiences (Guideline 2.3.8), Kalamu being rated
4+.

**How to take them on a Mac.** Build the test build in the App Sandbox (Apple's Command Line Tools
are enough), then run the command on the Mac's own [demo data folder](#the-demo-data-folder):

```bash
scripts/app-driven/build-store-app.sh
```

```bash
npm run screenshots:store -- --library ~/kalamu-demo/data --issues ~/kalamu-demo/issues
```

The window is 1440 × 900 points, or 1280 × 800 where the screen has no room for it beside the menu
bar and the Dock; a Retina screen gives pictures twice as large, also accepted. The first time,
macOS must let the app the command runs in (Terminal) record the screen: System Settings › Privacy &
Security › Screen & System Audio Recording. Leave the window in front while it runs. The drafts go
to `test-results/store-screenshots/macos/`, are refused for the same reasons as on Windows and for
showing *Buy me a coffee*, and are kept, once read, with `npm run screenshots:store -- --keep`.
The app is this checkout's test build, sandboxed as the store's build is
([decision](decisions/2026-12-22-store-screenshots-by-command.md)).

The step-by-step to take them by hand is Part F of [mac-test-day.md](mac-test-day.md). Capture the window alone with ⌘⇧4 then Space, which adds a shadow with
transparency: hold ⌥ while clicking to leave it out, or export the image without alpha. Keep
the set in [store/screenshots/macos/](store/screenshots/macos/), `en/` and `fr/`, beside the Windows one.

The set for 1.13.0 is there, taken on the Mac test day of 6 December 2026: 1280 × 800 window
captures (the window alone, no shadow, no alpha), light theme, of the notarised disk image's
copy of 1.13.0 on an M1 Mac mini, macOS 26.7.3, the French set with the interface in French and
the same jobs. They come from the disk image, not the TestFlight build, because TestFlight could
not be installed that day, so the sidebar shows *Buy me a coffee*, which the store build leaves
out (E9): **retake them from the TestFlight build before they are uploaded**, since App Review
asks that the screenshots show the app it reviews. Scene 1 opens the reading *tht* (Gemini 4
Hydrogen) against *the* (Claude Sonnet 5.5) in the column on the agricultural students, page 1
marked reviewed; scene 2 has the 15 February issue selected; scene 3 corrects *tattitude* to
*latitude*, line 4; scene 4 is the *Newspapers* run stopped after its first step; scene 5 asks
*students kept away from classes by illness* (French: *étudiants empêchés d'aller en cours par
la maladie*); scene 6 is transcribed by Mistral's Voxtral, since Gemini 3.5 Transcribe labelled
no speakers, the two named Aminata Ouédraogo and Adama Sawadogo; scene 7 is the screening's
review of the 15 February issue (*Relevant*, its reason, the passage marked in the text), not
the project's table, whose answer column is too narrow at this size; scene 8 is the nine issues
with Gemini 4 Hydrogen and Mistral OCR 4.1 on *Newspaper or magazine*, $1.57, not started;
scene 9 the 24 May issue's twelve entries; scene 10 Tesseract with French on
`bulletin-page.jpg`, $0.000, *Start* active. The workflow, its steps, the jobs' names and the
screening question were made in English, so they stay English in the French set.
