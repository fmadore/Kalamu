// The English interface: a project's comparison table (#675), its documents side by side with
// what its analyses answered of each. Assembled with the other parts in `index.ts`.

const documents = (n: number) => (n === 1 ? '1 document' : `${n} documents`);

export const matrix = {
	/** The section of a project, and its heading. */
	title: 'Comparison table',
	lede: 'What your analyses answered, one row for each document. Open an answer to read the passages it rests on. Opening this table sends nothing and asks no model anything.',
	loading: 'Gathering the answers…',
	/** No analysis read any of the documents; `prompt` is a ready-made one's name. */
	empty: (prompt: string) =>
		`No analysis has read these documents yet. Run one on them, such as “${prompt}”, and its answers stand here side by side.`,

	/** Which documents and which analyses are compared. */
	decisions: {
		kept: (n: number) => `Kept (${n})`,
		set_aside: (n: number) => `Set aside (${n})`,
		undecided: (n: number) => `Undecided (${n})`,
		all: (n: number) => `All of them (${n})`
	},
	analyses: 'Analyses compared',
	/** Beside an analysis: how many of the documents it read. */
	readOf: (read: number, all: number) => `${read} of ${all} read`,
	/** Beside a list: where a document was read several times, which reading the table takes. */
	stands: 'Several readings',
	standsFor: (analysis: string) => `Several readings by “${analysis}”`,
	standsHint: 'Where a document was read several times, the reading whose answers are compared.',
	oneByOne: 'I choose',
	kind: (model: string, prompt: string, n: number) =>
		`${model}${prompt ? `, ${prompt}` : ''} (${n})`,
	newestPrompt: 'the newest prompt',
	promptOf: (day: string) => `the prompt of ${day}`,
	/** After who read a document and when. */
	askedBefore: (day: string) => `It was asked with the prompt of ${day}, changed since.`,

	/** What there is to say of a document's reading: each a filter with how many it is said of. */
	statesLegend: 'Show only the documents',
	states: {
		read: 'Read',
		to_choose: 'Reading to choose',
		waiting: 'Waiting',
		failed: 'Failed',
		not_read: 'Not read',
		incomplete: 'Incomplete text',
		changed: 'Input changed',
		earlier_version: 'Earlier prompt',
		to_review: 'Not reviewed',
		reviewed: 'Reviewed'
	},
	stateHints: {
		read: 'Its answers are in the table.',
		to_choose: 'It was read several times, and no reading is chosen yet.',
		waiting: 'A job was given it and has not read it yet.',
		failed: 'A job was given it and could not read it.',
		not_read: 'No job of this analysis was given it.',
		incomplete: 'The text it was read from lacks pages, or was not read to its end.',
		changed: 'Its text or its file is no longer the one that was read.',
		earlier_version: 'It was read under an earlier version of the prompt.',
		to_review: 'You have not marked its answers as reviewed.',
		reviewed: 'You marked its answers as reviewed.'
	},

	/** Finding documents in the table. */
	find: 'Find in the table',
	findPlaceholder: 'A word, an author, a place…',
	/** The list of answers to look for: its name, and what it shows. */
	withAnswer: 'With the answer…',
	/** The answers of one field, in the list; for a field of entries, theirs. */
	answersOf: (column: string, own: string) => `${column}: ${own}`,
	counted: (value: string, n: number) => `${value} (${n})`,
	withoutAnswer: 'With no answer in',
	/** An answer asked for, on its button. */
	answerIs: (field: string, value: string) => `${field}: ${value}`,
	noAnswerIn: (field: string) => `${field}: no answer`,
	stopAsking: (asked: string) => `Stop asking for “${asked}”`,
	sameEntry: 'Answers asked of one column are looked for in one and the same entry.',
	orders: { title: 'Title', author: 'Author', year: 'Year' },
	columns: (shown: number, all: number) =>
		shown === all ? `Columns (${all})` : `Columns (${shown} of ${all})`,
	columnsLegend: 'Columns shown',
	everyColumn: 'Show every column',
	answeredBy: (n: number) => (n === 1 ? 'an answer in 1 document' : `an answer in ${documents(n)}`),
	shown: (kept: number, all: number) =>
		kept === all ? documents(all) : `${kept} of ${documents(all)}`,
	noDocument: 'No document here carries this decision or this tag.',
	noMatch: 'No document matches.',
	clear: 'Show them all',

	/** The table. */
	document: 'Document',
	reading: 'Reading',
	memos: (n: number) => (n === 1 ? '1 memo' : `${n} memos`),
	addMemo: 'Add a memo',
	memosOn: (title: string) => `Memos on “${title}”`,
	noAnswer: 'No answer',
	notAsked: 'Not asked',
	corrected: 'Corrected by you',
	passages: (n: number) => (n === 1 ? '1 passage' : `${n} passages`),
	/** The entries of an answer beyond those a cell shows. */
	moreEntries: (n: number) => `and ${n} more`,
	apart: (n: number) => (n === 1 ? '1 set apart' : `${n} set apart`),
	readBy: (model: string, day: string) => `${model}, ${day}`,
	openReview: 'Open the review',
	openReviewOf: (title: string) => `Open the review of “${title}”`,
	otherReadings: (n: number) => (n === 1 ? '1 other reading' : `${n} other readings`),
	otherReadingsOf: (n: number, title: string) =>
		n === 1 ? `1 other reading of “${title}”` : `${n} other readings of “${title}”`,
	/** The pages or parts a reading lacks, `list` already joined. */
	missing: (n: number, list: string) =>
		n === 1 ? `Page ${list} missing` : `Pages ${list} missing`,
	partsFailed: (n: number, list: string) =>
		n === 1 ? `Part ${list} not read` : `Parts ${list} not read`,
	/** Under a column's name, then in full. */
	reworded: 'Worded differently before',
	differs: 'Its wording or its choices changed from one version of the prompt to another.',
	keys: 'Arrow keys go from answer to answer, Enter opens one, Escape closes it.',

	/** In place of the answers of a document no reading stands for. */
	why: {
		to_choose: (n: number) => `Read ${n} times. Choose the reading to compare:`,
		waiting: (job: string) => `“${job}” has not read it yet.`,
		failed: (job: string) => `“${job}” could not read it.`,
		not_read: 'This analysis has not read it.'
	},
	chosenHint: 'The reading you choose becomes the one the project prefers for this document.',

	/** An answer opened under its row. */
	noAnswerHint:
		'The model gave no answer here. That is not a finding: what it did not see may still be in the text. Read the document before you write that its author says nothing of it.',
	notAskedHint:
		'The prompt that read this document did not ask this: another version of it does. Read the document again to have an answer.',
	noPassageHint:
		'This answer names no passage of the text, so nothing here shows where it comes from. Check it against the document.',
	reason: 'The model’s reason',
	setApart: (n: number) =>
		n === 1
			? '1 more answer is set apart in the review: no words of the text show it.'
			: `${n} more answers are set apart in the review: no words of the text show them.`,
	from: (model: string, day: string, job: string) => `Read by ${model} on ${day}, in “${job}”.`,
	inTable: 'In the table',
	preferred: 'Preferred',
	showOneOf: (said: string) => `Show in the text of its review: ${said}`,

	/** The documents an analysis lacks, read with a saved pipeline: under its name where several
	 * are compared. */
	lacking: (n: number) =>
		n === 1
			? '1 document is left to read, or changed since.'
			: `${n} documents are left to read, or changed since.`,
	outdated: (n: number) =>
		n === 1
			? '1 document was read under an earlier prompt.'
			: `${n} documents were read under an earlier prompt.`,
	read: (n: number) => (n === 1 ? 'Read it…' : `Read these ${n}…`),
	readAgain: (n: number) => (n === 1 ? 'Read it again…' : `Read these ${n} again…`),
	readHint:
		'Opens the reviewed selection with these documents alone: what is read and what it costs come before anything is sent.',
	savePipeline: (job: string) =>
		`No saved pipeline asks this yet. Save the set-up of “${job}” as a pipeline, to read them with it?`,

	/** The files it writes: the documents and the columns shown. */
	exportMenu: 'Export',
	exportMenuLabel: 'Export the comparison table',
	exportTable: 'Comparison table…',
	exportTableHint:
		'The documents and the columns shown, a row for each document: an Excel workbook, with a CSV beside it.',
	exportPassages: 'Supporting passages…',
	exportPassagesHint:
		'A row for each passage behind the answers shown, joined to the table by document_id: an Excel workbook, with a CSV beside it.',
	noPassages: 'No column shown quotes its text.',
	exportProfile: (name: string) => `With the profile “${name}”…`,
	exportProfileHint:
		'The documents shown, in the columns of your export profile: a JSON file, with an Excel workbook and a CSV beside it.',
	exportedTable: 'Comparison table exported.',
	exportedPassages: 'Supporting passages exported.',
	tableName: (project: string) => `${project} - comparison`,
	passagesName: (project: string) => `${project} - passages`,
	profileName: (project: string, profile: string) => `${project} - ${profile}`
};
