// The English interface: analysing texts and interviews: screening, quotations, units, themes and
// memos. Assembled with the other parts in `index.ts`.

/** "Analyse this interview": one question, the model said in one line, and one button. */
export const interview = {
	title: 'Analyse this interview',
	lede: 'Kalamu sends the transcript, as you corrected it, to a model, which finds its themes, keywords and the passages worth quoting. A passage is kept only if its words are found in the transcript.',
	question: 'What is your research about?',
	questionHint:
		'A sentence or two helps the model pick out what matters to your work. You can leave it empty.',
	questionPlaceholder:
		'For example: how young traders find their first customers, and the help their families give them.',
	model: (name: string, provider: string) => `Model: ${name} (${provider})`,
	cost: (usd: string) => `Estimated cost: ${usd}`,
	/** Said in place of the cost when the transcript is too long for the model chosen. */
	tooLong: (model: string, words: string, most: string) =>
		`This transcript is too long for ${model}: about ${words} words, where it reads about ${most} at once. Choose another model under More choices.`,
	more: 'More choices',
	start: 'Analyse',
	preparing: 'Getting the transcript ready…',
	jobName: (file: string) => `Interview analysis: ${file}`,
	research: 'Your research',
	researchNew: 'A new description',
	keep: 'Keep this for my next interviews',
	keptName: 'Name',
	keptHint: 'You can change or delete it in Prompts.',
	openPrompts: 'Open Prompts',
	/** Said beside the cost when the transcript is too long to be read at once. */
	inParts: (n: number) =>
		`This interview is long: it will be read in ${n} parts, then brought together.`,
	/** Under More choices: the researcher's own themes or interview guide. */
	themes: 'Your own themes or interview guide',
	themesHint:
		'Optional. One theme per line. Add a definition after a dash or colon (e.g. Land tenure — how plots are inherited or disputed). Each theme found says whether it comes from your list or from the interview, and absent themes are listed apart.',
	themesPlaceholder:
		'For example:\nFirst customers — how young traders find initial buyers\nHelp from the family\nSavings groups',
	presetLabel: 'Analysis approach',
	presetNames: {
		'analysis.interview': 'Themes and quotations',
		'analysis.interview_emic': 'Local terms and code-switching',
		'analysis.interview_interactional': 'Interactional and reflexive notes',
		'analysis.interview_life_history': 'Life history and social ties',
		'analysis.interview_focus_group': 'Group discussion and consensus',
		'analysis.quasi_identifiers': 'Check indirect identifiers'
	} as Record<string, string>,
	presetHints: {
		'analysis.interview':
			'Summary, themes (from your guide or emergent), keywords, people/places/organisations and key verbatim quotations.',
		'analysis.interview_emic':
			'Local terms, idioms and categories kept in their original language with context, plus code-switching.',
		'analysis.interview_interactional':
			'Hesitations, evasions, contradictions, interviewer framing and unexplored leads.',
		'analysis.interview_life_history':
			'Chronological turning points, biographies and kin or institutional social ties.',
		'analysis.interview_focus_group':
			'Shared premises, open disagreements, silenced voices and turns that shift the group.',
		'analysis.quasi_identifiers':
			'Spots indirect identifiers that stay even after names are replaced: professions, offices, kin links, dates or events.'
	} as Record<string, string>,
	counterReading:
		'Include a counter-reading pass (looks for tensions, counter-examples and silences against each theme)',
	pseudonymisedTitle: 'Analyse this pseudonymised copy',
	quasiIdentifiersTitle: 'Check for indirect identifiers',
	pseudonymisedLede: (name: string) =>
		`Kalamu sends only the copy you have just read, under the name “${name}”: never the original file’s name or place, nor a name you replaced. The answers speak of Person 1, Town 1 and so on.`
};

/** "Which of these speak of my question?": a project's documents read against one question,
 *  then filtered by the answer and kept or set aside by the researcher. */
