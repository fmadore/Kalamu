// The English interface: the queue and the list of jobs. Assembled with the other parts in
// `index.ts`.

export const queue = {
	title: 'To check',
	lede: 'Read from stored results — nothing is sent to a model. Only you mark a page as reviewed.',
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
		flagged: (flagged: number, unresolved: number) => `${flagged} flagged, ${unresolved} still open`
	},
	coverageHint:
		'Counted over every result read below, whatever is shown. The reviewed pages are the only ones checked; flagged pages are not a sample of the whole.',
	results: 'Results read',
	resultsExcluded: (n: number) => `${n} set aside`,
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
		wordless: 'Minutes without words',
		passages: 'Passages to check',
		references: 'References to check',
		translation: 'Translation to check',
		register_checks: 'Register checks',
		disagrees: 'Models disagree',
		stale: 'Input changed',
		not_reviewed: 'Not reviewed'
	},
	showResolved: 'Include reviewed',
	resetFilters: 'Reset filters',
	showUnreviewed: (n: number) => `Show unreviewed items (${n})`,
	showWholeProject: 'Show the whole project',
	processing: 'Failed or not read',
	processingHint:
		'Open the job to start it or retry failed pages. Select the row to inspect the source.',
	answers: 'Answers to check',
	allFlaggedResolved: 'All flagged items here are reviewed.',
	nothingFlagged: 'Nothing is flagged here.',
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
		/** A transcript that says nothing for a minute or more, once or several times. */
		wordless: (stretches: number, from: string, to: string) =>
			stretches === 1
				? `No words from ${from} to ${to}`
				: `No words in ${stretches} places, the longest from ${from} to ${to}`,
		/** An analysis that quotes its text: answers set apart, and passages found twice. */
		leftOut: (n: number) =>
			n === 1 ? 'No passage shows 1 answer' : `No passage shows ${n} answers`,
		unsure: (n: number) =>
			n === 1 ? '1 passage stands in several places' : `${n} passages stand in several places`,
		/** A page of a bibliography whose references hold something to look at. */
		references: (n: number) => (n === 1 ? '1 reference to check' : `${n} references to check`),
		/** A page's translation beside its original (#679), one of these after the other. */
		untranslated: (n: number) =>
			n === 1
				? '1 paragraph that nothing seems to translate'
				: `${n} paragraphs that nothing seems to translate`,
		numbers: (n: number) =>
			n === 1 ? '1 number not in the translation' : `${n} numbers not in the translation`,
		terms: (n: number) => (n === 1 ? '1 glossary term not used' : `${n} glossary terms not used`),
		length: (percent: number) =>
			percent === 0 ? 'An empty translation' : `${percent}% as long as usual`,
		registerBroken: (n: number) =>
			n === 1 ? '1 broken register rule' : `${n} broken register rules`,
		registerIncomplete: (n: number) =>
			n === 1 ? '1 incomplete register input' : `${n} incomplete register inputs`,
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
	correctedBadge: 'Corrected',
	reviewedBadge: 'Reviewed',
	answered: (when: string) => `Answered ${when}`,
	answeredHint: 'When the answer was stored. A new answer is reviewed afresh.',
	open: (document: string, place: string) => `Open ${document}, ${place}, in the review`,
	openJob: 'Open job',
	openJobLabel: (job: string) => `Open job ${job}`,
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
		drawAgainHint: 'A new seed, and so other pages. The pages drawn now will no longer be marked.',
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
};

