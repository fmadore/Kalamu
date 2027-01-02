// The English interface: the review of a job’s results. Assembled with the other parts in
// `index.ts`.

export const review = {
	title: 'Review',
	back: 'Back to job',
	page: (label: string) => `Page ${label}`,
	/** A page and the label the researcher gave it in New job (#52). */
	pageLabelled: (page: string, label: string) => `${page} · ${label}`,
	pageHalf: (n: number, half: 'left' | 'right') =>
		`Page ${n}, ${half === 'left' ? 'left' : 'right'} half`,
	pageHalfShort: (n: number, half: 'left' | 'right') => `${n}${half === 'left' ? 'l' : 'r'}`,
	passage: (n: number) => `Passage ${n}`,
	chapter: (n: number, title: string | null, part: number | null) => {
		const base = title ? `Chapter ${n} · ${title}` : `Chapter ${n}`;
		return part ? `${base} (part ${part})` : base;
	},
	turns: (n: number, first: number, last: number) => `Part ${n} (turns ${first}–${last})`,
	segment: (label: string) => `From ${label}`,
	document: 'Whole document',
	video: 'Whole video',
	openVideo: 'Open on YouTube',
	originalFile: (name: string) => `Original: ${name}`,
	originalHint: 'Open the original image of this page',
	videoPlayer: 'The video, in YouTube’s player',
	videoHint: 'Click a line to play the video from there.',
	videoHintOpen: 'Click a line to open the video there on YouTube.',
	playVideo: 'Play the video',
	playVideoNote: 'Plays from YouTube, in its privacy-enhanced player.',
	videoBlocked:
		'This video cannot be played here: its owner may not allow it, or this computer is offline.',
	videoNotHere:
		'YouTube’s player does not play videos inside Kalamu on this computer. Open the video on YouTube instead.',
	previous: 'Previous',
	next: 'Next',
	source: 'Source',
	panes: 'Review layout',
	split: 'Split view',
	textPane: 'Text',
	showOriginal: 'Show the text read',
	showOriginalHint: 'The page’s text as the model was given it, in place of the page image',
	showPage: 'Show the page',
	showPageHint: 'The page image, in place of the text the model was given',
	itemMenu: (name: string) => `What to do with “${name}”`,
	renameItem: 'Rename',
	removeItem: 'Remove from the answers',
	itemKeys:
		'Marked in the source while it has the focus. Enter, or the menu key, renames or removes it.',
	pageImage: 'Page image: the arrow keys move it, with Shift by longer steps',
	itemRemoved: (name: string) => `“${name}” removed from the answers`,
	itemEverywhere:
		'Changed in this document’s corrected answers, for every model that found it. The model’s own answers are kept.',
	/** The button at the end of a list answer that opens a field to add to it. */
	addItem: 'Add',
	addTo: (field: string) => `Add to “${field}”`,
	addName: (field: string) => `Add to “${field}”: one name, or several separated by semicolons`,
	addChoice: (field: string) => `Choice to add to “${field}”`,
	addPlaceholder: 'A name; another name',
	addHint:
		'Enter adds and keeps the field open; Escape closes it. Added for every model that read the document; the models’ own answers are kept.',
	addEmpty: 'Type a name to add.',
	allChosen: 'Every choice is already listed.',
	itemsAdded: (names: string[]) => `${names.map((n) => `“${n}”`).join(', ')} added to the answers`,
	alreadyListed: (names: string[]) =>
		`Already in the list: ${names.map((n) => `“${n}”`).join(', ')}`,
	notAChoice: (names: string[]) =>
		`Not one of this field’s choices: ${names.map((n) => `“${n}”`).join(', ')}`,
	/** Read after a name the researcher added or renamed, which no model listed. */
	yours: (name: string) => `${name}, your correction`,
	yoursHint: 'Added or renamed by you; no model listed it',
	choiceKeys: 'Marked in the source while it has the focus. Enter, or the menu key, removes it.',
	edit: 'Correct',
	save: 'Save correction',
	discard: 'Discard changes',
	revert: 'Back to model output',
	reviewed: 'Reviewed',
	markReviewed: 'Mark as reviewed',
	corrected: 'Corrected',
	/** Of a model that cut a recording into other parts than the one whose text is shown. */
	cutOtherwise: 'Cut the recording at other times: its text is not compared with this part',
	showItsText: 'Show its text',
	showDiff: 'Highlight differences',
	/** The same for a screen reader, with the count that the switch shows. */
	showDifferences: (n: number) =>
		n === 1 ? 'Highlight 1 difference' : `Highlight ${n} differences`,
	scores: 'Scores',
	cer: 'Character error rate',
	wer: 'Word error rate',
	scoredPages: (n: number) => (n === 1 ? 'on 1 reviewed page' : `on ${n} reviewed pages`),
	noReference:
		'Correct a page, or mark it as reviewed, to score the models against it. Until then, the view shows where they disagree.',
	agreement: (pct: string) => `${pct} different`,
	truncated:
		'The model’s answer stopped at its length limit here, so the end may be missing. Check it against the source, or correct it.',
	truncatedFilter:
		'The provider’s filter stopped the model’s answer here, so the end may be missing. Check it against the source, or correct it; another model may read it whole.',
	truncatedOther:
		'The provider stopped the model’s answer here before its end, so the end may be missing. Check it against the source, or correct it.',
	truncatedRepetition:
		'Kalamu stopped the model’s answer here because it wrote the same words over and over. Read the page again with another model, or turn or crop it first.',
	warningNoSpeakers: 'Speaker labels were asked for, but the model returned none for this part.',
	warningEmptyTranscript:
		'The model returned no speech text for this part. Check the recording, or try another model.',
	warningBadTimestamps:
		'Some timestamps from the model run backwards or past the end of this part. Check the timings against the recording.',
	warningUntranslated:
		'The model gave this text back word for word. Unless it was in the language asked for already, it is not translated: try another model.',
	/** Where a transcript says nothing for a minute or more: `stretches` joins what `fromTo` says of
	 * each, and `moreStretches` of those past the first few. */
	wordless: (stretches: string) =>
		`No words ${stretches}. The recording may be silent there, or the model left out what is said: listen to check.`,
	fromTo: (from: string, to: string) => `from ${from} to ${to}`,
	moreStretches: (n: number) => (n === 1 ? 'once more' : `${n} more times`),
	/** Words in letters of an alphabet that the job's languages do not use, by alphabet: `found`
	 * joins what `lettersIn` says of each. */
	otherLetters: (found: string) =>
		`Letters from another alphabet: ${found}. Check these words against the source.`,
	lettersIn: (alphabet: string, words: string) => `${alphabet} in ${words}`,
	quotedWord: (word: string) => `“${word}”`,
	moreWords: (n: number) => `${n} more`,
	alphabets: {
		latin: 'Latin',
		romanian: 'Romanian',
		greek: 'Greek',
		cyrillic: 'Cyrillic',
		arabic: 'Arabic',
		hebrew: 'Hebrew',
		ethiopic: 'Ethiopic',
		devanagari: 'Devanagari',
		armenian: 'Armenian',
		georgian: 'Georgian',
		chinese: 'Chinese',
		japanese: 'Japanese',
		korean: 'Korean'
	},
	noPreview: 'No preview for this file type.',
	notDone: 'Not read yet.',
	saved: 'Saved; the result files follow in a few seconds.',
	pieceReviewed: (label: string) => `${label}, reviewed`,
	/** A piece's tile named by its number as well, when its label does not show it (a
	 * recording's "From 00:20:00"), so the name holds what the tile shows. */
	pieceNumbered: (number: string, label: string) => `${number}, ${label}`,
	zoomOutShortcut: '−',
	zoomInShortcut: '+',
	zoomFitShortcut: '0',
	zoomIn: 'Zoom in',
	zoomOut: 'Zoom out',
	zoomHint: (key: string) => `${key} + wheel: zoom · drag: move · double-click: zoom in`,
	turnLeft: 'Turn the page left',
	turnRight: 'Turn the page right',
	regionsShow: 'Show text regions',
	regionsHint:
		'Outline the blocks, lines and words the model placed on the page; select one to find its text',
	regionsFallback:
		'This model did not place the text on this page: check the text against the whole page.',
	regionsLabel: 'Text regions on the page: the arrow keys go from one to the next',
	regionMarked: 'Marked in the text.',
	regionNotPlaced:
		'Not marked in the text: these words stand there more than once, or not exactly as read.',
	regionNotPlacedCorrected:
		'Not marked in the text: the page was corrected, and these words no longer stand there once, exactly as read.',
	regionEstimated:
		'Approximate: the model placed only the whole block, so its lines and words are estimated.',
	regionClose: 'Close',
	/** The researcher's own regions over the scan: drawn, moved, resized, removed. */
	regionEdit: {
		ownHint: 'Show the regions you drew on the page, and draw new ones',
		/** The switch where a page has only the researcher's own regions. */
		showOwn: 'Show regions',
		draw: 'Draw a region',
		drawHint:
			'Drag over the page to draw a box around a part of it. Press again to place a box in the middle of the page and move it with the arrow keys.',
		drawing:
			'Drag over the page to draw the box, or press “Draw a region” again to place one in the middle. Escape cancels.',
		adjusting: (shift: string) =>
			`Drag the box to move it, or its corners and sides to resize it. With the keyboard: the arrow keys move it, ${shift} and the arrow keys resize it, Enter saves, Escape cancels.`,
		box: 'The region’s box',
		moveResize: 'Move or resize',
		done: 'Done',
		cancel: 'Cancel',
		remove: 'Remove',
		putBack: 'Put back the model’s box',
		adjusted: 'You moved or resized this box. The model’s own box is kept and can be put back.',
		yours: 'Your region',
		ownName: (text: string) => (text ? `Your region: ${text}` : 'Your region'),
		adjustedName: (text: string) => `${text} (your box)`,
		text: 'What is written here (optional)',
		textHint: (keys: string) => `Saved when you leave the field, or with ${keys}.`,
		moveCard: 'Move this card',
		moveCardHint:
			'Drag to move this card out of the way, or use the up and down arrow keys. A double click puts it back.',
		menu: 'What to do with this region',
		copyText: 'Copy its text',
		read: 'Read this region again…',
		saved: 'Region saved.',
		removed: 'Region removed.',
		putBackDone: 'The model’s box is back.',
		noPositions:
			'This model did not place the text on this page: check the text against the whole page, or draw a region yourself.',
		noneYet: 'No region on this page yet. Draw one around a part you want to note.',
		said: {
			right: 'Moved right',
			left: 'Moved left',
			up: 'Moved up',
			down: 'Moved down',
			wider: 'Wider',
			narrower: 'Narrower',
			taller: 'Taller',
			shorter: 'Shorter'
		}
	},
	play: 'Play',
	pausePlayback: 'Pause',
	position: 'Position in this piece',
	noAudio: 'This piece could not be played.',
	lines: 'Transcript lines',
	noTimings: 'This model gave no timings, so lines cannot follow the recording.',
	reviewedOf: (n: number, total: number) => `Reviewed ${n} of ${total}`,
	readingText: 'Reading text',
	correcting: 'Correcting',
	/** In a place's readings, where a text has nothing: no words were read there. */
	noText: '(no text)',
	speakers: 'Speakers',
	speakersHint:
		'Give the model’s labels real names. They replace the labels here and in every file; the model’s own output is kept.',
	speakerPlaceholder: 'Name',
	speakerName: (label: string) => `Name for ${label}`,
	speakerRole: (label: string) => `Role for ${label}`,
	speakerRoles: {
		none: 'No role set',
		interviewer: 'Interviewer',
		interlocutor: 'Interlocutor',
		interpreter: 'Interpreter',
		other: 'Other participant'
	},
	saveNames: 'Save names',
	namesSaved: 'Names saved; the result files follow in a few seconds.',
	speakersPieces:
		'This recording was sent in several pieces: the same label may be a different person in each piece. Names apply to the whole recording.',
	yourCorrections: 'Your corrections',
	answers: 'Answers',
	noneFound: 'None found',
	onePerLine: 'One per line.',
	reviewedShortcut: '↵',
	markNotReviewed: 'Mark as not reviewed',
	pages: 'Pages',
	differences: (n: number) => (n === 1 ? '1 difference' : `${n} differences`),
	noDifferences: 'The models agree',
	/** The same where one text was changed: by the researcher, or by a correction's model. */
	noneChanged: 'No word changed',
	previousDifference: 'Previous difference',
	nextDifference: 'Next difference',
	differenceOf: (n: number, total: number) => `${n} of ${total}`,
	disagree: 'The models read this differently',
	corrected_here: 'You corrected this',
	useReading: 'Use this reading',
	wordsChanged:
		'The words there had just been changed, so this reading was not used. Choose the reading again.',
	showReadings: 'Show the readings here',
	copyCompared: 'Copy the whole text compared',
	compareMenu: 'What to do in the text compared',
	inUse: 'In the text',
	ownReading: 'Your own reading',
	ownReadingPlaceholder: 'Type what the source says',
	apply: 'Apply',
	readingKept: 'The model’s text is kept; your choice is stored as a correction.',
	modelText: (label: string) => `${label}, model output`,
	models: 'Models',
	legendDiffer: 'Models disagree',
	legendCorrected: 'Your correction',
	fitWidth: 'Fit width',
	compare: 'Compare',
	compareWith: 'Text compared',
	closeCompare: 'Close the comparison',
	resizeSource: 'Resize the source and the text',
	resizeCompare: 'Resize the text and the compared text',
	addedHere: 'Another model adds words here',
	leftOutHere: 'This model leaves out words here',
	pickReading: 'Choose the correct reading',
	moveReadings: 'Move this box (drag it or use the arrow keys)',
	original: 'Original text',
	changedHere: 'The correction changed this',
	legendChanged: 'Changed from the original',
	originalSiglum: 'O',
	contentsTitle: 'Table of contents',
	entries: (n: number) => (n === 1 ? '1 entry' : `${n} entries`),
	entryPages: 'Pages',
	entryTitle: 'Title',
	addEntry: 'Add an entry',
	removeEntry: 'Remove this entry',
	goToPage: (page: string) => `Show page ${page}`,
	pageReading: 'Read on this page',
	pageNote: 'Also on this page',
	notCombined: 'The pages have not been combined yet.',
	editEntries: 'Correct the entries',
	search: 'Search',
	searchShortcut: 'F',
	/** The name of a table too wide for its pane, for a screen reader: a stop to scroll it. */
	table: 'Table',
	copyText: 'Copy text',
	copyTextHint: 'Copy text: the text shown, as plain text, with your corrections',
	copyMenu: 'More ways to copy the text',
	copyShown: 'Copy the text shown',
	copyDocument: 'Copy the whole document’s text',
	textCopied: 'Text copied.',
	documentCopied: 'The whole document’s text is copied.',
	searchText: 'Search this document',
	searchEntries: 'Search the entries',
	found: (n: number) => (n === 1 ? '1 found' : `${n} found`),
	foundAt: (at: number, n: number) => `${at} of ${n}`,
	notFound: 'Not found',
	previousMatch: 'Previous match',
	nextMatch: 'Next match',
	listMatches: 'List',
	listMatchesHint: 'List the matches by page',
	matches: 'Matches',
	moreMatches: (shown: number, n: number) => `The first ${shown} of ${n} are listed.`,
	closeSearch: 'Close the search',
	entriesFound: (n: number, total: number) =>
		`${n} of ${total} ${total === 1 ? 'entry' : 'entries'}`,
	noEntryFound: 'No entry holds these words.',
	searchAnswers: 'Search the answers',
	searchAnswersAndText: 'Search the answers and the document',
	answersFound: (n: number, total: number) =>
		`${n} of ${total} ${total === 1 ? 'answer' : 'answers'}`,
	inDocument: (n: number) => `${n} in the document`,
	noAnswerFound: 'No answer holds these words.',
	rowsTitle: 'Rows on this page',
	rows: (n: number) => (n === 1 ? '1 row' : `${n} rows`),
	rowNumber: 'No.',
	rowActions: 'Row',
	noRows: 'No entry was read on this page.',
	rowsNotRead:
		'This page could not be read, so its entries are missing. Retry it from the job’s page.',
	addRow: 'Add a row',
	insertRow: (n: number) => `Add a row after row ${n}`,
	removeRow: (n: number) => `Remove row ${n}`,
	cell: (column: string, n: number) => `${column}, row ${n}`,
	noChoice: 'None',
	rowsBy: 'Rows read by',
	rowsKept:
		'Each change is saved at once, apart from the model’s rows, which stay as they were. Separate a list’s names with semicolons.'
};