export const screening = {
	action: 'Which of these speak of my question?',
	title: 'Which of these documents speak of my question?',
	lede: 'Kalamu sends the text of each document, as you corrected it, to a model, which says whether it speaks of your question, why, and with which passages. A passage is kept only if its words are found in the document. “Unsure” is an honest answer the model may give.',
	question: 'Your research question',
	questionHint: 'In a sentence or two, as you would ask a colleague.',
	questionPlaceholder:
		'For example: what the market women asked of the town council, and how it answered, 1950 to 1960.',
	documents: (n: number) => (n === 1 ? '1 document will be read.' : `${n} documents will be read.`),
	noText: (titles: string, n: number) =>
		n === 1
			? `Left out, not read into text yet: ${titles}. Read it first with New job.`
			: `Left out, not read into text yet: ${titles}. Read them first with New job.`,
	undecided: (titles: string) =>
		`Left out, read more than once with no reading preferred: ${titles}. Choose one in the document first.`,
	nothing:
		'None of these documents has been read into text yet. Read them first with New job, then come back.',
	model: (name: string, provider: string) => `Model: ${name} (${provider})`,
	cost: (usd: string) => `Estimated cost: ${usd}`,
	/** Documents the model chosen cannot read even in parts: left out, the others read. */
	tooLong: (files: string, model: string, n: number) =>
		n === 1
			? `Left out, too long for ${model} even read in parts: ${files}. Another model, under More choices, may read it.`
			: `Left out, too long for ${model} even read in parts: ${files}. Another model, under More choices, may read them.`,
	more: 'More choices',
	start: 'Start',
	preparing: 'Getting the texts ready…',
	/** The filter of a project's documents by what an analysis answered. */
	filter: 'Filter by an answer',
	anyAnswer: 'Any answer',
	answerCount: (answer: string, n: number) => `${answer} (${n})`,
	group: (field: string, job: string) => `${field} · ${job}`,
	exportTable: 'Export the whole table',
	/** What the export holds, whatever answer the table is filtered by. */
	exportTableHint:
		'Every document this question was asked of, whatever its answer, as a spreadsheet and as CSV.',
	exported: 'Table exported, as a spreadsheet and as CSV.',
	/** The researcher's decision, kept as a tag of the documents. */
	keep: 'Keep',
	setAside: 'Set aside',
	keptTag: 'Kept',
	setAsideTag: 'Set aside',
	decided: (tag: string, n: number) =>
		n === 1 ? `1 document tagged “${tag}”` : `${n} documents tagged “${tag}”`,
	/** Above the answers of a long document read in parts, and a part that could not be read. */
	docReadInParts: (n: number) =>
		`This document was long: it was read in ${n} parts, then brought together.`,
	docPagesNotRead: (first: number, last: number) =>
		first === last
			? `Page ${first} could not be read: the answer leaves it out.`
			: `Pages ${first} to ${last} could not be read: the answer leaves them out.`,
	docPassagesNotRead: (first: number, last: number) =>
		`Passages ${first} to ${last} could not be read: the answer leaves them out.`,
	/** Under a document's title while the table is filtered by an answer. */
	passagesOf: (title: string) => `Passages quoted from “${title}”`,
	keepThis: (title: string) => `Keep “${title}”`,
	setAsideThis: (title: string) => `Set aside “${title}”`,
	decisionTakenOff: (tag: string) => `Tag “${tag}” taken off`,
	/** A document tagged both kept and set aside, perhaps in two interface languages. */
	decisionConflict: 'Kept and set aside: choose one',
	/** A question kept with the project, asked again of the documents added since. */
	notReadAgainst: (n: number, question: string) =>
		n === 1
			? `1 document has not been read against “${question}” yet.`
			: `${n} documents have not been read against “${question}” yet.`,
	askAgain: 'Read the new documents against this question',
	/** Documents answered in a text read again since: another reading preferred. */
	readAgainSince: (n: number, question: string) =>
		n === 1
			? `1 document was read again since it was read against “${question}”: its answer is for the earlier text.`
			: `${n} documents were read again since they were read against “${question}”: their answers are for the earlier texts.`,
	/** In place of `askAgain` when some documents were read again since. */
	askAgainAll: 'Read them against this question',
	/** Beside a question asked under two versions of its prompt, in the filter. */
	askedSince: (when: string) => `first asked ${when}`,
	/** Asked again after its prompt was edited: the answers form a group of their own. */
	promptChanged:
		'The prompt has changed since this question was asked. The new answers will be kept apart from the earlier ones, in the filter and in the exported table.'
};

