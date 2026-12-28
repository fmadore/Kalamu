// The English interface: the documents of a project that were kept, given to a saved pipeline
// (#671), and what went on before. Assembled with the other parts in `index.ts`.

const documents = (n: number) => (n === 1 ? '1 document' : `${n} documents`);
const hand = (n: number) => (n > 0 ? ` (${n} by hand)` : '');

export const handoff = {
	/** The section of a project, then its heading. */
	tab: 'Reviewed selection',
	title: 'Continue with the reviewed selection',
	lede: 'Gives the documents you kept to one of your saved pipelines. You see what it will read, what stays behind, where it goes and what it costs before anything is made or sent. A model’s answer never sends a document on: only your decision does.',
	scope: 'Documents of',
	wholeProject: 'The whole project',
	/** Opened from the comparison table, with the documents it lacks. */
	onlyThese: (n: number) =>
		n === 1
			? 'Only the document chosen in the comparison table is taken.'
			: `Only the ${n} documents chosen in the comparison table are taken.`,
	everyDocument: 'Take every document',
	pipeline: 'Saved pipeline',
	choosePipeline: 'Choose a pipeline…',
	noPipeline:
		'You have no saved pipeline yet. In New job, choose what to do with the documents you kept (the task, the model, the prompt), then Save as a pipeline.',
	openNewJob: 'Open New job',
	/** Under the pipeline chosen: its task, and each model with its prompt. */
	with: (model: string, prompt: string) => `${model} with “${prompt}”`,
	reads: 'What it reads of each document',
	readsWhat: {
		texts: 'Its text, as read and corrected',
		files: 'The file itself'
	},
	question: 'Answers shown beside your decisions',
	noQuestion: 'None',
	/** A question in the list: its words, then the model and the day it was first asked. */
	questionOf: (text: string, model: string, asked: string) => `${text} (${model}, ${asked})`,
	/** Quick decisions applied at thresholds, whose records are among the decisions. */
	sorts: (n: number) => (n === 1 ? 'Thresholds you applied' : `Thresholds you applied, ${n} times`),
	sortOn: (day: string) => `Applied on ${day}`,
	/** Before a pipeline is chosen, and always above the lists. */
	counts: (all: number, kept: number, aside: number, undecided: number) =>
		`${documents(all)}: ${kept} kept, ${aside} set aside, ${undecided} undecided`,
	countsByHand: (
		all: number,
		kept: number,
		keptByHand: number,
		aside: number,
		asideByHand: number,
		undecided: number
	) =>
		`${documents(all)}: ${kept} kept${hand(keptByHand)}, ${aside} set aside${hand(asideByHand)}, ${undecided} undecided`,
	noDecision:
		'No document here is kept or set aside yet. Filter the documents by an answer, or sort a quick decision’s files, then Keep the ones to go on with.',
	loading: 'Working out what goes on…',

	/** What becomes of the documents, each a list that opens. */
	groups: {
		reads: 'To be read',
		not_chosen: 'Kept, read several times: choose a reading',
		cannot_read: 'Kept, but cannot be read',
		read_before: 'Kept, already read by this pipeline',
		undecided: 'Undecided',
		set_aside: 'Set aside'
	},
	/** The same in the record of a selection that went on. */
	groupsThen: {
		reads: 'Read by the job',
		not_chosen: 'Kept, no reading chosen',
		cannot_read: 'Kept, could not be read',
		read_before: 'Kept, read by an earlier job',
		undecided: 'Undecided',
		set_aside: 'Set aside'
	},
	hints: {
		reads: '',
		not_chosen:
			'These were read more than once, and Kalamu does not choose for you. The reading you choose becomes the one the project prefers for this document.',
		cannot_read: '',
		read_before:
			'The last selection gave these to the same pipeline, and neither has changed since: they are not read, nor paid for, again.',
		undecided:
			'You have neither kept nor set these aside, so they stay where they are. What the model answered is its suggestion, not your decision.',
		set_aside: ''
	},
	again: 'Read them again',
	columns: {
		document: 'Document',
		decision: 'Your decision',
		answer: 'The model’s answer',
		input: 'What is read'
	},
	decided: {
		keep: 'Kept',
		set_aside: 'Set aside',
		both: 'Kept and set aside'
	},
	byHand: 'by hand',
	/** In place of a decision, for one that goes on without. */
	chosenThere: 'No decision: chosen in the comparison table',
	byThresholds: 'by the thresholds',
	/** What came of the question for a document. */
	asked: {
		none: 'Not asked',
		failed: 'Could not be answered',
		waiting: 'Not answered yet'
	},
	changed: 'Changed since this answer',
	changedHint:
		'The text or the file the model answered from is no longer this document’s: it was corrected, read again or replaced since.',
	reading: (job: string, model: string) => `The text of “${job}” (${model})`,
	ownFile: 'Its own file',
	notRead: (pages: number[], list: string) =>
		pages.length === 1 ? `Page or part ${list} not read` : `Pages or parts ${list} not read`,
	waiting: 'That job has not read it yet: resume it instead.',
	openWaiting: 'Open that job',
	why: {
		no_text: 'Nothing has been read of it into text yet.',
		other_kind: 'This pipeline does not read files of its kind.',
		file_missing: 'Its file is no longer where it was added.',
		file_changed: 'Its file is no longer the one that was added.',
		too_long: 'Its text is too long for the model.'
	},
	useReading: 'Use this reading',
	useReadingOf: (job: string, model: string, title: string) =>
		`Use the reading of “${job}” (${model}) for ${title}`,
	readIntoText: (n: number) =>
		n === 1 ? 'Read it into text in New job' : `Read these ${n} into text in New job`,
	/** Compared with the last selection given to the same pipeline: a line of counts, a mark on
	 * each document to be read, and the ones that no longer go on, by name. */
	since: (day: string) => `Since the selection of ${day}`,
	mark: {
		added: 'New since the last selection',
		changed: 'Changed since the last selection',
		unread: 'Given last time, never read'
	},
	added: (n: number) => `${n} added`,
	changedInputs: (n: number) => `${n} changed`,
	unchanged: (n: number) => `${n} unchanged`,
	unread: (n: number) => `${n} given then and never read`,
	removed: (n: number) => (n === 1 ? '1 no longer goes on' : `${n} no longer go on`),
	removedWhy: {
		set_aside: 'set aside since',
		undecided: 'undecided now',
		not_readable: 'cannot be read now',
		gone: 'no longer among these documents'
	},
	moreRemoved: (n: number) => (n === 1 ? 'and 1 more' : `and ${n} more`),
	pipelineChanged:
		'The pipeline has changed since (its model, its prompt or its settings): the documents it read before that are read again.',
	nothingBefore: 'This pipeline has read no earlier selection of these documents.',

	/** What it costs, where it goes, and the start. */
	start: 'Before it starts',
	costUnknown:
		'not known: a model has no published price, or the length of a recording could not be read',
	firstTime: (n: number) =>
		n === 1
			? '1 of these documents leaves this computer for the first time.'
			: `${n} of these documents leave this computer for the first time.`,
	results: 'Results',
	chooseFolder: 'Choose a folder…',
	ownPlace: 'Where the pipeline says',
	name: 'Name of the job',
	nothing: 'There is nothing to read: no document kept here has something new for this pipeline.',
	noFolder: 'Choose a folder for the results: these files have none of their own.',
	leaveBehind: (n: number) =>
		n === 1
			? 'Go on without the document kept that cannot go'
			: `Go on without the ${n} documents kept that cannot go`,
	mustLeave: 'Choose a reading, or read into text what has none yet; tick this to go on without.',
	go: (n: number) => (n === 1 ? 'Continue with 1 document' : `Continue with ${n} documents`),
	going: 'Starting…',
	changedNotice:
		'Something changed after this was shown, so nothing was made and nothing was sent. This is how the selection stands now: look at it again, then continue.',

	/** The selections that went on. */
	before: 'What went on before',
	beforeNone: 'No selection of this project has gone on yet.',
	went: (n: number, pipeline: string) => `${documents(n)} to “${pipeline}”`,
	of: (collection: string) => `of “${collection}”`,
	/** After how many documents went, and to which pipeline. */
	chosenBefore: (n: number): string =>
		n === 1 ? '(chosen in the comparison table)' : '(those chosen in the comparison table)',
	left: (behind: number, aside: number, undecided: number) =>
		`${behind} left behind, ${aside} set aside, ${undecided} undecided`,
	/** Those an earlier job had read, which this one was not given. */
	readBefore: (n: number) => `${n} read by an earlier job`,
	job: (name: string) => `Open the job “${name}”`,
	jobGone: 'Its job was deleted.',
	show: 'Show the documents',
	hide: 'Hide the documents',
	export: 'Export…',
	exportHint:
		'What went on, document by document: your decisions, the readings and which of the job’s files each became. A JSON file, with an Excel workbook and a CSV beside it.',
	exported: 'Exported what went on.',
	fileName: (job: string) => `${job} - selection`,

	/** On the page of the job made of a selection. */
	madeFrom: (project: string, day: string) =>
		`Made from the reviewed selection of “${project}”, on ${day}.`,
	madeOf: (kept: number, behind: number, aside: number, undecided: number) =>
		`${documents(kept)} kept; ${behind} left behind, ${aside} set aside, ${undecided} undecided.`,
	see: 'See the selection'
};
