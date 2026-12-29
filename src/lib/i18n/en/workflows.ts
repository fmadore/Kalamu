// The English interface: workflows, saved pipelines and comparisons’ scores. Assembled with the
// other parts in `index.ts`.

export const workflows = {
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
	activeRuns: 'Active and waiting',
	pastRuns: 'Past runs',
	noRuns: 'Workflows you run appear here, with each step’s job.',
	started: (when: string) => `Started ${when}`,
	concepts: {
		toggle: 'How prompts, saved pipelines and workflows differ',
		lead: 'For example, with a folder of scanned letters:',
		prompt: 'Prompt',
		promptText:
			'The instructions sent to a model for one task, such as “Printed or typed document” to transcribe a page, or “People, places and organisations” to list names.',
		pipeline: 'Saved pipeline',
		pipelineText:
			'One reusable job set-up (task, model, prompt, languages and formats), such as reading those letters in French and saving .txt and .docx.',
		workflow: 'Workflow',
		workflowText:
			'Several steps run in order on the same files: run that reading pipeline, pause so you can check and correct the text, then run “People, places and organisations” on your corrected text.'
	},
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
	readsStep: (n: number, name: string) => `The text from step ${n} (${name}), as you corrected it`,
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
	sendsTextWithPage: (n: number, provider: string) =>
		`the text of step ${n} and each page’s image, to ${provider}`,
	offline: 'stays on this computer',
	costKnown: (usd: string) => `about ${usd}`,
	/** After `offline`, which says that the step stays on this computer. */
	costHere: 'nothing to pay',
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
		},
		ocr_keep_layout: {
			name: 'Read and correct, keeping positions',
			about:
				'Tesseract places every word on this computer, then a vision model corrects the text line by line against each page image so ALTO, PAGE XML and a searchable PDF keep their boxes. For degraded scans or handwriting that Tesseract reads poorly, use LightOnOCR-3 or Mistral OCR directly instead.',
			steps: ['Read with Tesseract', 'Correct keeping the layout']
		}
	},
	stepState: {
		waiting: 'Waiting',
		running: 'Running',
		paused: 'Not started',
		review: 'For you to check',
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
	runDetail: {
		review: (n: number, of: number, name: string, next: string) =>
			next
				? `Step ${n} of ${of} (${name}) finished · Next step → ${next}`
				: `Step ${n} of ${of} (${name}) finished`,
		attention: (n: number, of: number, name: string, next: string) =>
			next
				? `Step ${n} of ${of} (${name}): some pages not read · Retry or continue before ${next}`
				: `Step ${n} of ${of} (${name}): some pages not read · Retry or continue`,
		paused: (n: number, of: number, name: string) =>
			`Step ${n} of ${of} (${name}) · Open to start or resume`,
		running: (n: number, of: number, name: string, progress: string | null) =>
			progress
				? `Step ${n} of ${of} (${name}): ${progress}`
				: `Step ${n} of ${of} (${name}) running`,
		waiting: (n: number, of: number, name: string) =>
			`Step ${n} of ${of} (${name}) waiting to start`,
		stepsWaiting: (n: number) => (n === 1 ? '1 step waiting' : `${n} steps waiting`),
		finished: (n: number) => (n === 1 ? '1 step finished' : `All ${n} steps finished`),
		finishedWithErrors: (n: number) =>
			n === 1
				? '1 step finished, with pages not read'
				: `All ${n} steps finished, with pages not read`,
		stoppedCancelled: (done: number, of: number) =>
			done > 0
				? `Stopped · ${done} of ${of} ${of === 1 ? 'step' : 'steps'} finished`
				: 'Stopped before finishing',
		stoppedStep: (n: number, of: number, name: string, state: string) =>
			`Step ${n} of ${of} (${name}): ${state}`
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
		position: (n: number, of: number) => `Step ${n} of ${of} · Next`,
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
};

// The diagram under the tasks in New job: how the work is split and put back together, with
// the user's own files once they are added.
export const pipeline = {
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
	extractTextOnly: 'Text only, not where it sits on the page: no searchable PDF, ALTO or PAGE XML',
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
	/** The works a publication cites, one row each (Extract bibliographic references). */
	referencesSource: 'A publication: a PDF, a scan or its text',
	referencesPages: 'The pages of its bibliography, or every page',
	referencesChosen: 'The pages you chose, one piece per page',
	referencesRead: (model: string) =>
		`${model} copies each reference as it is printed, then notes its parts`,
	referencesContext: 'Each page is read with the page before, for a reference that runs on',
	referencesTable:
		'One row per work cited, with its page, ready for Zotero, LaTeX or a spreadsheet',
	/** The heading of the records table's column of page numbers. */
	recordsPage: 'Page',
	/** Stand-ins for a prompt's fields, when it has none to show. */
	exampleFields: ['Summary', 'People', 'Places', 'Tone'],
	document: (n: number) => `Document ${n}`,
	video: (n: number) => `Video ${n}`,
	/** Stand-ins for the closed questions, until a question set is chosen. */
	question: (n: number) => `Question ${n}`,
	decisionSource: 'Pictures, PDFs, texts, recordings or videos',
	decisionRead: (model: string) =>
		`${model} answers your closed questions, and says how sure it is of each answer`,
	decisionPieces: 'Asked about each page on its own; about a text or a video, whole',
	decisionTable: 'A table of the answers: one row per file, one column per question',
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
	youtubeRead: (model: string) => `${model} watches the whole video, sound and picture, in one go`,
	/** What the video gives, by what it is asked for (#476). */
	youtubeAnswer: {
		transcript: 'A transcript with timestamps',
		visual_notes: 'A transcript with timestamps and notes of what is seen',
		description: 'A description, scene by scene, with timestamps',
		summary: 'A summary, its main parts with timestamps',
		quick_decision: 'A table of probabilities for your closed questions'
	},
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
	translationSource: 'A text that already exists: a file, a PDF’s text layer or an earlier result',
	translationRead: (model: string) => `${model} translates each page, leaving nothing out`,
	translationBeside: 'Each page of the text beside its translation, to check and correct'
};

export const scores = {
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
	/** The reference of a comparison made from a comparison may come from several jobs (#643):
	 *  all of it in a sentence, then one for each job. */
	againstSeveral: (jobs: number, amount: string, documents: string, corrected: number) =>
		`Measured against the text you corrected or marked as reviewed in ${jobs} jobs: ${amount} of ${documents}, ${corrected} of them corrected.`,
	againstFrom: (date: string, amount: string, documents: string, corrected: number) =>
		`“{job}”, as it stood on ${date}: ${amount} of ${documents}, ${corrected} of them corrected.`,
	againstFromDeleted: (date: string, amount: string, documents: string, corrected: number) =>
		`A job since deleted, as it stood on ${date}: ${amount} of ${documents}, ${corrected} of them corrected.`,
	/** The review's foot, where there is little room; the sentence above as its tooltip. */
	againstShort: 'against your earlier corrections',
	unscored: (_n: number, amount: string) =>
		`${amount} of the text you corrected or marked as reviewed could not be scored: not read, or cut otherwise in a document only partly reviewed.`,
	whole: (n: number) =>
		n === 1
			? 'This model cut 1 document otherwise, so it was scored over the whole document.'
			: `This model cut ${n} documents otherwise, so they were scored over each whole document.`
};

export const agreement = {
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
};