/** The cards of an answer that quotes the text: a theme, or a passage worth quoting. */
export const cited = {
	listen: 'Listen',
	listenTo: (said: string) => `Listen: ${said}`,
	showInText: 'Show in the text',
	showInTextOf: (said: string) => `Show in the text: ${said}`,
	/** Opens the page a passage stands on, its image beside its text. */
	openPage: 'Open the page',
	openPageOf: (said: string) => `Open the page: ${said}`,
	quotes: 'Quotations',
	/** Above the answers: what Kalamu checked, and what is left to the researcher. */
	checked:
		'Kalamu found each of these passages in the text, word for word. Whether they support the answer is for you to say: read them, then press Confirm.',
	noQuote: 'No passage supports this.',
	noQuoteYet:
		'No passage supports this yet. Select one in the text, then right-click it to add it here.',
	/** Under a quotation the researcher should look at first. */
	unsure:
		'These words stand in several places, and the model did not say which. Check that this is the right one.',
	changedSince: 'The text has been corrected here since the analysis read it.',
	/** Before words the model gave as the text's, which are not. */
	notInText: 'The model quoted words that are not in the text:',
	alsoNotInText: 'The model also quoted words that are not in the text:',
	/** A field the researcher corrected, as it was. */
	modelWrote: (label: string, value: string) => `${label}, as the model wrote it: ${value}`,
	confirm: 'Confirm',
	confirmEntry: (title: string) => `Confirm “${title}”`,
	confirmThis: 'Confirm this entry',
	confirmHint: 'You have read the passages, and they support what this says',
	unconfirmHint: 'Take your confirmation back',
	confirmedByYou: 'Confirmed by you',
	/** The model's answers no passage shows, under those kept. */
	leftOutTitle: (n: number) =>
		n === 1 ? '1 answer without a passage' : `${n} answers without a passage`,
	leftOutHint: (n: number): string =>
		n === 1
			? 'The model gave it, but no words of the text show it. Put it back to keep it, then add a passage to it.'
			: 'The model gave them, but no words of the text show them. Put back one you want to keep, then add a passage to it.',
	nothingQuoted: 'The model quoted nothing for it.',
	putBack: 'Put back',
	putBackOne: (title: string) => `Put back “${title}”`,
	putBackDone: (title: string) => `“${title}” put back among the answers`,
	edit: 'Edit',
	editEntry: (title: string) => `Edit “${title}”`,
	editThis: 'Edit this entry',
	remove: 'Remove',
	removeEntry: (title: string) => `Remove “${title}”`,
	removeThis: 'Remove this entry',
	removeQuote: (start: string) => `Remove the quotation “${start}”`,
	quoteRemoved: 'Quotation removed from the answers',
	entryRemoved: (title: string) => `“${title}” removed from the answers`,
	thisRemoved: 'Entry removed from the answers',
	leftOut: (n: number) =>
		n === 1
			? '1 quotation could not be found in the text and was left out.'
			: `${n} quotations could not be found in the text and were left out.`,
	dropped: (n: number) =>
		n === 1
			? '1 entry was left out: none of its quotations was found in the text.'
			: `${n} entries were left out: none of their quotations was found in the text.`,
	/** In the editor of the other answers, where quotations are not changed. */
	inCards: 'These answers and their quotations are changed in their cards, outside this editor.',
	/** Above the answers of a long transcript read in parts. */
	readInParts: (n: number) =>
		`This transcript was long: it was read in ${n} parts, then brought together.`,
	/** A part that could not be read, by its minutes when the transcript has times. */
	partNotRead: (from: string | null, to: string | null, first: number, last: number) =>
		from && to
			? `The part from ${from} to ${to} could not be read: the answers leave it out.`
			: from
				? `The part from ${from} to the end could not be read: the answers leave it out.`
				: `Turns ${first} to ${last} could not be read: the answers leave them out.`,
	readAgain: 'Read it again',
	readingAgain: 'The part is being read again.',
	/** The menu of a passage selected in the transcript, and what it does. */
	addQuotation: 'Add as a quotation',
	quoteAdded: (title: string) => `Quotation added to “${title}”`,
	addedByYou: 'Added by you',
	turnsRange: (from: number, to: number) => `turns ${from}–${to}`,
	addEntry: 'Add entry',
	addEntryTo: (field: string) => `Add entry to “${field}”`,
	newEntryWithSelection: 'New entry with this passage…',
	entryAdded: (title: string) => `“${title}” added to the answers`
};

