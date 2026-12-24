import { chapter, page } from '../../paths.ts';

export const home = {
	title: 'Kalamu: free app to read archives and transcribe interviews',
	description:
		'Free desktop app for Windows, Mac and Linux. It reads handwriting and print, transcribes recordings, and sets every line beside its source for you to check.',

	heading: 'Read archives, transcribe interviews, and check every line against its source.',
	lede: 'Kalamu is a free desktop app for researchers. It reads handwriting and print, transcribes recordings, then corrects, translates and analyses the text, with the AI provider you choose or entirely on your own computer.',
	download: 'Download Kalamu',
	systems: 'For Windows, macOS and Linux',

	letter: {
		scan: 'A page handwritten in French in 1755, seven words of it under a highlighter',
		firstReading: 'First reading',
		secondReading: 'Second reading',
		differ: 'The two readings differ here',
		look: 'Neither is what the page says. Type what you read there.',
		onThePage: 'That is what the page says.',
		caption: `A report on the wreck of the <i>Dodington</i> in 1755, read by one model on two days. Where its two readings differ, at least one is wrong, and you know where to look. <a href="${page('handwriting', 'en')}">How Kalamu reads handwriting</a>`
	},

	sources: {
		heading: 'Newspapers, recordings, registers',
		lede: 'Handwriting is the hardest case. Kalamu also reads print in columns, transcribes recordings and turns lists into tables. You choose the model and what to ask of it, and see what will be sent and what it should cost before anything starts.',
		newspapers: {
			heading: 'A newspaper issue, one entry per article',
			text: 'Columns, worn print and tables become text you can search and quote. A whole issue, file or book can also become a table of contents: each article with its pages and a summary, ready to be read on its own.',
			link: 'Reading print and newspapers',
			scan: 'The first page of The Daily Nebraskan, 24 May 1911, in four columns',
			entries: (n: number) => `${n} entries in this issue`,
			page: 'p.'
		},
		interviews: {
			heading: 'An interview, with who speaks and when',
			text: 'Each turn has its speaker and its time, and the recording follows the text as you check it. An analysis then draws out themes and quotations, and leaves out any quotation it cannot find word for word in the transcript.',
			link: 'Transcribing and analysing interviews',
			play: 'Play the recording',
			pause: 'Pause',
			from: (time: string) => `Play from ${time}`,
			note: 'Kalamu’s sample interview, in French, read by two synthetic voices. Choose a line to hear it.'
		},
		lists: {
			heading: 'A list, one row per entry',
			text: 'Directories, registers and cast lists become a spreadsheet in the columns you define. Every row is checked beside its page, and an entry cut by the end of a page can be put back together.',
			link: 'Making a table from a register',
			href: chapter('analyse', 'en', 'a-register-or-a-directory-as-a-table'),
			scan: 'A cast list printed in The Daily Nebraskan, 5 April 1911',
			columns: ['Role', 'Played by']
		},
		more: `It also takes <a href="${page('literature', 'en')}">articles and books</a> for a literature review, photographs and posters to describe, <a href="${chapter('transcribe', 'en')}">YouTube videos</a>, and <a href="${chapter('correct', 'en')}">texts you already have</a>, to correct or translate. To sort a box of scans before reading any of it, ask the same <a href="${chapter('quick-decision', 'en')}">closed questions</a> of every page.`
	},

	check: {
		heading: 'You have the last word',
		lede: 'A model can misread a date and sound sure of it. The review puts the source beside the text, shows where two models disagree, and keeps what you correct apart from what the model wrote.',
		screenshot:
			'Kalamu’s review: a newspaper page on the left, the text read from it on the right, with four words highlighted where two models differ',
		caption: 'The review, in Kalamu’s sample project.',
		points: [
			[
				'Two models on the same pages',
				'Go from one difference to the next with the keyboard. Take either reading, or type your own.'
			],
			[
				'Corrections kept apart',
				'The model’s text is never overwritten. The files you export use your corrections and say that you made them.'
			],
			[
				'An error rate on your own documents',
				'Once you have corrected a few pages, each model is scored against them, in characters and in words.'
			],
			[
				'Three pages first',
				'Try a sample, see what it gives and what it cost, then send the rest or change model.'
			],
			[
				'One bad passage',
				'Select a line, or draw a box on the scan, and have a model read only that again.'
			],
			[
				'What is left to check',
				'One list gathers the pages that failed, differ or wait for you. For a large collection, draw a random sample that a colleague can draw again.'
			]
		],
		link: 'Reviewing results, in the guide'
	},

	corpus: {
		heading: 'Search everything you have read',
		lede: 'A project keeps documents, readings, corrections and notes together, with dates, archival references and citation keys from Zotero. Searching by word happens on your computer and sends nothing.',
		concordance: 'Words in context',
		order: 'Order',
		caption:
			'Twelve lines for “student*”, from the first page of <i>The Daily Nebraskan</i>, 5 April 1911. In order of the word before, the law, forestry and women students stand out.',
		points: [
			['Meaning', 'Passages about your subject in other words, in texts, images and recordings.'],
			[
				'Quotations',
				'Every quotation in a Word draft checked against its source, down to the page number.'
			],
			[
				'Answers with their passages',
				'A question answered from the passages found, each sentence followed by the words it rests on.'
			],
			[
				'Timeline and map',
				'Where your documents are thick or thin over the years, and which ones resemble each other.'
			],
			[
				'Dictionary',
				'The spellings of a name gathered into one entry, translated the same way everywhere, or replaced by a pseudonym in the copy you share.'
			],
			[
				'Themes',
				'Each theme across all your interviews, with its quotations, its counter-examples and the interviews that are silent on it.'
			]
		],
		link: 'Projects, in the guide'
	},

	where: {
		heading: 'Where the work is done, and what it costs',
		lede: 'Kalamu is free, with every feature. It has no server and no account: its author never sees your files, your keys or your results.',
		columns: ['On this computer', 'With a provider', 'On a server of yours'],
		rows: [
			[
				'Models',
				'Whisper, Cohere Transcribe, Tesseract, LightOnOCR, Soma-1X Lite, Gemma and more, downloaded once',
				'Google Gemini, OpenAI, Claude or Mistral, with your own API key',
				'Ollama, LM Studio, vLLM, or the models your university hosts'
			],
			[
				'What leaves your computer',
				'Nothing',
				'The files of that job, sent straight to the provider you chose',
				'The files of that job, sent to the address you gave'
			],
			[
				'Price',
				'Free',
				'The provider’s own price, estimated before you start',
				'Free, unless its owner charges'
			],
			[
				'Suits',
				'Sensitive interviews, clean print, work without internet',
				'Difficult handwriting, long recordings, large collections',
				'Institutions with rules of their own, shared machines'
			]
		],
		kept: 'Mark a project <b>Keep on this computer</b>, and Kalamu refuses any job that would send it elsewhere.',
		prices: 'For example',
		examples: {
			pages: (model: string) => `100 pages with ${model}`,
			batch: 'The same in the cheaper mode, back within a day',
			hour: (model: string) => `One hour of interview with ${model}`,
			here: 'Anything on this computer'
		},
		checked: (date: string) => `Prices in US dollars, as the providers published them on ${date}.`,
		twice:
			'An answer already received is never paid for twice, a job stops at the ceiling you set, and one that is interrupted goes on where it stopped.',
		link: 'Costs and privacy, in the guide',
		models: 'Every model and its price'
	},

	exports: {
		heading: 'Files you can open without Kalamu',
		formats: [
			['To read and share', 'Word, Markdown, plain text'],
			['To count and sort', 'Excel, CSV, JSON'],
			['To subtitle a recording', 'SRT, WebVTT'],
			['To keep words in their place on the page', 'searchable PDF, ALTO XML, PAGE XML'],
			['To prepare an edition', 'TEI XML'],
			['To go on coding in NVivo, MAXQDA or ATLAS.ti', 'REFI-QDA project']
		],
		method: 'For your methods section',
		sentence:
			'The pages were transcribed with <i>model</i> (<i>provider</i>, <i>month and year</i>) using Kalamu <i>version</i>, with the prompt given in the appendix. <i>N</i> pages of <i>M</i> were checked against the scans and corrected by the author; the uncorrected and corrected texts are both preserved.',
		provenance:
			'Everything the sentence needs is in the <code>provenance.json</code> written beside each result: the exact model, the whole prompt, the settings, the date, and which pages you corrected and reviewed.',
		link: 'Exporting and citing, in the guide'
	},

	get: {
		heading: 'Get Kalamu',
		lede: 'Free and open source, in English and French. No account and nothing to configure: with a downloaded model you can start without a key.',
		more: 'All downloads and requirements',
		first: 'Your first job, step by step',
		repeat: `Do you work on thousands of files? Save the steps as a <a href="${chapter('workflows', 'en')}">workflow</a>, or run it from a terminal with <a href="${chapter('command-line', 'en')}"><code>kalamu-cli</code></a>.`
	},

	about: {
		name: '<i>Kalamu</i> is Swahili for pen, from the Arabic <i>qalam</i>.',
		text: `It is an independent project by <a href="https://www.frederickmadore.com/">Frédérick Madore</a>, University of Bayreuth, published under the MIT licence.`,
		cite: 'Who makes it, and how to cite it'
	}
};
