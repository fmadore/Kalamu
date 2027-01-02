// The English interface: the window around every screen: the sidebar, navigation, tasks and words
// shared by every screen. Assembled with the other parts in `index.ts`.

export const locale = { name: 'English', tag: 'en' };

/** Languages a model lists that the system has no name for, or not one a reader would know. */
export const languageNames = {
	kea: 'Kabuverdianu',
	rup: 'Aromanian',
	lg: 'Luganda',
	rn: 'Kirundi',
	ses: 'Songhay (Koyraboro Senni)',
	'he-x-oldprint': 'Hebrew (older print)'
} as Record<string, string>;

export const app = {
	name: 'Kalamu'
};

export const shell = {
	jobs: 'Jobs',
	running: 'Running',
	unfinished: 'Unfinished',
	toCheck: 'For you to check',
	finished: 'Finished',
	noJobs: 'Jobs you start appear here.',
	/** The key after the shortcut modifier (Ctrl, or ⌘ on a Mac: `platform.ts`). */
	newJobShortcut: 'N',
	/** At the sidebar's foot, once anything that runs a job offline is installed. */
	offlineReady: 'Ready to work offline',
	offlineReadyHint: 'Models ready on this computer, no internet needed',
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
	noProjects: 'No active projects. Create or restore one under Projects.',
	projectsUnavailable: 'Could not load projects. Open Projects to try again.',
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
};

export const nav = {
	newJob: 'New job',
	projects: 'Projects',
	workflows: 'Workflows',
	jobs: 'Jobs',
	prompts: 'Prompts',
	settings: 'Settings',
	glossary: 'Glossary',
	/** Back to the screen left, in a masthead. */
	back: 'Back'
};

export const task = {
	text_extraction: 'Extract text',
	text_extractionHint: 'Printed and handwritten documents: PDF, JPEG, PNG, TIFF',
	audio_transcription: 'Transcribe audio',
	audio_transcriptionHint: 'Recordings and video files on this computer: MP3, M4A, WAV, MP4',
	youtube: 'Read a YouTube video',
	youtubeHint:
		'Public videos from their link, sound and picture: a transcript, a description or a summary. Nothing is downloaded',
	analysis: 'Analyse texts',
	analysisHint:
		'Summaries, people and places, tone: you choose what to find. Texts, Word, LibreOffice, RTF, EPUB and HTML files, PDFs and earlier results',
	contents: 'Detailed table of contents',
	contentsHint:
		'Newspaper and magazine issues, archival files, books: one entry per article or item, with its pages',
	references: 'Extract bibliographic references',
	referencesHint:
		'The works that articles, books and theses cite, one row each, checked beside their page and exported for Zotero or LaTeX',
	text_correction: 'Correct existing text',
	text_correctionHint:
		'Machine-read text from a digital library or a PDF, corrected page by page: TXT, Word, LibreOffice, RTF, EPUB, HTML, PDF',
	translation: 'Translate a text',
	translationHint:
		'Text you already have, from a file, a PDF or an earlier result, put into another language page by page: TXT, Word, LibreOffice, RTF, EPUB, HTML, PDF',
	quick_decision: 'Quick decision',
	quick_decisionHint:
		'The same short questions asked of every file, answered yes or no, with one choice or on a scale',
	/** A transcript that came from a subtitle file: a job no model ran, never offered in New job. */
	imported: 'Imported transcript',
	/** A placed extraction imported from PAGE or ALTO XML: no model ran, never offered in New job. */
	imported_ocr: 'Imported extraction'
};

export const useText = {
	button: 'Use this text in a new job',
	short: 'Use this text',
	hint: 'Sends the text, as you corrected it, to a new job without reading the files again. Corrections you make afterwards do not reach the new job.',
	analyse: 'Analyse it',
	analyseHint: 'People and places, a summary, its tone, or fields of your own.',
	references: 'Extract its references',
	referencesHint:
		'The works it cites, each with its authors, date and title, for Zotero or a spreadsheet.',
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
};