/** Correcting a passage selected in the text review with a model. */
export const passage = {
	menu: 'What to do with the selected text',
	copy: 'Copy',
	correct: 'Correct this passage with a model…',
	button: 'Correct with a model…',
	buttonHint:
		'Ask a model to correct the selected text. Nothing changes until you accept its proposal.',
	title: 'Correct a passage with a model',
	passage: 'Selected passage',
	context: 'Context sent with it, not to be changed',
	chars: (n: number) => (n === 1 ? '1 character' : `${n} characters`),
	sentCloud: (provider: string, context: number) =>
		`Sent to ${provider}: the selected passage, and up to ${context} characters before and after it from the same page or part, marked as context the model must not change. Nothing else from the document is sent.`,
	sentOffline: (model: string) => `Read on this computer by ${model}; nothing is sent.`,
	sentServer: (server: string, host: string, context: number) =>
		`Sent to the server “${server}” at ${host}: the selected passage, and up to ${context} characters before and after it from the same page or part, marked as context the model must not change. Nothing else from the document is sent.`,
	cut: 'The selection went beyond the text of this page or part: only that text is taken.',
	tooShort: (n: number) => `Select at least ${n} letters or figures.`,
	tooLong: (n: number, max: number) =>
		`The selection is ${n} characters long. At most ${max} are sent at once, so that the corrected passage comes back whole in one answer; correct a longer stretch with a correction job.`,
	costAbout: (usd: string) => `About ${usd}`,
	costStored: 'Asked before: the proposal kept is shown again, at no cost.',
	costOffline: 'On this computer, at no cost.',
	costUnknown: 'This model has no published price.',
	noKey: (provider: string) => `Add a key for ${provider} in Settings first.`,
	notInstalled: (model: string) => `Download ${model} in Settings first.`,
	ask: 'Ask for a proposal',
	waiting: (model: string) => `Waiting for ${model}…`,
	stop: 'Stop waiting',
	stopped:
		'Stopped waiting. If the answer still comes, it is kept, and asking again costs nothing.',
	ready: 'Proposal ready.',
	proposal: 'Proposed correction, with the changes marked',
	removed: 'removed',
	added: 'added',
	notes: {
		context_removed: 'The model gave back some of the context; it was taken out.',
		commentary_removed: 'The model added words of its own around the passage; they were taken out.',
		length_changed: 'The proposal is much longer or shorter than the passage: check it closely.',
		unchanged: 'The model found nothing to correct.'
	},
	accept: 'Accept',
	edit: 'Edit before accepting',
	editLabel: 'Proposed correction, to edit',
	discard: 'Discard',
	failed: (reason: string) =>
		`No proposal (${reason}). An answer that is not a correction of the passage is not offered: try again, or another model or prompt.`,
	changed:
		'The text under the selection changed while the model was answering, so the proposal was not applied.',
	lookAgain: 'Look again',
	accepted: 'Passage corrected; the result files follow in a few seconds.',
	undone: 'Correction of the passage undone.'
};