export const jobs = {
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
	deleteConfirm: (name: string) => `Delete “${name}”? Files already written stay on disk.`,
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
	/** A job's results exported again from its page, in a format chosen there. */
	exportAgain: {
		format: 'Format',
		button: 'Export…',
		written: (n: number) => (n === 1 ? '1 file written.' : `${n} files written.`),
		/** Before files already in the folder are replaced: `named` of the `count` are in `names`,
		 *  listed and quoted. */
		replaceConfirm: (names: string, count: number, named: number) =>
			count === 1
				? `${names} is already in this folder. Replace it?`
				: count === named
					? `${names} are already in this folder. Replace them?`
					: `${count} files are already in this folder under the same names, ${names} among them. Replace them?`,
		replace: 'Replace'
	},
	livePreview: 'Latest result',
	livePreviewCorrected: 'As corrected in the review',
	outputs: 'Written',
	/** Formats that need to know where the text sits on the page, not written for the models that
	 * do not report it: under the files a job wrote, and under New job's formats. `formats` is
	 * those of `placedFormat`, joined with "or"; `n` is how many models. */
	unplaced: (formats: string, models: string, n: number) =>
		`No ${formats} from ${models}: ${n === 1 ? 'this model does not report where its' : 'these models do not report where their'} text sits on the page.`,
	/** The same for files corrected, whose text came from a model that does not. */
	unplacedFiles: (formats: string, n: number) =>
		n === 1
			? `No ${formats} for 1 file: its text came without its place on the page.`
			: `No ${formats} for ${n} files: their text came without its place on the page.`,
	/** Before a button named after the workflow example that keeps positions. */
	unplacedHint: 'To have them, let Tesseract place the words and another model correct them.',
	placedFormat: { searchable_pdf: 'searchable PDF', alto: 'ALTO XML', page_xml: 'PAGE XML' },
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
	/** A job Kalamu kept from sending more for want of consent: withdrawn while it waited for a
	 *  connection or for its batches, or never asked for, the job having seemed to need nothing
	 *  more from the provider when it started. */
	noConsentNotice: (provider: string) =>
		`Paused by Kalamu: it needs your consent to send files to ${provider}, so nothing more was sent. Resume to agree and continue where it left off. Finished pieces are saved, and nothing is sent or paid for twice.`,
	/** A stopped job whose offline model is not downloaded (#379). */
	notDownloadedNotice: (model: string) =>
		`Paused by Kalamu: ${model} is not downloaded on this computer, so the job cannot go on. Download it in Settings › Offline models, then Resume. Finished pieces are saved.`,
	/** The same, for Tesseract's data for the languages it reads. */
	languageDataNotice: (languages: string) =>
		`Paused by Kalamu: the language data for ${languages} is not downloaded on this computer, so the job cannot go on. Download it in Settings › Offline models, then Resume. Finished pieces are saved.`,
	/** A job Kalamu paused itself: a disk it writes to is full, or too full to start on. */
	diskFullNotice: (folder: string | null, free: string | null) =>
		`Paused by Kalamu: ${folder ? `the disk that holds ${folder}` : 'the disk that holds Kalamu’s data'} is ${free ? `too full to work on (${free} free)` : 'full'}. Free some space, then Resume. Finished pieces are saved; Settings › Storage shows what Kalamu keeps.`,
	waitingNotice: (n: number, due: string) =>
		`${n === 1 ? '1 piece is' : `${n} pieces are`} with the provider’s batch service, answered by ${due} at the latest. Kalamu can be closed in the meantime: it collects the answers when it opens again.`,
	/** Beside `waitingNotice`, while the job's other pieces wait for the batch. */
	restWaits:
		'The job’s other pieces wait until these are back: sent now, they could cost more than it may spend.',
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
		compareStart: 'Start',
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
		/** The same, for a model that has neither (Tesseract). */
		sameModelOnly:
			'This model has read these documents already, and it has no prompt or thinking to change. Choose another model.',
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
		/** The earlier model's own price: nothing for one on this computer. */
		readAgain: (n: number, amount: string) =>
			n === 1
				? `${amount} read before is no longer kept, or lacks something: it will be read again with the earlier model, at that model’s price, on top of the price above.`
				: `${amount} read before are no longer kept, or lack something: they will be read again with the earlier model, at that model’s price, on top of the price above.`,
		readAgainRetired: (n: number, amount: string) =>
			n === 1
				? `${amount} read before is no longer kept, or lacks something: a model still served reads it again, at its own price, on top of the price above, and a model no longer served leaves it as it is.`
				: `${amount} read before are no longer kept, or lack something: a model still served reads them again, at its own price, on top of the price above, and a model no longer served leaves them as they are.`,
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
};

/** The Jobs page: every job in a table, found, filtered and sorted. */
export const allJobs = {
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
	videos: (n: number) => (n === 1 ? '1 video' : `${n} videos`),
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
};

/** How a model runs on its server, as the server says once it is loaded (#375): after a
 * model's trial in Settings › Ollama and other servers, and on a running job's page; and how long a page
 * took there, under New job's estimate. Sizes and times come formatted. */
export const modelLoad = {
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
};
