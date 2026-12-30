// The English interface: the passages the documents of a project share (#672). Assembled with
// the other parts in `index.ts`.

const documents = (n: number) => (n === 1 ? '1 other document' : `${n} other documents`);

export const reuse = {
	lede: 'The passages a document shares with the others, word for word or nearly: a reprint, an abridgement, a communiqué several papers printed. Kalamu sets them side by side and leaves the conclusion to you: it never says which came first, nor who took from whom. Nothing is sent.',
	document: 'Document whose passages are looked for',
	placeholder: 'Title of a document…',
	noDocument: 'No document with these words.',
	first: (shown: number, of: string) =>
		`The first ${shown} of ${of} documents: type part of the title to find another.`,
	noText: 'No text read yet',
	another: 'Choose another document',
	backToReview: 'Back to the review',
	onlyThis: 'Looking for this passage alone',
	whole: 'Look for the whole document',
	least: 'Fewest words in common',
	automatic: 'Automatic',
	leastHint:
		'Automatic is 25 words, or half of a short passage. With fewer, most of what is found is titles, formulas and names of institutions.',
	total: (found: number, of: number) =>
		found === 1
			? `1 passage shared with ${documents(of)}`
			: `${found} passages shared with ${documents(of)}`,
	none: 'No passage shared with the documents read.',
	noneHint:
		'A shorter one can be found with fewer words in common, under Options. One of the two texts may also have been misread.',
	tolerances: (least: number, gap: number) =>
		`Each has ${least} words or more in common, with ${gap} other words at most between two parts the same. Accents, capitals and punctuation are not compared; a word a letter or two apart counts as nearly the same, and is marked.`,
	more: (n: number) => (n === 1 ? 'Show 1 more' : `Show ${n} more`),
	unlisted: (n: number) =>
		n === 1
			? '1 more passage is not listed: ask for more words in common.'
			: `${n} more passages are not listed: ask for more words in common.`,
	words: (same: number, nearly: number) =>
		`${same} words the same${nearly > 0 ? `, ${nearly} nearly` : ''}`,
	pages: (from: number, to: number) => `Pages ${from}–${to}`,
	share: (percent: number) => `${percent}% of the document`,
	shareOfPassage: (percent: number) => `${percent}% of the passage`,
	alsoIn: (n: number) => `also in ${documents(n)}`,
	quoted: 'between quotation marks',
	begins: 'The document begins here',
	ends: 'The document ends here',
	lacking: 'Words the other document has here',
	open: 'Open in the review',
	wholePassage: 'Show the whole passage',
	less: 'Show less',
	decide: 'Your decision',
	verdicts: {
		likely_reuse: 'Likely reuse',
		boilerplate: 'Boilerplate',
		unrelated: 'Unrelated',
		undecided: 'Undecided'
	},
	verdictHints: {
		likely_reuse: 'One was likely taken from the other, or both from another text.',
		boilerplate:
			'A newspaper’s name, a formula, a notice: words that stand in many texts. The next searches list them last.',
		unrelated: 'Alike by chance, or by what they are about.',
		undecided: 'Looked at, and not settled.'
	},
	known: 'Boilerplate elsewhere',
	knownHint: 'You said of another passage with nearly the same words that it is boilerplate.',
	note: 'Your note on this passage',
	notePlaceholder: 'Note…',
	changed: 'One of the two texts has changed since you said so.',
	confirm: 'It still holds',
	export: 'Export the list…',
	file: (title: string) => `reused passages - ${title}`,
	exported: 'Exported.',
	decided: 'What you said of passages',
	noneDecided:
		'Choose a document to see what it shares with the others. What you say of each passage is then listed here.',
	show: 'Show',
	all: 'All',
	with: (own: string, other: string) => `${own} and ${other}`,
	changedShort: 'Text changed since',
	exportDecisions: 'Export the decisions…',
	decisionsFile: 'reused passages - decisions',
	/** From a document's menu and page, and from words selected in its review. */
	ofDocument: 'Find its reused passages',
	elsewhere: 'Find elsewhere',
	elsewhereHint: 'Look for the selected words in the other documents of the project',
	inOthers: 'Find in the other documents',
	inProject: (project: string) => `Find in the other documents of “${project}”`
};
