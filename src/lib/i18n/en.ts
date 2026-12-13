// The English interface. Every visible string lives here; other languages are `fr.ts` and the
// like, typed `: Messages` so a missing or extra key fails the type check, as in Live
// Translation.

/** A default field's words in another language: shown, never stored or sent to a model. */
export interface FieldText {
	label: string;
	help: string;
	/** A choice field's choices, by the English value the model answers with and Kalamu stores. */
	values?: Record<string, string>;
	/** The fields of each entry of a repeating group or of entries that quote the text, by key. */
	fields?: Record<string, FieldText>;
}

/**
 * A default prompt's text in another language, for reading only (#435): the model is always
 * sent the shipped English, and none of this is stored or sent.
 */
export interface PromptText {
	/**
	 * The fingerprint of the shipped English this translates (`promptFingerprint` in the tests):
	 * when the default's English changes, the tests fail until the translation follows it.
	 */
	from: string;
	/** The instructions (system prompt), its variables (`{languages}`) kept as written. */
	instructions: string;
	/** The request sent with each page or document. */
	request: string;
	/** A table of contents' instructions for combining the pages. */
	merge?: string;
}

/** A default prompt's name and description, and its fields by key, in another language. */
export interface PresetText {
	name: string;
	description: string;
	fields?: Record<string, FieldText>;
	prompt?: PromptText;
}

/** A size in bytes, sent as text by an error's values, as Settings words sizes. */
function diskSize(bytes: string): string {
	const n = Number(bytes);
	return n >= 1e9 ? `${(n / 1e9).toFixed(1)} GB` : `${Math.round(n / 1e6)} MB`;
}