/** Reading one region of a page again with a model, from the review. */
export const regionReading = {
	title: 'Read this region again',
	picture: 'The part of the page that will be read',
	noPicture: 'The part of the page inside the box will be read.',
	readBy: (model: string) => `Read by ${model}`,
	change: 'Choose another model',
	defaultPrompt: 'Default',
	sentCloud: (provider: string) =>
		`Only this part of the page is sent to ${provider}, as a picture. Nothing else from the document is sent.`,
	sentOffline: 'Read on this computer; nothing is sent.',
	sentServer: (server: string, host: string) =>
		`Only this part of the page is sent to the server “${server}” at ${host}, as a picture. Nothing else from the document is sent.`,
	costAbout: (usd: string) => `About ${usd}.`,
	costOffline: 'Free, on this computer.',
	costStored: 'Already read: no cost.',
	costUnknown: 'This model has no published price.',
	noKey: (provider: string) => `Add a key for ${provider} in Settings first.`,
	notInstalled: (model: string) => `Download ${model} in Settings first.`,
	noModel:
		'None of your models reads pictures of pages. Add a key in Settings, or download a model that runs on this computer.',
	read: 'Read',
	waiting: (model: string) => `${model} is reading this part of the page…`,
	stop: 'Stop',
	stopped: 'Stopped. If the answer still comes, it is kept, and reading again costs nothing.',
	ready: 'Reading ready.',
	answer: 'What the model read',
	replaced: 'The words now in the page’s text, and the new ones',
	removed: 'removed',
	added: 'added',
	useRegion: 'Use as this region’s text',
	useText: 'Replace these words in the page’s text',
	edit: 'Edit first',
	editLabel: 'What the model read, to edit',
	copy: 'Copy',
	copied: 'Copied.',
	discard: 'Discard',
	close: 'Close',
	nowhere:
		'Kalamu cannot tell exactly where this region’s words are in the page’s text, so this reading can be copied but not put into the text.',
	failed: (reason: string) => `Nothing to offer (${reason}). Try again, or choose another model.`,
	changed:
		'The words in the page’s text changed while the model was reading, so nothing was replaced.',
	lookAgain: 'Look again',
	acceptedRegion: 'The region’s text is saved.',
	acceptedText: 'Words replaced; the result files follow in a few seconds.',
	undone: 'Reading of the region undone.'
};
