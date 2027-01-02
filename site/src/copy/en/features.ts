import { chapter, page } from '../../paths.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'en', anchor);

/** A feature: its name, what it does, and the page that explains it. */
export type Feature = [name: string, text: string, href: string];

export interface FeaturePart {
	id: string;
	/** In the list at the top of the page. */
	short: string;
	heading: string;
	lede: string;
	features: Feature[];
}

const parts: FeaturePart[] = [
	{
		id: 'sources',
		short: 'Sources',
		heading: 'Bring in your sources',
		lede: 'Your files stay where they are and are never changed.',
		features: [
			[
				'Scans and photographs',
				'PDF, JPEG, PNG, TIFF, WebP and HEIC, one by one or a whole folder at once.',
				guide('prepare-files')
			],
			[
				'Volumes in a digital library',
				'Paste the address of an IIIF manifest from Gallica, the Internet Archive or another library. Kalamu fetches the pages, with the rights and the description the library gives.',
				guide('prepare-files', 'a-volume-from-a-digital-library')
			],
			[
				'Recordings and videos',
				'MP3, M4A, WAV, MP4, MOV and other common formats, and public YouTube videos by their link.',
				guide('transcribe')
			],
			[
				'Texts you already have',
				'Word, LibreOffice, RTF, EPUB, saved web pages, plain text, Markdown and CSV files, or the text inside a PDF.',
				guide('tasks')
			],
			[
				'Transcripts you already have',
				'Subtitle files (SRT or WebVTT), taken with their times and speakers. The recording can be paired with them, to hear each line, and no model is needed.',
				guide('transcribe', 'import-a-transcript-you-already-have')
			],
			[
				'PAGE XML and ALTO XML extractions',
				'Existing OCR or HTR from eScriptorium, Transkribus or digital libraries, imported offline with their regions and reading order. Pair scans or a PDF now or later for overlays and searchable PDFs.',
				guide('extract-text', 'import-page-alto-xml')
			],
			[
				'Photographs to put right',
				'Turn a page, crop what lies around it, or cut an open book in two, for one photograph or the whole folder.',
				guide('prepare-files', 'turning-or-cropping-a-photo')
			],
			[
				'Problems found before you pay',
				'Two pages on one scan, low resolution, a page that leans or lies on its side, the same page photographed twice, a recording too quiet.',
				guide('prepare-files', 'what-kalamu-checks-for-you')
			],
			[
				'Folios, not file names',
				'A folder of photographs becomes one document whose pages are called <i>f. 12v</i> or <i>p. iii</i>, from the review to the exported files.',
				guide('prepare-files', 'naming-the-pages-of-a-document-of-photos')
			]
		]
	},
	{
		id: 'reading',
		short: 'Reading',
		heading: 'Read and transcribe',
		lede: 'With a model from Google, OpenAI, Anthropic or Mistral, one on your own computer, or one your institution hosts.',
		features: [
			[
				'Print, typescript, newspapers',
				'Columns, tables and worn type. Lines kept as they stand on the page, or joined into paragraphs.',
				page('newspapers', 'en')
			],
			[
				'Handwriting',
				'Letters, diaries and registers. Give a difficult hand to two models and see where they differ.',
				page('handwriting', 'en')
			],
			[
				'Models for a single script',
				'Printed Arabic and Urdu, older Hebrew print, handwritten German: a model made for each, on your computer.',
				guide('offline', 'models-for-one-script')
			],
			[
				'Languages of Africa',
				'Recordings in Mooré, Dioula, Fon, Hausa, Yoruba, Wolof and many others written down by Omnilingual ASR, as a draft to correct; pages read by Soma-1X Lite, trained for ten of them; and texts translated by Sunflower 9B, trained for 67: all on your computer.',
				guide('offline', 'recordings-in-african-languages')
			],
			[
				'Languages of Central Asia',
				'Recordings in Kazakh, Kyrgyz, Uzbek, Tajik and Turkmen, and print in these, in Uyghur, Mongolian and Pashto, on your computer.',
				guide('offline', 'languages-of-the-speech-models')
			],
			[
				'Interviews and recordings',
				'Who speaks and when, without the silences, with names and words spelled your way.',
				page('interviews', 'en')
			],
			[
				'YouTube videos',
				'What is said, what the picture shows, or a summary with its times.',
				guide('transcribe', 'youtube-videos')
			],
			[
				'Articles that run over the page',
				'Several pages can be read together, then set back page by page for you to check.',
				guide('extract-text', 'one-page-at-a-time-or-several')
			],
			[
				'Three pages first',
				'Try a sample of a long document, with one model or two, then run the rest.',
				guide('first-job', 'what-to-do-next')
			]
		]
	},
	{
		id: 'checking',
		short: 'Checking',
		heading: 'Check and correct',
		lede: 'What the model wrote is never overwritten. Your corrections are kept beside it, and the exported files use them.',
		features: [
			[
				'Source and text side by side',
				'The scan beside its text, or the player beside the transcript: choose a line to hear it.',
				guide('review')
			],
			[
				'Where models disagree',
				'Every difference is marked, to go through from the keyboard. Keep one reading, take the other or type your own.',
				guide('review', 'compare-models')
			],
			[
				'An error rate on your own pages',
				'Once you have corrected a few, each model is scored against them, in characters and in words. A project says which one reads it best, and what a page cost. Analyses have a rate of agreement, with Cohen’s kappa.',
				guide('review', 'which-model-reads-your-documents-best')
			],
			[
				'Words found on the page',
				'Choose a block of the scan to mark its words in the text, when the model has noted where they stand.',
				guide('review', 'see-where-the-words-came-from')
			],
			[
				'Letters that slipped in',
				'A Cyrillic letter in a Yoruba word looks right, and no search finds that word. Kalamu names such words above the text.',
				guide('review', 'what-can-go-wrong-and-how-kalamu-tells-you')
			],
			[
				'One passage read again',
				'Select a line, or draw a box on the scan, and have a model read only that.',
				guide('review', 'have-a-model-correct-one-passage')
			],
			[
				'What still needs you',
				'One list for the whole project: the pages that failed, were cut off, differ, or that nobody has looked at.',
				guide('projects', 'what-to-check')
			],
			[
				'A sample to vouch for the rest',
				'Pages drawn at random, with a number by which a colleague can draw the same ones.',
				guide('projects', 'review-a-sample')
			]
		]
	},
	{
		id: 'text',
		short: 'Text',
		heading: 'Work on the text',
		lede: 'Each task can start from the text you have corrected.',
		features: [
			[
				'Your questions, for every document',
				'The same questions put to each, and the answers in one table. Start from a ready-made analysis or write your own fields.',
				guide('analyse')
			],
			[
				'The themes of an interview',
				'Six ways to read it, with your own interview guide if you have one. A quotation that is not in the transcript word for word is left out.',
				guide('analyse', 'an-interview')
			],
			[
				'Articles and books',
				'The argument, sources and findings of each publication, for a literature review. Ask for the passages, and each answer stands beside the words it rests on, with their page.',
				page('literature', 'en')
			],
			[
				'Registers and directories',
				'One row per entry, in the columns you define, even when an entry runs over the page. Optional local checks flag missing cells, duplicates, numbering gaps and subtotals before export without rewriting historical irregularities.',
				guide('analyse', 'a-register-or-a-directory-as-a-table')
			],
			[
				'Photographs, posters, maps',
				'What the image shows, the text written on it, and keywords.',
				guide('ready-made-prompts', 'analysis-image-description')
			],
			[
				'Table of contents',
				'An issue, an archival file or a book divided into its items, with pages and summaries. Each can then be read, analysed or cut out on its own.',
				guide('contents')
			],
			[
				'References for Zotero',
				'The bibliography of an article, a book or a thesis read into references, each checked beside its page. For EndNote and LaTeX too.',
				guide('references')
			],
			[
				'Correction',
				'Bad OCR repaired with every change marked, and the words kept in their place on the page.',
				guide('correct')
			],
			[
				'Translation',
				'Page by page, beside the text, with your own glossary. A paragraph left out or a number changed is pointed out, and a transcript keeps its speakers and times.',
				guide('correct', 'translate-a-text')
			],
			[
				'Quick decision',
				'Closed questions, such as <i>Is this page handwritten?</i>, put to thousands of files. Each answer says how sure the model is, to keep or set aside many at once, by one question or several, with thresholds calibrated on a blind sample and inter-rater agreement (Cohen’s kappa) with a colleague.',
				guide('quick-decision')
			]
		]
	},
	{
		id: 'collection',
		short: 'Collections',
		heading: 'Study a whole collection',
		lede: 'A project keeps your sources together with everything read from them, your corrections and your notes.',
		features: [
			[
				'Collections, tags, preferred readings',
				'File a document in several places at once, and say which of its readings you rely on.',
				guide('projects', 'documents-and-collections')
			],
			[
				'What is new in its folders',
				'Open a project, and Kalamu says which files came into its folders since. You add them, and have them read as the others were.',
				guide('projects', 'add-what-is-new')
			],
			[
				'Descriptions and Zotero',
				'Repository, shelfmark, date, interviewee, consent. References exported from Zotero fill them in, citation keys included.',
				guide('describe-sources')
			],
			[
				'Which of these speak of my question?',
				'Hundreds of reports put to your research question, each with a reason and the passages. You keep it or set it aside.',
				guide('projects', 'which-of-these-speak-of-my-question')
			],
			[
				'Go on with what you kept',
				'The documents you kept, given to a saved analysis. Kalamu shows what it will read first, and records on whose decision each one went.',
				guide('projects', 'continue-with-what-you-kept')
			],
			[
				'Side by side',
				'What your analyses answered of each document, in one table. Every answer opens on the passages it rests on, and the table goes to Excel.',
				guide('projects', 'compare-documents-side-by-side')
			],
			[
				'Search by word',
				'On your computer, whatever the capitals, the accents or the vowel marks of Arabic.',
				guide('search', 'find-a-passage')
			],
			[
				'Words in context',
				'A concordance, with the frequency of a word over time and by document, and the words often beside it.',
				guide('search', 'a-word-in-context')
			],
			[
				'Search by meaning',
				'Passages on your subject in other words, in texts, images and recordings, and a map of the documents that resemble each other.',
				guide('search', 'search-by-meaning-and-the-map')
			],
			[
				'Answers that quote',
				'A question answered from the passages found. Every sentence carries words that Kalamu has checked are in the source.',
				guide('search', 'an-answer-from-the-passages-found')
			],
			[
				'Quotations checked',
				'Your draft, in Word, LibreOffice or RTF, compared with your sources, notes included, down to the page number.',
				guide('search', 'check-your-quotations')
			],
			[
				'Reused passages',
				'A reprint, an abridgement or a communiqué several papers printed, set side by side with what each one changed.',
				guide('search', 'reprints-and-reused-passages')
			],
			[
				'Timeline',
				'The years where your documents are many and those where they are few, for the whole project or for a word.',
				guide('projects', 'the-timeline')
			],
			[
				'Dictionary',
				'The spellings of a person or a place gathered under one name, with its translation.',
				guide('dictionary')
			],
			[
				'Pseudonyms',
				'A copy of each transcript with the names replaced, and a search for what could still identify someone.',
				guide('dictionary', 'pseudonyms')
			],
			[
				'Themes across interviews',
				'One table of interviews and themes, a synthesis of any theme, and a brief for the next interview.',
				guide('themes')
			],
			[
				'Memos',
				'Your own notes on a document, a theme or a quotation. No model reads them.',
				guide('themes', 'your-own-memos')
			]
		]
	},
	{
		id: 'again',
		short: 'Repeating',
		heading: 'Do it again on the next box',
		lede: 'What you have set up once can be kept, shared and cited.',
		features: [
			[
				'Pipelines',
				'The model, prompt and settings of a job under one name, to start again or to print as an appendix.',
				guide('workflows', 'pipelines-a-set-up-you-can-start-again')
			],
			[
				'Workflows',
				'Several steps in a row, with a stop wherever you want to check. Run one again, and it pays only for what changed.',
				guide('workflows', 'workflows-several-steps-and-your-check-between-them')
			],
			[
				'Prompts',
				'All of them can be read in full, changed, and shared as files.',
				guide('prompts')
			],
			[
				'Command line',
				'<code>kalamu-cli</code> does the same work from a terminal, overnight or in a script. It can also watch a folder and read each scan as it lands.',
				guide('command-line')
			]
		]
	},
	{
		id: 'control',
		short: 'Files and costs',
		heading: 'Keep hold of your files and your budget',
		lede: 'Kalamu has no server and no account. Its author never sees your files, your keys or your results.',
		features: [
			[
				'The price first',
				'An estimate before each job, a ceiling for a job or for the month, and a record of what was spent.',
				guide('costs', 'keeping-to-a-budget')
			],
			[
				'Half price, within a day',
				'For work that can wait, the cheaper mode uses the provider’s batch service.',
				guide('costs', 'three-ways-to-pay-less')
			],
			[
				'Nothing paid for twice',
				'Each answer is kept as it arrives. A job goes on in the background, and picks up where it stopped.',
				guide('around', 'follow-your-jobs')
			],
			[
				'Models on your own computer',
				'For print, handwriting, speech, analysis and search, with nothing sent and nothing to pay.',
				guide('offline')
			],
			[
				'A server of yours',
				'Ollama, LM Studio, vLLM or a service your university hosts. Kalamu tries each model before it offers it.',
				guide('other-servers')
			],
			[
				'Projects that stay here',
				'Mark a project <b>Keep on this computer</b>, and Kalamu refuses any work that would send it elsewhere.',
				guide('projects', 'keep-a-project-on-this-computer')
			],
			[
				'Keys in your system’s keychain',
				'Windows Credential Manager, the macOS Keychain or your Linux keyring. Never in a file.',
				guide('install', 'where-the-key-is-kept')
			],
			[
				'Safety copies',
				'Of your work, on this disk and in a second place that you choose.',
				guide('data')
			]
		]
	},
	{
		id: 'files',
		short: 'Results',
		heading: 'Take your results elsewhere',
		lede: 'Every file holds the text as you corrected it.',
		features: [
			[
				'To read',
				'Word, where a page’s table stays a table. Markdown, plain text.',
				guide('export', 'formats')
			],
			['To count and sort', 'Excel, CSV, JSON.', guide('export', 'tables')],
			[
				'To subtitle',
				'SRT and WebVTT, in the language spoken or in translation.',
				guide('transcribe', 'in-another-language')
			],
			[
				'To keep words in their place',
				'Searchable PDF, ALTO XML and PAGE XML, for digital libraries, Transkribus or eScriptorium.',
				guide('correct', 'keep-the-words-in-their-place')
			],
			[
				'To prepare an edition',
				'TEI XML, ready to go on encoding.',
				guide('export', 'tei-for-an-edition')
			],
			[
				'To go on coding',
				'A REFI-QDA project for NVivo, MAXQDA or ATLAS.ti.',
				guide('export', 'for-nvivo-maxqda-or-atlasti')
			],
			[
				'To cite',
				'BibTeX, RIS or CSL JSON, for Zotero, EndNote or LaTeX.',
				guide('references', 'open-them-in-zotero')
			],
			[
				'To catalogue',
				'Descriptions as Dublin Core, or in columns of your own.',
				guide('describe-sources', 'export-the-descriptions')
			],
			[
				'To account for your method',
				'A <code>provenance.json</code> beside each result: the model, the whole prompt, the settings, the date, and what you corrected.',
				guide('export', 'provenance')
			],
			[
				'To hand over',
				'A whole project in one file, for another computer or a colleague.',
				guide('project-files')
			]
		]
	}
];

export const features = {
	heading: 'What Kalamu does, from the scan to the footnote',
	lede: 'Every feature, in the order of the work. All of them are free, and each name leads to the page that explains it.',
	jump: 'Parts of this page',
	parts,

	newJob: {
		alt: 'New job in Kalamu: two files, two warnings about double pages and low resolution, the provider they will be sent to and an estimated cost of 5 cents',
		caption: 'A new job, before anything is sent: where the files will go, and what it should cost.'
	},

	workflows: {
		number: 5,
		caption: `The five workflows that come with Kalamu. Each one waits for you after its first step, so that the next works on a text you have checked. <a href="${guide('workflows', 'build-your-own')}">Building your own</a>`
	},

	get: {
		heading: 'Get Kalamu',
		lede: 'Free, in English, French and German, in a light or a dark theme, with the text as large as you need and a glossary for the words of AI.'
	}
};
