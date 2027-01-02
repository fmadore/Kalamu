// The English interface: the works a publication cites (#664), in the review of what was read of
// its bibliography and on the job's page, where they are written as one file. Assembled with the
// other parts in `index.ts`.

export const bibliography = {
	title: 'References',
	/** Of the whole document, in the bar over them. */
	inDocument: 'In this document',
	found: (n: number) => (n === 1 ? '1 reference' : `${n} references`),
	toCheck: (n: number) => (n === 1 ? '1 to check' : `${n} to check`),
	/** In the bar over the references, once the document has none left to check. */
	checkedAll: 'None to check',
	previousToCheck: 'Previous reference to check',
	nextToCheck: 'Next reference to check',
	nextDocument: 'Next document',
	nextDocumentHint: 'The job’s next document with references to check',
	nothingLeft: 'No reference is left to check in this job.',
	readBy: 'References read by',
	none: 'No reference was read here.',
	notRead:
		'This part could not be read, so the works it cites are missing. Retry it from the job’s page.',
	saved:
		'Each change is saved at once, apart from what the model read. Separate names with semicolons.',
	/** Where a reference is printed, inside a sentence. */
	page: (n: string) => `page ${n}`,
	passage: (n: string) => `passage ${n}`,
	chapter: (n: string) => `chapter ${n}`,
	/** A reference by its place in the document and its first words. */
	named: (n: number, start: string) => `Reference ${n}: ${start}`,
	printed: (n: number) => `Reference ${n} as printed`,
	printedRest: (n: number, place: string) => `Reference ${n} as printed, the rest on ${place}`,
	part: (label: string, n: number) => `${label}, reference ${n}`,
	putBack: (label: string) => `${label}: put back what the model read`,
	putBackPrinted: 'Put back the words the model read',
	/** The names a dash stands for. */
	standsFor: (names: string) => `read as ${names}`,
	goesOn: (place: string) => `The rest is on ${place}`,
	restOf: (place: string, start: string) =>
		`The rest of a reference that begins on ${place}: “${start}”`,
	show: (place: string) => `Show ${place}`,
	separate: 'Not the same reference',
	addedByYou: 'Added by you',
	reasons: 'Why to check it',
	check: 'Mark as checked',
	checked: 'Checked',
	checkHint: 'You read it against its page: it no longer waits to be checked',
	uncheckHint: 'Take this back: the reference waits to be checked again',
	leaveOut: 'Leave out',
	leaveOutHint: 'Keep it out of the files: a note, a running head, no reference at all',
	putIn: 'Put back in',
	leftOut: 'Left out of the files',
	key: 'Its key in the files',
	more: (n: number) => `More for reference ${n}`,
	join: 'Join to the reference before',
	split: 'Split in two…',
	addAfter: 'Add a reference after this one…',
	remove: 'Remove',
	empty: (n: number) => (n === 1 ? '1 empty part' : `${n} empty parts`),
	splitWhere: 'Choose the first word of the second reference.',
	splitKeys:
		'The left and right arrow keys go from word to word, Enter splits the reference there.',
	splitWords: 'Words of the reference',
	add: 'Add a reference',
	addLabel: 'The reference as printed',
	addHint: 'Nothing is sent to a model: you fill in its parts once it is added.',
	addNow: 'Add',
	doubt: {
		said: (words: string) => `The model says: ${words}`,
		missing: (part: string) => `Missing: ${part}`,
		unclassified: 'Kind of work not known',
		repeated: (part: string) => `${part}: a dash, read as those of the reference before`,
		unresolved: (part: string) => `${part}: a dash, and nothing says for whom`,
		notPrinted: (part: string) => `${part}: not among the printed words`,
		malformed: (part: string) => `${part}: not in the form it should have`,
		inTwo: (part: string) => `${part}: put together from two pieces`,
		several: 'May be several references read as one',
		gap: (from: number, to: number) =>
			from === to
				? `Number ${from} of the list is missing before it`
				: `Numbers ${from} to ${to} of the list are missing before it`,
		startMissing: 'May begin on the page before, which was not read',
		endMissing: 'Its end may be missing'
	},
	/** What a change just did, in the message that offers to undo it. */
	said: {
		leftOut: 'Left out of the files.',
		putIn: 'Back in the files.',
		joined: 'Joined to the reference before.',
		separated: 'Now a reference of its own.',
		split: 'Split in two references.',
		added: 'Reference added.',
		removed: 'Reference removed.'
	},
	/** The section of a job's page. */
	job: {
		title: 'References',
		counted: (found: number, documents: number) =>
			`${found === 1 ? '1 reference' : `${found} references`} read in ${
				documents === 1 ? '1 document' : `${documents} documents`
			}`,
		leftOut: (n: number) => `${n} left out of the files`,
		toCheck: (n: number) => `${n} still to check`,
		corrected: (n: number) => `${n} corrected`,
		pagesWithout: (n: number) => (n === 1 ? '1 page without any' : `${n} pages without any`),
		pagesNotRead: (n: number) =>
			n === 1
				? '1 page not read: what it cites is missing'
				: `${n} pages not read: what they cite is missing`,
		none: 'No reference read yet.',
		check: 'Check them',
		format: 'Write them as',
		formats: {
			bibtex: 'BibTeX (.bib), for Zotero and LaTeX',
			ris: 'RIS (.ris), for Zotero, EndNote and Mendeley',
			csl_json: 'CSL JSON (.json), for Zotero and Pandoc',
			xlsx: 'Spreadsheet (.xlsx and .csv)'
		},
		exportAll: 'Export…',
		exportHint:
			'One file for the whole job, with your corrections. A table beside it says where each reference was read. Nothing is sent.',
		/** The file's name, offered in the save dialog. */
		fileName: (job: string) => `${job} references`,
		written: (n: number) =>
			n === 1 ? 'File written, with 1 reference.' : `File written, with ${n} references.`,
		lost: 'What this format could not hold as it was read; the table beside the file has it:',
		losses: {
			unclassified: (n: number) =>
				`${n} of no kind of work the format tells apart: written as its most general one`,
			unknownAuthors: (n: number) =>
				`${n} whose authors are a dash that nothing explains: written without them`,
			untitled: (n: number) => `${n} without a title: the printed words are in the note`,
			yearLetters: (n: number) =>
				`${n} with a letter after the year (2019a): the year alone is kept`,
			accessDates: (n: number) =>
				`${n} whose date of consultation is not written as the format takes one`,
			namesWithComma: (n: number) =>
				`${n} with an institution’s name that holds a comma: a program may take it for a person’s`,
			ownColumns: (n: number) => `${n} with values in columns of your own`
		}
	}
};