export const en = {
	locale: { name: 'English', tag: 'en' },
	/** Languages a model lists that the system has no name for. */
	languageNames: { kea: 'Kabuverdianu', rup: 'Aromanian' } as Record<string, string>,
	/**
	 * The default prompts' names and descriptions, by id, where the interface language differs
	 * from the core's English, and their fields' labels, help and choices by field key (shown by
	 * `localiseFields`); empty here, since the core's text is English.
	 */
	presets: {} as Record<string, PresetText>,
	app: {
		name: 'Kalamu'
	},
	shell: {
		jobs: 'Jobs',
		running: 'Running',
		unfinished: 'Unfinished',
		toCheck: 'For you to check',
		finished: 'Finished',
		noJobs: 'Jobs you start appear here.',
		/** The key after the shortcut modifier (Ctrl, or ⌘ on a Mac: `platform.ts`). */
		newJobShortcut: 'N',
		/** At the sidebar's foot, once anything that runs a job offline is installed. */
		offlineReady: 'Models ready on this computer, no internet needed',
		/** The guide's link, in the first-launch welcome, the Glossary and Settings › About. */
		guideLink: 'Read the guide',
		/** This language's guide, relative to the English one (`./`): French is `fr/`. A language
		 * the guide is not written in keeps `./`. */
		guidePage: './',
		collapse: 'Hide the job list',
		expand: 'Show the job list',
		/** The first stop of Tab, shown when it has the focus: past the sidebar, to the screen. */
		skipToContent: 'Skip to main content',
		sidebarShortcut: 'B',
		settingsShortcut: ',',
		/** The menu a right click (Control-click on a Mac) opens on a job in the list. */
		jobMenu: (name: string) => `Actions for “${name}”`,
		addToProject: 'Add to a project',
		noProjects: 'No project yet. Create one under Projects.',
		addedTo: (project: string) => `Added to the project “${project}”.`,
		pauseFirst: 'Pause or cancel the job before deleting it.',
		showProjects: 'Show the projects',
		hideProjects: 'Hide the projects',
		/** Said while a finished job is dragged over the list of projects. */
		dropOnProject: 'Drop on a project to add the job to it',
		dragHint: 'Drag it onto a project in the list to add it there',
		/** The sidebar's foot: jobs paused, or cut short by a quit or a crash, to go on with. */
		toResume: 'To resume',
		resumeJob: (name: string) => `Resume “${name}”`,
		/** Under the job stopped last, the others stopped too, shown on asking. */
		resumeOthers: (n: number) => (n === 1 ? '1 more' : `${n} more`),
		/** Said politely once a job resumes from the sidebar's foot. */
		resumed: (name: string) => `“${name}” resumed.`
	},
	nav: {
		newJob: 'New job',
		projects: 'Projects',
		workflows: 'Workflows',
		jobs: 'Jobs',
		prompts: 'Prompts',
		settings: 'Settings',
		glossary: 'Glossary',
		/** Back to the screen left, in a masthead. */
		back: 'Back'
	},
	task: {
		text_extraction: 'Extract text',
		text_extractionHint: 'Printed and handwritten documents: PDF, JPEG, PNG, TIFF',
		audio_transcription: 'Transcribe audio',
		audio_transcriptionHint: 'Recordings and video files on this computer: MP3, M4A, WAV, MP4',
		youtube: 'Transcribe YouTube',
		youtubeHint: 'Public YouTube videos, from their link. Nothing is downloaded',
		analysis: 'Analyse texts',
		analysisHint:
			'Summaries, people and places, tone: you choose what to find. Texts, Word files, PDFs and earlier results',
		contents: 'Detailed table of contents',
		contentsHint:
			'Newspaper and magazine issues, archival files, books: one entry per article or item, with its pages',
		text_correction: 'Correct existing text',
		text_correctionHint:
			'Machine-read text from a digital library or a PDF, corrected page by page: TXT, Word, PDF',
		translation: 'Translate a text',
		translationHint:
			'Text you already have, from a file, a PDF or an earlier result, put into another language page by page: TXT, Word, PDF'
	},
	useText: {
		button: 'Use this text in a new job',
		short: 'Use this text',
		hint: 'Sends the text, as you corrected it, to a new job without reading the files again. Corrections you make afterwards do not reach the new job.',
		analyse: 'Analyse it',
		analyseHint: 'People and places, a summary, its tone, or fields of your own.',
		correct: 'Correct it',
		correctHint:
			'A model fixes reading errors, keeping the spelling and wording; every change is shown.',
		translate: 'Translate it',
		translateHint:
			'Into a language you choose, everything kept in order; the review shows it beside the text.',
		workflow: 'Run a workflow on it',
		workflowHint: 'Several steps one after another, from your workflows or an example.',
		interview: 'Analyse this interview',
		interviewHint:
			'Its themes, keywords and the passages worth quoting, each with who speaks and when.'
	},
	/** "Analyse this interview": one question, the model said in one line, and one button. */
	interview: {
		title: 'Analyse this interview',
		lede: 'Kalamu sends the transcript, as you corrected it, to a model, which finds its themes, keywords and the passages worth quoting. A passage is kept only if its words are found in the transcript.',
		question: 'What is your research about?',
		questionHint:
			'A sentence or two helps the model pick out what matters to your work. You can leave it empty.',
		questionPlaceholder:
			'For example: how young traders find their first customers, and the help their families give them.',
		model: (name: string, provider: string) => `Model: ${name} (${provider})`,
		cost: (usd: string) => `Estimated cost: ${usd}`,
		/** Said in place of the cost when the transcript is too long for the model chosen. */
		tooLong: (model: string, words: string, most: string) =>
			`This transcript is too long for ${model}: about ${words} words, where it reads about ${most} at once. Choose another model under More choices.`,
		more: 'More choices',
		start: 'Analyse',
		preparing: 'Getting the transcript ready…',
		jobName: (file: string) => `Interview analysis: ${file}`,
		research: 'Your research',
		researchNew: 'A new description',
		keep: 'Keep this for my next interviews',
		keptName: 'Name',
		keptHint: 'You can change or delete it in Prompts.',
		openPrompts: 'Open Prompts',
		/** Said beside the cost when the transcript is too long to be read at once. */
		inParts: (n: number) =>
			`This interview is long: it will be read in ${n} parts, then brought together.`,
		/** Under More choices: the researcher's own themes or interview guide. */
		themes: 'Your own themes or interview guide',
		themesHint:
			'Optional. One theme per line. Add a definition after a dash or colon (e.g. Land tenure — how plots are inherited or disputed). Each theme found says whether it comes from your list or from the interview, and absent themes are listed apart.',
		themesPlaceholder:
			'For example:\nFirst customers — how young traders find initial buyers\nHelp from the family\nSavings groups',
		presetLabel: 'Analysis approach',
		presetNames: {
			'analysis.interview': 'Themes and quotations',
			'analysis.interview_emic': 'Local terms and code-switching',
			'analysis.interview_interactional': 'Interactional and reflexive notes',
			'analysis.interview_life_history': 'Life history and social ties',
			'analysis.interview_focus_group': 'Group discussion and consensus',
			'analysis.quasi_identifiers': 'Check indirect identifiers'
		} as Record<string, string>,
		presetHints: {
			'analysis.interview':
				'Summary, themes (from your guide or emergent), keywords, people/places/organisations and key verbatim quotations.',
			'analysis.interview_emic':
				'Local terms, idioms and categories kept in their original language with context, plus code-switching.',
			'analysis.interview_interactional':
				'Hesitations, evasions, contradictions, interviewer framing and unexplored leads.',
			'analysis.interview_life_history':
				'Chronological turning points, biographies and kin or institutional social ties.',
			'analysis.interview_focus_group':
				'Shared premises, open disagreements, silenced voices and turns that shift the group.',
			'analysis.quasi_identifiers':
				'Spots indirect identifiers that stay even after names are replaced: professions, offices, kin links, dates or events.'
		} as Record<string, string>,
		counterReading:
			'Include a counter-reading pass (looks for tensions, counter-examples and silences against each theme)',
		pseudonymisedTitle: 'Analyse this pseudonymised copy',
		quasiIdentifiersTitle: 'Check for indirect identifiers',
		pseudonymisedLede:
			'Kalamu sends only the pseudonymised text copy shown here (without the original file path or replaced names). Replaced tokens stay as [Person 1], [Place 1], etc.'
	},
	/** "Which of these speak of my question?": a project's documents read against one question,
	 *  then filtered by the answer and kept or set aside by the researcher. */
	screening: {
		action: 'Which of these speak of my question?',
		title: 'Which of these documents speak of my question?',
		lede: 'Kalamu sends the text of each document, as you corrected it, to a model, which says whether it speaks of your question, why, and with which passages. A passage is kept only if its words are found in the document. “Unsure” is an honest answer the model may give.',
		question: 'Your research question',
		questionHint: 'In a sentence or two, as you would ask a colleague.',
		questionPlaceholder:
			'For example: what the market women asked of the town council, and how it answered, 1950 to 1960.',
		documents: (n: number) =>
			n === 1 ? '1 document will be read.' : `${n} documents will be read.`,
		noText: (titles: string, n: number) =>
			n === 1
				? `Left out, not read into text yet: ${titles}. Read it first with New job.`
				: `Left out, not read into text yet: ${titles}. Read them first with New job.`,
		undecided: (titles: string) =>
			`Left out, read more than once with no reading preferred: ${titles}. Choose one in the document first.`,
		nothing:
			'None of these documents has been read into text yet. Read them first with New job, then come back.',
		model: (name: string, provider: string) => `Model: ${name} (${provider})`,
		cost: (usd: string) => `Estimated cost: ${usd}`,
		/** Documents the model chosen cannot read even in parts: left out, the others read. */
		tooLong: (files: string, model: string, n: number) =>
			n === 1
				? `Left out, too long for ${model} even read in parts: ${files}. Another model, under More choices, may read it.`
				: `Left out, too long for ${model} even read in parts: ${files}. Another model, under More choices, may read them.`,
		more: 'More choices',
		start: 'Start',
		preparing: 'Getting the texts ready…',
		/** The filter of a project's documents by what an analysis answered. */
		filter: 'Filter by an answer',
		anyAnswer: 'Any answer',
		answerCount: (answer: string, n: number) => `${answer} (${n})`,
		group: (field: string, job: string) => `${field} · ${job}`,
		exportTable: 'Export the whole table',
		/** What the export holds, whatever answer the table is filtered by. */
		exportTableHint:
			'Every document this question was asked of, whatever its answer, as a spreadsheet and as CSV.',
		exported: 'Table exported, as a spreadsheet and as CSV.',
		/** The researcher's decision, kept as a tag of the documents. */
		keep: 'Keep',
		setAside: 'Set aside',
		keptTag: 'Kept',
		setAsideTag: 'Set aside',
		decided: (tag: string, n: number) =>
			n === 1 ? `1 document tagged “${tag}”` : `${n} documents tagged “${tag}”`,
		/** Above the answers of a long document read in parts, and a part that could not be read. */
		docReadInParts: (n: number) =>
			`This document was long: it was read in ${n} parts, then brought together.`,
		docPagesNotRead: (first: number, last: number) =>
			first === last
				? `Page ${first} could not be read: the answer leaves it out.`
				: `Pages ${first} to ${last} could not be read: the answer leaves them out.`,
		docPassagesNotRead: (first: number, last: number) =>
			`Passages ${first} to ${last} could not be read: the answer leaves them out.`,
		/** Under a document's title while the table is filtered by an answer. */
		passagesOf: (title: string) => `Passages quoted from “${title}”`,
		keepThis: (title: string) => `Keep “${title}”`,
		setAsideThis: (title: string) => `Set aside “${title}”`,
		decisionTakenOff: (tag: string) => `Tag “${tag}” taken off`,
		/** A document tagged both kept and set aside, perhaps in two interface languages. */
		decisionConflict: 'Kept and set aside: choose one',
		/** A question kept with the project, asked again of the documents added since. */
		notReadAgainst: (n: number, question: string) =>
			n === 1
				? `1 document has not been read against “${question}” yet.`
				: `${n} documents have not been read against “${question}” yet.`,
		askAgain: 'Read the new documents against this question',
		/** Documents answered in a text read again since: another reading preferred. */
		readAgainSince: (n: number, question: string) =>
			n === 1
				? `1 document was read again since it was read against “${question}”: its answer is for the earlier text.`
				: `${n} documents were read again since they were read against “${question}”: their answers are for the earlier texts.`,
		/** In place of `askAgain` when some documents were read again since. */
		askAgainAll: 'Read them against this question',
		/** Beside a question asked under two versions of its prompt, in the filter. */
		askedSince: (when: string) => `first asked ${when}`,
		/** Asked again after its prompt was edited: the answers form a group of their own. */
		promptChanged:
			'The prompt has changed since this question was asked. The new answers will be kept apart from the earlier ones, in the filter and in the exported table.'
	},
	/** The cards of an answer that quotes the text: a theme, or a passage worth quoting. */
	cited: {
		listen: 'Listen',
		listenTo: (said: string) => `Listen: ${said}`,
		showInText: 'Show in the text',
		showInTextOf: (said: string) => `Show in the text: ${said}`,
		quotes: 'Quotations',
		noQuote: 'No quotation left.',
		edit: 'Edit',
		editEntry: (title: string) => `Edit “${title}”`,
		editThis: 'Edit this entry',
		remove: 'Remove',
		removeEntry: (title: string) => `Remove “${title}”`,
		removeThis: 'Remove this entry',
		removeQuote: (start: string) => `Remove the quotation “${start}”`,
		quoteRemoved: 'Quotation removed from the answers',
		entryRemoved: (title: string) => `“${title}” removed from the answers`,
		thisRemoved: 'Entry removed from the answers',
		leftOut: (n: number) =>
			n === 1
				? '1 quotation could not be found in the text and was left out.'
				: `${n} quotations could not be found in the text and were left out.`,
		dropped: (n: number) =>
			n === 1
				? '1 entry was left out: none of its quotations was found in the text.'
				: `${n} entries were left out: none of their quotations was found in the text.`,
		/** In the editor of the other answers, where quotations are not changed. */
		inCards: 'Themes and quotations are changed in their cards, outside this editor.',
		/** Above the answers of a long interview read in parts. */
		readInParts: (n: number) =>
			`This interview was long: it was read in ${n} parts, then brought together.`,
		/** A part that could not be read, by its minutes when the transcript has times. */
		partNotRead: (from: string | null, to: string | null, first: number, last: number) =>
			from && to
				? `The part from ${from} to ${to} could not be read: its themes and quotations are missing.`
				: from
					? `The part from ${from} to the end could not be read: its themes and quotations are missing.`
					: `Turns ${first} to ${last} could not be read: their themes and quotations are missing.`,
		readAgain: 'Read it again',
		readingAgain: 'The part is being read again.',
		/** The menu of a passage selected in the transcript, and what it does. */
		addQuotation: 'Add as a quotation',
		quoteAdded: (title: string) => `Quotation added to “${title}”`,
		addedByYou: 'Added by you',
		turnsRange: (from: number, to: number) => `turns ${from}–${to}`,
		addEntry: 'Add entry',
		addEntryTo: (field: string) => `Add entry to “${field}”`,
		newEntryWithSelection: 'New entry with this passage…',
		addEntryPlaceholder: 'Theme or heading',
		addEntryDescription: 'Description or why it matters (optional)',
		entryAdded: (title: string) => `“${title}” added to the answers`
	},
	units: {
		tab: 'Items',
		lede: 'Each article, letter or item as pages of this document, to read, analyse or export on its own. The table of contents stays as it is.',
		make: 'Make items from the entries',
		makeHint:
			'One item per entry, with its title, pages and fields. The items are then yours to correct: correcting the entries afterwards does not change them.',
		made: (n: number) => (n === 1 ? '1 item made.' : `${n} items made.`),
		unknownPages: (entry: number, pages: string) =>
			`Entry ${entry} names ${pages}, which this document does not have.`,
		unreadPages: (entry: number, pages: string) =>
			`The pages of entry ${entry} (“${pages}”) could not be read: give the item its pages.`,
		count: (n: number) => (n === 1 ? '1 item' : `${n} items`),
		selected: (n: number, total: number) => `${n} of ${total} selected`,
		select: (title: string) => `Select “${title}”`,
		selectAll: 'Select all the items',
		untitled: 'Untitled',
		noPages: 'No pages yet',
		shares: (page: string, titles: string) => `${page} also holds ${titles}.`,
		precision:
			'An item is made of whole pages: where two share a page, each takes all of it, and a model reading one also sees the other.',
		title: 'Title',
		pages: 'Pages',
		pagesHint: 'In reading order, as this document numbers them: 1, 3-5, 8 (left).',
		/** How a list of pages names a page's halves: "8 (left)". */
		halves: { left: 'left', right: 'right' },
		edit: 'Correct',
		editItem: (title: string) => `Correct “${title}”`,
		save: 'Save',
		cancel: 'Cancel',
		add: 'Add an item',
		remove: 'Remove',
		removeItem: (title: string) => `Remove “${title}”`,
		joinNext: 'Join with the next',
		joinHint: 'The next item’s pages are added after these: an article and its continuation.',
		split: 'Split',
		splitHint: 'Two items an entry took for one: the second starts at the page chosen.',
		splitAt: (page: string) => `${page} onwards`,
		extract: 'Extract the text',
		extractHint: 'A new job reads only the selected items’ pages, each item as a file of its own.',
		analyse: 'Analyse',
		analyseHint: 'A new analysis reads each selected item’s pages as one document.',
		export: 'Export',
		exportHint:
			'Each selected item’s pages as a PDF in a folder you choose, with a list of the items as an Excel spreadsheet, a CSV and JSON.',
		exported: (n: number) => (n === 1 ? '1 file written.' : `${n} files written.`),
		pdfOnly: 'Only a PDF’s items can be read or exported on their own for now.',
		notCombined: 'Items are made from the combined entries: run the job to the end first.'
	},
	workflows: {
		title: 'Workflows',
		lede: 'Pipelines run one after another on the same files: extract the text, check it, then analyse it.',
		newWorkflow: 'New workflow',
		import: 'Import a workflow',
		imported: (name: string) => `Imported “${name}” with its prompts.`,
		saved: 'Saved workflows',
		empty: 'No workflow saved yet. Start from an example below, or build one from your pipelines.',
		steps: (n: number) => (n === 1 ? '1 step' : `${n} steps`),
		version: (n: number) => `version ${n}`,
		runs: 'Runs',
		noRuns: 'Workflows you run appear here, with each step’s job.',
		started: (when: string) => `Started ${when}`,
		back: 'All workflows',
		name: 'Name of the workflow',
		stepsTitle: 'Steps',
		noSteps:
			'Add a first step: a prompt, as Kalamu ships it or as you wrote it, or one of your saved pipelines.',
		addStep: 'Add a step',
		addStepHint: 'Choose a prompt or a pipeline',
		fromPipelines: 'Your pipelines',
		fromPrompts: (task: string) => `Prompts · ${task}`,
		prompt: 'Prompt',
		promptMissing: 'A prompt no longer listed',
		language: 'Translate into',
		languageNone: 'Choose a language',
		saveNeedsStep: 'Add a step to save the workflow',
		stepNumber: (n: number) => `Step ${n}`,
		reads: 'Works on',
		readsFiles: 'The files or text you run it on',
		readsStep: (n: number, name: string) =>
			`The text from step ${n} (${name}), as you corrected it`,
		review: 'Let me check the results before going on',
		reviewHint:
			'Kalamu waits while you check and correct them in the review, and goes on when you press Continue.',
		moveUp: (n: number) => `Move step ${n} up`,
		moveDown: (n: number) => `Move step ${n} down`,
		remove: (n: number) => `Remove step ${n}`,
		save: 'Save',
		savedAs: (name: string, version: number) => `Saved “${name}”, version ${version}.`,
		savedNote:
			'Saving makes a new version. Runs already started keep the steps and prompts they started with.',
		duplicate: 'Duplicate',
		copyName: (name: string) => `${name} (copy)`,
		export: 'Export',
		exported: (file: string) =>
			`Written to ${file}, with a Markdown record beside it. No keys, files or folders are included.`,
		delete: 'Delete',
		deleteConfirm: (name: string) =>
			`Delete the workflow “${name}”? Its runs and their jobs are kept.`,
		run: 'Run on files',
		runTitle: 'Run this workflow',
		chooseFiles: 'Choose files',
		files: (n: number) => (n === 1 ? '1 file' : `${n} files`),
		runName: 'Name of the run',
		unsaved: 'Save the workflow before running it.',
		sends: 'What each step sends',
		sendsFiles: (provider: string) => `the files, to ${provider}`,
		sendsText: (n: number, provider: string) => `the text of step ${n}, to ${provider}`,
		offline: 'stays on this computer',
		costKnown: (usd: string) => `about ${usd}`,
		costLater: (n: number) => `known once step ${n} has read the files`,
		costUnknown: 'cost unknown',
		cloudAfterOffline:
			'A step reads on this computer, and a later one sends its text off it, to a cloud provider or a server on the network. Remove the later step if the material must stay on this computer.',
		start: 'Start',
		fromProject: (name: string) => `Its jobs join the project “${name}”.`,
		onText: (files: string) =>
			`Runs on the text already read, as you corrected it: ${files}. Choose a workflow that starts by correcting or analysing.`,
		notOnText: 'starts from scans or recordings',
		runOf: (name: string, version: number) => (version > 0 ? `${name}, version ${version}` : name),
		diagram: {
			title: 'How the steps follow each other',
			replay: 'Play again',
			files: 'Your files',
			check: 'You check',
			checkNote: 'then press Continue',
			written: 'Results saved'
		},
		examplesTitle: 'Start from an example',
		useExample: 'Use this example',
		examplesHint:
			'Each example uses the models you have keys for. Open one, adjust it if you like, save it, then run it on your files.',
		examples: {
			letters: {
				name: 'Letters: read, check, then people and places',
				about: 'Scanned letters or reports, their text checked before names are listed.',
				steps: ['Read the text', 'People, places and organisations']
			},
			interviews: {
				name: 'Interviews: transcribe, check, then summarise',
				about: 'Recordings transcribed, the transcript corrected, then summarised for research.',
				steps: ['Transcribe the interview', 'Summary and keywords']
			},
			library: {
				name: 'Digital library text: correct, then summarise',
				about: 'Machine-read text from a digital library, corrected, then summarised.',
				steps: ['Correct the text', 'Summary and keywords']
			},
			translated: {
				name: 'Documents in another language: read, check, translate, then summarise',
				about:
					'Scanned documents read and checked, translated into the language you choose, then summarised from the translation.',
				steps: ['Read the text', 'Translate the text', 'Summary and keywords']
			}
		},
		stepState: {
			waiting: 'Waiting',
			running: 'Running',
			paused: 'Not started',
			review: 'Ready for you to check',
			attention: 'Some pages not read',
			done: 'Done',
			done_with_errors: 'Done with errors',
			cancelled: 'Cancelled',
			blocked: 'Cannot start',
			failed: 'Could not start'
		},
		runStatus: {
			running: 'Running',
			needs_you: 'Waiting for you',
			finished: 'Finished',
			stopped: 'Stopped'
		},
		waitingFor: (n: number) => `Starts when step ${n} is done.`,
		reviewNotice:
			'Review and correct its results, then continue: the next steps read the text as you leave it.',
		attentionNotice:
			'Some pieces could not be read. Retry them on the job’s page, or continue with what was read: the pieces left out are named in the provenance.',
		pausedNotice: 'Its job is not running. Open it to start or resume it.',
		blockedNotice: 'The step it reads was cancelled, deleted or could not start.',
		failedNotice: (reason: string) => `It could not start: ${reason}`,
		continue: 'Continue',
		continueAnyway: 'Continue with what was read',
		openJob: 'Open the job',
		openReview: 'Review',
		approved: (when: string) => `Continued ${when}`,
		approvedPartial: (when: string) => `Continued ${when} with the pieces read`,
		cancel: 'Stop the run',
		cancelConfirm:
			'Stop this run? Running steps are cancelled and no further step starts. What was read is kept.',
		forget: 'Remove from this list',
		forgetConfirm: 'Remove this run from the list? Its jobs and their results are kept.',
		banner: {
			step: (n: number, of: number, run: string) => `Step ${n} of ${of} in “${run}”.`,
			review: (next: string) =>
				`When you have checked and corrected the text, press Continue: ${next} will then read it as you left it.`,
			attention: (next: string) =>
				`Some pages could not be read. Retry them, or continue: ${next} will read the pages that were.`,
			next: (next: string) => `Then: ${next}, once this job is done.`,
			nextAfterCheck: (next: string) => `Then: ${next}, once you have checked the text.`,
			see: 'See the workflow'
		},
		notify: {
			review: 'ready for you to check, then press Continue',
			attention: 'some pages were not read; retry them or continue'
		}
	},
	dictionary: {
		title: 'Dictionary',
		lede: 'The names and terms your analyses listed, field by field. Gather the spellings of one person, place or term into an entry under the label you prefer. The analyses’ answers stay as the models gave them.',
		coverage: (read: number, total: number) =>
			`Gathered from the analyses of ${read} of ${total === 1 ? '1 document' : `${total} documents`}.`,
		empty:
			'No analysis of these documents lists names yet. Run an analysis with a list field, such as “People, places and organisations”, on the project’s documents.',
		field: 'Field',
		fieldCount: (label: string, rows: number, toReview: number) =>
			`${label} (${rows}${toReview > 0 ? `, ${toReview} to review` : ''})`,
		scope: 'Documents',
		wholeProject: 'The whole project',
		search: 'Find a name',
		show: 'Show',
		filter: {
			all: 'All',
			to_review: 'To review',
			similar: 'Possible variants',
			reviewed: 'Reviewed',
			unseen: 'No longer found'
		},
		noMatch: 'Nothing matches.',
		columnLabel: 'Entry',
		columnDocuments: 'Documents',
		columnAgreement: 'Listed by',
		columnStatus: 'Status',
		agreement: (listed: number, read: number) =>
			`${listed} of ${read === 1 ? '1 result' : `${read} results`}`,
		agreementHint:
			'How many of the results that read these documents listed it. Two models listing a name is agreement, not a second mention.',
		reviewed: 'Reviewed',
		toReview: 'To review',
		unseen: 'No longer found',
		unseenHint:
			'None of its forms is listed by the analyses any longer: a job was deleted, or its answers corrected. The entry is kept.',
		similar: 'Possibly the same as',
		similarHint:
			'Spelled alike once capitals, accents, punctuation and word order are set aside. Only you decide whether they are one.',
		selectSimilar: 'Select them together',
		apart: 'Kept apart from',
		withdraw: (label: string) => `No longer keep apart from ${label}`,
		selected: (n: number) => (n === 1 ? '1 selected' : `${n} selected`),
		clearSelection: 'Clear',
		selectAll: 'Select all shown',
		select: (label: string) => `Select ${label}`,
		merge: 'Merge into one entry',
		mergeLabel: 'Label of the entry',
		mergeConfirm: 'Merge',
		markReviewed: 'Mark reviewed',
		markToReview: 'Mark to review',
		keepApart: 'Keep apart',
		keepApartHint: 'Two different people, places or terms, however alike they look.',
		details: (label: string) => `Details of ${label}`,
		forms: 'Forms as written',
		formDocuments: (n: number) => (n === 1 ? '1 document' : `${n} documents`),
		takeOut: (form: string) => `Take “${form}” out of this entry`,
		rename: 'Rename',
		label: 'Label',
		save: 'Save',
		cancel: 'Cancel',
		evidence: 'Where it was found',
		/** A spelling the researcher wrote in a corrected answer, not the model. */
		byHand: 'added or renamed by you',
		noEvidence: 'No result lists it any longer.',
		openReview: 'Open the review',
		export: 'Export',
		exported:
			'The dictionary was saved as JSON, with every form found beside it as an Excel spreadsheet and a CSV.',
		fileName: (project: string) => `${project} dictionary`,
		proposals: {
			title: 'Proposed merges',
			ask: 'Ask a model to propose merges',
			plan: (field: string, rows: number, groups: number) =>
				groups === 1
					? `All ${rows} rows of ${field} are sent in one request, with their spellings, the titles of up to three documents naming each, and the pairs you kept apart.`
					: `The ${rows} rows of ${field} are too many for one request: they are sent in ${groups} requests. First in alphabetical order with accents set aside, about 100,000 tokens at a time, each request sharing a tenth of its rows with the next. Then, so that names far apart in the alphabet are compared too, the rows that share a word or initials or sound alike, such as “Ouédraogo, Moussa” and “Moussa Ouédraogo”. Each row goes with its spellings, the titles of up to three documents naming it, and the pairs you kept apart.`,
			prompt: 'See or edit the prompt',
			sends: (provider: string) =>
				`Sent to ${provider} with your key, as an analysis job of its own: its cost and answers are in Jobs. Nothing is merged until you accept it.`,
			/** The same, for a model on this computer: nothing is sent, no key is used. */
			sendsHere: (provider: string) =>
				`Read on this computer by ${provider}, as an analysis job of its own: its answers are in Jobs. Nothing is sent, and nothing is merged until you accept it.`,
			noKey: (provider: string) => `Add a key for ${provider} in Settings first.`,
			economy: 'Cheaper mode: half price, answered within a day',
			cost: (usd: string) => `About ${usd}.`,
			costUnknown: 'The cost could not be estimated.',
			start: 'Send',
			jobName: (field: string) => `Dictionary: merges in ${field}`,
			request: (status: string, answered: number, groups: number, open: number, date: string) =>
				`Asked on ${date}: ${status.toLowerCase()}, ${answered} of ${groups === 1 ? '1 group' : `${groups} groups`} answered, ${open === 1 ? '1 proposal' : `${open} proposals`} open.`,
			unknown: (n: number) =>
				n === 1
					? '1 reference to an unknown row, left out'
					: `${n} references to unknown rows, left out`,
			openJob: 'Open the job',
			forget: 'Forget',
			forgetHint: 'Forget this request and its proposals. The job stays in Jobs.',
			none: 'No proposal left: every one was merged, turned down or kept apart, or the model found none.',
			certainty: {
				certain: 'Certain',
				likely: 'Likely',
				possible: 'Possible'
			},
			certaintyHint: 'How sure the model says it is, in its own words. It is not a probability.',
			dismiss: 'Turn down',
			dismissedCount: (n: number) => (n === 1 ? '1 turned down' : `${n} turned down`),
			takeBack: 'Take back'
		}
	},
	/** Pseudonyms (#214): replacements set in a project's dictionary, and a document's
	 *  pseudonymised copy. Never "anonymised": replacement cannot promise it. */
	pseudonyms: {
		toggle: 'Pseudonyms',
		toggleHint: 'Give names a replacement, for a copy of a text without them',
		notice:
			'Kalamu replaces only the names you give a replacement here, wherever a text writes them as the dictionary does (capitals and accents aside). It does not find a name written another way, a name the dictionary does not hold, or details that point to someone without naming them: a job, a village, a relative, a date. A pseudonymised copy is not anonymous: read it whole before you share it.',
		column: 'Replace with',
		none: 'Not replaced',
		label: 'Replacement',
		suggest: 'Suggest',
		suggestHint: 'The kind of name and the next free number. Nothing is sent.',
		save: 'Save',
		remove: 'Remove the replacement',
		/** The kind a suggestion starts with, by field; another field gives its own name. */
		kind: {
			people: 'Person',
			places: 'Place',
			organisations: 'Organisation'
		} as Record<string, string>,
		exportTable: 'Save the replacement table…',
		tableFileName: (project: string) => `${project} replacement table`,
		tableSaved:
			'Replacement table saved. It links every pseudonym to the real name: keep it apart from the copies you share.',
		copyTitle: 'Pseudonymised copy',
		copyLede:
			'A copy of this document’s text in which the names you gave a replacement in the dictionary are replaced. The document, its text and your corrections stay as they are.',
		show: 'Show the pseudonymised copy',
		hide: 'Hide the copy',
		undecided:
			'This document was read more than once. Choose the reading you rely on first (Make preferred).',
		noText: 'Nothing has been read into text from this document yet.',
		foundTitle: 'What was replaced',
		nothingFound: 'None of the names you gave a replacement appears in this text.',
		times: (n: number) => (n === 1 ? 'once' : `${n} times`),
		left: (n: number) => (n === 1 ? '1 left as written' : `${n} left as written`),
		textTitle: 'The copy',
		textHint:
			'Click a replaced name to leave it as written here; click it again to replace it. Kalamu keeps your choices for this text, in this computer’s job database only.',
		setAside: (n: number) =>
			n === 1
				? 'A name you had left as written is replaced again: the text or the dictionary changed since you chose. Look at the copy again.'
				: `${n} names you had left as written are replaced again: the text or the dictionary changed since you chose. Look at the copy again.`,
		leaveAsWritten: (written: string, replacement: string) =>
			`${replacement}, replacing “${written}”: leave it as written`,
		replaceAgain: (written: string, replacement: string) =>
			`“${written}”, left as written: replace it with ${replacement}`,
		voice:
			'A recording still carries the voices: shared beside this copy, it tells who is speaking.',
		export: 'Export the pseudonymised copy…',
		fileName: (title: string) => `${title} (pseudonymised)`,
		textFile: 'Text',
		exported: 'Pseudonymised copy saved.',
		analyseCopy: 'Analyse this pseudonymised copy…',
		checkIdentifiers: 'Check for indirect identifiers…'
	},
	themes: {
		tab: 'Themes',
		title: 'Themes across interviews',
		lede: 'Compare reconciled themes across every analysed interview, read all verbatim quotations behind each cell, keep analytic memos and export tables or a REFI-QDA project.',
		filter: 'Filter themes',
		filterPlaceholder: 'A theme, interlocutor or site…',
		empty:
			'No interview analysis in this project yet. Run an interview analysis on a transcript, and its themes and quotations will appear here.',
		themeColumn: 'Theme',
		casesColumn: (n: number) => (n === 1 ? '1 case' : `${n} cases`),
		quotesColumn: (n: number) => (n === 1 ? '1 quote' : `${n} quotes`),
		originGuide: 'Guide',
		originEmerged: 'Emerged',
		originMixed: 'Both',
		absentSection: 'Guide themes absent from some interviews',
		absentIn: (n: number) => (n === 1 ? 'absent from 1 interview' : `absent from ${n} interviews`),
		quotationsFor: (theme: string) => `Quotations for “${theme}”`,
		closeDrawer: 'Close',
		openReview: 'Open in review',
		exportMatrix: 'Export matrix…',
		exportQuotations: 'Export quotations…',
		exportQda: 'Export project (.qdpx)…',
		matrixFileName: (project: string) => `${project} theme matrix`,
		quotationsFileName: (project: string, theme: string | null) =>
			theme ? `${project} - ${theme}` : `${project} theme quotations`,
		qdaFileName: (project: string) => project,
		exported: 'Table saved as Excel and CSV.',
		exportedQda: 'REFI-QDA project package saved.',
		synthesise: 'Synthesise across interviews…',
		synthesising: 'Synthesising…',
		counterReading: 'Contrast and check tensions (counter-reading)',
		nextBrief: 'Prepare next interview…',
		preparingBrief: 'Preparing brief…',
		keptNotice:
			'This project is kept on this computer: select a local offline model or local server to run cross-interview AI syntheses.',
		estimateLine: (items: number, chars: string, usd: string | null, offline: boolean) =>
			offline
				? `${items} passages (${chars} chars) · Runs locally without a charge`
				: usd
					? `${items} passages (${chars} chars) · Estimated cost: ${usd}`
					: `${items} passages (${chars} chars)`,
		sendSynthesis: 'Generate verified synthesis',
		sendBrief: 'Generate preparation brief',
		uncheckedWarning: (n: number) =>
			n === 1
				? '1 sentence did not carry a verified quotation.'
				: `${n} sentences did not carry a verified quotation.`,
		leftOut: (n: number) =>
			n === 1 ? '1 unverified citation left out.' : `${n} unverified citations left out.`,
		wellCovered: 'Well covered across interviews',
		underExplored: 'Guide themes still under-explored',
		followUpProbes: 'Suggested follow-up probes',
		emergentLeads: 'Emergent leads',
		researchQuestion: 'Research question (optional)',
		guideLabel: 'Interview guide (one theme per line)',
		briefLeads: 'Unexplored leads or field notes (one per line)',
		modelLabel: 'Model'
	},
	memos: {
		title: 'Analytic memos & fieldnotes',
		empty: 'No memos here yet.',
		newMemo: 'New memo',
		titleLabel: 'Title',
		titlePlaceholder: 'Observation, working hypothesis, reflexive note…',
		bodyLabel: 'Note',
		bodyPlaceholder: 'Write your fieldwork observation or analytic memo…',
		save: 'Save memo',
		edit: 'Edit',
		delete: 'Delete',
		deleteConfirm: (title: string) => `Delete memo “${title}”?`,
		cancel: 'Cancel',
		exportAll: 'Export memos (.md)…',
		exportFileName: (project: string) => `${project} memos`,
		exported: 'Memos exported as Markdown.',
		saved: 'Memo saved.',
		deleted: 'Memo deleted.',
		noteQuotation: 'Memo on this quotation'
	},
	search: {
		title: 'Search',
		lede: 'Every passage of the project’s documents that holds your words, in the text as you corrected it, each opening where it stands. Capitals, accents and Arabic vowel marks are ignored. Nothing is sent: the search runs on this computer.',
		query: 'Words to find',
		placeholder: 'A name, an organisation, a phrase…',
		go: 'Search',
		tooShort: 'Type two letters at least.',
		mode: 'Find',
		modes: {
			phrase: 'The exact phrase',
			all_words: 'All these words',
			near: 'These words near each other'
		},
		near: 'At most',
		nearWords: 'words apart',
		quotesHint:
			'Each word is looked for in the same page or answer. Put words that belong together between quotes, and OR in capitals between two words when either will do: “mission catholique” Koupéla OR Ouagadougou.',
		orHint:
			'Write OR in capitals between two phrases to find either: mission catholique OR mission protestante.',
		ignored: (words: string) => `Left out, too short to look for: ${words}.`,
		preparing: (done: number, total: number) =>
			`Preparing the text for searching: ${done} of ${total === 1 ? '1 page or part' : `${total} pages or parts`}…`,
		scope: 'Documents',
		wholeProject: 'The whole project',
		tag: 'Tag',
		anyTag: 'Any tag',
		task: 'Results of',
		anyTask: 'Every task',
		review: 'Pages',
		reviewFilter: { any: 'All', reviewed: 'Reviewed', not_reviewed: 'Not yet reviewed' },
		results: 'Readings',
		resultChoice: { preferred: 'The preferred one, where chosen', all: 'Every reading' },
		generated: 'Also search what models wrote about them: analyses and tables of contents',
		searching:
			'Searching… The first search of a project prepares its text, which can take a moment.',
		matches: (matches: number, documents: number) =>
			`${matches === 1 ? '1 match' : `${matches} matches`} in ${documents === 1 ? '1 document' : `${documents} documents`}`,
		listedOnly: (listed: number, matches: number) =>
			`The first ${listed} of ${matches} matches are listed. Narrow the search to see the rest.`,
		none: 'Not found in the text searched.',
		coverage: (searched: number, documents: number) =>
			`Searched the text of ${searched} of ${documents === 1 ? '1 document' : `${documents} documents`}.`,
		unread: (n: number) =>
			n === 1
				? '1 document has nothing read yet of the kinds searched: its content is not searched.'
				: `${n} documents have nothing read yet of the kinds searched: their content is not searched.`,
		piecesUnread: (n: number) =>
			n === 1
				? '1 page or part of the results searched is still to read, or could not be read.'
				: `${n} pages or parts of the results searched are still to read, or could not be read.`,
		withoutPreference: (n: number) =>
			n === 1
				? '1 document has several readings and none preferred: every reading was searched.'
				: `${n} documents have several readings and none preferred: every reading was searched.`,
		absence:
			'Finding nothing does not mean the documents never mention it: only the text read and kept is searched, and a model may have misread a name.',
		preferred: 'Preferred',
		generatedResult: 'Written by a model',
		writtenByYou: 'Written by you',
		writtenByYouHint: 'You added this name to the answers, or wrote it in your own form.',
		stale: 'Out of date',
		staleHint: 'The text this analysis read has been corrected since.',
		reason: 'reason',
		open: (place: string) => `Open ${place} in the review`,
		rebuild: 'Prepare the text again',
		rebuildHint:
			'The search keeps a copy of your results’ text, prepared for searching, in Kalamu’s data folder. Preparing it again starts from your results and corrections; nothing is lost.',
		rebuilt: 'The text will be prepared again at the next search.',
		moved:
			'The words are no longer where the search found them: the text was corrected since. The search in the review shows where they are now.'
	},
	/** An answer written from the passages a search by meaning found (#323): one named control
	 * under the results, the model and what is sent, then the answer with its passages. */
	meaningAnswer: {
		open: 'Write an answer from these passages',
		openHint:
			'A model writes a few sentences from the passages found, each one tied to the passages it rests on. Nothing is sent until you press “Write the answer”.',
		title: 'An answer from the passages found',
		sentCloud: (provider: string, passages: number, documents: number, chars: string) =>
			`Sent to ${provider}: your question and the ${passages === 1 ? 'passage' : `${passages} passages`} closest to it, from ${documents === 1 ? '1 document' : `${documents} documents`}, numbered (${chars} characters). No title or file name is sent.`,
		sentServer: (server: string, host: string, passages: number, chars: string) =>
			`Sent to the server “${server}” at ${host}: your question and the ${passages === 1 ? 'passage' : `${passages} passages`} closest to it, numbered (${chars} characters). No title or file name is sent.`,
		sentOffline: (model: string) => `Written on this computer by ${model}; nothing is sent.`,
		costAbout: (usd: string) => `About ${usd}`,
		costStored: 'Asked before: the answer kept is shown again, at no cost.',
		costOffline: 'On this computer, at no cost.',
		costUnknown: 'This model has no published price.',
		noKey: (provider: string) => `Add a key for ${provider} in Settings first.`,
		notInstalled: (model: string) => `Download ${model} in Settings first.`,
		write: 'Write the answer',
		waiting: (model: string) => `Waiting for ${model}…`,
		stop: 'Stop waiting',
		stopped:
			'Stopped waiting. If the answer still comes, it is kept, and asking again costs nothing.',
		ready: 'Answer ready.',
		close: 'Close',
		heading: 'Answer',
		note: (passages: number) =>
			`Written only from the ${passages === 1 ? 'passage' : `${passages} passages`} below, not from every document of the project, nor from what the model knows. Kalamu checked that each quotation stands word for word in its passage.`,
		/** The model's own answer that the passages do not answer, named so it is not taken for
		 * Kalamu's check. */
		notAnswered: (model: string) => `${model} said the passages found do not answer this question.`,
		notAnsweredHint:
			'This does not mean the documents never speak of it: try other words, a search by words, or “Which of these speak of my question?” in the project’s documents to have every document read.',
		/** The model wrote an answer, but none of its quotations passed the word-for-word check. */
		noneChecked: (model: string) =>
			`${model} wrote an answer, but none of its quotations stands word for word in the passages, so none of it is shown.`,
		noneCheckedHint:
			'Kalamu shows only what it could check. Another model, or the question asked in other words, may give an answer that can be checked.',
		unchecked: 'Sentences that could not be checked',
		uncheckedNote:
			'The model wrote these without words that could be found in the passages. They are not part of the answer: do not rely on them.',
		leftOut: (n: number) =>
			n === 1
				? '1 quotation could not be found in the passages and was left out.'
				: `${n} quotations could not be found in the passages and were left out.`,
		passages: 'Passages sent',
		passage: (n: number) => `Passage ${n}`,
		openPassage: (n: number, place: string) => `Open passage ${n}, ${place}, in the review`,
		openQuote: (n: number) => `Open these words of passage ${n} in the review`,
		cost: (usd: string) => `Cost: ${usd}`,
		cached: 'Asked before: shown again at no cost.',
		copy: 'Copy the answer',
		copied: 'The answer and its passages are copied.',
		copyQuestion: (question: string) => `Question: ${question}`,
		copyPassages: 'Passages',
		copyNote:
			'Written by a model only from these passages, each quotation checked by Kalamu to stand in its passage.'
	},
	meaning: {
		/** The choice above the project's search between its two kinds. */
		kind: 'Search by',
		kinds: { words: 'Words', meaning: 'Meaning' },
		lede: 'Passages close in meaning to a question or a description, even when they use other words or another language, in the text read from the documents as you corrected it. A model turns each passage into numbers once, when you prepare the project, and each question you type with it. You get passages to read; an answer is written from them only when you ask for one.',
		query: 'Question or description',
		placeholder: 'Quarrels over who leads the Friday prayer…',
		go: 'Search',
		searching: 'Searching…',
		similarity: 'Similarity',
		similarityHint:
			'How close a passage is to your question as this model sees it, from −1 to 1. It is not a probability nor a mark of relevance: compare passages with each other, not with a threshold.',
		found: (listed: number, compared: number) =>
			`The ${listed === 1 ? 'closest document' : `${listed} closest documents`} of ${compared === 1 ? '1 compared' : `${compared} compared`}, closest first`,
		none: 'No passage was compared: prepare the project’s text first.',
		open: (place: string) => `Open ${place} in the review`,
		likeThis: 'Documents like this one',
		coverage: {
			compared: (compared: number, documents: number) =>
				`Compared the text of ${compared} of ${documents === 1 ? '1 document' : `${documents} documents`}.`,
			notPrepared: (n: number) =>
				n === 1
					? '1 document has text not yet prepared for this model: it was not compared.'
					: `${n} documents have text not yet prepared for this model: they were not compared.`,
			missing: (n: number) =>
				n === 1
					? '1 page or part is not prepared for this model yet.'
					: `${n} pages or parts are not prepared for this model yet.`,
			changed: (n: number) =>
				n === 1
					? '1 page or part was corrected since it was prepared: it is left out until you update.'
					: `${n} pages or parts were corrected since they were prepared: they are left out until you update.`,
			absence:
				'A passage not listed does not mean the documents never speak of it: only the text prepared is compared, and the model can miss what a word search finds.'
		},
		setup: {
			title: 'Set-up',
			show: 'Show the set-up',
			hide: 'Hide the set-up',
			noModels:
				'No model for the search by meaning is available in this copy of Kalamu yet. The search by words works as before.',
			model: 'Model',
			chooseModel: 'Choose a model…',
			local: 'On this computer: nothing is sent',
			cloud: (provider: string) => `Sent to ${provider}`,
			/** A model of a server of the researcher's own (#373). */
			/** In the list of models, a server's model beside the server it is on (#418). */
			onServer: (model: string, server: string) => `${model} (${server})`,
			serverHere: (server: string) => `On this computer, through ${server}: nothing leaves it`,
			serverAway: (server: string, host: string) => `Sent to ${server}, a server at ${host}`,
			price: (usd: string) => `${usd} per million tokens`,
			languages: { many: 'many languages', english: 'mainly English' },
			gone: 'The model chosen for this project is no longer offered. Choose another: what the old one prepared is kept until you remove it below.',
			notInstalled:
				'This model is not downloaded yet. Download it in Settings › Offline models, then come back.',
			missingKey: 'No API key is saved for this provider. Save one in Settings › API keys.',
			openOffline: 'Open Offline models',
			openKeys: 'Open API keys',
			consentTitle: (provider: string) => `Send this project’s text to ${provider}?`,
			consentBody: (provider: string) =>
				`To prepare the search by meaning, Kalamu sends the corrected text of this project’s documents to ${provider}, which turns it into numbers. Afterwards, each question you type in the search by meaning is sent to ${provider} too. What ${provider} keeps is set by its own terms. Nothing is sent until you start preparing.`,
			consentServerTitle: (server: string, host: string) =>
				`Send this project’s text to ${server} at ${host}?`,
			consentServerBody: (server: string, host: string) =>
				`To prepare the search by meaning, Kalamu sends the corrected text of this project’s documents to ${server}, a server at ${host}, which turns it into numbers. Afterwards, each question you type in the search by meaning is sent there too. The server is run by whoever set it up, under their rules, not by a company under your account. If its address changes, you are asked again. Nothing is sent until you start preparing.`,
			consentedServer: (server: string, host: string, when: string) =>
				`On ${when} you agreed to send this project’s text and questions to ${server} at ${host}.`,
			consent: 'Agree to send it',
			consented: (provider: string, when: string) =>
				`On ${when} you agreed to send this project’s text and questions to ${provider}.`,
			estimate: 'What preparing will do',
			pieces: (n: number) => (n === 1 ? '1 page or part read' : `${n} pages or parts read`),
			prepared: (n: number) => `${n} already prepared`,
			missing: (n: number) => `${n} not prepared yet`,
			changed: (n: number) =>
				n === 1 ? '1 corrected since it was prepared' : `${n} corrected since they were prepared`,
			chunks: (n: number) => (n === 1 ? '1 passage to send' : `${n} passages to send`),
			chunksLocal: (n: number) => (n === 1 ? '1 passage to prepare' : `${n} passages to prepare`),
			chars: (n: string) => `${n} characters`,
			tokens: (n: string) => `about ${n} tokens`,
			cost: (usd: string) => `about ${usd}`,
			under: (usd: string) => `less than ${usd}`,
			noPrice: 'The price of this model is not known.',
			estimateNote:
				'An estimate: the provider counts tokens its own way. What it bills is recorded as preparing goes.',
			localNote: 'On this computer: nothing is sent and nothing is billed. It can take a while.',
			skipped: (n: number) =>
				n === 1
					? '1 passage with almost no letters (a page number, a stamp) is left out.'
					: `${n} passages with almost no letters (a page number, a stamp) are left out.`,
			nothingRead: 'Nothing has been read yet in this project to prepare.',
			prepare: 'Prepare the text',
			update: 'Update',
			resume: 'Continue',
			ready: (when: string) => `Everything read is prepared. Last finished on ${when}.`,
			readyNever: 'Everything read is prepared.',
			running: (done: number, total: number) =>
				`Preparing: ${done} of ${total} ${total === 1 ? 'passage' : 'passages'}…`,
			pause: 'Pause',
			cancel: 'Cancel',
			runs: 'Preparations',
			state: {
				running: 'Running',
				paused: 'Paused',
				cancelled: 'Cancelled',
				interrupted: 'Interrupted',
				failed: 'Failed',
				done: 'Finished'
			},
			run: (chunks: number, tokens: string) =>
				`${chunks === 1 ? '1 passage' : `${chunks} passages`}, ${tokens} tokens billed`,
			spent: (usd: string) => `Recorded for this project so far, questions included: ${usd}.`,
			queries: (n: number) => (n === 1 ? '1 question asked' : `${n} questions asked`),
			kept: 'Kept on this computer',
			keptLine: (chunks: number, size: string) =>
				`${chunks === 1 ? '1 passage' : `${chunks} passages`}, ${size}`,
			inUse: 'In use',
			remove: 'Remove',
			removed: 'Removed. Preparing the text again with this model would send it again.',
			lostNote:
				'These numbers are kept in Kalamu’s data folder. Removed or lost, they cost only what preparing the text again costs: your results and corrections are not touched.',
			size: (bytes: number) =>
				bytes >= 1e9
					? `${(bytes / 1e9).toFixed(1)} GB`
					: bytes >= 1e6
						? `${(bytes / 1e6).toFixed(1)} MB`
						: `${Math.max(1, Math.round(bytes / 1e3))} kB`
		},
		map: {
			title: 'Map',
			lede: 'Each document as one point, placed by its text as the model sees it: documents close together have similar wording and subject. Positions are approximate and the axes mean nothing. A long document’s point is the average of everything in it.',
			made: (model: string, when: string) =>
				`Made with ${model}, from the text prepared on ${when}.`,
			madeNever: (model: string) => `Made with ${model}.`,
			shown: (share: string) =>
				`Its two directions show about ${share} of the differences between the documents; the list of nearest documents beside it uses all of them.`,
			placed: (placed: number, documents: number) =>
				`${placed} of ${documents === 1 ? '1 document' : `${documents} documents`} placed.`,
			unread: (n: number) => `${n} with nothing read yet.`,
			notPrepared: (n: number) => `${n} not prepared for this model yet.`,
			changed: (n: number) =>
				n === 1 ? '1 corrected since it was prepared.' : `${n} corrected since they were prepared.`,
			withoutPreference: (n: number) =>
				`${n} with several readings and none preferred: the first reading is placed.`,
			tooFew: (placed: number) =>
				`A map needs at least five documents placed, and ${placed === 0 ? 'none is' : placed === 1 ? 'only 1 is' : `only ${placed} are`}. Prepare more of the project’s text, or add documents.`,
			noModel:
				'The map is drawn from the text prepared for the search by meaning. Choose a model and prepare the text in Search, under Meaning.',
			openSetup: 'Open the search by meaning',
			groupBy: 'Group by',
			groups: { collection: 'Collection', tag: 'Tag' },
			inNone: 'In none',
			others: 'Others',
			legend: 'Legend',
			zoomIn: 'Zoom in',
			zoomOut: 'Zoom out',
			whole: 'Show the whole map',
			canvas:
				'Map of the documents. Arrow keys move from point to point, Enter opens the document, plus and minus zoom.',
			point: (title: string, group: string) => (group ? `${title}, ${group}` : title),
			documents: 'Documents placed',
			selected: 'Selected',
			nearest: 'Nearest documents',
			noneSelected:
				'Choose a point, or a document in the list, to see the documents nearest to it.',
			noNeighbours: 'No other document is placed.',
			openDocument: 'Open the document',
			chunks: (n: number) => (n === 1 ? '1 passage averaged' : `${n} passages averaged`)
		}
	},
	queue: {
		title: 'To check',
		lede: 'The pages and answers across these documents that need you, each with its reason. It is read from what Kalamu already keeps: nothing is sent to a model. Only you mark a page as reviewed; models agreeing is not a review.',
		scope: 'Documents',
		wholeProject: 'The whole project',
		selection: (n: number) => (n === 1 ? 'The selected document' : `The ${n} selected documents`),
		checkSelection: 'What to check',
		loading: 'Gathering what needs checking…',
		coverage: {
			documents: (read: number, total: number) =>
				`${read} of ${total === 1 ? '1 document' : `${total} documents`} read`,
			pieces: (processed: number, pieces: number) =>
				`${processed} of ${pieces === 1 ? '1 page or part' : `${pieces} pages or parts`} read`,
			unprocessed: (n: number) => `${n} failed or not read yet`,
			reviewed: (reviewed: number, processed: number) => `${reviewed} of ${processed} reviewed`,
			flagged: (flagged: number, unresolved: number) =>
				`${flagged} flagged, ${unresolved} still open`
		},
		coverageHint:
			'Counted over every result read below, whatever is shown. The reviewed pages are the only ones checked; flagged pages are not a sample of the whole.',
		results: 'Results read',
		resultsHint:
			'Where you chose a preferred result for a document, only it is read. Elsewhere every result is read and listed here: set aside those you do not want to check. The project keeps what you set aside for this list, and pages are drawn at random without them. A document read by several models is still one document.',
		preferred: (n: number) =>
			n === 1
				? '1 document read through its preferred result'
				: `${n} documents read through their preferred result`,
		resultChoice: (label: string, job: string, documents: number) =>
			`${label}, ${job} (${documents === 1 ? '1 document' : `${documents} documents`})`,
		show: 'Show',
		reason: {
			failed: 'Failed',
			not_read: 'Not read',
			truncated: 'Cut off',
			disagrees: 'Models disagree',
			stale: 'Input changed',
			not_reviewed: 'Not reviewed'
		},
		showResolved: 'Include reviewed',
		processing: 'Failed or not read',
		processingHint:
			'Nothing was read here, so there is nothing to check yet: retry the failed pages on the job’s page, or start the job.',
		answers: 'Answers to check',
		none: 'Nothing needs you for the reasons shown.',
		empty:
			'Nothing has been read here yet. Once a job has read these documents, this list shows the pages that failed or were cut off, that two models read differently, or that are not yet reviewed.',
		detail: {
			failed: (error: string | null) => (error ? `Failed: ${error}` : 'Failed'),
			notRead: 'Not read yet',
			neverStarted: 'Not started yet',
			truncated: 'Stopped at the model’s length limit: the end may be missing',
			truncatedFilter: 'Stopped by the provider’s filter: the end may be missing',
			truncatedOther: 'Stopped early by the provider: the end may be missing',
			truncatedRepetition: 'Stopped for repeating itself: nothing of the answer was kept',
			disagreesWords: (labels: string, words: number) =>
				`Reads differently from ${labels}: ${words === 1 ? '1 word' : `${words} words`}`,
			disagreesFields: (labels: string, fields: string) =>
				`Answers differently from ${labels}: ${fields}`,
			stale: 'Read a text that has been corrected since',
			gone: 'Read a text whose job has since been deleted',
			unitChanged: 'Read an item whose pages have changed since',
			unitGone: 'Read an item that has since been deleted',
			notReviewed: 'Not reviewed yet'
		},
		wholeResult: 'The whole result',
		preferredBadge: 'Preferred',
		reviewedBadge: 'Reviewed',
		answered: (when: string) => `Answered ${when}`,
		answeredHint: 'When the answer was stored. A new answer is reviewed afresh.',
		open: (document: string, place: string) => `Open ${document}, ${place}, in the review`,
		more: (n: number) => `Show ${n} more`,
		export: 'Export the list',
		exported: 'The list was saved as JSON, with an Excel spreadsheet and a CSV beside it.',
		fileName: (project: string) => `${project} review list`,
		sample: {
			title: 'Drawn at random',
			hint: 'Pages drawn at random from those nothing flags, to see how the rest of these documents reads. Flagged pages were picked for a problem: what you find among them says nothing of the whole.',
			size: 'Pages',
			draw: 'Draw at random',
			drawAgain: 'Draw again',
			drawAgainHint:
				'A new seed, and so other pages. The pages drawn now will no longer be marked.',
			remove: 'Remove the sample',
			summary: (drawn: number, candidates: number) =>
				`${drawn} of the ${candidates === 1 ? '1 page' : `${candidates} pages`} nothing flags`,
			seed: (seed: number) => `Seed ${seed}`,
			seedHint:
				'The same seed draws the same pages from the same documents: note it to cite this sample.',
			drawnOn: (when: string) => `drawn ${when}`,
			reviewed: (reviewed: number, drawn: number) => `${reviewed} of ${drawn} reviewed`,
			none: 'No page here is read and free of flags, so there is nothing to draw.',
			badge: 'Drawn at random',
			seedField: 'Seed',
			seedFieldHint:
				'Leave it empty for a new draw, or type the seed of a sample, read in a manifest or an article, to draw the same pages again.',
			seedInvalid: 'A seed is a number of six digits at most.'
		},
		keep: {
			action: 'Keep aside',
			label: (document: string, place: string) => `Keep aside ${document}, ${place}`,
			note: 'Note',
			notePlaceholder: 'Why, and what to do later',
			save: 'Keep aside',
			cancel: 'Cancel',
			putBack: 'Put back',
			badge: 'Kept aside',
			earlier: 'Kept aside with an earlier answer',
			earlierHint: (note: string) =>
				`The answer has changed since you kept it aside${note ? ` (“${note}”)` : ''}: this one is listed with the others.`,
			section: 'Kept aside',
			sectionHint:
				'Items you set apart for later, with your note. They stay listed and still need you: keeping an item aside resolves nothing.'
		},
		banner: {
			position: (at: number, total: number) => `${at} of ${total} to check`,
			previous: 'Previous to check',
			next: 'Next to check',
			back: 'Back to the list'
		}
	},
	projects: {
		title: 'Projects',
		lede: 'Your documents, grouped as you like, with everything read from each.',
		newProject: 'New project',
		name: 'Name',
		description: 'Description',
		descriptionHint: 'What the project is about, for you and for colleagues.',
		create: 'Create',
		cancel: 'Cancel',
		save: 'Save',
		empty:
			'No project yet. A project keeps your documents together, in collections, with every transcription, extraction and analysis made of them.',
		showArchived: 'Show archived projects',
		archived: 'Archived',
		counts: (documents: number, collections: number, jobs: number) =>
			`${documents === 1 ? '1 document' : `${documents} documents`} · ${
				collections === 1 ? '1 collection' : `${collections} collections`
			} · ${jobs === 1 ? '1 job' : `${jobs} jobs`}`,
		updated: (date: string) => `Changed ${date}`,
		back: 'Projects',
		edit: 'Edit',
		archive: 'Archive',
		restore: 'Restore',
		archivedNotice:
			'This project is archived. Nothing in it has changed; restore it to list it again.',
		/** A project kept on this computer (#282). */
		keep: 'Keep on this computer',
		lift: 'Lift the lock',
		keptBadge: 'On this computer only',
		keptNotice: (date: string) =>
			`Kept on this computer since ${date}. Its documents are read only by engines on this computer: Tesseract, Whisper, the vision and analysis models Kalamu downloads, and a server of your own at an address on this computer. New job, workflows, the dictionary’s proposals, the review and the search by meaning offer nothing else, and Kalamu refuses any other.`,
		liftConfirm: (name: string) =>
			`Lift the lock on “${name}”? Its documents could then be sent to a company’s service or to a server on the network, by you or by anyone using this computer, once a model there is chosen. What was read on this computer stays as it was. Keep it on this computer again at any time.`,
		keptChoices:
			'This project is kept on this computer: only engines on this computer are offered.',
		/** Where a job's work is asked outside the project's page: a passage or region asked
		 * from the review, a sample's next step, a workflow started. */
		keptChoicesOf: (name: string) =>
			`The project “${name}” is kept on this computer: only engines on this computer are offered.`,
		keptNone:
			'No engine on this computer can do this, and the project’s documents are sent nowhere else. A server of your own at an address on this computer may: add it in Settings › Other servers.',
		keptRestNone:
			'The sample’s model is not on this computer, so reading the rest with it is not offered.',
		keptSteps: (name: string) =>
			`The project “${name}” is kept on this computer, and a step of this workflow sends to a model off it. Change the workflow so that every step uses an engine on this computer to run it on this project’s documents.`,
		delete: 'Delete project',
		deleteConfirm: (name: string, copied: number) =>
			copied === 0
				? `Delete the project “${name}”? Its collections and documents are removed from Kalamu. The files on your computer are kept, and the jobs and their results stay under Jobs.`
				: `Delete the project “${name}”? Its collections and documents are removed from Kalamu, with ${copied === 1 ? 'the original file' : `the ${copied} original files`} Kalamu copied into its data folder when it opened the project file. Your own files elsewhere are kept, and the jobs and their results stay under Jobs, showing ${copied === 1 ? 'that file' : 'those files'} as missing.`,
		allDocuments: 'All documents',
		collections: 'Collections',
		newCollection: 'New collection',
		collectionName: 'Name of the collection',
		renameCollection: 'Rename',
		deleteCollection: 'Delete collection',
		deleteCollectionConfirm: (name: string) =>
			`Delete the collection “${name}”? Its documents stay in the project.`,
		activity: 'Activity',
		activityLede: 'The jobs that read this project’s documents, newest first.',
		noActivity:
			'No job has read these documents yet. Select documents and choose “New job with these”.',
		activityFilters: 'Filter the jobs',
		filterBy: {
			task: 'Task',
			status: 'State',
			model: 'Model',
			workflow: 'Workflow',
			period: 'Started'
		},
		anyTask: 'Any task',
		anyStatus: 'Any state',
		anyModel: 'Any model',
		anyWorkflow: 'In a workflow or not',
		period: {
			any: 'Any time',
			week: 'Past 7 days',
			month: 'Past 30 days',
			year: 'Past year'
		},
		clearFilters: 'Show all',
		noActivityMatch: 'No job matches these filters.',
		activityShown: (shown: number, total: number) =>
			shown === total ? (total === 1 ? '1 job' : `${total} jobs`) : `${shown} of ${total} jobs`,
		activityCost: (cost: string) => `${cost} spent`,
		activityUnpriced: (n: number) =>
			`${n === 1 ? '1' : n} without a price (offline or not yet answered)`,
		addFiles: 'Add files',
		addFolder: 'Add a folder',
		addedFiles: (n: number) => (n === 1 ? '1 document added' : `${n} documents added`),
		/** Over the project while files are dragged over the window. */
		dropHere: 'Drop here to add them to the project',
		removedFromCollection: (n: number, collection: string) =>
			`${n === 1 ? '1 document' : `${n} documents`} removed from “${collection}”`,
		notReadable: (n: number) =>
			n === 1
				? '1 file could not be read and was left out.'
				: `${n} files could not be read and were left out.`,
		attachJob: 'Add an existing job',
		noDocuments:
			'No documents here yet. Add files, or add a job you ran before: its results come with it, without being paid for again.',
		/** In a project with no documents yet, in place of the table: what to do first. */
		start: {
			title: 'Start by adding your documents',
			first: (files: string, folder: string, job: string) =>
				`Choose “${files}” or “${folder}” for the sources you want to read. Already ran a job on them? “${job}” brings in its results, without paying again.`,
			rest: 'Nothing else has to be filled in. The other sections fill themselves as jobs read your documents: the search, the map, what to check, the dictionary and the activity.',
			/** Above a project's search while nothing in it has been read. */
			nothingToSearch:
				'Nothing has been read in this project yet. Once a job has read its documents, their text can be searched here, by words or by meaning.'
		},
		search: 'Find a document',
		noMatch: 'No document matches.',
		sortBy: 'Sort by',
		sortTitle: 'Title',
		sortAdded: 'Date added',
		sortRun: 'Last read',
		columnTitle: 'Document',
		columnKind: 'Kind',
		columnCollections: 'Collections and tags',
		anyTag: 'Any tag',
		tagFilter: 'Tag',
		tagCount: (tag: string, n: number) => `${tag} (${n})`,
		addTag: 'Add a tag',
		addTagHint: 'A new tag, or one already used',
		tagButton: 'Tag',
		removeTag: 'Remove a tag…',
		removeTagFrom: (tag: string) => `Remove the tag ${tag}`,
		renameTag: 'Rename tag',
		renameTagTo: (tag: string) => `New name for “${tag}”`,
		tagRenamed: (n: number) => (n === 1 ? 'Renamed on 1 document.' : `Renamed on ${n} documents.`),
		describe: {
			title: 'Source and fieldwork description',
			lede: 'Archival provenance and fieldwork context, written by you and never changed by a model. A field left empty inherits the project’s shared value.',
			projectTitle: 'Shared by its documents',
			projectLede:
				'Parts of the description every document shares, such as the repository, fonds or field site. A document’s own value takes their place.',
			archivalGroup: 'Archival description',
			fieldworkGroup: 'Fieldwork and interview context',
			fields: {
				repository: 'Repository',
				fonds: 'Fonds or collection',
				series: 'Series',
				file: 'Box or folder',
				shelfmark: 'Shelfmark or call number',
				creator: 'Creator',
				date: 'Date',
				url: 'Web address',
				citation: 'Citation',
				rights: 'Rights',
				interlocutor: 'Interlocutor (or pseudonym)',
				interlocutor_role: 'Social position or role',
				site: 'Field site',
				setting: 'Setting and conditions',
				interview_languages: 'Languages spoken',
				interpreter: 'Interpreter',
				consent: 'Consent and access',
				interview_number: 'Interview number'
			},
			fromProject: 'From the project',
			save: 'Save description',
			saved: 'Description saved.',
			export: 'Export descriptions',
			exported:
				'The descriptions were saved as JSON, with an Excel spreadsheet and a CSV beside it.'
		},
		profiles: {
			title: 'Export descriptions',
			/** The file's name the save dialog suggests. */
			fileName: (project: string) => `${project} descriptions`,
			lede: 'Kalamu’s own export gives every part of each description with where it came from. A profile writes the columns you choose, in your order and under your headings, for a spreadsheet or another tool’s import. It is kept for every project and holds none of this one’s values.',
			columns: 'Columns',
			kalamu: 'Every part, with where it came from',
			newProfile: 'New profile',
			starters: {
				every: 'From every column',
				dublin_core: 'From Dublin Core terms'
			},
			import: 'Import a profile…',
			imported: (name: string) => `Profile “${name}” imported.`,
			edit: 'Edit',
			duplicate: 'Duplicate',
			copyName: (name: string) => `${name} (copy)`,
			share: 'Share…',
			shareFixed:
				'Include the fixed texts? They may belong to this project. Without them the columns stay, their texts left empty.',
			shared: 'The profile was saved as a file another Kalamu can import.',
			delete: 'Delete',
			deleteConfirm: (name: string) =>
				`Delete the profile “${name}”? Files already exported stay as they are.`,
			name: 'Name',
			heading: 'Heading',
			value: 'Value',
			fixedText: 'Text in every row',
			groups: {
				document: 'The document',
				parts: 'Its description',
				from: 'Where each part came from',
				result: 'Its result for a task',
				other: 'Other'
			},
			tasks: {
				text_extraction: 'Text extraction',
				text_correction: 'Text correction',
				translation: 'Translation',
				audio_transcription: 'Transcription',
				analysis: 'Analysis',
				contents: 'Table of contents'
			},
			resultValues: {
				status: (task: string) => `${task}: how far reviewed`,
				model: (task: string) => `${task}: model`,
				text: (task: string) => `${task}: text, as corrected`
			},
			answer: 'Analysis: an answer',
			labelled: 'Analysis: an answer, under the dictionary’s labels',
			answerKey: 'Field',
			resultHint:
				'A result’s column reads the document’s preferred result for the task, or its only one. When it has several and none is preferred, the cell is left empty: choose one on the document’s page. Under the dictionary’s labels, each name an entry gathers is written under its label, and a name no entry holds as the model gave it.',
			values: {
				document_id: 'Document id',
				title: 'Title',
				file_name: 'File name',
				path: 'Path',
				project: 'Project name',
				collections: 'Collections',
				tags: 'Tags',
				fixed: 'A fixed text'
			},
			fromPart: (part: string) => `${part}: where it came from`,
			moveUp: (n: number) => `Move column ${n} up`,
			moveDown: (n: number) => `Move column ${n} down`,
			remove: (n: number) => `Remove column ${n}`,
			addColumn: 'Add a column',
			separator: 'Between the items of a list',
			separatorHint: 'In a CSV cell; JSON keeps lists as lists.',
			missing: 'What an empty cell holds',
			missingHint: 'Nothing if left blank; JSON writes null.',
			joinLines: 'Line breaks inside a value made a space',
			problems: {
				no_name: 'Give the profile a name.',
				no_columns: 'Add at least one column.',
				unnamed: (column: number) => `Column ${column} needs a heading.`,
				bad_heading: (column: number) => `The heading of column ${column} must fit on one line.`,
				duplicate: (column: number, first: number) =>
					`Column ${column} has the same heading as column ${first}; capitals do not tell them apart.`,
				bad_separator: 'The list separator cannot be empty or hold a line break.',
				bad_value: (column: number) =>
					`Column ${column} asks for what Kalamu cannot give: a text from a task that writes one, or an answer named by its field.`
			},
			save: 'Save profile',
			saved: 'Profile saved.',
			cancel: 'Cancel',
			export: 'Export…',
			close: 'Close'
		},
		columnResults: 'Results',
		columnDate: 'Added',
		selectAll: 'Select all documents shown',
		select: (title: string) => `Select ${title}`,
		selected: (n: number) => (n === 1 ? '1 selected' : `${n} selected`),
		clearSelection: 'Clear',
		addTo: 'Add to a collection…',
		removeFromCollection: 'Remove from this collection',
		newJobWith: 'New job with these',
		workflowWith: 'Run a workflow',
		removeDocuments: 'Remove from project',
		removeDocumentsConfirm: (n: number) =>
			`Remove ${n === 1 ? 'this document' : `these ${n} documents`} from the project? The files, the jobs that read them and their results stay.`,
		missing: 'File missing',
		missingHint:
			'The file is not where it was added, or this project came from another computer without its files. Its results are kept; put the file back, or find it with Find the files… on the project’s page, to read it again.',
		sameContent: (n: number) =>
			n === 1 ? 'Same content as 1 other' : `Same content as ${n} others`,
		noResults: 'Not read yet',
		kind: {
			pdf: 'PDF',
			image: 'Image',
			audio: 'Recording',
			video: 'Video',
			text: 'Text',
			youtube: 'YouTube'
		},
		/** A task's marks in the table's Results column, in words. */
		taskResults: (task: string, n: number, reviewed: number, preferred: boolean) =>
			`${task}: ${n === 1 ? '1 result' : `${n} results`}${reviewed > 0 ? `, ${reviewed} reviewed` : ''}${preferred ? (n === 1 ? ', preferred' : ', one of them preferred') : ''}`,
		resultCount: (n: number) => (n === 1 ? '1 result' : `${n} results`),
		reviewedMark: (n: number) => (n === 1 ? '1 reviewed' : `${n} reviewed`),
		preferredMark: 'Preferred: the result relied on for this document',
		fromProject: (name: string) =>
			`Started from the project “${name}”: the job’s files become its documents, and its results theirs.`,
		linkFailed: (name: string) =>
			`The job started, but could not be added to the project “${name}”. Add it from the project with “Add an existing job”.`,
		attach: {
			title: 'Add an existing job',
			lede: 'Its results join the documents they were read from. Nothing is sent again.',
			job: 'Job',
			chooseJob: 'Choose a job',
			file: 'File',
			document: 'Document',
			newDocument: 'A new document',
			skip: 'Leave out',
			proposed: (title: string) => `${title} (the same file)`,
			sameContent: (title: string) => `${title} (same content, another file)`,
			already: (title: string) => `${title} (already added)`,
			sameContentHint:
				'Files with the same content may be copies of one item, or two items that happen to match. Choose for each.',
			confirm: 'Add',
			attached: (n: number) =>
				n === 1 ? '1 file added to the project' : `${n} files added to the project`
		},
		document: {
			back: (project: string) => project,
			source: 'Original',
			reveal: 'Show in folder',
			collections: 'Collections',
			notInCollection: 'In no collection.',
			tags: 'Tags',
			noTags: 'No tag yet. Tags are labels of your own, to find documents across collections.',
			rename: 'Rename',
			title: 'Title',
			results: 'Results',
			noResults: 'Nothing has been read from this document yet.',
			job: 'Job',
			setup: 'Model',
			progress: 'Read',
			reviewed: 'Reviewed',
			cost: 'Cost',
			preferred: 'Preferred',
			prefer: 'Make preferred',
			preferHint: 'The result you rely on for this task. A newer run never replaces it.',
			open: 'Review',
			openJob: 'Job page',
			detach: 'Untie',
			detachConfirm: 'Untie this result from the document? The job and its results stay.',
			pieces: (finished: number, total: number, failed: number) =>
				`${finished} of ${total}${failed > 0 ? `, ${failed} failed` : ''}`,
			reviewedCount: (reviewed: number, total: number, corrected: number) =>
				`${reviewed} of ${total}${corrected > 0 ? `, ${corrected} corrected` : ''}`,
			sameContentTitle: 'Same content',
			sameContentLede:
				'These documents have exactly the same content. If they are one item, merge them: their results and collections come together, and nothing is read again.',
			merge: 'Merge into this one',
			mergeConfirm: (other: string) =>
				`Merge “${other}” into this document? Its results and collections move here and it is removed.`
		}
	},
	newJob: {
		/** Empties the form kept from an earlier visit. */
		startOver: 'Start over',
		startOverHint: 'Empty the form: files, models and settings',
		then: {
			title: 'Then (optional)',
			hint: 'Once the text is read, Kalamu can analyse it for you: the people and places it names, a summary, its tone.',
			analyse: 'Analyse the text',
			nothing: 'Nothing more',
			check: 'Let me check the text first',
			checkHint:
				'Recommended. Correct what the model misread; the analysis then reads your corrected text.',
			whatHappens: (analysis: string, model: string) =>
				`When the text is read, ${model} analyses it (${analysis}) straight away. Its cost depends on the text, so it is known once the text is read.`,
			whatHappensChecked: (analysis: string, model: string) =>
				`When the text is read, check it in the review, then press Continue: ${model} analyses it (${analysis}). Nothing is sent for the analysis before you do. Its cost depends on the text.`,
			workflowName: (task: string, analysis: string) => `${task}, then ${analysis}`
		},
		title: 'New job',
		lede: 'Choose the files, a model and a prompt. The cost is estimated before anything is sent.',
		taskLabel: 'What do you want to do?',
		filesTitle: 'Files',
		addFiles: 'Add files',
		addFolder: 'Add a folder',
		dropHint: 'Or drop files and folders anywhere on this window.',
		/** Over New job while files are dragged over the window. */
		dropHere: 'Drop here to add them to the job',
		/** Files and folders added that the task chosen does not read. */
		setAside: {
			files: (names: string, task: string, n: number) =>
				n === 1
					? `Not added: ${names}. ${task} does not read this kind of file.`
					: `Not added: ${names}. ${task} does not read these kinds of file.`,
			folders: (names: string, task: string) =>
				`Nothing added from ${names}: no file in it that ${task} reads.`,
			kinds:
				'Kalamu reads PDFs, images (JPEG, PNG, TIFF, WebP, HEIC), recordings, video files and texts (TXT, Markdown, Word, CSV).',
			youtube:
				'Here videos are added by their YouTube link. Recordings and video files on this computer are read by “Transcribe audio”.',
			instead: (task: string) => `${task} instead`,
			insteadHint: 'Switches the task and adds these files to it',
			dismiss: 'Dismiss this message'
		},
		noFiles: 'No files yet.',
		remove: 'Remove',
		pages: (n: number) => (n === 1 ? '1 page' : `${n} pages`),
		hoursMinutes: (h: number, min: string) => `${h} h ${min} min`,
		minutes: (min: number) => `${min} min`,
		seconds: (s: number) => `${s} s`,
		evenOut: 'Even out the volume',
		frozenText: 'corrected text, as it is now',
		itemPages: 'an item’s pages, as they are now',
		splitSpreads: 'Split double pages',
		languageTitle: 'Language',
		languageAuto: 'Detect automatically',
		languagePick: 'Choose languages',
		analysisLanguageTitle: 'Language of the answers',
		analysisLanguageAuto: 'Same as the document',
		analysisLanguageHint:
			'Choose a language to have summaries, subjects and reasons written in it, whatever the language of the document. Names stay as the document spells them.',
		contentsLanguageHint:
			'Choose a language to have every entry’s summary written in it, whatever the language of the pages. Titles and names stay as printed.',
		translationLanguageTitle: 'Translate into',
		translationLanguageHint:
			'The text is translated into this language, whatever language or languages it is in. Names of people, places and organisations stay as the text spells them.',
		languageHint:
			'Choosing helps with short or noisy material. Pick several for documents or recordings that mix languages.',
		addLanguage: 'Add a language…',
		findLanguage: 'Type to find a language',
		/** The search field at the top of an open model list. */
		findModel: 'Type to find a model',
		findModelPlaceholder: 'Find by name or provider',
		noModelFound: 'No model matches what you typed.',
		favouriteLanguages: 'Favourites',
		allLanguages: 'All languages',
		noLanguageFound: 'No language by that name.',
		addFavourite: (language: string) => `Add ${language} to favourites`,
		removeFavourite: (language: string) => `Remove ${language} from favourites`,
		favouritesHint: 'Star the languages you use most to find them first.',
		languagesNarrowed: (models: string) => `Only the languages ${models} can read are listed.`,
		languageUnsupported: (language: string, models: string) =>
			`${models} cannot use ${language}: remove it or choose another model.`,
		languageOneOnly: (models: string) =>
			`Only one language is passed to ${models}: with several chosen, the language is detected instead.`,
		languageNotWithTimes: (models: string) =>
			`The language is passed to ${models} only when it neither labels speakers nor times the lines; with either, the language is detected.`,
		languageNeedsTwoLetters: (language: string, models: string) =>
			`${models} can be told only languages with a two-letter code, so ${language} is not passed on: the model detects it.`,
		languageNotDetected: (models: string) =>
			`${models} does not detect the language: choose the languages of the documents.`,
		languageDataMissing: (languages: string) =>
			`Language data not yet on this computer: ${languages}. Download it once in Settings, then start.`,
		languageIgnoredAll: (models: string) =>
			`${models} recognises the language on its own, so there is nothing to choose.`,
		languageIgnoredSome: (models: string) =>
			`${models} recognises the language on its own; your choice applies to the other models.`,
		/** The step that chooses the model, before the prompt's. */
		setupsTitle: 'Which model should do the work?',
		setupsHint: 'Add a second model to compare their results side by side.',
		provider: 'Provider',
		model: 'Model',
		/** A prompt list's name where a model and a prompt are chosen together (the review's
		 * passage and region dialogs). */
		prompt: 'Prompt',
		/** The step that chooses the prompt, after the model's. */
		promptStep: {
			/** Its title, in the task's word for what the prompt makes. */
			title: {
				prompt: 'Which prompt should the model follow?',
				analysis: 'Which analysis should the model make?',
				contents: 'What kind of document is it?'
			},
			/** In place of the choice, when no model chosen takes a prompt. */
			none: (models: string, n: number) =>
				n === 1
					? `${models} takes no prompt: it works its own way, so there is nothing to choose here.`
					: `${models} take no prompt: they work their own way, so there is nothing to choose here.`,
			/** In a comparison, models that take none beside others that do. */
			some: (models: string, n: number) =>
				n === 1
					? `${models} takes no prompt: this choice is for the other models.`
					: `${models} take no prompt: this choice is for the other models.`,
			/** In a comparison whose models share the prompt. */
			shared: 'Every model compared gets the same instructions.',
			separate: 'Choose separately for each model',
			together: 'Choose once for every model',
			/** Under *Does it speak of my question?*: Start waits for the question. */
			questionNeeded: 'Write your research question under the analysis chosen.',
			/** A set-up's own prompt list, in a comparison: its letter and its model. */
			forSetup: (siglum: string, model: string) => `${siglum} · ${model}`,
			/** Opens Prompts on the prompt chosen. */
			open: 'Read or change these instructions in Prompts',
			/** After `open`: what happens to the form meanwhile. */
			kept: 'This form stays as you left it, files included.'
		},
		/** How the model fields list models, and the tiers they are grouped under. */
		tiers: {
			listBy: 'List models by',
			by: { provider: 'Provider', tier: 'Tier' },
			/** Headings in a model list. */
			group: { top: 'Most capable', balanced: 'Balanced', light: 'Lightweight' },
			/** Beside the chosen model. */
			one: { top: 'Most capable', balanced: 'Balanced', light: 'Lightweight' },
			local: 'On this computer',
			/** The researcher's own servers, after the offline engines. */
			servers: 'Other servers',
			/** Under a model whose provider has no key yet. */
			noKey: (provider: string) => `No ${provider} key yet: add one in Settings.`
		},
		/** Under a model that documents its languages: opens the list. */
		modelLanguages: (n: number) =>
			n === 1 ? 'The only language it supports' : `The ${n} languages it supports`,
		reasoning: {
			title: 'Thinking',
			suggested: (level: string) => `${level} (suggested)`,
			level: (level: string) =>
				({
					none: 'None',
					minimal: 'Minimal',
					low: 'Low',
					medium: 'Medium',
					high: 'High',
					xhigh: 'Extra high',
					max: 'Maximum'
				})[level] ?? level,
			hint: 'More thinking costs more and takes longer.',
			/** For a model with nothing to pay, on this computer. */
			hintFree: 'More thinking takes longer.'
		},
		label: 'Label',
		compareAdd: 'Compare with another model',
		finds: 'Fills in',
		entryHas: 'Each entry has',
		mergeTitle: 'Combine the pages with',
		mergeHint:
			'Reading each page is the hard part. Combining the pages into entries is easier, so a smaller, cheaper model, from any provider, usually does it well.',
		mergeRow: (model: string) => `${model}, combining the pages`,
		pipelinesTitle: 'Start from a pipeline',
		pipelineSave: 'Save as a pipeline',
		pipelineName: 'Name of the pipeline',
		pipelineSaved: (name: string) => `Saved as “${name}”. It appears at the top of New job.`,
		pipelineApplied: (name: string) => `Settings of “${name}” applied. Add the files.`,
		pipelineDelete: (name: string) => `Delete the pipeline “${name}”`,
		pipelineDeleteConfirm: (name: string) =>
			`Delete the pipeline “${name}”? Jobs already run with it are kept.`,
		pipelineExport: (name: string) =>
			`Export “${name}”: models, settings and full prompts, to cite or share`,
		/** `markdown` is the Markdown file's name, `file.md` unless a file of the researcher's had
		 * that name. */
		pipelineExported: (file: string, markdown: string) =>
			`Saved ${file}.json, to import into Kalamu, and ${markdown}, for a methods section.`,
		pipelineImport: 'Import a pipeline',
		pipelineImported: (name: string) => `Imported “${name}” with its prompts.`,
		linesTitle: 'Line breaks',
		together: {
			title: 'Pages per call',
			one: 'One page at a time',
			one_hint: 'Recommended. Each page is read on its own.',
			several: 'Several pages together',
			several_hint:
				'The model sees an article whole when it continues on the next page. Fewer calls.',
			whole: 'The whole document',
			whole_hint: 'As many pages as the model can write in one answer.',
			pages: 'Pages per call',
			safety:
				'Kalamu never sends more pages together than the model can write in one answer, and splits the answer back into pages for the review. A page the model leaves out, or that its answer cuts short, is read again on its own.',
			economy: 'In the cheaper batch mode, pages are sent one at a time.',
			alone: 'Images, and PDFs whose double pages are split, are read one page at a time.',
			noPrompt: (models: string) => `${models} reads pages one at a time.`
		},
		grouping: {
			title: 'How the images are read',
			separate: 'Separate documents',
			separate_hint: 'Each image is a document of its own, with its own result files.',
			one: 'Pages of one document',
			one_hint:
				'The images are the pages of one document: read in the order below and written as one result.',
			name: 'Name of the document',
			nameHint: 'The result files are named after it, in the folder of the first page.',
			order: 'Order of the pages',
			orderHint:
				'Sorted by the numbers in the file names, page 2 before page 10. Move a page with its buttons, or drag it.',
			/** In place of `orderHint` once a page was moved by hand. */
			orderHintMoved: 'In the order you chose. Move a page with its buttons, or drag it.',
			sorting: 'Putting the pages in order…',
			position: (n: number) => `Page ${n}`,
			moveUp: (name: string) => `Move ${name} up`,
			moveDown: (name: string) => `Move ${name} down`,
			missing: (from: number, to: number) =>
				from === to
					? `No file numbered ${from} before this one`
					: `No files numbered ${from} to ${to} before this one`,
			duplicate: (n: number) => `Another file is also numbered ${n}`,
			naturalOrder: 'Back to the order of the names',
			/** A page's own label (#52), typed beside its file in the order. */
			label: (n: number, name: string) => `Label of page ${n} (${name})`,
			labelPlaceholder: 'Label',
			labelsHint:
				'A label names the page in the review and the result files in place of its number: f. 12v, p. iii, plate 4. Leave it empty to keep the number.',
			/** Beside the hint when the pages come from a digital library, whose labels are shown greyed. */
			labelsHintLibrary:
				'The library’s own labels are shown greyed; they name the pages once you type or take them.',
			labelsAfter: (name: string) => `Number the pages after ${name} from its label`,
			labelsAfterShort: 'Number the next pages',
			labelsCounted: (n: number) => (n === 1 ? '1 page labelled.' : `${n} pages labelled.`),
			labelsNotCounted: (label: string) =>
				`Kalamu cannot count on from “${label}”: end the label with a number, a folio such as 12v, or a Roman figure such as iii.`,
			libraryLabels: 'Take the library’s labels',
			clearLabels: 'Clear the labels',
			labelsCleared: 'Labels cleared.',
			formats:
				'A searchable PDF is written only from a PDF. ALTO and PAGE XML, when the model gives positions, place each page in its own image.',
			refused: 'An analysis reads each image as a document of its own.'
		},
		lines: {
			running_text: 'Running text',
			running_text_hint:
				'Lines joined into paragraphs and words split across lines rejoined. Best for reading and for searching the text.',
			as_on_page: 'As on the page',
			as_on_page_hint:
				'Every line kept where it ends on the page, end-of-line hyphens included. Easiest to check against the scan, but a word split across two lines is harder to find by search.'
		},
		linesNoPromptAll: (models: string) =>
			`${models} takes no instructions and lays out lines its own way, so there is nothing to choose.`,
		linesNoPromptSome: (models: string) =>
			`${models} takes no instructions and lays out lines its own way; this choice applies to the other models.`,
		removeSetup: 'Remove',
		noKey: (provider: string) => `Add a ${provider} key in Settings to use it.`,
		noProvider: 'Add an API key in Settings to choose a model.',
		diarize: 'Label speakers',
		noSpeakers: 'This model cannot label speakers',
		noTimestamps: 'This model cannot give timestamps',
		costly:
			'Very expensive, and most likely more than this task needs: the recommended models read print, handwriting and speech almost as well for a fraction of the cost. Try a sample first.',
		modelReplaced: (model: string, next: string) =>
			`${next} replaces ${model}. This set-up keeps ${model} while its provider serves it, so its results stay comparable with earlier ones.`,
		modelRetired: (model: string) =>
			`Its provider no longer serves ${model}: choose another model to start the job.`,
		useModel: (model: string) => `Use ${model}`,
		notDownloaded: 'This offline model has not been downloaded yet.',
		openSettings: 'Download in Settings',
		/** Why Start is off: a chosen offline model is not on this computer (#379). */
		notDownloadedStart: (model: string) =>
			`${model} is not on this computer yet: download it in Settings › Offline models, or choose another model.`,
		timestamps: 'Timestamps',
		translate: 'Write it in English',
		translateHint:
			'Whisper writes what is said in English, whatever language is spoken. The transcript is then a translation, which provenance records.',
		vocabulary: {
			title: 'Names and words to spell',
			placeholder: 'Samory Touré\nBobo-Dioulasso\nmadrasa',
			hint: 'People, places and terms as you write them, one a line. The model is given them with each part of the recording and spells them so when it hears them. Whisper, on this computer, uses the first sixty or so; GPT Transcribe receives them with the recording, on OpenAI’s servers, and Voxtral on Mistral’s, the first 6,000 characters or so.',
			fromProject: 'Add the names in this project’s dictionary',
			noProjectNames: 'This project’s dictionary has no names yet: they come from its analyses.'
		},
		sampleTitle: 'Try a sample first',
		sample: (n: number) =>
			n === 1
				? 'Only the first page of each document'
				: `Only the first ${n} pages of each document`,
		/** New job's suggestion for a long document: a few pages first, then the rest (#215). */
		trySample: {
			title: 'Try on a few pages first',
			offer: (pages: number, n: number) =>
				`${pages} pages is a lot to read at once. Try the model on ${n} pages first: you see how well it reads them and what it costs, then run the rest from the job’s page without paying for these pages again.`,
			one: (n: number) => `Try on ${n} pages`,
			two: (n: number) => `Try on ${n} pages with two models`,
			chosen: (n: number) =>
				`Kalamu will read ${n} pages spread through each document, not the first ones, which are often a cover or a title page. Once you have looked at them, run the rest from the job’s page.`,
			chosenTwo: (n: number) =>
				`Kalamu will read ${n} pages spread through each document with both models, not the first ones, which are often a cover or a title page. Compare them in the review, then run the rest with the one you prefer from the job’s page.`,
			every: 'Read every page',
			/** The sample in the results step, when its pages are spread through each document. */
			spread: (n: number) =>
				n === 1 ? '1 page from each document' : `${n} pages spread through each document`
		},
		outputTitle: 'Results',
		formats: 'Formats',
		subtitlesNeedTimes:
			'Subtitles (SRT, WebVTT) are offered for the translation of a transcript with times, sent here from its job with Use this text in a new job.',
		/** Under the formats when no chosen file is a PDF: the searchable PDF cannot be ticked. */
		searchablePdfNone:
			'A searchable PDF is made only from a PDF, and none of the files chosen is one.',
		/** Under the formats when some chosen files are PDFs and others are not. */
		searchablePdfSome:
			'Only the PDFs get a searchable PDF; the other files are written in the other formats.',
		besideSources: 'Next to the original files',
		inFolder: 'In a folder',
		chooseFolder: 'Choose…',
		estimate: 'Estimated cost',
		estimateUnknown: 'no published price',
		/** A model of a server on the network without a price set in Settings › Other servers. */
		estimateNotPriced: 'not priced',
		/** A model whose work stays on this computer and costs nothing: an engine of Kalamu's, or
		 *  a server on this computer without a price set in Settings › Other servers (#412). */
		estimateHere: 'nothing to pay, on this computer',
		estimateNote: 'An estimate from page counts and published prices; actual costs vary.',
		/** A recording or video whose length Kalamu could not read, so it cannot be priced. */
		estimateLength: 'length unknown',
		estimateLengthNote:
			'Kalamu could not read how long a recording lasts, so its cost is known only as the job runs, in Jobs.',
		paceTitle: 'Speed and price',
		pace: {
			fast: 'Faster',
			fast_hint: 'Each page is sent on its own, and results arrive as they are read.',
			economy: 'Cheaper',
			economy_hint:
				'All pages are sent together to the provider’s batch service, at about half the price. Results can take up to a day; Kalamu can be closed in the meantime and collects them when it opens again.'
		},
		paceNotBatched: (names: string) =>
			`${names} has no batch service in Kalamu and still runs page by page, at its usual price.`,
		/** A model whose provider batches its work but states no discount for it (Voxtral). */
		paceNoDiscount: (names: string) =>
			`${names} goes to the provider’s batch service at its usual price: the provider states no discount for it. Results can still take up to a day.`,
		paceQuotes: (names: string) =>
			`With ${names}, an analysis that quotes the text is sent at once, at the usual price, so that Kalamu can check each quotation against the text.`,
		paceTimedLines: (names: string) =>
			`With ${names}, a transcript translated line by line is sent at once, at the usual price, so that Kalamu can check that no line is missing.`,
		start: 'Start',
		startShortcut: '↵',
		starting: 'Starting…',
		name: 'Name of the job',
		inspecting: 'Reading files…',
		linksTitle: 'Videos',
		linkField: 'YouTube links',
		linkPlaceholder: 'https://www.youtube.com/watch?v=…',
		addLinks: 'Add',
		linksHint:
			'Paste one link or several, one per line. Watch, youtu.be, Shorts and live links work; playlists and channels do not.',
		openVideo: 'Open on YouTube',
		openVideoNamed: (title: string) => `Open ${title} on YouTube`,
		linksAdded: (added: number, refused: number) =>
			[
				added === 1 ? '1 video added' : `${added} videos added`,
				refused > 0 ? (refused === 1 ? '1 link not added' : `${refused} links not added`) : ''
			]
				.filter(Boolean)
				.join(', '),
		saveIn: 'Save results in',
		linkFolder:
			'A video has no folder of its own, so its transcripts and provenance files need one.',
		needFolder: 'Choose a folder for the results before starting.',
		/** Said where Start is, off, when a set-up names an engine off a project kept on this
		 * computer (#282). */
		keptStart: 'This project is kept on this computer: choose an engine on this computer to start.',
		keptStartOf: (name: string) =>
			`These files are documents of “${name}”, a project kept on this computer: choose an engine on this computer to start.`,
		/** Files chosen from anywhere that are a kept project's documents, or texts read from them. */
		keptFiles: (name: string) =>
			`These files are documents of “${name}”, a project kept on this computer, or texts read from them: only engines on this computer are offered.`,
		libraryFolder:
			'Pages fetched from a library are kept in Kalamu’s data folder, so their results need a folder of your choice.',
		/** Said where Start is, which is off, when a text is too long for a model chosen. */
		tooLong: (file: string, model: string, words: string, most: string, others: number) =>
			`${file} is too long for ${model}: about ${words} words, where it reads about ${most} at once${others === 0 ? '' : others === 1 ? ', and so is 1 other text' : `, and so are ${others} other texts`}. Choose another model, or split the text into shorter documents.`,
		estimateVideo:
			'A video’s length is known only once Gemini has read it, so the cost shows in Jobs as it runs.'
	},
	/** Add from a digital library (IIIF) (#286): a IIIF manifest read, its pages fetched. */
	library: {
		open: 'Add from a digital library (IIIF)',
		openHint:
			'Read a volume a digital library serves through IIIF, from its manifest’s address, as one document of pages.',
		title: 'Add from a digital library (IIIF)',
		lede: 'Paste the address of a IIIF manifest: the link a digital library gives for a volume, often beside a IIIF logo or under “IIIF”. Kalamu lists its pages, then fetches those you choose.',
		addressLabel: 'Manifest address',
		addressPlaceholder: 'https://…/manifest.json',
		read: 'Read the address',
		reading: 'Reading the manifest…',
		privacy:
			'Kalamu asks the library’s server for this address, then for the thumbnails and the pages you choose. The library sees your computer’s address and what you read, as when you visit its site. None of your files is sent, and nothing goes to Kalamu’s developer.',
		collection: (label: string) => `“${label}” holds several volumes. Choose one.`,
		collectionWithin: 'A collection',
		back: 'Back',
		rightsTitle: 'Rights',
		rightsNone:
			'The manifest gives no rights statement. Check the library’s terms on its site before you use these images.',
		licence: 'Licence or rights statement',
		attribution: 'Attribution',
		responsible: 'You remain responsible for using these images within the library’s terms.',
		descriptionTitle: 'Description from the manifest',
		fromManifest: (from: string) => `From the manifest (${from})`,
		fromParts: {
			provider: 'its provider',
			rights: 'its rights',
			address: 'its address'
		},
		useDescription: 'Fill the document’s description with the values ticked',
		pagesTitle: (n: number) => (n === 1 ? '1 page' : `${n} pages`),
		all: 'All pages',
		range: 'Pages',
		rangeFrom: 'from',
		rangeTo: 'to',
		pieces: (n: number) => `${n} images: the one covering the page is fetched`,
		noImage: 'No image to fetch',
		sizeNote:
			'Each page is fetched at about 3,000 pixels on its long side, within what the library allows, and kept in Kalamu’s data folder. Nothing is fetched before you press the button.',
		confirmMany: (n: number) =>
			`Yes, fetch all ${n} pages: this takes a while and room in Kalamu’s data folder.`,
		fetch: (n: number) => (n === 1 ? 'Fetch 1 page' : `Fetch ${n} pages`),
		fetching: (done: number, total: number) => `Fetching pages: ${done} of ${total}`,
		stop: 'Stop',
		stopping: 'Stopping: the pages already asked for are finishing.',
		stopped:
			'Stopped. The pages already fetched are kept: fetch again to go on from where it stopped.',
		failed: (n: number) =>
			n === 1 ? '1 page could not be fetched:' : `${n} pages could not be fetched:`,
		failedPage: (label: string) => `Page “${label}”`,
		retry: 'Fetch again',
		addFetched: (n: number) => (n === 1 ? 'Add the page fetched' : `Add the ${n} pages fetched`),
		cancel: 'Cancel',
		added: (n: number) =>
			n === 1 ? '1 page added from the library' : `${n} pages added from the library`
	},
	/** New job's *Turn or crop…* (#53): a page of a photograph turned, cut to the part kept, its
	 * fold between two pages moved; kept for the photograph, which is never changed. */
	prepare: {
		open: 'Turn or crop…',
		openHint:
			'Turn a page, cut off its edges or move the fold between two pages. Your photo itself is never changed.',
		title: (name: string) => `Turn or crop ${name}`,
		pageOf: (page: number, pages: number) => `Page ${page} of ${pages}`,
		previous: 'Previous page',
		next: 'Next page',
		turnLeft: 'Turn left',
		turnRight: 'Turn right',
		crop: 'Crop the edges',
		cropBox: 'Part kept',
		cropHint: (shift: string) =>
			`Drag the box or its corners. With the box selected, the arrow keys move it, and ${shift} and the arrow keys change its size.`,
		twoPages: 'Two pages side by side',
		fold: 'Where the two pages meet',
		foldValue: (percent: number) => `${percent}% from the left`,
		photographed: 'As photographed',
		photographedHint: 'Put this page back as it was photographed',
		keep: 'Keep',
		what: 'What will be read is drawn on the photo: the part kept and the fold between two pages. What is cut off stays visible here, greyed out.',
		kept: 'Kept for this photo: later jobs read it the same way, and only the pages you changed are read again.',
		picture: (name: string) => `${name}, as photographed`,
		prepared: (n: number) =>
			n === 1 ? '1 page turned or cropped' : `${n} pages turned or cropped`,
		saved: (name: string) => `Changes kept for ${name}`,
		same: 'Do the same for pages',
		sameFirst: 'First page',
		sameLast: 'Last page',
		sameTo: 'to',
		sameHint: (page: number, from: number, to: number) =>
			`Pages ${from} to ${to} will be turned, cropped and split as page ${page} is. Pages you changed outside them keep their own changes.`,
		sameAsPhotographed: (from: number, to: number) =>
			`Pages ${from} to ${to} will be read as photographed.`,
		sameOrder: 'The first page must come before the last.',
		sameOthers: (n: number) =>
			n === 1 ? 'Do the same for the other photo' : `Do the same for the ${n} other photos`,
		sameOthersHint: (n: number): string =>
			n === 1
				? 'It will be turned, cropped and split as the page shown is, and kept for its own photo.'
				: 'They will be turned, cropped and split as the page shown is, each kept for its own photo.',
		sameOthersPhotographed: (n: number): string =>
			n === 1 ? 'It will be read as photographed.' : 'They will be read as photographed.',
		savedOthers: (name: string, n: number) =>
			n === 1
				? `Changes kept for ${name} and 1 other photo`
				: `Changes kept for ${name} and ${n} other photos`
	},
	/** References from a bibliography file exported from Zotero (#217), filling descriptions. */
	references: {
		open: 'Fill descriptions from Zotero',
		openHint:
			'Read a bibliography file exported from Zotero and fill the descriptions of the documents it matches. Nothing is sent.',
		title: 'Fill descriptions from Zotero',
		lede: {
			windows:
				'In Zotero, right-click the collection and choose Export Collection…, then the format BibTeX, RIS or CSL JSON. BibTeX is best: it names each reference’s PDF, so Kalamu finds the document by its file name. RIS names it only if you tick Export Files; CSL JSON is matched by title only.',
			macos:
				'In Zotero, Control-click the collection and choose Export Collection…, then the format BibTeX, RIS or CSL JSON. BibTeX is best: it names each reference’s PDF, so Kalamu finds the document by its file name. RIS names it only if you tick Export Files; CSL JSON is matched by title only.',
			linux:
				'In Zotero, right-click the collection and choose Export Collection…, then the format BibTeX, RIS or CSL JSON. BibTeX is best: it names each reference’s PDF, so Kalamu finds the document by its file name. RIS names it only if you tick Export Files; CSL JSON is matched by title only.'
		},
		privacy:
			'Kalamu reads the file on this computer. Nothing is sent anywhere, and nothing is written before you confirm.',
		fileType: 'Bibliography (BibTeX, RIS, CSL JSON)',
		choose: 'Choose the file…',
		chooseAnother: 'Choose another file…',
		reading: 'Reading the file…',
		formats: { bibtex: 'BibTeX', csl_json: 'CSL JSON', ris: 'RIS' },
		summary: (matched: number, references: number, format: string) =>
			`${format} file: ${references === 1 ? '1 reference' : `${references} references`}, ${matched === 1 ? '1 matches a document' : `${matched} match a document`}.`,
		none: 'No reference in the file matches a document of this project. Check below what was left.',
		matchesTitle: 'Matches',
		matchesLede:
			'Untick what you do not want. A part you already wrote is kept; nothing else of the project changes.',
		byFileName: 'Same file name',
		byTitle: 'Same title',
		untitled: 'Untitled reference',
		reference: (title: string, creator: string | null, year: string | null) =>
			[title, [creator, year].filter(Boolean).join(', ')].filter(Boolean).join(' — '),
		key: (key: string) => `Citation key: ${key}`,
		kept: (value: string) => `Kept: yours (“${value}”)`,
		replacesShared: 'Replaces the project’s value for this document',
		titleLabel: 'Title',
		nothingNew: 'Nothing to fill: every part is already written.',
		severalTitle: (n: number) =>
			n === 1
				? '1 document fits more than one reference'
				: `${n} documents fit more than one reference`,
		severalLede: 'Kalamu does not choose: describe these on each document’s page.',
		documentsAloneTitle: (n: number) =>
			n === 1 ? '1 document with no reference' : `${n} documents with no reference`,
		referencesAloneTitle: (n: number) =>
			n === 1 ? '1 reference with no document' : `${n} references with no document`,
		setAsideTitle: (n: number) =>
			n === 1 ? '1 entry could not be read' : `${n} entries could not be read`,
		entry: (place: number, line: number | null, key: string | null, reason: string) =>
			`Entry ${place}${line != null ? `, line ${line}` : ''}${key ? ` (${key})` : ''}: ${reason}`,
		reasons: {
			not_an_item: 'not a reference',
			empty: 'no title and no name',
			field: (field: string) => `the field “${field}” cannot be read`,
			unclosed: 'a brace or a quote is never closed',
			unreadable: 'it cannot be read past some point'
		},
		fill: (n: number) => (n === 1 ? 'Fill 1 description' : `Fill ${n} descriptions`),
		filled: (n: number) => (n === 1 ? '1 description filled.' : `${n} descriptions filled.`),
		filledNone: 'Nothing was left to fill.',
		undoLede:
			'Undo takes out what was just filled, except what you have changed since. Once this window is closed, edit a description on its document’s page.',
		undo: 'Undo',
		undone: (n: number) =>
			n === 1 ? '1 description put back as it was.' : `${n} descriptions put back as they were.`,
		cancel: 'Cancel',
		close: 'Close'
	},
	warning: {
		double_page_spread: (pages: string) =>
			`Two pages side by side (page ${pages}): models may read across both. Split them before running.`,
		low_resolution: (dpi: number, pages: string) =>
			`Low resolution, about ${dpi} dpi (page ${pages}): small print and handwriting may be misread. Rescan at 300 dpi or more if you can.`,
		/** The same, on pages turned or cropped (#53): what the crop keeps is too small. */
		low_resolution_prepared: (dpi: number, pages: string) =>
			`Low resolution once cropped, about ${dpi} dpi (page ${pages}): small print and handwriting may be misread. Crop less in Turn or crop…, or photograph the page closer.`,
		/** Two pages side by side on pages turned or cropped but not split (#53). */
		double_page_spread_prepared: (pages: string) =>
			`Two pages side by side as turned or cropped (page ${pages}): models may read across both. In Turn or crop…, tick Two pages side by side.`,
		has_text_layer: (n: number) =>
			`This PDF already contains text on ${n} of the first pages. Extraction may not be needed, or the existing text can serve for comparison.`,
		unsupported_image: (detail: string) => detail,
		large_file: 'This file is large; it will be split before sending.',
		tool_missing:
			'Reading this file needs FFmpeg, which was not found next to the app. Reinstall Kalamu, or convert the file to MP3.',
		no_sound_track: 'This file has no audio track, so there is nothing to transcribe.',
		long_recording: (length: string, pieces: number) =>
			`Long recording (${length}): it will be sent in ${pieces} pieces, cut at pauses. Speaker labels may differ from one piece to the next.`,
		quiet_recording: (db: number) =>
			`Very quiet recording (about ${db} dB): quiet speech may be missed. Evening out the volume usually helps.`,
		same_page: (first: string, second: string) => `${first} and ${second} look like the same page`,
		blurred: (name: string) => `${name} looks blurred`,
		/** The check of photographs against each other: retakes of one page, blurred photos. */
		photos: {
			checking: 'Looking for photos taken twice and blurred photos…',
			sharper: (name: string) => `${name} is sharper. Sending both would pay for the page twice.`,
			asSharp: 'Both look about as sharp. Sending both would pay for the page twice.',
			blurredWhy: 'Blurred letters are often misread. Retake it if you can.',
			stays: 'Leaving a photo out changes only this job’s list: the file stays on your computer.',
			keepSharper: 'Keep the sharper one',
			keepOnly: (name: string) => `Keep only ${name}`,
			keepBoth: 'Keep both',
			keepIt: 'Keep it',
			leaveOut: 'Leave it out',
			sharperMark: 'Sharper',
			closeUp: (name: string) => `${name}, close-up`,
			whole: (name: string) => `${name}, whole photo`,
			leftOut: (name: string) => `${name} left out of this job`
		}
	},
	tips: {
		title: 'Tips for better results',
		scanning:
			'One page per image or PDF page, not an open double-page spread; flat and fully in frame; even light without shadows or flash glare; 300–400 dpi; colour or greyscale rather than black and white for faded or handwritten material.',
		recording:
			'Microphone close to the speakers, a quiet room, one recording per interview, and a short spoken introduction with names and date.',
		youtubePublic:
			'Only public videos can be read: private and unlisted ones are refused. Kalamu asks YouTube for each video’s title when you add it; Google then reads the video itself, and nothing is downloaded to this computer.',
		youtubePreview:
			'Reading YouTube links is a preview feature of Gemini, and Google may change its limits. A free key reads up to 8 hours of video a day. Each video is transcribed in one go, which suits videos up to about two hours.',
		results:
			'Try a sample before a whole folder, compare two models on difficult material, check names, numbers and dates against the source, and keep the originals.',
		analysisUnit:
			'One file per document: a PDF of several pages is read as a whole and gets one set of answers. Put each article, letter or report in its own file. Several documents in one file get mixed answers, and one document spread over several files gets several partial ones.',
		analysisInput:
			'Scans and text both work: the model reads a PDF’s pages itself. For faded print or handwriting, extracting and correcting the text first means every answer rests on a reading you have checked.',
		analysisFields:
			'Describe each field as you would to a research assistant, give choices that do not overlap, and ask for a reason. Try it on a few documents first, and compare two models where the answer is a judgement, such as tone.',
		contentsUnit:
			'One file per issue, archival file or volume: it is read page by page, then the pages are combined. Put photographs of one archival file together into a single PDF first.',
		contentsCheck:
			'Try the first pages as a sample, then check the page ranges and the articles that run over several pages: the review shows each entry beside its first page.',
		correctionInput:
			'Kalamu corrects the text already in the file: a PDF’s own text layer, or a text file from a digital library (Gallica, Europeana, Internet Archive…). A scan without a text layer needs Extract text instead.',
		correctionCheck:
			'The review highlights every change against the original text. Check names, numbers and dates, which machine reading gets wrong most often.',
		translationInput:
			'Kalamu translates text that already exists: a text or Word file, a PDF’s own text layer, or the text of an earlier extraction, transcription or correction through Use this text in a new job. Correct a machine-read text first: the translation is only as good as the text it reads.',
		translationCheck:
			'The review shows each page of the text beside its translation. Check names, figures and dates, and the words the model marked as unsure, such as [word?].'
	},
	// The diagram under the tasks in New job: how the work is split and put back together, with
	// the user's own files once they are added.
	pipeline: {
		title: 'How it works',
		replay: 'Play again',
		moreFiles: (n: number) => (n === 1 ? 'and 1 more file' : `and ${n} more files`),
		theModel: 'The model',
		extractSource: 'A PDF or images',
		extractSplit: 'Split into pages: one piece per page',
		extractSpreads: 'Double pages are split in two first',
		extractRead: (model: string) => `${model} reads each page on its own`,
		extractJoin: 'Joined into one text per file, page numbers kept',
		/** In place of `extractJoin` when images are read as the pages of one document. */
		extractJoinDocument: 'Joined into one text for the document, page numbers kept',
		/** Under the reading step, for a model that reports where text sits (Tesseract, Mistral
		 * OCR); the second names it beside models that do not. */
		extractPlace: 'And notes where its text sits on the page',
		extractPlaces: (models: string) => `${models} also notes where its text sits`,
		/** Under the reading step, for models that do not (language models). */
		extractTextOnly:
			'Text only, not where it sits on the page: no searchable PDF, ALTO or PAGE XML',
		extractSearchable: 'Also ALTO XML, PAGE XML and a searchable PDF, each word in its place',
		extractPdfOnly: 'The searchable PDF for PDF files only',
		analysisWhole: 'Read whole, as one piece, however many pages',
		analysisFill: (model: string) => `${model} fills in your fields`,
		analysisTable: 'One row of answers per document, ready for a spreadsheet',
		/** An analysis whose fields are one repeating group (One row per entry). */
		recordsSource: 'A register, a directory or a list: a PDF or images',
		recordsRead: (model: string) =>
			`${model} lists each page’s entries in reading order, in your columns`,
		recordsTable:
			'One row per entry, with its file, page and place on the page, ready for a spreadsheet',
		/** The heading of the records table's column of page numbers. */
		recordsPage: 'Page',
		/** Stand-ins for a prompt's fields, when it has none to show. */
		exampleFields: ['Summary', 'People', 'Places', 'Tone'],
		document: (n: number) => `Document ${n}`,
		audioSource: 'A recording',
		// The length of a piece is DEFAULT_PIECE_MS in crates/media/src/audio.rs.
		audioCut: (pieces: number, minutes: number): string =>
			pieces === 1
				? 'Short enough to send whole: one piece'
				: `Cut at pauses into ${pieces} pieces of about ${minutes} min`,
		audioCutExample: 'Cut at pauses into pieces of at most 20 min',
		audioRead: (model: string) => `${model} transcribes each piece`,
		audioJoin: 'Joined into one transcript, with timestamps',
		audioJoinUntimed: 'Joined into one transcript',
		audioJoinSome: (names: string) =>
			`Joined into one transcript, with timestamps except from ${names}`,
		audioSpeakers: 'Speaker labels may differ from one piece to the next',
		youtubeSource: 'A public YouTube link',
		youtubeSend: 'Only the link leaves this computer: nothing is downloaded',
		youtubeRead: (model: string) => `${model} watches the whole video in one go`,
		youtubeJoin: 'A transcript with timestamps',
		thisPc: 'This computer',
		google: 'Google',
		contentsSource: 'A long document: an issue, an archival file, a volume',
		contentsRead: (model: string) => `${model} lists the articles or items on each page`,
		contentsContinues: 'Notes such as “continued on page 5” are kept',
		contentsMerge: (model: string) => `${model} combines the pages: one entry per article or item`,
		contentsTable: 'A detailed table of contents: each entry with its pages and your fields',
		/** Stand-ins for a table of contents' entries, before there are any. */
		exampleEntries: ['Editorial', 'Interview', 'Letters to the editor'],
		correctionSource: 'Text that already exists: a PDF’s text layer or a text file',
		correctionSplit: 'One piece per page, or per passage of a long text',
		correctionRead: (model: string) => `${model} corrects the machine-reading errors`,
		correctionCompare: 'Every change shown against the original text, to keep or undo',
		translationSource:
			'A text that already exists: a file, a PDF’s text layer or an earlier result',
		translationRead: (model: string) => `${model} translates each page, leaving nothing out`,
		translationBeside: 'Each page of the text beside its translation, to check and correct'
	},
	scores: {
		title: 'Errors found in review',
		rates: (characters: string, words: string) =>
			`${characters} of characters and ${words} of words wrong`,
		summary: (rates: string, plain: string, on: string) => `${rates} (${plain}), ${on}`,
		noErrors: (on: string) => `No errors, ${on}`,
		oneIn: (n: string) => `about 1 character in ${n}`,
		many: 'half the characters or more',
		/** A rate past 100%: more errors than the corrected text has characters or words, when a
		 *  model's text is much longer than it (#418). */
		over: 'more than 100%',
		pages: (n: number) => (n === 1 ? 'on 1 reviewed page' : `on ${n} reviewed pages`),
		parts: (n: number) => (n === 1 ? 'on 1 reviewed part' : `on ${n} reviewed parts`),
		note: 'Counted against the pages you corrected or marked as reviewed, so errors you did not catch are not counted.',
		/** A comparison made from finished work (#361): what its scores are measured against.
		 *  `{job}` is the earlier job's name, a link to its page. */
		against: (date: string, amount: string, documents: string, corrected: number) =>
			`Measured against the text you corrected or marked as reviewed in “{job}”, as it stood on ${date}: ${amount} of ${documents}, ${corrected} of them corrected.`,
		againstDeleted: (date: string, amount: string, documents: string, corrected: number) =>
			`Measured against the text you corrected or marked as reviewed in a job since deleted, as it stood on ${date}: ${amount} of ${documents}, ${corrected} of them corrected.`,
		/** The review's foot, where there is little room; the sentence above as its tooltip. */
		againstShort: 'against your earlier corrections',
		unscored: (_n: number, amount: string) =>
			`${amount} of that text could not be scored: not read, or cut otherwise in a document only partly corrected.`,
		whole: (n: number) =>
			n === 1
				? 'This model cut 1 document otherwise, so it was scored over the whole document.'
				: `This model cut ${n} documents otherwise, so they were scored over each whole document.`
	},
	agreement: {
		title: 'Agreement between models',
		intro:
			'How often the models gave the same answers, field by field, over every document both answered. Their own answers are compared, before your corrections. Free-text fields are not counted.',
		field: 'Field',
		pair: 'Models',
		measure: 'Measured by',
		measures: { choice: 'Same choice', overlap: 'Items in common' },
		agreement: 'Agreement',
		kappa: 'Kappa',
		compared: 'Answers compared',
		pairOf: (a: string, b: string) => `${a} and ${b}`,
		none: 'None yet',
		notApplicable: 'Does not apply',
		noKappa: 'Cannot be computed',
		kappaNote:
			'Kappa sets aside the agreement two models would reach by chance, given how often each gives each answer: 1 means they always agree, 0 no more often than chance, below 0 less often. When both gave every document the same answer, chance alone explains their agreement and kappa cannot be computed.',
		overlapNote:
			'For lists, the items both gave out of all the items either gave, ignoring capitals and accents, averaged over the documents; two empty lists count as agreeing.'
	},
	jobs: {
		title: 'Jobs',
		empty: 'No jobs yet. Start one from New job.',
		resume: 'Resume',
		pause: 'Pause',
		cancel: 'Cancel',
		cancelling: 'Cancelling: the pages already sent finish first, and are paid for.',
		/** Pause pressed, or Kalamu paused the job: the pages in flight finish first (#388). */
		pausing:
			'Pausing: the pages in progress finish first, and are kept. Stop now ends the work on this computer or on one of your servers at once; it is done again when you resume.',
		/** Pause pressed again, while the job is pausing. */
		stopNow: 'Stop now',
		save: 'Save',
		retry: 'Retry failed pages',
		delete: 'Delete',
		deleteConfirm: 'Delete this job? Files already written stay on disk.',
		review: 'Review',
		summarise: 'Analyse the results',
		analyseSetup: 'Text from',
		derivedChanged:
			'The text this analysis read has been corrected since. Its answers stay as they were; analyse the text again to include the corrections.',
		derivedAgain: 'Analyse the corrected text',
		derivedGone:
			'The job this text came from was deleted. The text it read is kept, and its answers stay as they are.',
		noTextOutputs:
			'This job wrote no text file to analyse. Add Text (.txt) to its formats and export again.',
		openFolder: 'Show in folder',
		openFile: 'Open in its app',
		rename: 'Rename',
		nameLabel: 'Name of the job',
		progress: (done: number, total: number) =>
			`${done} of ${total} ${total === 1 ? 'piece' : 'pieces'}`,
		failed: (n: number) => (n === 1 ? '1 failed' : `${n} failed`),
		truncated: (n: number) => `${n} cut off`,
		truncatedNote:
			'The model’s answer stopped before its end, at its length limit or by the provider’s filter, so the end of these pieces may be missing. The review marks them and says why; check them against the source.',
		files: 'Files',
		/** A job's files: every one, or only those with a failed piece, however far down. */
		filesShown: 'Files shown',
		allFiles: (n: number) => `All files (${n})`,
		failedFiles: (n: number) => `Files with failures (${n})`,
		/** Read out when only the files with failures are listed. */
		failedListed: (n: number, total: number) =>
			`${n === 1 ? '1 file' : `${n} files`} with failures listed, of ${total}`,
		livePreview: 'Latest result',
		livePreviewCorrected: 'As corrected in the review',
		outputs: 'Written',
		created: 'Created',
		task: 'Task',
		models: 'Models',
		pieces: 'Pieces',
		cost: 'Spent',
		/** Under what a job has spent, while it has a ceiling not yet reached (#281). */
		ceilingAhead: (limit: string) => `Pauses at ${limit}, its ceiling`,
		interruptedNotice:
			'This job stopped before it finished, when the app closed or a key stopped working. Finished pieces are saved: resuming continues where it left off, and nothing is sent or paid for twice.',
		pausedNotice: 'Paused. Resume to continue where it left off.',
		/** Above the files a finished job could not write, each with its reason. */
		unwrittenNotice: 'Some files could not be written:',
		/** A job Kalamu paused itself, after calls failed in a row for want of a connection. */
		unreachableNotice: (provider: string) =>
			`Paused by Kalamu: ${provider} could not be reached, so nothing more was sent. It resumes on its own once ${provider} answers again; Resume tries now. Finished pieces are saved, and nothing is sent or paid for twice.`,
		/** A stopped job whose offline model is not downloaded (#379). */
		notDownloadedNotice: (model: string) =>
			`Paused by Kalamu: ${model} is not downloaded on this computer, so the job cannot go on. Download it in Settings › Offline models, then Resume. Finished pieces are saved.`,
		/** The same, for Tesseract's data for the languages it reads. */
		languageDataNotice: (languages: string) =>
			`Paused by Kalamu: the language data for ${languages} is not downloaded on this computer, so the job cannot go on. Download it in Settings › Offline models, then Resume. Finished pieces are saved.`,
		/** A job Kalamu paused itself: a disk it writes to is full, or too full to start on. */
		diskFullNotice: (folder: string | null, free: string | null) =>
			`Paused by Kalamu: ${folder ? `the disk that holds ${folder}` : 'the disk that holds Kalamu’s data'} is ${free ? `too full to work on (${free} free)` : 'full'}. Free some space, then Resume. Finished pieces are saved; Settings › General › Storage shows what Kalamu keeps.`,
		waitingNotice: (n: number, due: string) =>
			`${n === 1 ? '1 piece is' : `${n} pieces are`} with the provider’s batch service, answered by ${due} at the latest. Kalamu can be closed in the meantime: it collects the answers when it opens again.`,
		heldNotice: (n: number) =>
			`${n === 1 ? '1 piece is' : `${n} pieces are`} still with the provider’s batch service. Resume to collect the answers; nothing is sent or paid for twice.`,
		pace: 'Speed',
		paceName: { fast: 'Faster', economy: 'Cheaper (batch)' },
		/** A sample's page: the rest of its documents, or another model on its pages (#215). */
		sample: {
			first: (n: number) =>
				n === 1
					? 'A sample: the first page of each document.'
					: `A sample: the first ${n} pages of each document.`,
			spread: (n: number) =>
				n === 1
					? 'A sample: 1 page from each document.'
					: `A sample: ${n} pages spread through each document.`,
			next: 'Once you have looked at them, run the rest, or try another model on the same pages.',
			runRest: (model: string) => `Run the rest with ${model}`,
			left: (n: number) => (n === 1 ? '1 page left' : `${n} pages left`),
			about: (cost: string) => `about ${cost}`,
			free: (n: number) =>
				n === 1
					? 'The page already read costs nothing.'
					: `The ${n} pages already read cost nothing.`,
			/** The name of the job that reads every page, after the sample's. */
			restName: (name: string) => `${name} (every page)`,
			compareLede: (model: string) =>
				`Another model reads the same pages beside ${model}. Only the new model is paid for: the pages already read are not sent again.`,
			compareStart: 'Start',
			compareCost: (cost: string) => `About ${cost} for the new model.`,
			/** The name of the comparison, after the sample's. */
			compareName: (name: string) => `${name} (compared)`
		},
		/** Compare with another model, from a finished job, a sample or a project's selection
		 *  (#361): the dialog, and what it says before anything is sent. */
		compare: {
			lede: (models: string) =>
				`Another model reads the same documents beside ${models}. Only the new model is paid for: what was read before comes from what Kalamu kept.`,
			other: 'Other settings',
			otherHint:
				'To compare a model with itself asked otherwise, choose the same model above, then another prompt or thinking level here.',
			prompt: 'Prompt',
			sameModel:
				'This model has read these documents already. To compare it with itself, change its prompt or thinking under Other settings.',
			scope: 'Documents',
			scopeReviewed: (n: number) => `Only the documents you corrected or reviewed (${n})`,
			scopeAll: (n: number) => `Every document (${n})`,
			selected: (n: number) =>
				n === 1 ? 'On the document selected.' : `On the ${n} documents selected.`,
			scoredOn: (_n: number, amount: string, documents: string) =>
				`Scored against the ${amount} you corrected or marked as reviewed, in ${documents}.`,
			noReference:
				'Nothing in these documents was corrected or marked as reviewed, so the comparison will show where the models differ, but no error rates.',
			cost: (cost: string, model: string) => `About ${cost} for ${model}.`,
			/** A model on this computer without a price (#412): said as New job says it. */
			costHere: (model: string) => `Nothing to pay for ${model}: it runs on this computer.`,
			costUnknown: (model: string) => `${model} has no published price.`,
			free: (models: string) =>
				`The results of ${models} cost nothing: they come from what Kalamu kept.`,
			retired: (models: string, n: number) =>
				`${models} ${n === 1 ? 'is' : 'are'} no longer served by ${n === 1 ? 'its provider' : 'their providers'}: ${n === 1 ? 'its' : 'their'} results come only from what Kalamu kept.`,
			readAgain: (n: number, amount: string) =>
				n === 1
					? `${amount} read before is no longer kept, so it will be read again with the earlier model and paid for, on top of the price above.`
					: `${amount} read before are no longer kept, so they will be read again with the earlier model and paid for, on top of the price above.`,
			readAgainRetired: (n: number, amount: string) =>
				n === 1
					? `${amount} read before is no longer kept: a model still served reads it again, paid for on top of the price above, and a model no longer served leaves it unread.`
					: `${amount} read before are no longer kept: a model still served reads them again, paid for on top of the price above, and a model no longer served leaves them unread.`,
			pages: (n: number) => (n === 1 ? '1 page' : `${n} pages`),
			parts: (n: number) => (n === 1 ? '1 part' : `${n} parts`),
			documents: (n: number) => (n === 1 ? '1 document' : `${n} documents`),
			/** Why a project's selection cannot be compared at once. */
			whyNot: {
				several_jobs:
					'The texts of these documents were read by different jobs. Choose documents read by one job.',
				undecided: (titles: string, n: number) =>
					`${titles} ${n === 1 ? 'was' : 'were'} read more than once, with no reading preferred. Choose one in the document first.`,
				no_text: (titles: string) => `Nothing has been read into text from ${titles} yet.`
			}
		},
		empty_new: 'Start a job'
	},
	/** The Jobs page: every job in a table, found, filtered and sorted. */
	allJobs: {
		title: 'All jobs',
		count: (n: number) => (n === 1 ? '1 job' : `${n} jobs`),
		/** The sidebar's link under its most recent finished jobs. */
		link: (n: number) => `All jobs (${n})`,
		search: 'Search names and files',
		anyTask: 'All tasks',
		anyStatus: 'All statuses',
		sortBy: 'Sort by',
		sortNewest: 'Newest first',
		sortOldest: 'Oldest first',
		sortName: 'Name',
		columnName: 'Name',
		columnTask: 'Task',
		columnStatus: 'Status',
		columnPieces: 'Pieces',
		columnCost: 'Spent',
		columnDate: 'Created',
		files: (n: number) => (n === 1 ? '1 file' : `${n} files`),
		noMatch: 'No job matches these filters.',
		selectAll: 'Select all jobs shown',
		select: (name: string) => `Select “${name}”`,
		selected: (n: number) => (n === 1 ? '1 selected' : `${n} selected`),
		clearSelection: 'Clear',
		actions: 'Actions',
		addTo: 'Add to a project…',
		addedTo: (n: number, project: string) =>
			`${n === 1 ? '1 job' : `${n} jobs`} added to the project “${project}”.`,
		delete: 'Delete',
		deleteConfirm: (n: number) =>
			`Delete ${n === 1 ? 'this job' : `these ${n} jobs`}? Files already written stay on disk.`,
		runningKept: 'Running jobs cannot be deleted: pause or cancel them first.'
	},
	status: {
		pending: 'Waiting',
		running: 'Running',
		paused: 'Paused',
		interrupted: 'Interrupted',
		completed: 'Done',
		completed_with_errors: 'Done with errors',
		cancelled: 'Cancelled',
		done: 'Done',
		cached: 'From cache',
		submitted: 'With the provider',
		failed: 'Failed'
	},
	review: {
		title: 'Review',
		back: 'Back to job',
		page: (label: string) => `Page ${label}`,
		/** A page and the label the researcher gave it in New job (#52). */
		pageLabelled: (page: string, label: string) => `${page} · ${label}`,
		pageHalf: (n: number, half: 'left' | 'right') =>
			`Page ${n}, ${half === 'left' ? 'left' : 'right'} half`,
		pageHalfShort: (n: number, half: 'left' | 'right') => `${n}${half === 'left' ? 'l' : 'r'}`,
		passage: (n: number) => `Passage ${n}`,
		turns: (n: number, first: number, last: number) => `Part ${n} (turns ${first}–${last})`,
		segment: (label: string) => `From ${label}`,
		document: 'Whole document',
		video: 'Whole video',
		openVideo: 'Open on YouTube',
		originalFile: (name: string) => `Original: ${name}`,
		originalHint: 'Open the original image of this page',
		videoPlayer: 'The video, in YouTube’s player',
		videoHint: 'Click a line to play the video from there.',
		videoHintOpen: 'Click a line to open the video there on YouTube.',
		playVideo: 'Play the video',
		playVideoNote: 'Plays from YouTube, in its privacy-enhanced player.',
		videoBlocked:
			'This video cannot be played here: its owner may not allow it, or this computer is offline.',
		videoNotHere:
			'YouTube’s player does not play videos inside Kalamu on this computer. Open the video on YouTube instead.',
		previous: 'Previous',
		next: 'Next',
		source: 'Source',
		showOriginal: 'Show the text read',
		showOriginalHint: 'The page’s text as the model was given it, in place of the page image',
		showPage: 'Show the page',
		showPageHint: 'The page image, in place of the text the model was given',
		itemMenu: (name: string) => `What to do with “${name}”`,
		renameItem: 'Rename',
		removeItem: 'Remove from the answers',
		itemKeys:
			'Marked in the source while it has the focus. Enter, or the menu key, renames or removes it.',
		pageImage: 'Page image: the arrow keys move it, with Shift by longer steps',
		itemRemoved: (name: string) => `“${name}” removed from the answers`,
		itemEverywhere:
			'Changed in this document’s corrected answers, for every model that found it. The model’s own answers are kept.',
		/** The button at the end of a list answer that opens a field to add to it. */
		addItem: 'Add',
		addTo: (field: string) => `Add to “${field}”`,
		addName: (field: string) => `Add to “${field}”: one name, or several separated by semicolons`,
		addChoice: (field: string) => `Choice to add to “${field}”`,
		addPlaceholder: 'A name; another name',
		addHint:
			'Enter adds and keeps the field open; Escape closes it. Added for every model that read the document; the models’ own answers are kept.',
		addEmpty: 'Type a name to add.',
		allChosen: 'Every choice is already listed.',
		itemsAdded: (names: string[]) =>
			`${names.map((n) => `“${n}”`).join(', ')} added to the answers`,
		alreadyListed: (names: string[]) =>
			`Already in the list: ${names.map((n) => `“${n}”`).join(', ')}`,
		notAChoice: (names: string[]) =>
			`Not one of this field’s choices: ${names.map((n) => `“${n}”`).join(', ')}`,
		/** Read after a name the researcher added or renamed, which no model listed. */
		yours: (name: string) => `${name}, your correction`,
		yoursHint: 'Added or renamed by you; no model listed it',
		choiceKeys: 'Marked in the source while it has the focus. Enter, or the menu key, removes it.',
		edit: 'Correct',
		save: 'Save correction',
		discard: 'Discard changes',
		revert: 'Back to model output',
		reviewed: 'Reviewed',
		markReviewed: 'Mark as reviewed',
		corrected: 'Corrected',
		showDiff: 'Highlight differences',
		scores: 'Scores',
		cer: 'Character error rate',
		wer: 'Word error rate',
		scoredPages: (n: number) => (n === 1 ? 'on 1 reviewed page' : `on ${n} reviewed pages`),
		noReference:
			'Correct a page, or mark it as reviewed, to score the models against it. Until then, the view shows where they disagree.',
		agreement: (pct: string) => `${pct} different`,
		truncated:
			'The model’s answer stopped at its length limit here, so the end may be missing. Check it against the source, or correct it.',
		truncatedFilter:
			'The provider’s filter stopped the model’s answer here, so the end may be missing. Check it against the source, or correct it; another model may read it whole.',
		truncatedOther:
			'The provider stopped the model’s answer here before its end, so the end may be missing. Check it against the source, or correct it.',
		truncatedRepetition:
			'Kalamu stopped the model’s answer here because it wrote the same words over and over. Read the page again with another model, or turn or crop it first.',
		noPreview: 'No preview for this file type.',
		notDone: 'Not read yet.',
		saved: 'Saved; the result files follow in a few seconds.',
		pieceReviewed: (label: string) => `${label}, reviewed`,
		/** A piece's tile named by its number as well, when its label does not show it (a
		 * recording's "From 00:20:00"), so the name holds what the tile shows. */
		pieceNumbered: (number: string, label: string) => `${number}, ${label}`,
		zoomOutShortcut: '−',
		zoomInShortcut: '+',
		zoomFitShortcut: '0',
		zoomIn: 'Zoom in',
		zoomOut: 'Zoom out',
		zoomHint: (key: string) => `${key} + wheel: zoom · drag: move · double-click: zoom in`,
		turnLeft: 'Turn the page left',
		turnRight: 'Turn the page right',
		regionsShow: 'Show text regions',
		regionsHint:
			'Outline the blocks, lines and words the model placed on the page; select one to find its text',
		regionsFallback:
			'This model did not place the text on this page: check the text against the whole page.',
		regionsLabel: 'Text regions on the page: the arrow keys go from one to the next',
		regionMarked: 'Marked in the text.',
		regionNotPlaced:
			'Not marked in the text: these words stand there more than once, or not exactly as read.',
		regionNotPlacedCorrected:
			'Not marked in the text: the page was corrected, and these words no longer stand there once, exactly as read.',
		regionEstimated:
			'Approximate: the model placed only the whole block, so its lines and words are estimated.',
		regionClose: 'Close',
		/** The researcher's own regions over the scan: drawn, moved, resized, removed. */
		regionEdit: {
			ownHint: 'Show the regions you drew on the page, and draw new ones',
			/** The switch where a page has only the researcher's own regions. */
			showOwn: 'Show regions',
			draw: 'Draw a region',
			drawHint:
				'Drag over the page to draw a box around a part of it. Press again to place a box in the middle of the page and move it with the arrow keys.',
			drawing:
				'Drag over the page to draw the box, or press “Draw a region” again to place one in the middle. Escape cancels.',
			adjusting: (shift: string) =>
				`Drag the box to move it, or its corners and sides to resize it. With the keyboard: the arrow keys move it, ${shift} and the arrow keys resize it, Enter saves, Escape cancels.`,
			box: 'The region’s box',
			moveResize: 'Move or resize',
			done: 'Done',
			cancel: 'Cancel',
			remove: 'Remove',
			putBack: 'Put back the model’s box',
			adjusted: 'You moved or resized this box. The model’s own box is kept and can be put back.',
			yours: 'Your region',
			ownName: (text: string) => (text ? `Your region: ${text}` : 'Your region'),
			adjustedName: (text: string) => `${text} (your box)`,
			text: 'What is written here (optional)',
			textHint: (keys: string) => `Saved when you leave the field, or with ${keys}.`,
			moveCard: 'Move this card',
			moveCardHint:
				'Drag to move this card out of the way, or use the up and down arrow keys. A double click puts it back.',
			menu: 'What to do with this region',
			copyText: 'Copy its text',
			read: 'Read this region again…',
			saved: 'Region saved.',
			removed: 'Region removed.',
			putBackDone: 'The model’s box is back.',
			noPositions:
				'This model did not place the text on this page: check the text against the whole page, or draw a region yourself.',
			noneYet: 'No region on this page yet. Draw one around a part you want to note.',
			said: {
				right: 'Moved right',
				left: 'Moved left',
				up: 'Moved up',
				down: 'Moved down',
				wider: 'Wider',
				narrower: 'Narrower',
				taller: 'Taller',
				shorter: 'Shorter'
			}
		},
		play: 'Play',
		pausePlayback: 'Pause',
		position: 'Position in this piece',
		noAudio: 'This piece could not be played.',
		lines: 'Transcript lines',
		noTimings: 'This model gave no timings, so lines cannot follow the recording.',
		reviewedOf: (n: number, total: number) => `Reviewed ${n} of ${total}`,
		readingText: 'Reading text',
		correcting: 'Correcting',
		/** In a place's readings, where a text has nothing: no words were read there. */
		noText: '(no text)',
		speakers: 'Speakers',
		speakersHint:
			'Give the model’s labels real names. They replace the labels here and in every file; the model’s own output is kept.',
		speakerPlaceholder: 'Name',
		speakerName: (label: string) => `Name for ${label}`,
		speakerRole: (label: string) => `Role for ${label}`,
		speakerRoles: {
			none: 'No role set',
			interviewer: 'Interviewer',
			interlocutor: 'Interlocutor',
			interpreter: 'Interpreter',
			other: 'Other participant'
		},
		saveNames: 'Save names',
		namesSaved: 'Names saved; the result files follow in a few seconds.',
		speakersPieces:
			'This recording was sent in several pieces: the same label may be a different person in each piece. Names apply to the whole recording.',
		yourCorrections: 'Your corrections',
		answers: 'Answers',
		noneFound: 'None found',
		onePerLine: 'One per line.',
		reviewedShortcut: '↵',
		markNotReviewed: 'Mark as not reviewed',
		pages: 'Pages',
		differences: (n: number) => (n === 1 ? '1 difference' : `${n} differences`),
		noDifferences: 'The models agree',
		previousDifference: 'Previous difference',
		nextDifference: 'Next difference',
		differenceOf: (n: number, total: number) => `${n} of ${total}`,
		disagree: 'The models read this differently',
		corrected_here: 'You corrected this',
		useReading: 'Use this reading',
		showReadings: 'Show the readings here',
		copyCompared: 'Copy the whole text compared',
		compareMenu: 'What to do in the text compared',
		inUse: 'In the text',
		ownReading: 'Your own reading',
		ownReadingPlaceholder: 'Type what the source says',
		apply: 'Apply',
		readingKept: 'The model’s text is kept; your choice is stored as a correction.',
		modelText: (label: string) => `${label}, model output`,
		models: 'Models',
		legendDiffer: 'Models disagree',
		legendCorrected: 'Your correction',
		fitWidth: 'Fit width',
		compare: 'Compare',
		compareWith: 'Text compared',
		closeCompare: 'Close the comparison',
		resizeSource: 'Resize the source and the text',
		resizeCompare: 'Resize the text and the compared text',
		addedHere: 'Another model adds words here',
		leftOutHere: 'This model leaves out words here',
		pickReading: 'Choose the correct reading',
		moveReadings: 'Move this box (drag it or use the arrow keys)',
		original: 'Original text',
		changedHere: 'The correction changed this',
		legendChanged: 'Changed from the original',
		originalSiglum: 'O',
		contentsTitle: 'Table of contents',
		entries: (n: number) => (n === 1 ? '1 entry' : `${n} entries`),
		entryPages: 'Pages',
		entryTitle: 'Title',
		addEntry: 'Add an entry',
		removeEntry: 'Remove this entry',
		goToPage: (page: string) => `Show page ${page}`,
		pageReading: 'Read on this page',
		pageNote: 'Also on this page',
		notCombined: 'The pages have not been combined yet.',
		editEntries: 'Correct the entries',
		search: 'Search',
		searchShortcut: 'F',
		copyText: 'Copy text',
		copyTextHint: 'Copy text: the text shown, as plain text, with your corrections',
		copyMenu: 'More ways to copy the text',
		copyShown: 'Copy the text shown',
		copyDocument: 'Copy the whole document’s text',
		textCopied: 'Text copied.',
		documentCopied: 'The whole document’s text is copied.',
		searchText: 'Search this document',
		searchEntries: 'Search the entries',
		found: (n: number) => (n === 1 ? '1 found' : `${n} found`),
		foundAt: (at: number, n: number) => `${at} of ${n}`,
		notFound: 'Not found',
		previousMatch: 'Previous match',
		nextMatch: 'Next match',
		listMatches: 'List',
		listMatchesHint: 'List the matches by page',
		matches: 'Matches',
		moreMatches: (shown: number, n: number) => `The first ${shown} of ${n} are listed.`,
		closeSearch: 'Close the search',
		entriesFound: (n: number, total: number) =>
			`${n} of ${total} ${total === 1 ? 'entry' : 'entries'}`,
		noEntryFound: 'No entry holds these words.',
		searchAnswers: 'Search the answers',
		searchAnswersAndText: 'Search the answers and the document',
		answersFound: (n: number, total: number) =>
			`${n} of ${total} ${total === 1 ? 'answer' : 'answers'}`,
		inDocument: (n: number) => `${n} in the document`,
		noAnswerFound: 'No answer holds these words.',
		rowsTitle: 'Rows on this page',
		rows: (n: number) => (n === 1 ? '1 row' : `${n} rows`),
		rowNumber: 'No.',
		rowActions: 'Row',
		noRows: 'No entry was read on this page.',
		rowsNotRead:
			'This page could not be read, so its entries are missing. Retry it from the job’s page.',
		addRow: 'Add a row',
		insertRow: (n: number) => `Add a row after row ${n}`,
		removeRow: (n: number) => `Remove row ${n}`,
		cell: (column: string, n: number) => `${column}, row ${n}`,
		noChoice: 'None',
		rowsBy: 'Rows read by',
		rowsKept:
			'Each change is saved at once, apart from the model’s rows, which stay as they were. Separate a list’s names with semicolons.'
	},
	/** Correcting a passage selected in the text review with a model. */
	passage: {
		menu: 'What to do with the selected text',
		copy: 'Copy',
		correct: 'Correct this passage with a model…',
		button: 'Correct with a model…',
		buttonHint:
			'Ask a model to correct the selected text. Nothing changes until you accept its proposal.',
		title: 'Correct a passage with a model',
		passage: 'Selected passage',
		context: 'Context sent with it, not to be changed',
		chars: (n: number) => (n === 1 ? '1 character' : `${n} characters`),
		sentCloud: (provider: string, context: number) =>
			`Sent to ${provider}: the selected passage, and up to ${context} characters before and after it from the same page or part, marked as context the model must not change. Nothing else from the document is sent.`,
		sentOffline: (model: string) => `Read on this computer by ${model}; nothing is sent.`,
		sentServer: (server: string, host: string, context: number) =>
			`Sent to the server “${server}” at ${host}: the selected passage, and up to ${context} characters before and after it from the same page or part, marked as context the model must not change. Nothing else from the document is sent.`,
		cut: 'The selection went beyond the text of this page or part: only that text is taken.',
		tooShort: (n: number) => `Select at least ${n} letters or figures.`,
		tooLong: (n: number, max: number) =>
			`The selection is ${n} characters long. At most ${max} are sent at once, so that the corrected passage comes back whole in one answer; correct a longer stretch with a correction job.`,
		costAbout: (usd: string) => `About ${usd}`,
		costStored: 'Asked before: the proposal kept is shown again, at no cost.',
		costOffline: 'On this computer, at no cost.',
		costUnknown: 'This model has no published price.',
		noKey: (provider: string) => `Add a key for ${provider} in Settings first.`,
		notInstalled: (model: string) => `Download ${model} in Settings first.`,
		ask: 'Ask for a proposal',
		waiting: (model: string) => `Waiting for ${model}…`,
		stop: 'Stop waiting',
		stopped:
			'Stopped waiting. If the answer still comes, it is kept, and asking again costs nothing.',
		ready: 'Proposal ready.',
		proposal: 'Proposed correction, with the changes marked',
		removed: 'removed',
		added: 'added',
		notes: {
			context_removed: 'The model gave back some of the context; it was taken out.',
			commentary_removed:
				'The model added words of its own around the passage; they were taken out.',
			length_changed: 'The proposal is much longer or shorter than the passage: check it closely.',
			unchanged: 'The model found nothing to correct.'
		},
		accept: 'Accept',
		edit: 'Edit before accepting',
		editLabel: 'Proposed correction, to edit',
		discard: 'Discard',
		failed: (reason: string) =>
			`No proposal (${reason}). An answer that is not a correction of the passage is not offered: try again, or another model or prompt.`,
		changed:
			'The text under the selection changed while the model was answering, so the proposal was not applied.',
		lookAgain: 'Look again',
		accepted: 'Passage corrected; the result files follow in a few seconds.',
		undone: 'Correction of the passage undone.'
	},
	/** Reading one region of a page again with a model, from the review. */
	regionReading: {
		title: 'Read this region again',
		picture: 'The part of the page that will be read',
		noPicture: 'The part of the page inside the box will be read.',
		readBy: (model: string) => `Read by ${model}`,
		change: 'Choose another model',
		defaultPrompt: 'Default',
		sentCloud: (provider: string) =>
			`Only this part of the page is sent to ${provider}, as a picture. Nothing else from the document is sent.`,
		sentOffline: 'Read on this computer; nothing is sent.',
		sentServer: (server: string, host: string) =>
			`Only this part of the page is sent to the server “${server}” at ${host}, as a picture. Nothing else from the document is sent.`,
		costAbout: (usd: string) => `About ${usd}.`,
		costOffline: 'Free, on this computer.',
		costStored: 'Already read: no cost.',
		costUnknown: 'This model has no published price.',
		noKey: (provider: string) => `Add a key for ${provider} in Settings first.`,
		notInstalled: (model: string) => `Download ${model} in Settings first.`,
		noModel:
			'None of your models reads pictures of pages. Add a key in Settings, or download a model that runs on this computer.',
		read: 'Read',
		waiting: (model: string) => `${model} is reading this part of the page…`,
		stop: 'Stop',
		stopped: 'Stopped. If the answer still comes, it is kept, and reading again costs nothing.',
		ready: 'Reading ready.',
		answer: 'What the model read',
		replaced: 'The words now in the page’s text, and the new ones',
		removed: 'removed',
		added: 'added',
		useRegion: 'Use as this region’s text',
		useText: 'Replace these words in the page’s text',
		edit: 'Edit first',
		editLabel: 'What the model read, to edit',
		copy: 'Copy',
		copied: 'Copied.',
		discard: 'Discard',
		close: 'Close',
		nowhere:
			'Kalamu cannot tell exactly where this region’s words are in the page’s text, so this reading can be copied but not put into the text.',
		failed: (reason: string) => `Nothing to offer (${reason}). Try again, or choose another model.`,
		changed:
			'The words in the page’s text changed while the model was reading, so nothing was replaced.',
		lookAgain: 'Look again',
		acceptedRegion: 'The region’s text is saved.',
		acceptedText: 'Words replaced; the result files follow in a few seconds.',
		undone: 'Reading of the region undone.'
	},
	prompts: {
		title: 'Prompts',
		/** In the masthead, when Prompts was opened from New job: back to the form as it was left. */
		backToNewJob: 'Back to New job',
		hint: 'Each task comes with tested prompts. Edit one to adapt it; your version replaces it until you reset it. Variables: {languages}, {speakers}.',
		builtin: 'Default',
		modified: 'Edited',
		own: 'Yours',
		name: 'Name',
		description: 'Description',
		instructions: 'Instructions (system prompt)',
		userPrompt: 'Request sent with each page',
		userPromptDocument: 'Request sent with each document',
		question: 'What is your research about?',
		questionHint:
			'Optional. Sent with each document, so you write it once for all your interviews. A description typed in Analyse this interview replaces it.',
		themes: 'Your own themes or interview guide',
		themesHint:
			'Optional. One theme per line, sent with each document. Themes typed in Analyse this interview replace them.',
		mergeInstructions: 'Instructions for combining the pages',
		dense: 'Pages full of text',
		denseHint:
			'For newspapers and other pages of close columns. When a job reads several pages in one call, fewer go together, so the answer has room for all their text.',
		save: 'Save',
		duplicate: 'Duplicate',
		copyName: (name: string) => `${name} (copy)`,
		newPrompt: 'New prompt',
		newName: 'My prompt',
		task: 'Used for',
		taskHint: 'A prompt belongs to one task: New job offers it when that task is chosen.',
		newHint:
			'Write your instructions. The request, and for an analysis or a table of contents its fields, start from this task’s default prompt; change them as you need.',
		instructionsPlaceholder:
			'For example: You read printed newspaper pages from French West Africa, 1940 to 1960. Transcribe the text exactly as printed, column by column, keeping the original spelling.',
		discard: 'Discard',
		reset: 'Reset to default',
		/** The questions before a prompt's own version is removed (#388). */
		resetConfirm: (name: string) =>
			`Reset “${name}” to the default? Your version of it is deleted; jobs already run keep the prompt they used.`,
		delete: 'Delete',
		deleteConfirm: (name: string) =>
			`Delete the prompt “${name}”? This cannot be undone; jobs already run keep the prompt they used.`,
		export: 'Export…',
		import: 'Import…',
		imported: (n: number) => `${n} imported`,
		saved: 'Saved',
		unsaved: 'Unsaved changes',
		analysisHint:
			'An analysis is a set of fields to fill in for each document. Create a new prompt, or duplicate one of these to start from it.',
		contentsHint:
			'A table of contents has two steps: instructions for reading each page, and instructions for combining the pages. Every entry has a title and pages; the fields below add what you want for each.',
		dictionary: 'Dictionary',
		dictionaryHint:
			'Sent when you ask a model to propose merges in a project’s dictionary. Edit the instructions to change what it groups; reset restores the default.',
		dictionaryFields:
			'The answer’s fields are fixed (the rows of each group, a label, a reason and a certainty), because the dictionary reads them. The instructions say what to group.',
		/**
		 * Above a default prompt's instructions shown in the interface language (#435), which the
		 * English interface never shows: the model is sent the English.
		 */
		translated: 'Translation for reading. The model receives this prompt in English, as stored.',
		translatedMarks:
			'The marks and values the model must write, such as [illegible] or a field’s choices, are left in English.',
		showOriginal: 'Show the original',
		showTranslation: 'Show the translation',
		/**
		 * Makes the researcher's own copy with the translated text, which is then sent as is.
		 * Shown only beside a translation, so never in English, the defaults' own language.
		 */
		duplicateTranslated: 'Duplicate in English',
		duplicateTranslatedHint:
			'Makes a prompt of your own with this text and the fields’ names in English, sent to the model as written.'
	},
	fields: {
		title: 'Fields',
		hint: 'What to find in each document. Each field becomes a column in the spreadsheet export.',
		name: 'Name',
		kind: 'Answer',
		kinds: {
			text: 'Text',
			list: 'List of names or terms',
			choice: 'One choice',
			choices: 'Several choices',
			cited: 'Passages quoted from the text'
		},
		/** Under a field of quoted passages, which comes with a ready-made prompt. */
		citedNote:
			'Kalamu checks each quotation word for word against the text. What each entry holds comes with the ready-made prompt and cannot be changed here.',
		max: 'At most',
		values: 'Choices, separated by commas',
		valuesPlaceholder: 'Positive, Neutral, Negative',
		instructions: 'What belongs here',
		instructionsPlaceholder: 'For example: towns, villages and regions; mosques count as places.',
		reason: 'Ask for a reason',
		remove: (label: string) => `Remove ${label || 'this field'}`,
		up: 'Move up',
		down: 'Move down',
		add: 'Add a field',
		rowsToggle: 'One row per entry',
		rowsHint:
			'For a register, a directory or a list of names: each page is read on its own, and every entry on it becomes a row whose columns are the fields below. Turned off, the analysis answers once for each document.',
		rowsLabel: 'Entries',
		rowsInstructions: 'Every entry on this page, one row each, in reading order.',
		rowsWhich: 'Which entries to read',
		columns: 'Columns',
		columnsHint:
			'What to read in each entry. Each column becomes a column in the spreadsheet export, with the page and the entry’s place on it.',
		firstColumn: 'Name',
		addColumn: 'Add a column',
		removeColumn: (label: string) => `Remove ${label || 'this column'}`,
		templates: {
			summary: {
				label: 'Summary',
				instructions: 'What this document in particular says: who, what, where, when.'
			},
			people: { label: 'People', instructions: 'People named in the document.' },
			places: { label: 'Places', instructions: 'Places named in the document.' },
			organisations: {
				label: 'Organisations',
				instructions: 'Associations, parties, administrations, companies, religious bodies.'
			},
			keywords: {
				label: 'Keywords',
				instructions: 'Terms someone would search for, specific rather than general.'
			},
			tone: { label: 'Tone', instructions: 'How the document presents its main subject.' },
			custom: { label: 'Other', instructions: '' }
		},
		toneValues: ['Positive', 'Neutral', 'Negative', 'Mixed']
	},
	/** Settings › Spending (#281): the ledger of what was spent, month by month, the default
	 * ceiling and the pause past an estimate; and a job's ceiling at Start and when it is held. */
	/** An analysis that quotes the text, for qualitative analysis software (#285). */
	qda: {
		title: 'For NVivo, MAXQDA or ATLAS.ti',
		lede: 'A REFI-QDA project (.qdpx) these programs import: each text, and each quotation as a passage coded under this analysis, its field and its theme. Each passage says the model proposed it, and whether you checked it. Made from what Kalamu holds; nothing is sent.',
		export: 'Export as a REFI-QDA project…',
		exportOf: (label: string) => `Export ${label} as a REFI-QDA project…`,
		exported:
			'REFI-QDA project saved. In your program, its codes sit under one code named after the analysis: check them before relying on them.'
	},
	spending: {
		title: 'Spending',
		lede: 'What your work cost, month by month, from the record Kalamu keeps on this computer of every paid call. Prices are in US dollars, as the providers set them; the figures are what Kalamu worked out from them, not the providers’ invoices.',
		limitsTitle: 'Limits',
		defaultCeiling: 'Stop a job at (USD)',
		defaultCeilingHint:
			'Offered at Start in New job, and taken by every job started without a ceiling of its own: a workflow’s steps, the rest of a sample. Empty for none.',
		monthCeiling: 'Stop all work in a month at (USD)',
		monthCeilingHint:
			'Once what every job and the search by meaning cost this month reaches this, each job pauses before its next paid call, and says why. Calls already sent are paid. Months follow this computer’s calendar. Empty for none.',
		pastEstimate: 'Pause a job whose cost runs well past its estimate',
		pastEstimateHint:
			'A job that has cost half as much again as its estimate, and at least ten cents more, pauses and says why. Resume lets it go on.',
		reportTitle: 'What was spent',
		year: 'Year',
		allYears: 'Every year',
		month: 'Month',
		cost: 'Cost',
		notPriced: 'Not priced',
		/** Calls on this computer without a cost: nothing to pay (#412). */
		here: 'On this computer',
		hereShare: 'On this computer, nothing to pay',
		byProvider: 'By provider',
		byProject: 'By project',
		noProject: 'No project',
		calls: (n: number) => (n === 1 ? '1 call' : `${n} calls`),
		total: (amount: string) => `${amount} in all`,
		unpricedNote:
			'Calls on this computer, to an engine of Kalamu’s or to a server of your own there given no price, have nothing to pay and are counted apart. Calls to a server of your own on the network given no price are not priced: they are counted apart and never added in as nothing.',
		earlierNote: (day: string) =>
			`Spending before ${day} was counted from the jobs and projects Kalamu held that day; jobs deleted before then are not counted.`,
		nothing: 'Nothing spent yet.',
		export: 'Export as a spreadsheet…',
		exportTitle:
			'Every paid call of the year shown, as an Excel workbook with a CSV file beside it.',
		exportName: 'Kalamu spending',
		exported: 'Spending exported.',
		/** New job's Start. */
		ceiling: 'Stop at (USD)',
		ceilingHint:
			'The job pauses once its cost reaches this; calls already sent are paid, and a batch already sent is paid when it comes back. Empty for no ceiling.',
		ceilingAnalysis:
			'Each job of the reading and the analysis after it takes the ceiling set in Settings › Spending.',
		/** A job Kalamu paused at its ceiling, or past its estimate. */
		ceilingNotice: (limit: string, spent: string) =>
			`Paused by Kalamu: this job has cost ${spent}, which reached its ceiling of ${limit}. Nothing more was sent; finished pieces are saved, and nothing is sent or paid for twice. To go on, set a higher ceiling or none.`,
		newCeiling: 'New ceiling (USD)',
		resumeWith: 'Resume with this ceiling',
		resumeWithout: 'Resume without a ceiling',
		ceilingAbove: (spent: string) => `Set a ceiling above ${spent}, what the job has cost.`,
		pastEstimateNotice: (estimate: string, spent: string) =>
			`Paused by Kalamu: this job has cost ${spent}, well past its estimate of ${estimate}. Look at the cost of the pieces finished before going on. Resume lets it go on, and it is not paused for this again.`,
		/** A job Kalamu paused at the month's ceiling, set in Settings › Spending. */
		monthNotice: (limit: string, spent: string) =>
			`Paused by Kalamu: your work has cost ${spent} this month, which reached the monthly ceiling of ${limit} set in Settings › Spending. Nothing more was sent; finished pieces are saved, and nothing is sent or paid for twice. To go on, raise the monthly ceiling or remove it; it applies to every job.`,
		newMonthCeiling: 'New monthly ceiling (USD)',
		resumeWithMonth: 'Resume with this monthly ceiling',
		resumeWithoutMonth: 'Resume without a monthly ceiling',
		monthCeilingAbove: (spent: string) =>
			`Set a monthly ceiling above ${spent}, what this month has cost.`
	},
	settings: {
		title: 'Settings',
		lede: 'Keys, offline models, other servers, processing, spending, appearance and language.',
		tabsLabel: 'Settings sections',
		tabs: {
			keys: 'API keys',
			offline: 'Offline models',
			servers: 'Other servers',
			general: 'General',
			spending: 'Spending',
			about: 'About'
		},
		/** The welcome at the top of Settings, only while no key is saved and nothing is
		 * installed offline: two ways to start, each opening its tab. */
		welcomeTitle: 'Welcome to Kalamu',
		welcomeLede:
			'To read your documents and recordings, Kalamu needs a model. Choose one of two ways to start; you can add the other later.',
		welcomeOffline: 'Use a model on this computer',
		welcomeOfflineHint:
			'Free, with no account. Nothing leaves your computer. The model is downloaded once; it is slower than an online one.',
		welcomeKey: 'Add a key from an online provider',
		welcomeKeyHint:
			'Faster and often more accurate. You open an account with the provider, which charges for what you use, and your files are sent to it.',
		welcomeGuide: 'New to these tools? The guide explains each step.',
		/** Settings › About, before the guide's link. */
		aboutGuide: 'Step by step, from installing Kalamu to exporting checked results.',
		/** Settings › About, before Kalamu's DOI; shown only once Kalamu has one. */
		aboutCite: 'To cite Kalamu in a publication, give the version above and its DOI:',
		keysTitle: 'API keys',
		keysHint: (keychain: string) =>
			`Keys are stored in ${keychain} and sent only to their provider. Files go directly from this computer to the provider you choose.`,
		keySaved: 'Saved',
		keyMissing: 'No key',
		keyPlaceholder: 'Paste the key',
		save: 'Save',
		test: 'Test',
		remove: 'Remove',
		/** Asked before a provider's key is removed, naming where the system keeps it. */
		removeKeyAsk: (provider: string, keychain: string) =>
			`Remove the ${provider} key? The key saved in ${keychain} is deleted. To use ${provider} again, you will need to paste a key.`,
		getKey: 'Get a key',
		testOk: (n: number) =>
			n === 1 ? 'Key works: 1 model available' : `Key works: ${n} models available`,
		more: 'More choices',
		perMinute: 'Requests a minute, at most',
		perMinuteNone: 'No limit',
		perMinuteHint:
			'For an account whose tier allows few requests a minute. Left empty, Kalamu sends as fast as the provider answers, and slows down for every job by itself when the provider asks.',
		offlineTitle: 'Working offline',
		whisperTitle: 'Transcription with Whisper',
		tesseractTitle: 'Text extraction with Tesseract',
		tesseractHint: (version: string) =>
			`Tesseract ${version} reads printed pages on this computer: nothing is sent, no key or account is needed, and it works without an internet connection once a language is downloaded. It is meant for clean print; handwriting, faded or damaged pages and complex layouts read better with a cloud model. Its speed depends on this computer’s processor: from about a second to several seconds a page. It does not detect the language: download each language you read, then choose it in New job.`,
		latinScript: (languages: string) =>
			`Languages written in Latin letters without a model of their own: ${languages}`,
		noLanguageData: 'No language downloaded yet.',
		ocrTitle: 'Text extraction with OCR models',
		ocrHint:
			'Small vision models trained to read pages, run on this computer: nothing is sent, no key or account is needed, and they work without an internet connection once downloaded. They read degraded print, old newspapers in columns, tables and mixed layouts far better than Tesseract, but are much slower: from tens of seconds to over a minute a page, depending on this computer’s processor, its memory and how much text the page holds. On a Mac, and on Windows and Linux when Kalamu finds a graphics processor it can use, they run on the graphics processor and are several times faster. Like any language model they can write text that is not on the page, so compare doubtful pages with Tesseract or a cloud model. For clean print Tesseract is quicker; for large volumes a cloud model is.',
		ocrSpeed: (seconds: number, graphics: boolean) =>
			`On this computer${graphics ? ', with its graphics processor' : ''}: about ${seconds} s a page, from the pages it read last.`,
		ocrGraphics: (name: string) =>
			`Run Whisper, the OCR and the language models on the graphics processor (${name})`,
		ocrGraphicsHint:
			'Usually faster than the processor, often several times. Only the models known to read correctly on this graphics processor use it; the others read on the processor. If a page fails there, Kalamu reads it again on the processor and keeps to the processor until it is restarted. The offline language models below follow this choice too, putting as much of the model there as its memory holds, and so does Whisper on Windows and Linux: a recording that fails there is transcribed again on the processor. Turn this off to leave the graphics processor free for other work.',
		ocrNotTimed: 'Not yet timed on this computer: the first pages read will tell.',
		ocrNoEngine:
			'This copy of Kalamu was built without the engine that runs OCR models: the installers and the Store’s version carry it.',
		ocrCpu: (missing: string) =>
			`This processor lacks ${missing}, which offline OCR models need. Use Tesseract or a cloud model instead.`,
		llmTitle: 'Analyses with language models',
		llmHint:
			'Small language models from Google, run on this computer, for analyses, tables of contents and corrections: nothing is sent, no key or account is needed, and they work without an internet connection once downloaded. They are far weaker than the cloud models: their answers are plainer, they can miss or invent names and facts, and they follow long instructions less well, so check what they write. They read texts of up to about 11,000 words, and photographed pages; to analyse a PDF, extract its text first. They are slow on a processor, up to several minutes for a long text, and several times faster on a graphics processor: a Mac’s, or on Windows and Linux one Kalamu can use; one with little memory of its own takes part of the model. Each needs several gigabytes of free memory while it runs.',
		llmNoEngine:
			'This copy of Kalamu was built without the engine that runs offline language models: the installers and the Store’s version carry it.',
		llmCpu: (missing: string) =>
			`This processor lacks ${missing}, which offline language models need. Use a cloud model instead.`,
		embeddingTitle: 'Search by meaning',
		embeddingHint:
			'A small model from Google, run on this computer, that lets a project’s search find passages by what they mean, not only by their words, and draws the map of its documents: nothing is sent, no key or account is needed, and it works without an internet connection once downloaded. It reads more than a hundred languages. It is quick, even on a processor, and needs less than a gigabyte of free memory while it runs.',
		embeddingNoEngine:
			'This copy of Kalamu was built without the engine that runs the offline search by meaning: the installers and the Store’s version carry it.',
		embeddingCpu: (missing: string) =>
			`This processor lacks ${missing}, which the offline search by meaning needs. Choose a cloud model for it instead.`,
		embeddingName: 'EmbeddingGemma 2',
		embeddingDescription:
			'Google’s model that places texts of like meaning close together, for texts only, in more than a hundred languages.',
		addLanguageData: 'Download a language for Tesseract',
		/** Beside a language New job asked for whose data is not downloaded. */
		askedByNewJob: 'New job needs this language. Download it here.',
		findLanguageData: 'Find a language by its name',
		oneDownload: 'One download at a time: the next can start once this one is done.',
		offlineHint:
			'Whisper runs on this computer: recordings never leave it, no key or account is needed, and it works without an internet connection once a model is downloaded. It is slower than the cloud models and cannot label speakers. Large v3 Turbo suits most computers.',
		offlineCpu: (missing: string) =>
			`This processor lacks ${missing}, which offline transcription needs. Use a cloud model instead.`,
		modelInstalled: 'Downloaded',
		modelMissing: 'Not downloaded',
		modelDownloading: (pct: number) => `Downloading… ${pct}%`,
		modelStarting: 'Starting the download…',
		modelStopped: (pct: number) => `Stopped at ${pct}%`,
		modelKept: (size: string) =>
			`The ${size} already downloaded are kept: the download will continue from there.`,
		continueDownload: 'Continue download',
		discardDownload: 'Discard',
		modelInUse: 'In use by a job',
		download: 'Download',
		cancelDownload: 'Cancel',
		removeModel: 'Remove',
		size: (bytes: number) =>
			bytes >= 1e9
				? `${(bytes / 1e9).toFixed(1)} GB`
				: bytes > 0 && bytes < 5e5
					? 'less than 1 MB'
					: `${Math.round(bytes / 1e6)} MB`,
		jobsTitle: 'Processing',
		concurrency: 'Pages sent at the same time',
		concurrencyHint:
			'Takes effect the next time Kalamu opens. When a provider asks Kalamu to slow down, every job does so by itself; a limit a minute can be set for each provider under API keys.',
		catalogTitle: 'Models',
		catalogUpdated: (date: string) => `Model list from ${date}`,
		catalogRefresh: 'Check for an updated model list',
		catalogAuto: 'Check at startup',
		catalogRefused:
			'The latest model list from Kalamu’s repository failed Kalamu’s checks, so it is not used. Kalamu keeps the list above.',
		catalogNote:
			'Prices are in US dollars, from each provider’s published list on the date above. They change, so Kalamu shows estimates only. A model marked “preview” may change or be withdrawn.',
		appearanceTitle: 'Appearance and language',
		theme: 'Theme',
		themeSystem: 'Same as the system',
		themeLight: 'Light',
		themeDark: 'Dark',
		language: 'Language of the interface',
		languageSystem: 'Same as the system',
		languageHint:
			'Prompts, the models’ answers and the files Kalamu writes keep their own language: choose the language of the answers in New job.',
		aboutTitle: 'About',
		version: (v: string) => `Version ${v}`,
		dataFolder: 'Data folder',
		/** `{name}` marks a link; the names it shows are in `creditNames`. */
		credits:
			'Kalamu uses {ffmpeg} under the LGPL v2.1 (its {source} is published with each release), {opus} (BSD), {whisper} (MIT), the {models} (MIT), {tesseract} and its language data (Apache 2.0), {leptonica} (BSD), {hayro} (MIT), {llama} (MIT), {lighton} (Apache 2.0), {glm} (MIT) and {gemma} (Apache 2.0). The full licences are in the licences folder installed with the app.',
		creditNames: {
			ffmpeg: 'FFmpeg',
			source: 'source',
			opus: 'Opus',
			whisper: 'whisper.cpp',
			models: 'Whisper models',
			tesseract: 'Tesseract',
			leptonica: 'Leptonica',
			hayro: 'hayro',
			llama: 'llama.cpp',
			lighton: 'LightOnOCR-3',
			glm: 'GLM-OCR',
			gemma: 'Gemma 4'
		},
		privacy:
			'Nothing is sent to the developer: no files, keys, results or usage data. AI output can contain fluent but wrong text; check a sample against the source.',
		/** A release newer than this copy, named by the model list (never in a store's copy). */
		newerRelease: (version: string) => `Kalamu ${version} is available.`,
		releasePage: 'What’s new, and the download',
		hideRelease: 'Hide until the next version',
		storageTitle: 'Stored answers',
		storageHint:
			'Kalamu keeps every answer a model gave, so a page asked for again with the same settings costs nothing. Clearing removes the answers kept from jobs you deleted, to free space on the disk; asking for one of those pages again would be paid for again.',
		clearUnused: 'Clear unused results',
		clearUnusedBusy: 'Available once no job is running.',
		clearUnusedOk: 'Clear',
		clearUnusedDone: (count: number, answers: string, size: string) =>
			count === 0
				? 'No unused answers to remove.'
				: `${answers} ${count === 1 ? 'answer' : 'answers'} removed, ${size} freed.`,
		/** At start-up, when the settings file could not be read and was moved aside. */
		setAside: (path: string) =>
			`Your settings could not be read, so Kalamu started with its defaults. The old file is kept as ${path}.`,
		/** Clear unused results, when counting found none: said without asking. */
		clearUnusedNothing: 'Nothing to remove: every stored answer belongs to a job you kept.',
		/** Clear unused results, asked once counted. */
		clearUnusedAsk: (count: number, answers: string, bytes: number) =>
			`Remove ${answers} ${count === 1 ? 'answer' : 'answers'} kept from deleted jobs (${
				bytes < 1e6
					? 'less than 1 MB'
					: `about ${bytes >= 1e9 ? `${(bytes / 1e9).toFixed(1)} GB` : `${Math.round(bytes / 1e6)} MB`}`
			})? Asking for the same pages again would be paid for again.`
	},
	/** The copies of the job database (Settings, General) and what a launch did to it. */
	database: {
		title: 'Safety copies',
		hint: 'Kalamu keeps copies of its job database, which holds your jobs, your corrections, your projects and the answers you paid for: one each day you open Kalamu, the last three kept, and one before an update changes it. They stay on this computer, in this folder:',
		show: {
			windows: 'Show in File Explorer',
			macos: 'Show in Finder',
			linux: 'Show in File Manager'
		},
		none: 'No copy yet: the first is made a moment after Kalamu opens.',
		listLabel: 'Copies kept',
		kinds: {
			daily: 'Daily copy',
			before_update: 'Before an update',
			set_aside: 'Set aside',
			brought_in: 'From another folder'
		},
		/** A copy's line: its date, what it is, its size. */
		line: (date: string, kind: string, size: string) => `${date} · ${kind} · ${size}`,
		setAsideHint:
			'A file set aside is your job database as it was when a copy took its place, or when it could not be read. Kalamu never deletes it: you can delete it yourself once you no longer need it.',
		open: 'Open this copy…',
		openBusy: 'Available once no job is running.',
		openAsk: (date: string) =>
			`Open the copy of ${date} in place of your job database? Kalamu will restart. Your database as it is now is kept in the copies folder, so nothing is deleted, but what you did after ${date} will not show.`,
		openOk: 'Open and restart',
		skipped: (free: string) =>
			`No copy was made this time: the disk would have been left with too little free space (${free} free). Free some space so that Kalamu can make copies again.`,
		damaged:
			'Kalamu found damage in its job database a moment after it opened. Open the newest copy below to go back to it.',
		damagedAsk: (date: string) =>
			`Kalamu found damage in its job database. Open the copy of ${date} in its place? Kalamu will restart. The damaged file is kept in the copies folder, so nothing is deleted, but what you did after ${date} will not show.`,
		damagedNoCopy:
			'Kalamu found damage in its job database, and there is no copy of it yet. Export what matters to you now; Kalamu’s logs say more.',
		later: 'Not now',
		restored: (date: string) =>
			`The copy of ${date} is open in place of your job database. The database it replaced is kept in the copies folder.`,
		restoreFailed:
			'The copy you chose could not be opened, so Kalamu opened your job database as it was. Kalamu’s logs say why.',
		startedEmpty:
			'Your job database could not be read, so Kalamu started with an empty list. The damaged file is kept in the copies folder.',
		/** At start-up: jobs whose record this version cannot read, left out of the list. */
		unreadable: (names: string, count: number) =>
			count === 1
				? `One job could not be read by this version of Kalamu, so it is not listed: ${names}. Its record is kept as it is; a newer version of Kalamu may read it.`
				: `${count} jobs could not be read by this version of Kalamu, so they are not listed: ${names}. Their records are kept as they are; a newer version of Kalamu may read them.`
	},
	/** Settings › General › Safety copies: the newest copy kept in a second place, a folder the
	 * researcher chooses, and a copy opened from another folder (#304). */
	secondPlace: {
		title: 'A copy in a second place',
		hint: 'These copies are on this computer, so a lost, stolen or broken computer takes them with it. Kalamu can also put the newest copy in a folder you choose: one that OneDrive, Google Drive, iCloud Drive, Dropbox or Proton Drive keeps in sync, or a USB drive.',
		choose: 'Also keep a copy in another folder…',
		refused: {
			not_absolute: 'Choose a folder.',
			missing: 'This folder cannot be found. Choose another one.',
			inside_data:
				'This folder is inside Kalamu’s data folder, so it would be lost with this computer too. Choose another one.',
			redirected:
				'This folder is part of the place this computer keeps for Kalamu itself, which no service syncs. Choose another one.'
		},
		/** A second place refused while projects are kept on this computer (#282). */
		keptHere: (names: string, count: number) =>
			count === 1
				? `The project ${names} is kept on this computer, so no copy of your job database may leave it: a copy holds every project.`
				: `The projects ${names} are kept on this computer, so no copy of your job database may leave it: a copy holds every project.`,
		/** The question before a folder is used, in parts: where, who syncs it, what a copy holds. */
		askWhere: (folder: string) =>
			`Each day you open Kalamu, it will put the newest copy of your job database in this folder, and remove the copy it put there before:\n\n${folder}`,
		askService: (service: string) =>
			`${service} syncs this folder, so the copy will also be kept on ${service}’s servers.`,
		askUnnamed: 'A cloud service syncs this folder, so the copy will also be kept on its servers.',
		askMaybe: (service: string) =>
			`${service} may sync this folder, if you turned that on. The copy will then also be kept on its servers.`,
		askUnknown:
			'Kalamu cannot tell whether a service syncs this folder. If it is on this computer’s own disk and nothing syncs it, the copy will be lost with the computer.',
		askWhat:
			'The copy holds everything: the text of your sources, your transcripts and corrections, your projects and your dictionary.',
		ok: 'Keep a copy there',
		sending: 'Putting the newest copy there…',
		done: 'A copy is now kept there too.',
		/** The toast once a folder is chosen but no copy went there yet, with why (#381). */
		chosenNoCopy: (why: string) => `Kalamu will put its copies in this folder from now on. ${why}`,
		on: 'The newest copy is also kept in this folder:',
		/** The copy there: the date of the database it holds, its size. */
		there: (date: string, size: string) => `Copy there: ${date} · ${size}`,
		noneYet: 'No copy there yet: the next one is put there a moment after Kalamu opens.',
		unreachable:
			'This folder cannot be reached just now (a drive not plugged in, or a service signed out), so no copy was put there. Kalamu tries again the next time it opens.',
		skipped: (needed: string, free: string) =>
			`No copy was put there: its disk must keep 1 GB free beyond the copy (${needed}), and it has ${free} free.`,
		failed:
			'No copy could be put there. Kalamu’s logs say why; it tries again the next time it opens.',
		/** The newest copy is there, but one Kalamu put there earlier could not be removed (#381). */
		earlierLeft:
			'An older copy Kalamu put there could not be removed yet (its sync service may still be using it). Kalamu tries again the next time it opens.',
		heldBack: (names: string, count: number) =>
			count === 1
				? `No copy is put there while the project ${names} is kept on this computer. The copy already there stays: delete it yourself if it must not be kept there.`
				: `No copy is put there while the projects ${names} are kept on this computer. The copy already there stays: delete it yourself if it must not be kept there.`,
		stop: 'Stop keeping a copy there',
		stopAsk: (folder: string) =>
			`Stop putting copies in ${folder}? The copy already there stays: delete it yourself if you no longer want it there.`,
		stopOk: 'Stop',
		bringIn: 'Open a copy from another folder…',
		bringInHint:
			'On a new computer, or after a loss: open the copy you kept in another folder. Kalamu checks it before offering to open it.',
		bringing: 'Checking the copy…',
		bringRefused: {
			not_kalamu: 'This file is not a copy of Kalamu’s job database.',
			newer: 'This copy was made by a newer version of Kalamu. Update Kalamu, then open it again.',
			damaged:
				'This copy cannot be read whole: it may not be fully downloaded yet, or it was damaged. Try again once your service has finished syncing it, or choose another copy.',
			too_little_room: (needed: string, free: string) =>
				`There is not enough free space to bring this copy in: it takes ${needed}, and 1 GB must stay free beyond it (${free} free).`
		}
	},
	/** Settings › General › Storage: the data folder, what each part takes, and moving it (#288). */
	storage: {
		title: 'Storage',
		hint: 'Everything Kalamu keeps is in its data folder, on this computer:',
		show: {
			windows: 'Show in File Explorer',
			macos: 'Show in Finder',
			linux: 'Show in File Manager'
		},
		measuring: 'Measuring what each part takes…',
		total: (size: string, files: string) => `${size} in ${files} files.`,
		free: (size: string) => `${size} free on this disk.`,
		unreadable: (count: number) =>
			count === 1
				? 'One folder or file could not be read and is left out.'
				: `${count} folders or files could not be read and are left out.`,
		listLabel: 'What each part takes',
		parts: {
			models: 'Offline models',
			originals: 'Original files from project files',
			job_database: 'Jobs, answers and corrections',
			frozen: 'Frozen texts and items’ pages',
			search_index: 'Word search index',
			vectors: 'Search by meaning',
			safety_copies: 'Safety copies',
			logs: 'Logs',
			working: 'Working copies',
			other: 'Settings, prompts and the rest'
		},
		/** What clearing each part costs, and where it is cleared. */
		costs: {
			models:
				'Remove a model in Settings › Offline models; downloading it again costs nothing but the time.',
			originals:
				'Removed with the project that brought them. Its jobs then show those files as missing.',
			job_database:
				'Your work: never cleared here. Clear unused results, below, shrinks it; deleting a job removes its corrections.',
			frozen:
				'Kept: the jobs that read them would no longer find their text. Removed when Kalamu is uninstalled.',
			search_index:
				'Made again from your results, on this computer and for nothing: Prepare the text again, in a project’s search.',
			vectors:
				'Made again only by sending the text to be embedded again, which is paid for again: kept unless you remove a project’s preparation.',
			safety_copies:
				'The last three daily copies and one before an update are kept and replaced by themselves. A file set aside may be deleted once you no longer need it.',
			logs: 'Removed by themselves after thirty days.',
			working:
				'Copies of recordings converted for listening are made again when played; the rest is removed when done.',
			other: 'Small: your settings, prompts, pipelines, workflows and the window’s own data.'
		},
		clearListening: 'Clear the copies for listening',
		clearListeningDone: (size: string) => `${size} freed.`,
		moveTitle: 'Move the data folder',
		moveHint:
			'To a larger disk, or an encrypted one. Kalamu copies everything and checks each file, then uses the new folder from the next time it opens. The old folder stays as it was until you remove it.',
		move: 'Move…',
		moveBusy: 'Available once no job is running.',
		moveStoreBuild:
			'The Mac App Store’s Kalamu keeps its data in the folder macOS gives it, which it cannot move. The copy from Kalamu’s disk image can.',
		/** Asked once the destination is checked. */
		moveAsk: (to: string, size: string, free: string) =>
			`Copy ${size} into ${to}? That disk has ${free} free. Kalamu checks each file, then uses the new folder from the next time it opens; until then nothing changes, and you can cancel.`,
		moveWarning: (service: string) =>
			`${service} may sync this folder. A synced folder can damage the job database while Kalamu writes to it: choose a folder outside it unless you know it is not synced.`,
		moveOk: 'Copy',
		refused: {
			not_absolute: 'Choose a folder.',
			same: 'This is the data folder already.',
			inside_current: 'This folder is inside the data folder: choose one elsewhere.',
			holds_current: 'This folder holds the data folder: choose one elsewhere.',
			synced: (service: string | null) =>
				`${service ?? 'A cloud service'} syncs this folder. A synced folder can damage the job database while Kalamu writes to it: choose a folder outside it.`,
			redirected:
				'Windows keeps this folder for the Microsoft Store’s apps, and removes it with them: choose a folder outside AppData.',
			moved_from: (folder: string) =>
				`${folder} is where Kalamu’s data was before it was moved, left as it was. To come back to this place, rename that folder or move it elsewhere (keep it until you are sure you no longer need it: anything done there while the moved folder could not be found is only in it), then choose this place again. Kalamu copies the data folder in use there and uses it from the next time it opens.`,
			not_empty: (folder: string) =>
				`${folder} already holds files: choose an empty folder, or another place.`,
			too_little_room: (needed: string, free: string) =>
				`That disk has ${free} free; the copy needs ${needed}, a gigabyte to spare included.`,
			unreachable: (detail: string) => `That folder cannot be reached (${detail}).`
		},
		copying: (done: string, total: string, files: string, totalFiles: string) =>
			`Copying and checking: ${done} of ${total}, ${files} of ${totalFiles} files…`,
		stop: 'Stop',
		copied: (to: string) => `Copied and checked. Kalamu uses ${to} from the next time it opens.`,
		restart: 'Restart now',
		cancelMove: 'Cancel the move',
		stopped: 'The copy was stopped and removed. Nothing changed.',
		copyFailed: (reason: string) => `The copy failed and was removed; nothing changed. (${reason})`,
		copyFull: 'That disk filled during the copy, which was removed. Nothing changed.',
		movedFrom: (from: string) =>
			`The data folder was moved when Kalamu opened. The old folder, ${from}, is left as it was: remove it once you have checked that your work is here.`,
		previous: (from: string) =>
			`The previous data folder, ${from}, is no longer used. You may remove it.`,
		failed: (to: string) =>
			`The move to ${to} could not be finished when Kalamu opened, so the old folder is still in use and the copy was removed. Kalamu’s logs say why.`,
		missing: (folder: string) =>
			`The moved data folder, ${folder}, was not found when Kalamu opened, so Kalamu opened with the folder on this computer. Connect its disk and restart Kalamu to use it again.`
	},
	report: {
		/** Bugs and feedback; also the way Store policy 11.16 asks for to flag harmful output,
		 * which the note names so a reviewer finds it. */
		link: 'Report a problem',
		review: 'Report a problem',
		note: 'A bug, an idea, or offensive output from a model: tell us on GitHub. It opens in your browser; Kalamu sends nothing, so share only what is safe to make public.'
	},
	/** Settings › About: one zip of the logs and how Kalamu is set up, to attach to a report
	 * (#289). Rust decides what goes in; the dialog lists it before saving. */
	diagnostics: {
		button: 'Save a diagnostics file…',
		title: 'Save a diagnostics file',
		lede: 'One zip file to attach to a bug report, so that what went wrong can be found. Kalamu does not send it: you choose where it is saved, and you can open it to see what it holds.',
		reading: 'Gathering what the file will hold…',
		inFile: 'In the file',
		parts: {
			readme: 'What each file is, in English',
			about:
				'The versions of Kalamu, the system, the webview, FFmpeg, llama.cpp and Tesseract, the offline models installed and the graphics processor found',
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
	},
	/** A failure nobody expected: a screen that broke as it was drawn, or an error no code
	 * caught. Both are written to the log. */
	unexpected: {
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
	},
	glossary: {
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
			find: 'Go to the filter or search field: on Jobs, a project’s documents, its search and dictionary, and here',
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
			passageMenu: 'On text selected in the text: the menu to copy it or have a model correct it',
			nextDifference: 'Next place where the models differ, its readings open',
			previousDifference: 'Previous place where the models differ',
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
				text: 'Whisper is an open speech-recognition model that Kalamu runs on your own computer, after a one-time download in Settings. Nothing is sent anywhere and nothing is billed. It is slower than the cloud models and cannot tell speakers apart.'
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
				text: 'The share of characters, or of words, that a model got wrong compared with the ground truth: those added, left out or replaced, divided by the length of the correct text. A character error rate of 2% is about one character wrong in fifty. Kalamu counts them only on the pages you reviewed, so they show the errors you caught, not the ones you missed. A comparison made from a finished job is measured against the pages you had corrected or reviewed in that job, frozen when the comparison was made: a later correction does not change it.'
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
				text: 'A computer that runs models for you or your institution rather than for a company: Ollama on this computer or another in your office, or a service your university or computing centre offers its members, at an address that speaks like OpenAI’s. Add one in Settings › Other servers. Kalamu tries each of its models with three small requests (an answer, a picture read, a form filled) and offers it only for what it did. Your files go only to that server, and no provider bills the work; a key, when the server asks for one, is kept in the system’s keychain. A server elsewhere on the network is not this computer: a project kept on this computer uses only one at an address on this computer.'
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
				text: 'A project locked so that its documents are read only by engines on this computer: Tesseract, Whisper, the models Kalamu downloads, and a server of your own at an address on this computer. Set it with Keep on this computer, on the project’s page. New job, workflows, the dictionary’s proposals, the review and the search by meaning then offer nothing else, and Kalamu refuses any other, so a cloud model cannot be chosen by mistake. Lift the lock to let the documents be sent again once a model elsewhere is chosen.'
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
				'The original PDF with an invisible text layer, so it can be searched and its text copied. Only from models that report where text sits on the page: currently Tesseract and Mistral OCR.',
			alto: 'Each page’s text with where every block, line and word sits, in the ALTO standard that digital libraries, eScriptorium and Transkribus read. Only from models that report where text sits on the page: Tesseract places each word; Mistral OCR places paragraphs, whose lines and words are then estimated. Corrections keep their words’ places.',
			page_xml:
				'Each page’s text in a file of its own (name.p0001.page.xml), with where every region, line and word sits, in the PAGE format that Transkribus, eScriptorium and Aletheia read. Only from models that report where text sits on the page: Tesseract places each word; Mistral OCR places blocks, whose lines are then estimated and marked as such. Corrections keep their words’ places.',
			provenance: 'Always written beside the results: how they were made (see Provenance).'
		}
	},
	support: {
		title: 'Support development',
		/** Says plainly that paying changes nothing in the app. */
		/** `{author}` is a link to the author's page. */
		note: 'Kalamu is a project by {author} (University of Bayreuth). If it is useful to you, you can help fund its development. Supporting is entirely optional and does not unlock additional features.',
		link: 'Buy me a coffee'
	},
	/** Asked once for each cloud provider, before the first job, workflow run or dictionary
	 *  proposal sends the researcher's files to it. */
	/** Settings › Other servers: a server of the researcher's own (Ollama, a university's
	 *  service), found at its address, each model tried before it is offered. */
	servers: {
		title: 'Other servers',
		intro:
			'Use the models of a server you or your institution run: a service your university or computing centre offers its members, or Ollama on this computer or another one in your office. Kalamu tries each model before offering it, and your files go only to the server you add.',
		guide: 'How to add a server',
		empty: 'No server added yet.',
		add: 'Add a server',
		addTitle: 'Add a server',
		editTitle: (name: string) => `Change “${name}”`,
		name: 'Name',
		nameHint: 'Your own name for it, shown wherever a provider’s name is.',
		address: 'Address',
		addressHint:
			'Where the server answers. Ollama on this computer answers at http://localhost:11434.',
		asksKey: 'This server asks for a key',
		key: 'Key',
		keyHint: (keychain: string) => `Kept in ${keychain} and sent only to this server.`,
		keyKept: (keychain: string) =>
			`A key is saved in ${keychain}. Leave the field empty to keep it.`,
		keyRetype: 'The saved key was given for the address as it was: type it again for this address.',
		connect: 'Connect',
		connecting: 'Connecting…',
		/** What answered, in one line. `where` is `thisComputer` or `network`. */
		foundOllama: (version: string, where: string) => `Ollama ${version}, ${where}.`,
		foundOpenAi: (where: string) => `An OpenAI-style server, ${where}.`,
		thisComputer: 'on this computer',
		network: (host: string) => `on the network at ${host}`,
		unencrypted:
			'This address starts with http://: your files travel over the network unencrypted. Use it only on a network you trust, or ask whoever runs the server for an https:// address.',
		unencryptedKey:
			'This address starts with http://: your files and the key travel over the network unencrypted. Use it only on a network you trust, or ask whoever runs the server for an https:// address.',
		modelsTitle: 'Models on this server',
		modelsHint: 'Tick the models to use. Kalamu tries each one before offering it.',
		noModels: 'This server has no models yet. Add one on the server, then connect again.',
		/** What the server says of a model, beside its name. */
		readsImages: 'reads images, the server says',
		noImages: 'does not read images, the server says',
		imagesUnknown: 'the server does not say whether it reads images',
		elsewhere: (host: string) => `Runs at ${host}, not on this server, so it cannot be added.`,
		/** Beside a model's size on disk: its size in parameters, as the server writes it. */
		parameters: (size: string) => `${size} parameters`,
		loaded: 'loaded',
		notLoaded: 'not loaded',
		/** The models the server says write no answer, listed apart and never tried. */
		apartTitle: 'Not offered for work',
		apartHint:
			'The server says these models write no answer, so they can neither read a page nor fill a form.',
		apart: {
			embeddings: 'An embedding model: it turns texts into numbers for searching.',
			speech: 'A speech model: it hears recordings and writes no answer.',
			other: 'It writes no answer, the server says.'
		},
		added: 'Added',
		more: 'More choices',
		/** Below the models: the server's own, apart from the last model's (#418). */
		serverMore: 'More choices for this server',
		context: 'Reads up to',
		maxOutput: 'Longest answer',
		tokens: 'tokens',
		contextHint: 'In tokens, the answer included. More takes more of the server’s memory.',
		maxOutputHint: 'In tokens.',
		/** Before `contextHint`, where the server says what the model was trained to read. */
		contextTrained: (tokens: string) => `Trained to read up to ${tokens} tokens.`,
		pictureSide: 'Largest side of a picture',
		pictureSideHint:
			'In pixels, from 512 to 7,680. A page is made smaller to fit before it is sent: smaller takes less of the server’s memory, but small writing may be lost.',
		pictureSideOut: 'From 512 to 7,680 pixels.',
		/** Under a model's two limits, as they are typed: what saving would refuse. */
		limitsNoAnswer: '“Longest answer” must be more than 0 tokens.',
		limitsTooSmall:
			'This model must read more tokens than its longest answer: raise “Reads up to”, or lower “Longest answer”.',
		/** In the form, under a model added before whose digest on the server is not its trial's. */
		changedSince: (day: string | null) =>
			day
				? `Changed on the server since its trial on ${day}, so “Try and save” tries it again.`
				: 'Changed on the server since its trial, so “Try and save” tries it again.',
		priceIn: 'Price per million tokens read',
		priceOut: 'Price per million tokens written',
		priceHint:
			'In US dollars. Left empty, a job’s cost reads as nothing to pay for a server on this computer, and as not priced for one on the network, which may cost something.',
		atOnce: 'Requests at the same time',
		atOnceHint: `From 1 to 8. More is faster only if the server answers several at once.`,
		tryAndAdd: 'Try and add',
		/** The same, for a server already added and being changed (#418). */
		tryAndSave: 'Try and save',
		trying: 'Trying… a model can take a few minutes to load the first time.',
		waiting: 'Waits its turn.',
		stop: 'Stop',
		stopped: 'Stopped, so it is not added.',
		/** The two results of a trial, each yes or no, with what follows. */
		readsPages: 'Reads pages',
		fillsForms: 'Fills an analysis’s form',
		yes: 'Yes',
		no: 'No',
		readsPagesYes: 'offered for text extraction',
		readsPagesNo: 'not offered for text extraction',
		fillsFormsYes: 'offered for analyses, corrections and translations',
		fillsFormsNo: 'not offered for analyses, corrections and translations',
		both: 'With both, it is offered for tables of contents too.',
		neither: 'Not offered: it did neither.',
		/** The result of an embedding model's trial (#373). */
		embeds: 'For the search by meaning',
		embedsYes: (n: number) =>
			`turned the trial’s text into ${n} numbers: offered for the search by meaning, the documents’ neighbours and their map, and for nothing else`,
		/** Beside an embedding model's name, before its trial. */
		embedsAbout: (n: number | null) =>
			n
				? `An embedding model: it turns texts into ${n} numbers, the server says. Tried for the search by meaning only.`
				: 'An embedding model: it turns texts into numbers. Tried for the search by meaning only.',
		/** Under an embedding model's *Reads up to*. */
		embedsContextHint:
			'In tokens: the longest passage it is sent at once. Kalamu cuts the text to fit, counting two tokens a character.',
		noAnswer: (reason: string) => `No answer from the model. ${reason}`,
		said: 'The server said:',
		kept: (day: string) => `Tried on ${day} at this address: kept as it was.`,
		notSaved:
			'The server is not saved: none of its models read the trial’s picture, filled its form or turned its text into numbers. Tick other models, or check them on the server, then try again.',
		saved: (name: string) =>
			`“${name}” is saved. Its models are offered in New job for what they did in their trial.`,
		done: 'Done',
		/** The list of servers saved. */
		listTitle: 'Your servers',
		onThisComputer: 'On this computer',
		onNetwork: 'On the network',
		keySaved: 'Key saved',
		offered: {
			pages: 'text extraction',
			forms: 'analyses, corrections and translations',
			both: 'text extraction, analyses, tables of contents, corrections and translations',
			meaning: 'the search by meaning'
		},
		offeredFor: (what: string) => `Offered for ${what}`,
		triedOn: (day: string) => `tried on ${day}`,
		tryAgain: 'Try again',
		tryAgainLabel: (model: string) => `Try ${model} again`,
		edit: 'Edit',
		remove: 'Remove',
		removeAsk: (name: string) =>
			`Remove the server “${name}”? Its jobs and results stay. A job paused or interrupted on it cannot be finished, and saved pipelines and workflows that use it will fail: a server added again is a new server, whose models are chosen again.`,
		removed: (name: string) => `“${name}” removed.`,
		gone: (model: string) => `${model} is no longer on this server, so it was not tried.`,
		/** In the list, under a model whose digest on the server is not its trial's. */
		changedList: (day: string | null) =>
			day
				? `Changed on the server since it was tried on ${day}: the model under this name is not the one tried. Choose “Try again” before using it.`
				: 'Changed on the server since it was tried: the model under this name is not the one tried. Choose “Try again” before using it.',
		/** Above the result of Try again on such a model. */
		wasChanged:
			'The model under this name had changed on the server since its last trial: this trial is of the model there now.',
		/** Under a trial's results: why the model was not found to do what was asked, from the
		 *  trial's reasons (#372). `words` are the model's or the server's own, shortened. */
		reasons: {
			no_pictures: () => 'Its server says this model reads no pictures.',
			picture_misread: (words: string) =>
				`It did not read the number in the picture; it answered: “${words}”`,
			picture_failed: (words: string) => `It could not read the picture: ${words}`,
			form_wrong: (words: string) => `It did not fill the form right; it answered: “${words}”`,
			form_failed: (words: string) => `It could not fill the form: ${words}`,
			text_failed: (words: string) =>
				`It did not answer the text question (${words}), but read the picture.`
		},
		/** Where a model was in the list, once Try again has left it out. */
		removedAfterTrial: (model: string) =>
			`${model} was taken off this server’s list after trying it again. What the trial found:`,
		/** Before a job starts or goes on with a model changed on the server since its trial. */
		changedBeforeJob: (models: string, count: number) =>
			`${models} changed on the server since ${count === 1 ? 'its trial' : 'their trials'}: the model under ${count === 1 ? 'this name is' : 'these names is'} not the one tried, and may not read pages or fill forms as the trial found. Try ${count === 1 ? 'it' : 'them'} again in Settings › Other servers first, or start anyway.`,
		startAnyway: 'Start anyway',
		tryFirst: 'Try again first',
		/** Above a job whose pages failed, its model changed on the server since its trial. */
		changedFailed: (models: string, count: number) =>
			`${models} changed on the server since ${count === 1 ? 'its trial' : 'their trials'}: the model under ${count === 1 ? 'this name is' : 'these names is'} not the one tried, which may be why pages failed. Try ${count === 1 ? 'it' : 'them'} again in Settings › Other servers before retrying.`,
		openServers: 'Open Other servers',
		/** A model and its server, in the two sentences above. */
		modelOn: (model: string, server: string) => `“${model}” on “${server}”`,
		/** Added where a text is said to be too long for a model of the researcher's server. */
		raiseContext: (model: string, server: string) =>
			`To let ${model} read more, raise its “Reads up to” in Settings › Other servers: Edit “${server}”, Connect, then More choices.`,
		/** A server's model in the model lists, which give it no description. */
		summaryOllama: (where: string) => `Ollama ${where}`,
		summaryOpenAi: (where: string) => `An OpenAI-style server ${where}`,
		/** Under a review's request to a server's model without a price. */
		noPrice: 'Not priced: no price is set for this model.'
	},
	consent: {
		title: 'Send your files to an AI provider?',
		/** `providers` is a list of provider names; `policy` the privacy policy's address. */
		ask: (providers: string, policy: string) =>
			`Kalamu is about to send the content of your files to ${providers}: the pages, recordings or text, with the names and any other personal information they hold. Each provider reads them with its AI models under your own account and API key, and keeps them as its own terms say. Kalamu’s developer receives nothing.\n\nYou are asked once for each provider. Kalamu’s privacy policy: ${policy}`,
		/** A server of the researcher's own on the network, as `askServers` and `askBoth` list it. */
		serverNamed: (name: string, host: string) => `the server “${name}” at ${host}`,
		titleServer: 'Send your files to another server?',
		titleBoth: 'Send your files to an AI provider and a server?',
		/** `servers` is a list of `serverNamed`. */
		askServers: (servers: string, policy: string) =>
			`Kalamu is about to send the content of your files to ${servers}: the pages, recordings or text, with the names and any other personal information they hold. They do not go to a company under your own account and key: whoever runs that server reads them with its models under their own rules, and decides what is kept. Kalamu’s developer receives nothing.\n\nYou are asked once for each server, and again if its address changes. Kalamu’s privacy policy: ${policy}`,
		askBoth: (providers: string, servers: string, policy: string) =>
			`Kalamu is about to send the content of your files to ${providers}, and to ${servers}: the pages, recordings or text, with the names and any other personal information they hold. Each provider reads them with its AI models under your own account and API key, and keeps them as its own terms say. A server is not a company under your account: whoever runs it reads them under their own rules, and decides what is kept. Kalamu’s developer receives nothing.\n\nYou are asked once for each provider and each server. Kalamu’s privacy policy: ${policy}`,
		send: 'Send'
	},
	/** The Mac App Store's build, where macOS lets Kalamu write only in folders the researcher
	 *  has chosen. */
	access: {
		/** Before the folder picker opens. `folder` is the folder's name. */
		ask: (folder: string) =>
			`To save results next to your files, Kalamu needs your permission for the folder “${folder}”. Choose that folder in the next window.`,
		choose: 'Choose the folder…',
		/** Another folder was chosen than the one asked for. */
		missing: (folder: string) =>
			`Kalamu may not save in “${folder}”. Choose that folder when asked, or choose one folder for all results under Results.`
	},
	format: {
		txt: 'Text (.txt)',
		markdown: 'Markdown (.md)',
		docx: 'Word (.docx)',
		json: 'JSON',
		srt: 'Subtitles (.srt)',
		vtt: 'Subtitles (.vtt)',
		xlsx: 'Spreadsheet for Excel (.xlsx)',
		csv: 'Table for other tools: R, Python… (.csv)',
		searchable_pdf: 'Searchable PDF',
		alto: 'ALTO XML (word positions)',
		page_xml: 'PAGE XML (one file per page)'
	},
	close: {
		title: 'Jobs are still running',
		body: (tray: string) =>
			`They can keep running in the background, with Kalamu in ${tray}. Or quit now: the jobs pause, finished pages are kept, and you resume them next time from Jobs.`,
		background: 'Keep running in the background',
		quit: 'Pause and quit',
		stay: 'Cancel',
		waiting: (n: number) =>
			n === 1
				? 'Waiting for 1 piece already sent. It is paid for, so Kalamu stores it before closing; this takes a few minutes at most.'
				: `Waiting for ${n} pieces already sent. They are paid for, so Kalamu stores them before closing; this takes a few minutes at most.`,
		quitNow: 'Quit now',
		hidden: (reopen: string) =>
			`Kalamu is still working. Click its icon in ${reopen} to open it again.`
	},
	/** What each operating system calls the places Kalamu uses; `platform.ts` picks one. */
	/** A project saved as one file, to open on another computer or give to a colleague. */
	projectFile: {
		save: 'Save to a file…',
		title: 'Save this project to a file',
		lede: 'One file with this project, to open it on another computer, give it to a colleague, or keep it somewhere safe.',
		reading: 'Looking at what the file will hold…',
		inFile: 'In the file',
		documents: (documents: number, jobs: number) =>
			`${documents === 1 ? '1 document' : `${documents} documents`} and what ${
				jobs === 1 ? '1 job' : `${jobs} jobs`
			} read from them`,
		yourWork:
			'Your corrections and what you marked as checked, the collections, tags and descriptions, and the dictionary',
		never: 'Never in the file: your API keys, your settings, or anything from your other projects.',
		originals: 'Include the original files (scans, recordings)',
		originalsHint: (files: number, size: string) =>
			`${files === 1 ? '1 file' : `${files} files`}, ${size}. Without them, the file holds the text and your work on it, and the pages and recordings stay on this computer.`,
		noOriginals: 'This project has no original files on this computer.',
		originalsMissing: (n: number) =>
			n === 1
				? '1 original file can no longer be found on this computer and will be left out.'
				: `${n} original files can no longer be found on this computer and will be left out.`,
		size: (size: string) => `The file will take ${size}.`,
		/** A size as the sentences around it read it: `about` is in the size, so that none says
		 * “about less than 1 MB”. */
		bytes: (bytes: number) =>
			bytes < 1e6
				? 'less than 1 MB'
				: bytes < 1e9
					? `about ${Math.round(bytes / 1e6)} MB`
					: `about ${(bytes / 1e9).toFixed(1)} GB`,
		saveButton: 'Save…',
		cancel: 'Cancel',
		close: 'Close',
		saving: 'Saving the project…',
		leftOut: (n: number) =>
			n === 1
				? '1 original file was left out: it could not be found, or it changed since it was read.'
				: `${n} original files were left out: they could not be found, or they changed since they were read.`,
		show: {
			windows: 'Show in File Explorer',
			macos: 'Show in Finder',
			linux: 'Show in File Manager'
		},
		fileType: 'Kalamu project',
		open: 'Open a project file…',
		opening: 'Opening the project file…',
		opened: (name: string, documents: number, jobs: number) =>
			`“${name}” is open, with ${documents === 1 ? '1 document' : `${documents} documents`} and ${
				jobs === 1 ? '1 job' : `${jobs} jobs`
			}. It is a new project beside your others: nothing of theirs was changed.`,
		openedWithout:
			'The original files were not saved in it: the text, your corrections and the exports are all here. The pages and recordings will show once their files are found on this computer (Find the files… on the project’s page), or once the project is saved again with its original files.',
		openedPreparations: (n: number, kept: number) =>
			`${
				n === 1
					? 'The way 1 photographed page was turned or cropped came with it'
					: `The way ${n} photographed pages were turned or cropped came with it`
			}, for the next jobs on them.${
				kept === 0
					? ''
					: kept === 1
						? ' This computer had already prepared 1 of those pages its own way: that one was kept as it was.'
						: ` This computer had already prepared ${kept} of those pages its own way: those were kept as they were.`
			}`,
		missingTexts: (n: number) =>
			n === 1
				? 'One corrected text that a job read was not in the file: the job and its results are here, without the text it read.'
				: `${n} corrected texts that jobs read were not in the file: the jobs and their results are here, without the texts they read.`,
		missingText: (what: string, jobs: string) => `${what}, read by ${jobs}`,
		check: 'Check a project file…',
		checkTitle: 'Check a project file',
		checkLede:
			'Kalamu reads the file and checks that everything in it is intact. It does not open it as a project and changes nothing.',
		checking: 'Checking the file…',
		verdict: {
			whole: 'This file is whole: everything in it can be opened.',
			incomplete: 'This file opens, but some texts are missing from it.',
			damaged:
				'This file is damaged: parts of it no longer match what was saved, so it cannot be opened. Ask for it again, or save it again.'
		},
		checkedFile: (name: string, date: string, version: string) =>
			`“${name}”, saved on ${date} by Kalamu ${version}.`,
		textsWhole: (n: number) =>
			n === 1
				? 'The corrected text the jobs read is in it, intact.'
				: `The ${n} corrected texts the jobs read are in it, intact.`,
		checkMissingTexts: (n: number) =>
			n === 1
				? 'One corrected text that a job read is not in the file: opening it brings back the job and its results, without the text it read.'
				: `${n} corrected texts that jobs read are not in the file: opening it brings back the jobs and their results, without the texts they read.`,
		damagedParts: (n: number): string =>
			n === 1
				? 'This part no longer matches what was saved:'
				: 'These parts no longer match what was saved:',
		originalsIn: (n: number) =>
			n === 1 ? '1 original file is in it, intact.' : `${n} original files are in it, intact.`,
		originalsNotChosen:
			'It was saved without the original files (scans, recordings): the text and your work on it are all in it.',
		originalsNotCarried: (n: number) =>
			n === 1
				? '1 original file could not be put in it: it could not be found, or it changed since it was read.'
				: `${n} original files could not be put in it: they could not be found, or they changed since they were read.`,
		toFind: (n: number, missing: string) =>
			n === 1
				? `On another computer, this document will show as “${missing}” until its file is found again:`
				: `On another computer, these ${n} documents will show as “${missing}” until their files are found again:`,
		renamed: (n: number) =>
			n === 1
				? 'Opened on this computer, 1 original file would take another name, because this system does not accept its name as it is, or another file already has it:'
				: `Opened on this computer, ${n} original files would take another name, because this system does not accept their names as they are, or another file already has them:`,
		renamedFile: (documents: string, from: string, to: string) =>
			`${documents ? `${documents}: ` : ''}${from} becomes ${to}`,
		savedChecked: (path: string) =>
			`The project is saved in ${path} and checked: everything in it can be opened.`
	},
	/** A project's missing original files found again in a folder, by their content (#213). */
	originals: {
		notice: (n: number) =>
			n === 1
				? 'The file of 1 document is missing: its results are kept, but its pages cannot be shown or read again.'
				: `The files of ${n} documents are missing: their results are kept, but their pages cannot be shown or read again.`,
		find: 'Find the files…',
		title: 'Find the missing files',
		lede: 'Choose a folder: Kalamu looks through it and its sub-folders for files with exactly the same content as the missing ones, whatever their names. Nothing is moved, copied or changed.',
		choose: 'Choose a folder…',
		another: 'Choose another folder…',
		looking: (n: number) =>
			n === 1 ? 'Looking… 1 file looked at' : `Looking… ${n} files looked at`,
		stop: 'Stop',
		looked: (folder: string, n: number) =>
			`In ${folder}: ${n === 1 ? '1 file' : `${n} files`} looked at.`,
		stopped: 'You stopped the search: here is what it found until then.',
		cutShort:
			'The folder holds too many files, or folders too deep, to look through at once: some were not looked at. Choose a folder closer to the files.',
		found: (n: number) => (n === 1 ? 'Found: 1 file' : `Found: ${n} files`),
		foundAt: (documents: string, path: string) => `${documents}: ${path}`,
		different: 'Same name, other content: not used',
		differentHint:
			'These files have the name of a missing file, but what they hold is not the same, so Kalamu does not use them.',
		missing: (n: number) => (n === 1 ? 'Still missing: 1 file' : `Still missing: ${n} files`),
		none: 'None of the missing files is in this folder.',
		use: (n: number) => (n === 1 ? 'Use this file' : `Use these ${n} files`),
		used: (n: number) =>
			n === 1
				? '1 document uses the file found: its pages show again.'
				: `${n} documents use the files found: their pages show again.`,
		close: 'Close'
	},
	/** The size of the interface and of the text being read (Settings › General, and the keys). */
	textSize: {
		title: 'Text size',
		interface: 'Size of the interface',
		interfaceHint: (larger: string, smaller: string, usual: string) =>
			`Everything in the window, remembered on this computer. ${larger} and ${smaller} change it from any screen, and ${usual} goes back to 100%. In the review of a scan, these keys zoom the scan instead.`,
		reading: 'Size of the text being read',
		readingHint:
			'The text you check and correct in a review, on top of the size of the interface. Remembered on this computer.',
		/** The option for the usual size, after its percentage. */
		usual: (size: string) => `${size} (usual)`,
		/** A line set as the text being read, to see the size chosen. */
		sample: 'The Governor General received the delegates of the Catholic Mission this morning.',
		changed: (size: string) => `Interface size: ${size}`,
		largest: (size: string) => `Interface size: ${size}, the largest`,
		smallest: (size: string) => `Interface size: ${size}, the smallest`
	},
	os: {
		windows: {
			keychain: 'Windows Credential Manager',
			tray: 'the notification area next to the clock',
			reopen: 'the notification area',
			about: 'see Windows’ Settings › System › About'
		},
		macos: {
			keychain: 'the macOS Keychain',
			tray: 'the menu bar',
			reopen: 'the menu bar or the Dock',
			about: 'see Apple menu › About This Mac'
		},
		linux: {
			keychain: 'your desktop’s keyring (Secret Service)',
			tray: 'the tray, if your desktop shows one',
			reopen: 'the tray (or open Kalamu again from your applications)',
			about: 'see your system’s settings, under About'
		}
	},
	/** Settings › Other servers: Ollama found on this computer, and a model downloaded there (#374). */
	ollamaHere: {
		running: 'Ollama is running on this computer.',
		add: 'Add it',
		/** The name the form is filled with; the researcher may change it. */
		name: 'Ollama on this computer',
		install: 'Ollama on this computer: how to install it',
		/** The guide's section on installing Ollama, as the guide in this language names it. */
		installSection: 'before-you-start',
		downloadTitle: 'Download a model',
		downloadIntro:
			'Models Kalamu suggests, by how much memory the computer has. Ollama downloads the model from ollama.com, not Kalamu, and keeps it on this computer; Kalamu then tries it, as any model.',
		/** `about` is where the system shows its memory: `os.about`. */
		memory: (about: string) =>
			`Kalamu does not know how much memory this computer has: ${about}. Choose a model that leaves room to spare.`,
		allThere: 'Every model Kalamu suggests is already on this computer.',
		/** What a model is suggested for; `list` joins the tasks below. */
		forTasks: (list: string) => `Suggested for ${list}`,
		tasks: {
			read_pages: 'reading pages',
			analyse: 'analyses, corrections and translations',
			search_by_meaning: 'the search by meaning'
		},
		downloadSize: (size: string) => `${size} to download`,
		forMemory: (gb: number) => `for a computer with ${gb} GB of memory or more`,
		thinks: 'thinks before it answers, so it is slower',
		download: 'Download',
		downloadLabel: (model: string) => `Download ${model}`,
		stop: 'Stop',
		stage: {
			starting: 'Asking ollama.com for the model…',
			downloading: (done: string, total: string) => `Downloading… ${done} of ${total}`,
			checking: 'Ollama is checking what it downloaded…',
			finishing: 'Ollama is finishing…',
			done: 'Downloaded.'
		},
		stopped:
			'Stopped. Ollama keeps what it downloaded: Download again goes on from where it stopped.',
		/** Once downloaded, before its trial in the list above. */
		pulled: (model: string) => `${model} is on this computer. Kalamu tries it now.`,
		/** Once its trial is over: what it showed is in the list above. */
		pulledTried: (model: string) =>
			`${model} is on this computer and was tried: the list above says what it does.`
	},
	/** Key names in shortcuts; on a Mac the modifier is written ⌘. */
	keys: {
		ctrl: 'Ctrl',
		shift: 'Shift',
		alt: 'Alt',
		escape: 'Esc',
		pageUp: 'Page Up',
		pageDown: 'Page Down',
		home: 'Home',
		end: 'End',
		space: 'Space',
		menu: 'Menu key'
	},
	tray: {
		open: 'Open Kalamu',
		pause: 'Pause all jobs',
		quit: 'Quit',
		quitPausing: 'Pause jobs and quit',
		idle: 'No jobs running',
		/** The status line, its numbers filled in by the app as jobs run: `percent` and `jobs`
		 * are placeholders, to be kept as they are. */
		runningOne: (percent: string) => `1 job running · ${percent}%`,
		runningMany: (jobs: string, percent: string) => `${jobs} jobs running · ${percent}%`
	},
	/** How a model runs on its server, as the server says once it is loaded (#375): after a
	 * model's trial in Settings › Other servers, and on a running job's page; and how long a page
	 * took there, under New job's estimate. Sizes and times come formatted. */
	modelLoad: {
		graphics: (model: string, size: string) =>
			`${model} is wholly in the graphics memory (${size}): the fastest way this server can run it.`,
		partly: (model: string, percent: string, size: string) =>
			`Only ${percent} of ${model} (${size}) fits in the graphics memory; the rest runs on the processor, which slows every page. A smaller model, or a lower “Reads up to”, lets it fit.`,
		processor: (model: string, size: string) =>
			`${model} runs on the processor (${size}), with no graphics memory: as on a computer without a graphics card. Pages take longer than on one with it, and nothing is wrong; a smaller model reads faster.`,
		gigabytes: (size: string) => `${size} GB`,
		megabytes: (size: string) => `${size} MB`,
		context: (tokens: string) => `reads up to ${tokens} tokens`,
		until: (time: string) => `stays loaded until ${time}`,
		pace: (seconds: string) => `about ${seconds} s a page on this server`,
		paceLoading: (seconds: string, loading: string) =>
			`about ${seconds} s a page on this server, and ${loading} s more for the first while the model loads`
	},
	/** Records read with the page before (#54): New job's choice, what the review shows of it. */
	pageBefore: {
		title: 'Entries that run over a page',
		label: 'Read each page with the page before',
		hint: 'For a register or a list whose entries run from one page to the next. Each page is sent with the last entry read on the page before: an entry cut by the page break is marked as continued, and a date such as “the 14th of the said month” is completed beside what is written, with the words it comes from. The pages of a document are then read one after another, which takes longer.',
		cost: (tokens: string, price: string | null) =>
			price
				? `Each page sends and writes about ${tokens} more tokens: about ${price} more for this job.`
				: `Each page sends and writes about ${tokens} more tokens.`,
		pace: (names: string) =>
			`With ${names}, pages read with the page before are sent at once, at the usual price, since each page needs the answer to the one before it.`,
		readWith: {
			first: 'First page of the document: there is no page before.',
			read: 'Read with the last entry of the page before.',
			no_entries: 'The page before has no entry: this page was read alone.',
			not_in_job: 'The page before is not in this job: this page was read alone.',
			not_read: 'The page before could not be read: this page was read alone.',
			cut_off: 'The page before was cut off: this page was read alone.'
		},
		leftOut: (n: number) =>
			n === 1
				? '1 inferred value was left out: its words could not be found.'
				: `${n} inferred values were left out: their words could not be found.`,
		continues: (page: string) => `Continues the last entry of page ${page}`,
		notContinued: 'Not a continuation',
		markContinued: 'Mark as continuing the page before',
		inferred: 'Inferred',
		fromBefore: (page: string, words: string) => `from page ${page}: “${words}”`,
		fromHere: (words: string) => `from this page: “${words}”`,
		dropInferred: (column: string, row: number) =>
			`Remove the value inferred for ${column}, row ${row}`
	},
	common: {
		cancel: 'Cancel',
		/** A question's two answers, in the interface's language rather than the system's. */
		yes: 'Yes',
		no: 'No',
		/** In the toast, after a removal it can take back. */
		undo: 'Undo',
		save: 'Save',
		close: 'Close',
		dismissMessage: 'Dismiss this message',
		loading: 'Loading…',
		/** After a label, before what it labels: French sets a space before it. */
		colon: ':',
		/** Between items of a list that hold commas of their own. */
		semicolon: '; ',
		/** A title quoted in running text. */
		quoted: (text: string) => `“${text}”`,
		/** What the file picker calls the files Kalamu reads. */
		sources: 'Sources',
		unknown: 'Not known',
		/** Said for a value left empty, such as the cost of a job nothing was paid for. */
		none: 'None',
		preview: 'preview',
		retiring: 'retiring',
		/** A model a newer one replaces, kept for set-ups that name it. */
		replaced: 'replaced',
		/** A model its provider no longer serves. */
		retired: 'no longer served',
		/** An offline model not on this computer yet, after its name in a list of models. */
		notDownloaded: 'not downloaded',
		/** Beside a very expensive model's name in a list of models. */
		costly: 'very expensive',
		opensInBrowser: ' (opens in your browser)',
		/** An exported record's Markdown, written under another name than the JSON's. */
		markdownBeside: (name: string) =>
			`The Markdown was saved as “${name}”, since a file of yours already had its name.`,
		/** An exported table's workbook or CSV, written under another name than the file chosen,
		 *  `names` already listed and quoted. */
		tableBeside: (names: string, count: number) =>
			count === 1
				? `The table was saved as ${names}, since a file of yours already had that name.`
				: `The table was saved as ${names}, since files of yours already had those names.`,
		linkFailed: (url: string) => `This page could not be opened in your browser: ${url}`,
		/** Asked before leaving a correction, a prompt or a workflow with changes not saved. */
		unsaved: 'Your changes are not saved. Leave and discard them?',
		discardChanges: 'Discard changes',
		keepEditing: 'Keep editing',
		/** Under a long table drawn a page at a time. */
		shownRows: (shown: number, total: number) => `${shown} of ${total} shown`,
		showMore: (n: number) => `Show ${n} more`,
		/** An error that names the step of a workflow at fault. */
		atStep: (n: number, sentence: string) => `Step ${n}: ${sentence}`
	},
	error: {
		'library.address_empty': 'Paste the address of a IIIF manifest.',
		'library.address_unreadable':
			'This is not an address Kalamu can read. Paste the manifest’s address whole, starting with https://.',
		'library.address_scheme': 'A library’s address starts with https://.',
		'library.address_credentials': 'Leave the user name and password out of the address.',
		'library.address_local':
			'Kalamu asks only addresses on the internet, never this computer or the local network.',
		'library.refused':
			'The library refused the request. The volume may be restricted, or need a sign-in Kalamu does not do.',
		'library.not_found': 'The library has nothing at this address any more.',
		'library.failed': 'The library’s server failed to answer. Try again later.',
		'library.busy':
			'The library asked Kalamu to wait longer than it waits. Try again later: what was fetched is kept.',
		'library.unreachable':
			'The library could not be reached. Check the connection, or that the library’s server answers in https.',
		'library.too_large': 'The library’s answer is larger than Kalamu takes.',
		'library.not_a_manifest':
			'This address gives no IIIF manifest. Look on the library’s page for the IIIF link, often marked with the IIIF logo.',
		'library.no_pages': 'This manifest lists no page.',
		'library.too_many_pages': 'This manifest lists more pages than Kalamu reads as one volume.',
		'library.not_an_image':
			'The library answered with something that is not an image Kalamu reads (JPEG, PNG, TIFF or WebP).',
		'library.no_image': 'None of the pages chosen has an image Kalamu can fetch.',
		'library.stopped': 'Stopped.',
		'library.write_failed': 'The page could not be kept in Kalamu’s data folder.',
		'library.confirm_many': (p: Record<string, string>) =>
			`Confirm that Kalamu should fetch all ${p.count} pages.`,
		'references.empty': 'The file is empty.',
		'references.too_large': 'The file is larger than Kalamu reads (50 MB).',
		'references.too_many':
			'The file holds more than 20,000 references. Export a smaller collection from Zotero.',
		'references.unknown_format':
			'Kalamu reads BibTeX, RIS and CSL JSON. In Zotero, export the collection again in one of these three formats.',
		'references.not_json':
			'The file looks like CSL JSON but is not whole. Export it from Zotero again.',
		'references.not_csl':
			'This JSON file is not a list of references. In Zotero, export the collection as CSL JSON.',
		'references.none': 'Not one reference in the file could be read.',
		'meaning.unavailable': 'The search by meaning is not available in this copy of Kalamu.',
		'meaning.no_model': 'Choose a model for the search by meaning first.',
		'meaning.unknown_model': 'This model is not offered any more. Choose another.',
		'meaning.no_consent':
			'Agree first to send this project’s text to the model’s provider: nothing has been sent.',
		'meaning.running': 'The project’s text is already being prepared.',
		'meaning.model_changed':
			'The model changed on its server since this project’s text was prepared: another model now answers under its name, and its numbers cannot be compared with the old ones. Prepare the text again. What the old model prepared is kept until you remove it.',
		'meaning.empty_query': 'Type a question or a description.',
		'meaning.search_first': 'Search for this question again, then ask for an answer.',
		'meaning.cannot_answer': 'This model cannot write an answer from text. Choose another model.',
		'meaning.month_ceiling':
			'This month’s spending reached the ceiling set in Settings › Spending, so the preparation stopped. What it prepared is kept: raise the ceiling, then choose Update to go on from there.',
		'spending.month_ceiling':
			'This month’s spending has reached the ceiling set in Settings › Spending. Nothing has been sent.',
		'search.too_short': 'Type a word of two letters at least.',
		'search.stopped': 'The search was replaced by a newer one.',
		'search.index':
			'The search could not read its copy of your results’ text. Prepare the text again from the search; your results are not affected.',
		'project.not_found': 'This project, or what it refers to, no longer exists.',
		'project.elsewhere': 'This belongs to another project, or no longer exists.',
		'project.no_name': 'Give it a name.',
		'project.kept_here': (p: Record<string, string>) =>
			`“${p.project}” is kept on this computer: ${p.provider} would send its files elsewhere. Choose an engine on this computer, or lift the lock in the project. Nothing has been sent.`,
		'project.no_tag': 'Type the tag to add.',
		'project.seed': 'A seed is a number of six digits at most.',
		'project.export': 'The export could not be written.',
		'dictionary.no_entry':
			'This entry is no longer in the dictionary. It may have been merged or split.',
		'dictionary.no_label': 'Give the entry a label.',
		'dictionary.namespaces':
			'These come from different fields, people and places for example, and stay apart.',
		'dictionary.kept_apart':
			'You decided to keep some of these apart. Withdraw that decision first to merge them.',
		'dictionary.too_few': 'Choose at least two rows.',
		'dictionary.same_entry': 'These are already in one entry. Take one out of it first.',
		'dictionary.nothing_to_compare': 'This field has fewer than two rows to compare.',
		'dictionary.no_replacement': 'Type a replacement.',
		'dictionary.replacement_is_a_name': 'A replacement must differ from the names it replaces.',
		'dictionary.copy_changed':
			'The text changed since its copy was shown. Look at the copy again before exporting it.',
		'dictionary.copy_dictionary_changed':
			'The dictionary changed since this copy was shown, so the file would not be the copy you read. The copy is shown again: read it before exporting it.',
		'unit.pages_empty': 'Name at least one page.',
		'unit.pages_unreadable': 'Use page numbers and ranges, such as 1, 3-5, 8 (left).',
		'unit.no_such_page': 'This document has no such page.',
		'unit.not_contents': 'Only a table of contents has items.',
		'unit.already_made': 'The items were already made from these entries.',
		'unit.no_pages': 'Give this item its pages first.',
		'unit.not_pdf': 'Only a PDF’s items can be read on their own for now.',
		'unit.not_joinable': 'Only two different items of the same table of contents can be joined.',
		'unit.other_result': 'This item belongs to another table of contents. Open it from there.',
		'unit.bad_split': 'Split an item between two of its pages.',
		'unit.none_chosen': 'Choose at least one item.',
		'job.not_found': 'This job no longer exists.',
		'job.not_text':
			'Only extracted text, transcripts, corrected text and translations can be analysed this way.',
		'job.nothing_read':
			'Nothing has been read yet, so there is nothing to analyse. Run the job, or wait for its first pages.',
		'passage.too_short': 'Select at least 3 letters or figures to correct.',
		'passage.too_long':
			'The passage is too long to correct at once; correct a longer stretch with a correction job.',
		'passage.context': 'The context around the passage is too long.',
		'passage.changed':
			'The text under the selection changed, so nothing was sent or applied. Select the passage again.',
		'passage.empty': 'The model’s answer was empty.',
		'passage.too_different':
			'The model’s answer is too different from the passage to be a correction of it.',
		'passage.not_waiting': 'This proposal is no longer waiting for a decision.',
		'region.not_finite': 'The region could not be measured. Draw it again.',
		'region.outside': 'The region reaches outside the page. Draw it within the page.',
		'region.too_small': 'The region is too small. Draw a larger box.',
		'region.no_page': 'This page is not in the file, so no region can be drawn on it.',
		'region.adjusts':
			'The region you changed is no longer on this page as it was read. Draw the box again.',
		'region.not_found': 'This region no longer exists.',
		'region_reading.changed':
			'The words where this reading would go have changed, so nothing was sent or replaced. Look at the page again.',
		'region_reading.nowhere':
			'This reading has no certain place in the page’s text. Copy it instead.',
		'region_reading.empty': 'The model found no text in this region.',
		'region_reading.cannot_read': 'This model cannot read the text of a page. Choose another.',
		'region_reading.not_waiting': 'This reading is no longer waiting for a decision.',
		'media.region_not_finite': 'The region could not be measured. Draw it again.',
		'media.region_outside_page':
			'The region lies outside the page. Draw it again over the part to read.',
		'media.region_too_small': 'The region is too small to read. Draw a larger box.',
		'media.region_no_page': 'Only a page of a PDF or an image can be read again by region.',
		'media.preparation_invalid':
			'This page cannot be turned or cropped that way. Keep at least a tenth of the page each way, and the fold away from the edges.',
		'media.region_no_images':
			'This model does not read pictures, and a region is sent as one. Choose a model that reads pages.',
		'job.database': 'The job database could not be read or written.',
		'job.running': 'This job is already running.',
		'job.empty': 'Add at least one file and choose a model.',
		'job.no_language': 'Choose the language to translate into.',
		'job.same_setup':
			'This model is already in the job with the same prompt and settings, so it would be compared with itself. Choose another model, or change its prompt or settings.',
		'job.mixed_reading':
			'An analysis giving one row per entry reads page by page, so it cannot be compared with one answering once per document. Choose the same kind of analysis for every model.',
		'job.link_needs_folder':
			'Choose a folder for the results: a YouTube video, or pages fetched from a library, have no folder of their own to write them next to.',
		'source.private':
			'This video is private, so it cannot be read. Only public videos can be transcribed.',
		'source.not_found': 'YouTube has no video at this link: it may have been removed.',
		'source.not_youtube':
			'This is not a link to a YouTube video. Use a watch, youtu.be, Shorts or live link; playlists and channels cannot be read.',
		'media.encrypted':
			'This PDF is password-protected. Remove the password, then add the file again.',
		'media.unsupported': 'This file type is not supported yet.',
		'media.read': (p: Record<string, string>) =>
			p.file ? `${p.file} could not be read.` : 'The file could not be read.',
		'media.pdf': 'The PDF could not be opened.',
		'media.image': 'The image could not be read.',
		'media.no_such_page': (p: Record<string, string>) => `Page ${p.page} is not in this file.`,
		'media.ffmpeg': 'FFmpeg could not convert or cut this file.',
		'media.changed':
			'This file has changed since it was added to the job. Start a new job with it to read it as it is now.',
		'media.page_changed': (p: Record<string, string>) =>
			`The page’s file ${p.file} has changed since it was added to the job. Start a new job with it to read it as it is now.`,
		'media.no_text_to_correct':
			'This file holds no text to correct. Extract its text first, then correct the result.',
		'media.no_text_for_model':
			'This model reads text only, and this file has none. Choose a model that reads PDFs and images.',
		'media.page_without_text': (p: Record<string, string>) =>
			`Page ${p.page} has no text to read: it is a scan without a text layer. Extract its text first, or choose a model that reads page images.`,
		'media.no_pdf_of_pages': 'This model does not read PDFs of several pages.',
		'media.no_text_files': 'This model cannot read text files.',
		'media.analysis_of_text_only':
			'This model reads text only. Extract the text first, then analyse the result, or choose a model that reads PDFs and images.',
		'media.no_whole_pdf':
			'This model does not read PDFs whole. Extract the text first, then analyse the result, or choose a model that reads PDFs.',
		'media.no_images': 'This model does not accept images.',
		'media.image_format': (p: Record<string, string>) =>
			`This model does not accept ${p.format} images and they cannot be converted yet. Convert them to JPEG or PNG, or choose Gemini, which reads them directly.`,
		'media.no_pages_nor_images': 'This model reads neither PDF pages nor page images.',
		'media.photograph_format': 'This photograph cannot be shown: convert it to JPEG or PNG first.',
		'media.analysis_of_pages':
			'An analysis reads a document as one file. Extract the text of these pages first, then analyse the result.',
		'media.analysis_of_image_pages': (p: Record<string, string>) =>
			`This image holds ${p.pages} pages, and an analysis reads a document as one. Save the pages as a single PDF to analyse them together.`,
		'media.document_kind': 'This model cannot read this kind of document.',
		'media.no_youtube':
			'This model cannot read YouTube videos. Choose a Gemini model that reads them.',
		'media.reading_needs_ffmpeg':
			'Reading this file needs FFmpeg, which was not found next to the app.',
		'media.converting_needs_ffmpeg':
			'This model needs the recording converted or split, which needs FFmpeg; it was not found next to the app.',
		'media.no_audio_format': 'No audio format this model takes can be written.',
		'media.playing_needs_ffmpeg':
			'Playing this recording needs FFmpeg, which was not found next to the app.',
		'media.no_playing_format': 'No audio format the player reads can be written.',
		'source.lines_unreadable':
			'The timed lines of the transcript this text was taken from cannot be read. Send the transcript on again with Use this text in a new job.',
		'source.frozen_unreadable':
			'The transcript this text was frozen from can no longer be read. Send it on again with Use this text in a new job.',
		'job.pages_unread':
			'Some pages could not be read. Retry them, and their pages will be combined.',
		'job.no_page_read': 'No page could be read.',
		'job.no_part_read':
			'No part of the text could be read. Retry them, and they will be brought together.',
		'job.batch_ended':
			'The provider ended the batch without answering these pages. Click Retry failed pages to send them again.',
		'job.batch_unreadable':
			'The batch could not be read from the provider. Click Retry failed pages to send them again.',
		'job.batch_overdue':
			'The provider could not be reached about this batch long after it was due, so its answers are given up on. Click Retry failed pages to send them again.',
		'prompt.invalid': 'The prompt could not be saved: it needs a name and instructions.',
		'prompt.no_fields': 'An analysis needs at least one field.',
		'prompt.unnamed_field': 'Every field needs a name.',
		'prompt.duplicate_field': 'Two fields have the same name.',
		'prompt.reserved_field':
			'This is the name Kalamu gives the quotations: give the field another name.',
		'job.cited_needs_text':
			'Quotations can only be found in a transcript or a text. Transcribe or read this file first, then choose Use this text.',
		'job.text_too_long':
			'This text is too long for the model chosen to read at once. Choose a model that reads more.',
		'cited.not_cited': 'This answer holds no quotations to change.',
		'cited.no_entry': 'This entry is no longer in the answers. Look at them again.',
		'cited.no_quotation': 'This quotation is no longer in the answers. Look at them again.',
		'cited.no_field': 'This field is not one of the entry’s.',
		'cited.not_a_choice': 'Choose one of the field’s values, or leave it empty.',
		'cited.not_in_turn': 'Select a passage within one turn of the transcript.',
		'cited.invented':
			'Only quotations Kalamu found word for word in the text can be kept: this one is not among them.',
		'prompt.few_values': 'A choice needs at least two values to choose from.',
		'prompt.empty_group': 'One row per entry needs at least one column.',
		'prompt.nested_group': 'A column cannot itself hold rows.',
		'prompt.two_groups': 'An analysis gives one row per entry once, not twice.',
		'prompt.group_alone':
			'With one row per entry, every field is a column of the row: move the other fields into it.',
		'records.not_records': 'This analysis has no rows to correct.',
		'records.no_row': 'This row is no longer on the page. The rows were read again.',
		'records.no_column': 'This column is not in the analysis.',
		'records.not_a_choice': 'Choose one of the column’s values, or leave the cell empty.',
		'records.no_page_before': 'This page was not read with the page before.',
		'prompt.unnamed_pipeline': 'A pipeline needs a name and at least one model.',
		'workflow.incomplete': 'A workflow needs a name and at least one step, each with a model.',
		'workflow.no_steps': 'A workflow needs at least one step.',
		'workflow.not_earlier': 'A step can only read a step that comes before it.',
		'workflow.not_text':
			'A step can only read the text of an extraction, a transcription, a correction or a translation.',
		'workflow.cannot_read_text':
			'This step’s task does not read text: let it read the files instead.',
		'workflow.not_finished': 'This step has not finished yet.',
		'profile.no_name': 'An export profile needs a name.',
		'profile.no_columns': 'An export profile needs at least one column.',
		'profile.unnamed_column': 'Every column of an export profile needs a heading.',
		'profile.bad_heading': 'A column’s heading must fit on one line.',
		'profile.duplicate_heading': 'Two columns have the same heading.',
		'profile.bad_separator': 'The list separator cannot be empty or hold a line break.',
		'profile.bad_value': 'A column asks for a value Kalamu cannot give.',
		'prompt.invalid_file':
			'This is not a file of Kalamu prompts, a pipeline or a workflow, or it comes from a newer version of Kalamu.',
		'provider.unknown': 'Unknown provider.',
		'provider.missing_key': 'No API key is saved for this provider. Add one in Settings.',
		'provider.consent':
			'Kalamu has not been allowed to send your files to this provider. Start again and choose Send when asked.',
		'provider.unsupported': 'This model cannot do this task.',
		'provider.retired':
			'Its provider no longer serves this model. Choose the model that replaces it in New job.',
		'provider.retired_unkept': (p: Record<string, string>) =>
			`${p.model} is no longer served by its provider, and its earlier answer for this part is no longer kept, so it cannot be read again.`,
		'provider.cannot_read':
			'This model cannot read some of the files: images need a model that reads images, and an analysis of a PDF a model that reads PDFs. Choose another model, or extract the text first and analyse the result.',
		'source.unsupported':
			'One of the files cannot be read for this task. Remove it, or choose another task.',
		'provider.auth': 'The provider rejected the API key. Check it in Settings.',
		'provider.quota': 'Your account with this provider has no credit or quota left.',
		'provider.rate_limited':
			'The provider’s rate limit was reached, even after waiting. Wait a few minutes, then try again.',
		'provider.transient': 'The provider could not be reached.',
		'provider.unreachable':
			'Kalamu could not connect to the provider. Check the internet connection; a job pauses and resumes on its own once the connection is back.',
		'provider.proxy':
			'A proxy or a firewall on this network answered in the provider’s place, so the provider was not reached and the API key was not checked. Ask the network’s administrators, or connect through another network.',
		'provider.blocked': 'The provider refused to return text for this page.',
		'provider.invalid_request': 'The provider rejected the request.',
		'provider.other': 'The provider sent an unexpected response.',
		'provider.invalid_answer':
			'The model’s answer did not give the fields of the analysis, even when asked again. Choose a higher level under Thinking, or another model.',
		'provider.cut_off':
			'The answer stopped at the model’s output limit before it was complete. Send fewer pages in each call, ask for fewer or shorter fields, or choose a model that can write a longer answer.',
		'provider.cut_off_filter':
			'The provider’s filter stopped the answer before it was complete, so it cannot be read: the provider will not write about something in this text. Try another model or provider.',
		'provider.cut_off_other':
			'The provider stopped the answer before it was complete, for a reason other than the output limit, so it cannot be read. Try again later, or choose another model.',
		'provider.cut_off_repetition':
			'The model wrote the same words over and over, so Kalamu stopped its answer before the longest answer and kept nothing of it. Try another model, or turn or crop the page so that it is easier to read, then click Retry failed pages.',
		'provider.not_installed':
			'This offline model, or the language data it needs, has not been downloaded. Download it in Settings.',
		'provider.interrupted': 'Stopped before the end; it will continue when the job resumes.',
		'provider.out_of_memory':
			'The computer ran short of memory, or of graphics memory, for the offline model. Close other apps, then click Retry failed pages.',
		'offline.unknown_model': 'This offline model is not known to this version of Kalamu.',
		'offline.busy': 'Another model is downloading; wait for it to finish.',
		'offline.in_use': 'A running job uses this model; pause it first.',
		'offline.cancelled': 'Download cancelled.',
		'offline.download':
			'The model could not be downloaded. Check your internet connection and try again: the download continues where it stopped.',
		'offline.integrity': 'The downloaded model was damaged and has been discarded. Try again.',
		'offline.io': 'The model file could not be read or written.',
		'offline.no_space':
			'There is not enough free space on the drive that holds the models. Free some space and try again.',
		'output.write': 'The result files could not be written.',
		'disk.full':
			'The disk is full. Free some space, then try again: Settings › General › Storage shows what Kalamu keeps.',
		'disk.short': (p: Record<string, string>) =>
			`Not enough room on the disk: ${diskSize(p.free)} free, where this needs about ${diskSize(p.needed)}. Nothing was written. Free some space or choose another disk, then try again.`,
		'ollama.pull_not_here': (p: Record<string, string>) =>
			`Kalamu downloads a model only to Ollama on this computer, never to a server at ${p.host}.`,
		'ollama.pull_nothing_answers': (p: Record<string, string>) =>
			`Nothing answers at ${p.host}: check that Ollama is running, then try again.`,
		'ollama.pull_refused': (p: Record<string, string>) => `Ollama could not download ${p.model}.`,
		'ollama.pull_silent': (p: Record<string, string>) =>
			`Ollama sent nothing for ten minutes while downloading ${p.model}. Download again: it goes on from where it stopped.`,
		'ollama.pull_unfinished': (p: Record<string, string>) =>
			`The download of ${p.model} ended before the model was whole. Download again: it goes on from where it stopped.`,
		'ollama.pull_not_suggested': (p: Record<string, string>) =>
			`${p.model} is not among the models Kalamu suggests: download it with Ollama itself.`,
		'ollama.pull_busy': 'A model is already being downloaded: wait for it, or stop it.',
		'storage.refused': 'This folder cannot take Kalamu’s data: choose another.',
		'storage.busy': 'A move of the data folder is already under way.',
		'storage.store_build': 'The Mac App Store’s Kalamu cannot move its data folder.',
		'keys.keychain': 'The system’s keychain refused the request.',
		'keys.no_keychain':
			'No keyring is open on this desktop, so the key was not saved. Create or unlock one in your desktop’s password manager (Passwords and Keys on GNOME, KWallet on KDE), then save the key again. Kalamu never keeps keys in a plain file.',
		'keys.format': 'This key contains a character no API key has, so it was not saved.',
		'settings.write': 'The settings could not be saved.',
		'catalog.download': 'The model list could not be downloaded.',
		'catalog.invalid': 'The downloaded model list could not be read.',
		'catalog.refused':
			'The downloaded model list failed Kalamu’s checks, so it is not used. Kalamu keeps the list it has.',
		'file.read': 'The file could not be read or written.',
		'file.open': 'This file could not be opened. It may have been moved or deleted.',
		'file.missing':
			'The file is no longer where it was added, so its pages cannot be shown. Its results are kept; put it back to see it here.',
		'app.internal': 'Something went wrong inside the app.',
		'app.jobs_running': 'Not while a job is running: pause it or wait for it to finish.',
		'app.notDesktop': 'This works only in the desktop app.',
		'project.file_not_kalamu': 'This file is not a Kalamu project file.',
		'project.file_damaged':
			'This project file is damaged, perhaps cut short while it was copied. Ask for it again, or copy it again.',
		'project.file_newer':
			'This project file was saved by a newer version of Kalamu. Update Kalamu, then open it again.',
		'project.file_write':
			'The project file could not be written. Check that there is enough free space, or choose another place.',
		'project.file_read': 'The project file could not be read.',
		'project.frozen_text_missing':
			'The project was not saved: the corrected text a job read, which Kalamu kept as it was then, is no longer in Kalamu’s data folder. A file saved earlier under this name is unchanged.',
		'project.frozen_text_changed':
			'The project was not saved: the corrected text a job read, which Kalamu kept as it was then, has changed since. A file saved earlier under this name is unchanged.',
		/* Settings › Other servers. An address refused names `server` when it comes from the list
		   saved, nothing when it was just typed. */
		'server.address_empty': (p: Record<string, string>) =>
			p.server
				? `The server “${p.server}” has no address. Change it in Settings › Other servers.`
				: 'Type the server’s address, such as http://localhost:11434.',
		'server.address_unreadable': (p: Record<string, string>) =>
			p.server
				? `The address of the server “${p.server}” cannot be read. Change it in Settings › Other servers.`
				: 'This is not an address Kalamu can read. Write it as http://localhost:11434.',
		'server.address_scheme': (p: Record<string, string>) =>
			p.server
				? `The address of the server “${p.server}” must start with http:// or https://.`
				: 'The address must start with http:// or https://.',
		'server.address_credentials': (p: Record<string, string>) =>
			p.server
				? `The address of the server “${p.server}” holds a user name or password. Leave them out, and give a key under “This server asks for a key”.`
				: 'Leave the user name and password out of the address. If the server asks for a key, tick “This server asks for a key” and give it there.',
		'server.address_query': (p: Record<string, string>) =>
			p.server
				? `The address of the server “${p.server}” holds a ? or a #. Leave out what follows them.`
				: 'Leave out what follows ? or # in the address.',
		'server.nothing_answers': (p: Record<string, string>) =>
			`Nothing answers at ${p.host}. Check the address, and that the server’s program (Ollama, for instance) is running on that computer. For another computer, check that it was set to accept connections from the network: Ollama accepts only its own computer’s until told otherwise.`,
		'server.not_a_server': (p: Record<string, string>) =>
			`Something answers at ${p.host}, but it is not a server Kalamu knows: Ollama, or a server that speaks like OpenAI’s. Check the address with whoever runs it.`,
		'server.key_needed': (p: Record<string, string>) =>
			`The server at ${p.host} asks for a key. Tick “This server asks for a key” and give it.`,
		'server.key_refused': (p: Record<string, string>) =>
			`The server at ${p.host} refused the key. Check it with whoever runs the server.`,
		'server.unreadable': (p: Record<string, string>) =>
			`The server at ${p.host} answered, but Kalamu could not read its answer.`,
		'server.not_found': 'This server is no longer in the list. Close the form and look again.',
		'server.not_tried': (p: Record<string, string>) =>
			`${p.model} has not been tried at this address. Try it first.`,
		'server.did_nothing': (p: Record<string, string>) =>
			`${p.model} neither read the trial’s picture, filled its form nor turned its text into numbers, so it is left out.`,
		'server.key_empty':
			'Type the key this server asks for, or untick “This server asks for a key”.',
		'server.key_missing': (p: Record<string, string>) =>
			`“${p.server}” asks for a key: type it, or untick “This server asks for a key”.`,
		'server.bad_id': (p: Record<string, string>) =>
			`The server “${p.server}” is saved under an id Kalamu does not accept. Remove it and add it again.`,
		'server.same_id': (p: Record<string, string>) =>
			`The server “${p.server}” is saved twice under the same id. Remove it and add it again.`,
		'server.no_name': 'Give the server a name.',
		'server.same_name': (p: Record<string, string>) =>
			`A server is already called “${p.name}”. Choose another name.`,
		'server.at_once': (p: Record<string, string>) =>
			`Requests at the same time for “${p.server}” must be from 1 to ${p.most}.`,
		'server.model_no_name': (p: Record<string, string>) =>
			`A model of the server “${p.server}” has no name.`,
		'server.model_twice': (p: Record<string, string>) =>
			`${p.model} is listed twice for the server “${p.server}”.`,
		'server.no_answer_room': (p: Record<string, string>) =>
			`The longest answer of ${p.model} on “${p.server}” must be more than 0 tokens.`,
		'server.context_too_small': (p: Record<string, string>) =>
			`${p.model} on “${p.server}” must read more tokens than its longest answer: raise “Reads up to”, or lower “Longest answer”.`,
		'server.price': (p: Record<string, string>) =>
			`A price of ${p.model} on “${p.server}” is not a number of 0 or more.`,
		'server.trial_day': (p: Record<string, string>) =>
			`The day ${p.model} on “${p.server}” was tried cannot be read. Try it again.`,
		'server.picture_side': (p: Record<string, string>) =>
			`The largest side of a picture sent to ${p.model} on “${p.server}” must be from ${p.least} to ${p.most} pixels.`,
		'server.write': 'The list of your servers could not be saved.',
		'server.key_elsewhere': 'A server’s key is set with the server, in Settings › Other servers.',
		'server.trial_stopped': (p: Record<string, string>) => `The trial of ${p.model} was stopped.`,
		'server.in_use': (p: Record<string, string>) =>
			`“${p.server}” is in use by a running job, or a preparation for the search by meaning. Pause it, or let it finish, then change or remove the server.`,
		'server.removed':
			'This uses a server that was removed in Settings › Other servers. Add the server again, then start a new job with it: a server added again is a new server, which earlier jobs do not name.'
	}
};

export type Messages = typeof en;