export const status = {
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
};

export const common = {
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
	allSources: 'All supported files',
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
	/** Under an answer made outside any job: `model` is its name, with its exact version in
	 *  brackets where the name does not tell it. */
	writtenBy: (model: string, date: string) => `Written by ${model}, ${date}.`,
	/** An error that names the step of a workflow at fault. */
	atStep: (n: number, sentence: string) => `Step ${n}: ${sentence}`
};

export const consent = {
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
};

/** The Mac App Store's build, where macOS lets Kalamu write only in folders the researcher
 *  has chosen. */
export const access = {
	/** Before the folder picker opens. `folder` is the folder's name. */
	ask: (folder: string) =>
		`To save results next to your files, Kalamu needs your permission for the folder “${folder}”. Choose that folder in the next window.`,
	choose: 'Choose the folder…',
	/** Another folder was chosen than the one asked for. */
	missing: (folder: string) =>
		`Kalamu may not save in “${folder}”. Choose that folder when asked, or choose one folder for all results under Results.`
};

export const format = {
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
	page_xml: 'PAGE XML (one file per page)',
	tei: 'TEI XML',
	bibtex: 'BibTeX (.bib)',
	ris: 'RIS (.ris)',
	csl_json: 'CSL JSON (.csl.json)'
};

export const close = {
	title: 'Jobs are still running',
	body: (tray: string) =>
		`They can keep running in the background, with Kalamu in ${tray}. Or quit now: the jobs pause, finished pages are kept, and you resume them next time from Jobs.`,
	/** Only a project's preparation for the search by meaning runs. */
	preparing: {
		title: 'A project is still being prepared for the search by meaning',
		body: (tray: string) =>
			`The preparation can keep running in the background, with Kalamu in ${tray}. Or quit now: it pauses, what is prepared is kept, and you continue it next time from the project’s Search, under Meaning.`
	},
	/** Jobs and a preparation run. */
	both: {
		title: 'Jobs and a preparation are still running',
		body: (tray: string) =>
			`They can keep running in the background, with Kalamu in ${tray}. Or quit now: they pause, what is finished is kept, and next time you resume the jobs from Jobs and continue the preparation from the project’s Search, under Meaning.`
	},
	/** Only an answer asked outside a job is awaited: a passage corrected, a region read again, an
	 *  answer from the passages found, a synthesis or a brief. */
	answers: {
		title: 'An answer you asked for has not come yet',
		body: (tray: string) =>
			`Kalamu can wait for it in the background, in ${tray}. Or quit now: an answer asked of an online service is paid for, so Kalamu waits for it and keeps it before closing; one written on this computer or by a server of your own is stopped.`,
		quit: 'Quit'
	},
	background: 'Keep running in the background',
	quit: 'Pause and quit',
	stay: 'Cancel',
	waiting: (n: number) =>
		n === 1
			? 'Waiting for 1 answer already asked for. It is paid for, so Kalamu stores it before closing; this takes a few minutes at most.'
			: `Waiting for ${n} answers already asked for. They are paid for, so Kalamu stores them before closing; this takes a few minutes at most.`,
	quitNow: 'Quit now',
	hidden: (reopen: string) =>
		`Kalamu is still working. Click its icon in ${reopen} to open it again.`
};

/** The size of the interface and of the text being read (Settings › General › Appearance and
 *  language, and the keys). */
export const textSize = {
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
};

export const os = {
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
};

/** Key names in shortcuts; on a Mac the modifier is written ⌘. */
export const keys = {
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
};

export const tray = {
	open: 'Open Kalamu',
	pause: 'Pause all jobs',
	quit: 'Quit',
	quitPausing: 'Pause jobs and quit',
	idle: 'No jobs running',
	/** The status line, its numbers filled in by the app as jobs run: `percent` and `jobs`
	 * are placeholders, to be kept as they are. */
	runningOne: (percent: string) => `1 job running · ${percent}%`,
	runningMany: (jobs: string, percent: string) => `${jobs} jobs running · ${percent}%`
};
