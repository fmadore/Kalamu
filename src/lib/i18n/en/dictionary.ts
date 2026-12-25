// The English interface: a project’s dictionary and its pseudonyms. Assembled with the other parts
// in `index.ts`.

export const dictionary = {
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
	/** The translation wanted for an entry, for a translation's glossary (#167). */
	translations: {
		title: 'Translations',
		language: 'Language',
		field: 'Translation',
		save: 'Save the translation',
		hint: 'For the glossary of a translation started from this project.',
		remove: (language: string) => `Remove the translation into ${language}`
	},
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
		costHere: 'Nothing to pay, on this computer.',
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
};

/** Pseudonyms (#214): replacements set in a project's dictionary, and a document's
 *  pseudonymised copy. Never "anonymised": replacement cannot promise it. */
export const pseudonyms = {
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
	quoted: (written: string) => `“${written}”`,
	times: (n: number) => (n === 1 ? 'once' : `${n} times`),
	left: (n: number) => (n === 1 ? '1 left as written' : `${n} left as written`),
	remainsTitle: 'Parts of a replaced name still in the copy',
	remainsHint:
		'A surname or a first name on its own, or a name joined to another word. Kalamu leaves them, since someone else may bear the same name, and underlines them in the copy. Replace those that are the same person or place: each becomes a spelling of that name in the dictionary, for every document of the project.',
	partOf: (name: string) => `part of “${name}”`,
	replaceToo: (replacement: string) => `Replace with ${replacement}`,
	replaceTooLabel: (written: string, replacement: string) =>
		`Replace with ${replacement}: “${written}”`,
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
	voice: 'A recording still carries the voices: shared beside this copy, it tells who is speaking.',
	export: 'Export the pseudonymised copy…',
	fileName: (title: string) => `${title} (pseudonymised)`,
	textFile: 'Text',
	exported: 'Pseudonymised copy saved.',
	analyseCopy: 'Analyse this pseudonymised copy…',
	checkIdentifiers: 'Check for indirect identifiers…'
};