export const units = {
	tab: 'Items',
	lede: 'Each article, letter or item as pages of this document, to read, analyse or export on its own. The table of contents stays as it is.',
	make: 'Make items from the entries',
	makeHint:
		'One item per entry, with its title, pages and fields. The items are then yours to correct: correcting the entries afterwards does not change them.',
	made: (n: number) => (n === 1 ? '1 item made.' : `${n} items made.`),
	unknownPages: (entry: number, pages: string) =>
		`Entry ${entry} names ${pages}, which this document does not have.`,
	unreadPages: (entry: number, pages: string) =>
		`The pages of entry ${entry} (“${pages}”) could not be read: give the item its pages.`,
	count: (n: number) => (n === 1 ? '1 item' : `${n} items`),
	selected: (n: number, total: number) => `${n} of ${total} selected`,
	select: (title: string) => `Select “${title}”`,
	selectAll: 'Select all the items',
	untitled: 'Untitled',
	noPages: 'No pages yet',
	shares: (page: string, titles: string) => `${page} also holds ${titles}.`,
	precision:
		'An item is made of whole pages: where two share a page, each takes all of it, and a model reading one also sees the other.',
	title: 'Title',
	pages: 'Pages',
	pagesHint: 'In reading order, as this document numbers them: 1, 3-5, 8 (left).',
	/** How a list of pages names a page's halves: "8 (left)". */
	halves: { left: 'left', right: 'right' },
	edit: 'Correct',
	editItem: (title: string) => `Correct “${title}”`,
	save: 'Save',
	cancel: 'Cancel',
	add: 'Add an item',
	remove: 'Remove',
	removeItem: (title: string) => `Remove “${title}”`,
	joinNext: 'Join with the next',
	joinHint: 'The next item’s pages are added after these: an article and its continuation.',
	split: 'Split',
	splitHint: 'Two items an entry took for one: the second starts at the page chosen.',
	splitAt: (page: string) => `${page} onwards`,
	extract: 'Extract the text',
	extractHint: 'A new job reads only the selected items’ pages, each item as a file of its own.',
	analyse: 'Analyse',
	analyseHint: 'A new analysis reads each selected item’s pages as one document.',
	export: 'Export',
	exportHint:
		'Each selected item’s pages as a PDF in a folder you choose, with a list of the items as an Excel spreadsheet, a CSV and JSON.',
	exported: (n: number) => (n === 1 ? '1 file written.' : `${n} files written.`),
	pdfOnly: 'Only a PDF’s items can be read or exported on their own for now.',
	notCombined: 'Items are made from the combined entries: run the job to the end first.'
};

export const themes = {
	tab: 'Themes',
	title: 'Themes across interviews',
	lede: 'Compare reconciled themes across every analysed interview, read all verbatim quotations behind each cell, keep analytic memos and export tables or a REFI-QDA project.',
	filter: 'Filter themes',
	filterPlaceholder: 'A theme, interlocutor or site…',
	empty:
		'No interview analysis in this project yet. Run an interview analysis on a transcript, and its themes and quotations will appear here.',
	themeColumn: 'Theme',
	casesColumn: (n: number) => (n === 1 ? '1 case' : `${n} cases`),
	quotesColumn: (n: number) => (n === 1 ? '1 quote' : `${n} quotes`),
	originGuide: 'Guide',
	originEmerged: 'Emerged',
	originMixed: 'Both',
	absentSection: 'Guide themes absent from some interviews',
	absentIn: (n: number) => (n === 1 ? 'absent from 1 interview' : `absent from ${n} interviews`),
	quotationsFor: (theme: string) => `Quotations for “${theme}”`,
	closeDrawer: 'Close',
	openReview: 'Open in review',
	/** The button whose menu holds the exports below, and the menu's name. */
	exportMenu: 'Export',
	exportMenuLabel: 'Export the project’s themes',
	exportMatrix: 'Export matrix…',
	exportQuotations: 'Export quotations…',
	exportQda: 'Export project (.qdpx)…',
	matrixFileName: (project: string) => `${project} theme matrix`,
	quotationsFileName: (project: string, theme: string | null) =>
		theme ? `${project} - ${theme}` : `${project} theme quotations`,
	qdaFileName: (project: string) => project,
	exported: 'Table saved as Excel and CSV.',
	exportedQda: 'REFI-QDA project package saved.',
	synthesise: 'Synthesise across interviews…',
	synthesising: 'Synthesising…',
	counterReading: 'Contrast and check tensions (counter-reading)',
	nextBrief: 'Prepare next interview…',
	preparingBrief: 'Preparing brief…',
	keptNotice:
		'This project is kept on this computer: select a local offline model or local server to run cross-interview AI syntheses.',
	/** What a synthesis or a brief sends and costs; `kept` when its answer was written before. */
	estimateLine: (
		items: number,
		chars: string,
		usd: string | null,
		offline: boolean,
		kept: boolean
	) => {
		const count = items === 1 ? '1 passage' : `${items} passages`;
		if (kept) return `${count} (${chars} chars) · Already written: shown again at no cost`;
		return offline
			? `${count} (${chars} chars) · Runs locally without a charge`
			: usd
				? `${count} (${chars} chars) · Estimated cost: ${usd}`
				: `${count} (${chars} chars)`;
	},
	sendSynthesis: 'Generate verified synthesis',
	sendBrief: 'Generate preparation brief',
	stopWaiting: 'Stop waiting',
	stopped:
		'Stopped waiting. If the answer still comes, it is kept, and asking again costs nothing.',
	/** The model's own answer that the quotations say too little, and one Kalamu could not check. */
	notAnswered: 'The model said that these quotations do not allow a synthesis of this theme.',
	noneChecked:
		'The model wrote a synthesis, but none of its quotations stands word for word in the passages, so none of it is shown.',
	uncheckedWarning: (n: number) =>
		n === 1
			? '1 sentence did not carry a verified quotation.'
			: `${n} sentences did not carry a verified quotation.`,
	leftOut: (n: number) =>
		n === 1 ? '1 unverified citation left out.' : `${n} unverified citations left out.`,
	passage: (n: number) => `Passage ${n}`,
	wellCovered: 'Well covered across interviews',
	underExplored: 'Guide themes still under-explored',
	followUpProbes: 'Suggested follow-up probes',
	emergentLeads: 'Emergent leads',
	researchQuestion: 'Research question (optional)',
	guideLabel: 'Interview guide (one theme per line)',
	briefLeads: 'Unexplored leads or field notes (one per line)'
};

