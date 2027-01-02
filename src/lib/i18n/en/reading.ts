// The English interface: a project's texts read as a whole. A word in context, a draft's
// quotations checked, the documents over time. Assembled with the other parts in `index.ts`.

const documents = (n: number) => (n === 1 ? '1 document' : `${n} documents`);

/** What was read, under a concordance or a check. */
export const coverage = {
	read: (read: number, of: number) => `Read the text of ${read} of ${documents(of)}.`,
	withoutText: (n: number) => `${documents(n)} with no text yet.`,
	undated: (n: number) => `${documents(n)} left out: no date could be read there.`,
	undecided: (n: number) =>
		n === 1
			? '1 document left out: it has several readings and none preferred. Choose one in the document to include it.'
			: `${n} documents left out: each has several readings and none preferred. Choose one in each document to include it.`,
	piecesUnread: (n: number) =>
		n === 1
			? '1 page or part is still to read, or could not be read.'
			: `${n} pages or parts are still to read, or could not be read.`
};

export const concordance = {
	lede: 'Every place a word stands in the documents, one line each with the words around it, and how often it occurs by document and over time. Each document is read once, in its preferred reading. Nothing is sent.',
	query: 'Word to list',
	placeholder: 'laïcité, imam*, “mission catholique”…',
	go: 'List',
	hint: 'Whole words are listed, and accents count: * stands for any letters (imam* finds imams and imamat), and OR in capitals between two words finds either.',
	options: 'Options',
	near: 'Words near each other',
	nearWords: 'words apart',
	anyAccent: 'Ignore accents',
	case: 'Tell capitals apart',
	oldSpelling: 'Early print spellings (u and v, i and j, ſ and s, words broken across lines)',
	context: 'Words shown on each side',
	order: 'Order',
	orders: {
		document: 'By document',
		before: 'By the word before',
		after: 'By the word after',
		found: 'By the word found'
	},
	text: 'Text read',
	ownText: 'The documents’ own words',
	from: 'Dated from',
	to: 'to',
	anyDate: 'any date',
	dateHint: 'A year, a month and a year, or a day: 1985, March 1985, 12 March 1985',
	reading: 'Reading the texts…',
	total: (n: number, of: number, words: string) =>
		`${n === 1 ? '1 occurrence' : `${n} occurrences`} in ${documents(of)}, among ${words} words`,
	none: 'This word does not stand in the text read.',
	noneHint:
		'Accents count unless you ignore them, and only whole words are found: add * for the other endings. A model may also have misread the word.',
	listed: (shown: number, total: number) =>
		`${shown} of ${total} lines shown, taken from each document in turn. Exporting writes them all.`,
	lines: 'Lines',
	place: 'Place',
	open: (title: string, place: string) => `Open ${title}, ${place}, in the review`,
	overTime: 'Over time',
	overTimeNote: 'Occurrences per 10,000 words, by the date in each document’s description.',
	step: 'Bars',
	steps: { year: 'By year', decade: 'By decade' },
	bar: (period: string, count: number, rate: string, inDocuments: number) =>
		`${period}: ${count === 1 ? '1 occurrence' : `${count} occurrences`}, ${rate} per 10,000 words, ${documents(inDocuments)} read`,
	outside: (count: number, of: number) =>
		`${count === 1 ? '1 occurrence' : `${count} occurrences`} not drawn: ${documents(of)} with no date, or one that covers more than one bar or could not be read.`,
	noDates: 'No document read has a date that can be placed: add dates to their descriptions.',
	byDocument: 'By document',
	columns: {
		document: 'Document',
		date: 'Date',
		count: 'Occurrences',
		words: 'Words',
		rate: 'Per 10,000 words'
	},
	company: 'Words often beside it',
	companyNote:
		'Words that stand within five words of it more often than elsewhere on the same pages.',
	companyCount: (near: number, times: string | null) =>
		times
			? `${near} times beside it, ${times} times more than elsewhere`
			: `${near} times beside it`,
	exportLines: 'Export the lines…',
	exportCounts: 'Export the counts…',
	linesFile: (word: string) => `concordance - ${word}`,
	countsFile: (word: string) => `counts - ${word}`,
	exported: 'Exported.'
};

