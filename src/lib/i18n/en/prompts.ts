// The English interface: Prompts and the fields of an analysis. Assembled with the other parts in
// `index.ts`.

export const prompts = {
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
};

export const fields = {
	title: 'Fields',
	hint: 'What to find in each document. Each field becomes a column in the spreadsheet export.',
	name: 'Name',
	kind: 'Answer',
	kinds: {
		text: 'Text',
		list: 'List of names or terms',
		choice: 'One choice',
		choices: 'Several choices',
		supported: 'Answer with supporting passages',
		cited: 'Passages quoted from the text'
	},
	/** Under an answer with supporting passages: what Kalamu checks, and what it does not. */
	supportedNote:
		'Kalamu looks for each passage in the text, word for word, and sets apart an answer it finds none for. Whether a passage supports its answer is for you to say, in the review.',
	/** Under a field of quoted passages, whose entries' own fields come with a ready-made prompt. */
	citedNote:
		'Kalamu checks each quotation word for word against the text. What each entry holds comes with the prompt and cannot be changed here.',
	entryHolds: (fields: string) => `Each entry holds: ${fields}.`,
	/** Under either: a scan or a recording has no words to quote yet. */
	readsText:
		'Only a text or a transcript can be quoted: read a scan, a PDF or a recording into text first, then choose Use this text in a new job.',
	howMany: 'How many',
	oneAnswer: 'One answer',
	severalAnswers: 'Several answers',
	/** What an answer with supporting passages calls what it says, and what goes in it. */
	answerLabel: 'Answer',
	answerInstructions: 'What the passages show, in one or two sentences.',
	max: 'At most',
	values: 'Choices, separated by commas',
	valuesPlaceholder: 'Positive, Neutral, Negative',
	instructions: 'What belongs here',
	instructionsPlaceholder: 'For example: towns, villages and regions; mosques count as places.',
	whatCounts: 'What counts as an answer',
	whatCountsPlaceholder:
		'For example: the archives the authors worked from, not those they only mention.',
	reason: 'Ask for a reason',
	remove: (label: string) => `Remove ${label || 'this field'}`,
	up: 'Move up',
	down: 'Move down',
	add: 'Add a field',
	rowsToggle: 'One row per entry',
	rowsHint:
		'For a register, a directory or a list of names: each page is read on its own, and every entry on it becomes a row whose columns are the fields below. Turned off, the analysis answers once for each document.',
	rowsNotQuoting:
		'Not with passages quoted from the text: this analysis answers once for each document.',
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
		supported: { label: 'Answer with supporting passages', instructions: '' },
		custom: { label: 'Other', instructions: '' }
	},
	toneValues: ['Positive', 'Neutral', 'Negative', 'Mixed']
};