export const memos = {
	title: 'Analytic memos & fieldnotes',
	empty: 'No memos here yet.',
	newMemo: 'New memo',
	titleLabel: 'Title',
	titlePlaceholder: 'Observation, working hypothesis, reflexive note…',
	bodyLabel: 'Note',
	bodyPlaceholder: 'Write your fieldwork observation or analytic memo…',
	save: 'Save memo',
	edit: 'Edit',
	delete: 'Delete',
	deleteConfirm: (title: string) => `Delete memo “${title}”?`,
	cancel: 'Cancel',
	exportAll: 'Export memos (.md)…',
	exportFileName: (project: string) => `${project} memos`,
	exported: 'Memos exported as Markdown.',
	saved: 'Memo saved.',
	deleted: 'Memo deleted.',
	noteQuotation: 'Memo on this quotation'
};

/** Settings › Spending (#281): the ledger of what was spent, month by month, the default
 * ceiling and the pause past an estimate; and a job's ceiling at Start and when it is held. */
/** An analysis that quotes the text, for qualitative analysis software (#285). */
export const qda = {
	title: 'For NVivo, MAXQDA or ATLAS.ti',
	lede: 'A REFI-QDA project (.qdpx) these programs import: each text, and each quotation as a passage coded under this analysis, its field and its theme. Each passage says the model proposed it, and whether you checked it. Made from what Kalamu holds; nothing is sent.',
	export: 'Export as a REFI-QDA project…',
	exportOf: (label: string) => `Export ${label} as a REFI-QDA project…`,
	exported:
		'REFI-QDA project saved. In your program, its codes sit under one code named after the analysis: check them before relying on them.',
	/** The documents the file could not hold, one sentence for each reason. */
	savedWithout: (n: number) =>
		n === 1 ? 'Saved without 1 document:' : `Saved without ${n} documents:`,
	nothingSaved: 'Nothing was saved, as there is no document the file could hold:',
	leftOut: {
		no_answer: (names: string, _n: number) => `No answer from this analysis: ${names}.`,
		no_text: (names: string, n: number) =>
			n === 1
				? `Not read into text yet: ${names}. Read it first with New job.`
				: `Not read into text yet: ${names}. Read them first with New job.`,
		undecided: (names: string, _n: number) =>
			`Read more than once with no reading preferred: ${names}. Choose one in the document first.`,
		changed: (names: string, n: number) =>
			n === 1
				? `Its file has changed since it was read: ${names}. Start a new job with it to read it as it is now.`
				: `Their files have changed since they were read: ${names}. Start a new job with them to read them as they are now.`,
		unreadable: (names: string, n: number) =>
			n === 1
				? `Its file can no longer be read, moved or deleted perhaps: ${names}.`
				: `Their files can no longer be read, moved or deleted perhaps: ${names}.`
	}
};