export const quotations = {
	lede: 'Checks quotations against the project’s documents: where each one stands, whether word for word, and if not, which words differ. Your draft is only read, and nothing is sent.',
	one: 'A quotation',
	placeholder: 'Paste a quotation here…',
	oneHint:
		'Put [...] where the quotation is cut. Capitals, punctuation and spaces are not compared.',
	check: 'Check it',
	draft: 'Check a draft…',
	draftHint:
		'Reads a Word, LibreOffice or RTF file (.docx, .odt, .rtf): what stands between quotation marks, five words or more, and paragraphs set apart as quotations, in the text and in the notes.',
	fileType: 'Word, LibreOffice or RTF document',
	checking: 'Checking…',
	of: (name: string) => `Quotations in ${name}`,
	noneInDraft:
		'No quotation of five words or more was found in this draft: none between quotation marks, nor in a paragraph set apart.',
	summary: (n: number) => (n === 1 ? '1 quotation' : `${n} quotations`),
	show: 'Show',
	all: 'All',
	verdicts: { exact: 'Exact', close: 'Close', differs: 'Differs', not_found: 'Not found' },
	verdictHints: {
		exact: 'Every word, in order.',
		close: 'A few words differ.',
		differs: 'Clearly this passage, changed in several places.',
		not_found: 'It may come from a work outside the project, or from a page not read or misread.'
	},
	paragraph: (n: number) => `Paragraph ${n}`,
	footnote: (n: number) => `Footnote ${n}`,
	endnote: (n: number) => `Endnote ${n}`,
	yours: 'Your draft',
	source: 'The source',
	leftOut: 'Words left out here',
	added: 'Words the source does not have here',
	open: 'Open in the review',
	cited: (cited: string) => `Cited as: ${cited}`,
	pages: {
		agrees: 'The page agrees.',
		shifted: 'The page agrees: this document’s pages are numbered otherwise than its file.',
		differs: (place: string) =>
			`Another page than the one cited: found on page ${place} of the file.`,
		unsure: (place: string) =>
			`Found on page ${place} of the file: check whether its numbering or the citation differs.`
	},
	quotedThere: 'This document quotes it too: it stands between quotation marks there.',
	alsoIn: 'Also in',
	export: 'Export the list and a report…',
	file: (name: string) => `quotations - ${name}`,
	exported: 'Exported: a workbook, a CSV and a Word report.'
};

export const timeline = {
	title: 'Timeline',
	show: 'Show these documents on the timeline',
	lede: 'The documents by the date in their descriptions. A date is never guessed: those missing, or that could not be read, are listed below.',
	compare: 'Compare',
	addCollection: 'Add a collection',
	addTag: 'Add a tag',
	whole: 'The whole project',
	remove: (name: string) => `Remove ${name}`,
	full: 'Five groups at most are compared.',
	step: 'Bars',
	measure: 'Show',
	measures: { count: 'Documents', share: 'Share of each group' },
	certain: 'Date given',
	uncertain: 'Date uncertain (circa, a question mark or square brackets)',
	range: 'Longer range',
	bar: (period: string, n: number, uncertain: number) =>
		`${period}: ${documents(n)}${uncertain > 0 ? `, ${uncertain} with an uncertain date` : ''}`,
	shareOf: (share: string) => `${share} of the group’s dated documents`,
	decade: (start: number) => `${start} to ${start + 9}`,
	keys: 'Arrow keys go from bar to bar, and Enter lists its documents.',
	documentsIn: (name: string, period: string) => `${name}, ${period}`,
	ranges: (n: number) => `Dated over a longer range (${n})`,
	undated: (n: number) => `Undated (${n})`,
	unread: (n: number) => `Date not read (${n})`,
	unreadNote:
		'Written in a way Kalamu does not read: open the document to write its date otherwise.',
	nothing:
		'No document has a date to draw yet. Add dates to the documents’ descriptions, or fill them from a bibliography file.',
	export: 'Export the counts…',
	file: (name: string) => `timeline - ${name}`,
	exported: 'Exported.',
	close: 'Close the list'
};
