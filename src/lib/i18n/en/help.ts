// The English interface: the Glossary, reports, diagnostics and support. Assembled with the other
// parts in `index.ts`.

export const glossary = {
	title: 'Glossary',
	lede: 'The words Kalamu uses, for colleagues new to these tools, and what each export format suits.',
	/** Above the filter, before the guide's link. */
	guideLead: 'To learn Kalamu step by step, from the first job to the export:',
	wordsTitle: 'Words',
	formatsTitle: 'Export formats',
	/** The shortcuts, by where they work, written for the system in use. */
	keysTitle: 'Keyboard',
	keysLede:
		'The shortcuts, by where they work. A shortcut of the screen behind waits while a dialog is open.',
	/** Between two keys that do the same. */
	keysOr: 'or',
	keyPlaces: {
		everywhere: 'Everywhere',
		newJob: 'New job',
		review: 'In a review',
		search: 'In a review’s search',
		scan: 'On a scan'
	},
	keys: {
		newJob: 'Open New job',
		sidebar: 'Fold or unfold the sidebar',
		find: 'Go to the filter or search field in All jobs, a project’s documents, search or dictionary, or the Glossary',
		back: (pageBack: string) =>
			`Go back to the screen you came from, as the mouse’s back button does. In a review ${pageBack} turns to the previous page instead.`,
		escape: 'Close a menu or a dialog, or put away a failure message that has the focus',
		undo: 'Undo what the message at the bottom of the window reports, while it offers Undo (outside a text box)',
		interfaceLarger:
			'Make the whole interface larger (in the review of a scan, zoom in on the scan)',
		interfaceSmaller:
			'Make the whole interface smaller (in the review of a scan, zoom out of the scan)',
		interfaceUsual:
			'Put the interface back to its usual size (in the review of a scan, fit the page to the pane)',
		start: 'Start the job',
		addLinks: 'Add the YouTube links pasted',
		newLine: 'Start another line among the links',
		reviewed:
			'Mark the page reviewed, or not reviewed; while correcting, save the correction, which marks the page reviewed, as Save correction does',
		nextPage: 'Next page or part; Page Down scrolls a pane instead when it has the focus',
		previousPage: 'Previous page or part; Page Up scrolls a pane instead when it has the focus',
		differenceSteps: 'On a difference in the text: the previous or next one',
		differenceEnds: 'On a difference in the text: the first or last one',
		openReadings: 'On a difference in the text: open its readings, the focus in them',
		nameSteps:
			'On a name in an analysis: the previous or next one (Home and End: the first or last)',
		nameMenu: 'On a name in an analysis: the menu to rename or remove it',
		nextDifference:
			'Next place where the models differ, its readings open; in a bibliography, next reference to check',
		previousDifference:
			'Previous place where the models differ; in a bibliography, previous reference to check',
		closeReadings: 'Close the readings, from their own field too',
		moveReadings: 'Move the readings aside, from the grip at their left; with Shift, further',
		splitter: 'Move the boundary between two panes, once it has the focus; with Shift, further',
		search: 'Search the text, or go back to the search field',
		nextMatch: 'Next match',
		previousMatch: 'Previous match',
		closeSearch: 'Close the list of matches, then the search',
		zoomIn: 'Zoom in',
		zoomOut: 'Zoom out',
		fit: 'Fit the page to the pane’s width',
		pan: 'On the page image: move the page; with Shift, by most of the pane'
	},
	filter: 'Find a word',
	noMatch: 'No word by that name.',
	seeAlso: 'See also',
	/** The help link beside a word in the app. */
	whatIs: (word: string) => `What is meant by “${word}”`,
	/** At the foot of a word's definition, opened from its help link. */
	openGlossary: 'Open the glossary',
	openPrompts: 'See and edit the prompts',
	/** By theme: what a model is, then how it is used, then how its results are checked and
	 * recorded. The page lists them alphabetically by word. */
	terms: {
		ocr: {
			word: 'OCR and HTR',
			text: 'Optical character recognition (OCR) turns printed text in an image into text you can search and edit; handwritten text recognition (HTR) does the same for handwriting. Kalamu does both with AI models that read the whole page at once, rather than letter by letter as older OCR engines did. They cope better with columns, faded print and difficult hands, but can also go wrong in new ways (see hallucination). For clean print it also offers Tesseract, an OCR engine of the older kind, on your own computer.'
		},
		llm: {
			word: 'LLM (large language model)',
			text: 'A model trained on very large amounts of text to write the most likely continuation of what it is given. Gemini, GPT, Claude and Mistral’s models are LLMs that also read images and sound. What they write is fluent and often right, but never guaranteed: it is a likely text, not a copy.'
		},
		whisper: {
			word: 'Offline transcription (Whisper)',
			text: 'Whisper is an open speech-recognition model that Kalamu runs on your own computer, after a one-time download in Settings. Nothing is sent anywhere and nothing is billed. It is slower than the cloud models, and can label speakers locally once speaker labelling is downloaded in Settings.'
		},
		tesseract: {
			word: 'Offline text extraction (Tesseract)',
			text: 'Tesseract is an open OCR engine that Kalamu runs on your own computer. Download each language you read once in Settings; after that nothing is sent anywhere and nothing is billed. It reads clean print well and notes where every word sits on the page, which gives ALTO and PAGE XML files and searchable PDFs. Handwriting, faded or damaged pages and complex layouts read better with an AI model. It does not detect the language, so you choose it, and its speed depends on your computer’s processor.'
		},
		apiKey: {
			word: 'API key',
			text: 'A code from an AI provider (Google, OpenAI, Anthropic, Mistral) that lets Kalamu send work under your account; the provider bills what is used. Kalamu keeps keys in the system’s keychain (Credential Manager on Windows, the Keychain on a Mac) and sends each only to the provider that issued it.'
		},
		prompt: {
			word: 'Prompt',
			text: 'The instructions sent to the model with each page, recording or text: what to transcribe, how to lay it out, which language, what to leave out. Kalamu comes with prompts written for common kinds of material. Prompts (in the menu on the left) lists them by task: read what is sent, adapt them to your documents, or write your own with New prompt. New job offers those of the task chosen. Dedicated OCR and speech models, such as Mistral OCR, Voxtral and Whisper, take no prompt.'
		},
		setup: {
			word: 'Set-up and comparison',
			text: 'A set-up is one provider, model and prompt run over a job’s files. A job with two or more set-ups compares them: in the review each is named by a letter (its siglum), and the places where they read differently are highlighted, as an edition notes the readings of its witnesses.'
		},
		pipeline: {
			word: 'Pipeline',
			text: 'A job’s settings saved under a name: task, models, prompts, languages, formats and destination, so the next job starts in one click. Exported, a pipeline carries its full prompts and a Markdown record to cite in a methods section or share with colleagues. Several pipelines run one after another make a workflow.'
		},
		workflow: {
			word: 'Workflow',
			text: 'Several jobs run one after another on the same files, each called a step: read the text of the scans, check it, then find the people and places in it. A step works on the files or on the text a step before it produced, as you corrected it. Where you asked to check, Kalamu waits until you press Continue, on the job’s page or in its review, so the next step reads the text you approved. Choose “Then” at the bottom of New job for the simplest one, or build longer ones in Workflows.'
		},
		tokens: {
			word: 'Tokens',
			text: 'The units in which models count text and providers bill it. A token is a piece of a word, about four characters of English on average; other languages and scripts often take more. Images and sound are counted in tokens too. The estimated cost before a job, and the cost after it, come from the provider’s price per million tokens read and written.'
		},
		reasoning: {
			word: 'Thinking (reasoning effort)',
			text: 'How much some models work through a question before answering. The intermediate steps are billed as tokens written but not shown. More effort can help with hard judgements, such as an analysis or a difficult hand, but costs more and takes longer. Each model offers its own levels; New job suggests the lowest for reading pages and recordings, and you can choose another for each model under Thinking. The level used is recorded in the provenance.'
		},
		tier: {
			word: 'Tier',
			text: 'Where a model stands among its provider’s own: its most capable (slower and dearer, for the hardest hands and documents), the middle of its range, or its lightweight one (fast and cheap, for clean print). A tier compares a provider’s models with each other, not with another provider’s: a balanced model of one may read better than the most capable of another. Models on this computer are classed among their own family. New job lists models under their tiers, by provider or all together; the price and a trial on a few pages tell the rest.'
		},
		economy: {
			word: 'Cheaper mode (batches)',
			text: 'Sends a job to the provider’s batch service, which answers within a day at about half the price. Kalamu collects the answers when it next opens; the app does not need to stay open meanwhile. An analysis that quotes the text, and a transcript translated line by line, are still sent at once, at the usual price, so that Kalamu can check each answer against the text.'
		},
		groundTruth: {
			word: 'Ground truth',
			text: 'A text known to be correct, against which a model’s output is measured. In Kalamu, every page you correct, or mark as reviewed without changing it, becomes the ground truth for that page.'
		},
		errorRates: {
			word: 'Character and word error rates (CER, WER)',
			text: 'The share of characters, or of words, that a model got wrong compared with the ground truth: those added, left out or replaced, divided by the length of the correct text. A character error rate of 2% is about one character wrong in fifty. Kalamu counts them only on the pages you reviewed, so they show the errors you caught, not the ones you missed. In a transcript they count the words said, not the times or the speakers’ names. A comparison made from a finished job is measured against the pages you had corrected or reviewed in that job, frozen when the comparison was made: a later correction does not change it.'
		},
		agreement: {
			word: 'Agreement between models (kappa)',
			text: 'How often two models given the same documents gave the same answers to an analysis. For a choice from a list, Kalamu shows the share of documents where both chose the same value, and Cohen’s kappa, which sets aside the agreement expected by chance: two models that nearly always answer “Neutral” agree often without that saying much. A kappa of 1 is full agreement, 0 no better than chance. For a list of names or themes, it shows how many of the names either found both found. A job’s page shows it when the job compares models on an analysis; the answers compared are the models’ own, before your corrections.'
		},
		hallucination: {
			word: 'Hallucination',
			text: 'Text a model writes that is not in the source: a plausible word where the page is illegible, a sentence nobody spoke, a name an analysis supplies from elsewhere. Fluent output is no evidence of accuracy. Checking a sample against the source, as the review allows, is the safeguard.'
		},
		provenance: {
			word: 'Provenance',
			text: 'The record of how a result was made. Beside every output Kalamu writes a provenance.json file with the model and its exact version, the prompt, the settings each request carried, dates, costs, which pages were corrected or reviewed and, for a project’s document, its title and the description of its source, so the method can be described and repeated.'
		},
		machineReadable: {
			word: 'Machine-readable',
			text: 'In a form other software can process without a person reading it. JSON and CSV are machine-readable; a Word document much less so, and a scan not at all. Choose them when results will be counted, searched or imported into a database.'
		},
		openModels: {
			word: 'Open models (open weights)',
			text: 'Models whose makers publish the model itself, its weights, for anyone to download and run: Whisper, Google’s Gemma, the OCR and search-by-meaning models in Settings › Offline models, and most models Ollama serves. Run on your own computer or on a server of your own, they send nothing to a company and bill nothing, and they work without an internet connection once downloaded. Those small enough for a laptop are slower and weaker than the large cloud models, and can miss or invent text, so check what they write. “Open” varies: the weights are published, rarely the texts they were trained on, and each model comes with its own licence.'
		},
		ownServer: {
			word: 'Server of your own (Ollama)',
			text: 'A computer that runs models for you or your institution rather than for a company: Ollama on this computer or another in your office, or a service your university or computing centre offers its members, at an address that speaks like OpenAI’s. Add one in Settings › Ollama and other servers. Kalamu tries each of its models with three small requests (an answer, a picture read, a form filled) and offers it only for what it did. Your files go only to that server, and no provider bills the work; a key, when the server asks for one, is kept in the system’s keychain. A server elsewhere on the network is not this computer: a project kept on this computer uses only one at an address on this computer, never one you said leads to another computer.'
		},
		iiif: {
			word: 'IIIF (digital libraries)',
			text: 'IIIF (International Image Interoperability Framework) is a common way for digital libraries, archives and museums to serve their images. Each volume is described by a manifest: a small file at an address of its own, listing the volume’s pages and their images, and what the library says of it, such as its title and rights. Paste that address in Add from a digital library (IIIF), in New job or a project, and Kalamu lists the pages, then fetches those you choose into its data folder, as one document. The library sees what you fetch, as when you visit its site; none of your files is sent. Its rights statement says how the images may be used.'
		},
		meaning: {
			word: 'Search by meaning (embeddings)',
			text: 'A search that finds passages close in meaning to a question, even written in other words or another language. A model of a particular kind, an embedding model, turns each passage of a project’s corrected text into a list of numbers once, when you prepare the project, and each question you type; the passages whose numbers lie closest to the question’s come first. A cloud model is sent the text and your questions, once you agree, and bills them in tokens; the model in Settings › Offline models sends nothing. The numbers are kept in Kalamu’s data folder: lost, they cost only preparing again. Close is not the same as relevant, and the model can miss what a search by words finds. Reached in a project’s Search, under Meaning.'
		},
		pseudonym: {
			word: 'Pseudonymised copy',
			text: 'A copy of a document’s text in which the names you gave a replacement in the project’s dictionary, under Pseudonyms, are replaced wherever the text writes them as the dictionary does. The document, its text and your corrections stay as they are. It is not anonymous: Kalamu does not find a name written another way, a name the dictionary does not hold, or details that point to someone without naming them, such as a job, a village or a date. Read a copy whole before you share it, and keep the replacement table, which links every pseudonym to the real name, apart from it.'
		},
		keptHere: {
			word: 'Kept on this computer',
			text: 'A project locked so that its documents are read only by engines on this computer: Tesseract, Whisper, the models Kalamu downloads, and a server of your own at an address on this computer, unless you said that address leads to another computer. Set it with Keep on this computer, on the project’s page. New job, workflows, the dictionary’s proposals, the review and the search by meaning then offer nothing else, and Kalamu refuses any other, so a cloud model cannot be chosen by mistake. Lift the lock to let the documents be sent again once a model elsewhere is chosen.'
		}
	},
	formats: {
		txt: 'Plain text, readable anywhere and the simplest to search or put into other tools. A marker shows where each page starts.',
		markdown:
			'Text with light marks for headings and lists, readable as it is and well suited to note-taking tools such as Obsidian.',
		docx: 'A Word document with a heading for each page, to read, annotate or share with colleagues who work in Word.',
		json: 'Every page, segment, answer or entry with its details, machine-readable, for scripts and databases.',
		xlsx: 'A spreadsheet with one row per page, segment, document or entry (an analysis has a column per field) that opens with a double click in Excel, LibreOffice or Numbers, whatever their language. Every cell is text, exactly as written. Choose it to read, sort or filter results in a spreadsheet.',
		csv: 'The same table as plain text with commas, for R, Python, statistics software or a database import. Excel set to French or German may show it all in one column: open the .xlsx instead.',
		srt: 'Subtitles with their times, for video players and editing software.',
		vtt: 'Subtitles for the web (WebVTT), as web video players use them.',
		searchable_pdf:
			'The original PDF with an invisible text layer, so it can be searched and its text copied. Only from models that report where text sits on the page: Tesseract, Mistral OCR, LightOnOCR-3 and Soma-1X Lite.',
		alto: 'Each page’s text with where every block, line and word sits, in the ALTO standard that digital libraries, eScriptorium and Transkribus read. Only from models that report where text sits on the page: Tesseract places each word; Mistral OCR, LightOnOCR-3 and Soma-1X Lite place paragraphs, whose lines and words are then estimated. Corrections keep their words’ places.',
		page_xml:
			'Each page’s text in a file of its own (name.p0001.page.xml), with where every region, line and word sits, in the PAGE format that Transkribus, eScriptorium and Aletheia read. Only from models that report where text sits on the page: Tesseract places each word; Mistral OCR, LightOnOCR-3 and Soma-1X Lite place blocks, whose lines are then estimated and marked as such. Corrections keep their words’ places.',
		tei: 'The text in TEI P5, the standard of scholarly editions, to go on encoding in Oxygen, FairCopy or TEI Publisher: its pages, paragraphs and lines, or its turns with who speaks and when, and a header with the source as you describe it, the model and what you reviewed. Made by rule, with no model called and nothing guessed.',
		bibtex:
			'The references read from a bibliography, for LaTeX, Zotero or JabRef: an entry for each, with a citation key that stays the same from one export to the next. Only for the works a publication cites; the ones you leave out are not in it.',
		ris: 'The same references for Zotero, EndNote, Mendeley and most library catalogues.',
		csl_json:
			'The same references for Zotero, Pandoc and tools that write citations in a chosen style. Of the three, it keeps the most.',
		provenance: 'Always written beside the results: how they were made (see Provenance).'
	}
};

export const report = {
	/** Bugs and feedback; also the way Store policy 11.16 asks for to flag harmful output,
	 * which the note names so a reviewer finds it. */
	link: 'Report a problem',
	review: 'Report a problem',
	note: 'A bug, an idea, or offensive output from a model: tell us on GitHub. It opens in your browser; Kalamu sends nothing, so share only what is safe to make public.'
};

/** Settings › About: one zip of the logs and how Kalamu is set up, to attach to a report
 * (#289). Rust decides what goes in; the dialog lists it before saving. */
export const diagnostics = {
	button: 'Save a diagnostics file…',
	title: 'Save a diagnostics file',
	lede: 'One zip file to attach to a bug report, so that what went wrong can be found. Kalamu does not send it: you choose where it is saved, and you can open it to see what it holds.',
	reading: 'Gathering what the file will hold…',
	inFile: 'In the file',
	parts: {
		readme: 'What each file is, in English',
		about:
			'The versions of Kalamu, the system, the webview, FFmpeg, llama.cpp and Tesseract, the offline models installed, the graphics processors found and the one chosen',
		settings: 'Your settings, without the folders you chose',
		log: (day: string) => `The log of ${day}`,
		panic: 'What Kalamu wrote when it crashed'
	},
	never:
		'Never in the file: your documents or any text read from them, your prompts and the answers, your API keys, your user name, or the names and addresses of your own servers. Every path keeps only its last two parts.',
	size: (size: string) => `The file will take ${size}.`,
	bytes: (bytes: number) =>
		bytes < 1e6 ? `${Math.max(1, Math.round(bytes / 1e3))} KB` : `${(bytes / 1e6).toFixed(1)} MB`,
	saveButton: 'Save…',
	cancel: 'Cancel',
	close: 'Close',
	saving: 'Saving the file…',
	saved: (path: string) => `Saved to ${path}. Attach it to your report on GitHub.`,
	show: {
		windows: 'Show in File Explorer',
		macos: 'Show in Finder',
		linux: 'Show in File Manager'
	},
	fileType: 'Zip archive'
};

/** A failure nobody expected: a screen that broke as it was drawn, or an error no code
 * caught. Both are written to the log. */
export const unexpected = {
	screenTitle: 'This screen stopped working',
	screenBody:
		'Something went wrong in Kalamu while showing it. Everything you saved is kept, and running jobs carry on. Go back, or choose another screen in the sidebar.',
	back: 'Go back',
	reload: 'Reload the window',
	/** In the failure toast, once for a burst of them. */
	message:
		'Something went wrong in Kalamu. Everything you saved is kept. If the screen looks wrong, open it again from the sidebar.',
	/** The start-up failure, tried again. */
	retry: 'Try again'
};

export const support = {
	title: 'Support development',
	/** Says plainly that paying changes nothing in the app. */
	/** `{author}` is a link to the author's page. */
	note: 'Kalamu is a project by {author} (University of Bayreuth). If it is useful to you, you can help fund its development. Supporting is entirely optional and does not unlock additional features.',
	link: 'Buy me a coffee'
};
