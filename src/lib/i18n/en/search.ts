// The English interface: the project search, by words and by meaning. Assembled with the other
// parts in `index.ts`.

export const search = {
	title: 'Search',
	lede: 'Every passage of the project’s documents that holds your words, in the text as you corrected it, each opening where it stands. Capitals, accents and Arabic vowel marks are ignored. Nothing is sent: the search runs on this computer.',
	query: 'Words to find',
	placeholder: 'A name, an organisation, a phrase…',
	go: 'Search',
	tooShort: 'Type two letters at least.',
	mode: 'Find',
	modes: {
		phrase: 'The exact phrase',
		all_words: 'All these words',
		near: 'These words near each other'
	},
	near: 'At most',
	nearWords: 'words apart',
	quotesHint:
		'Each word is looked for in the same page or answer. Put words that belong together between quotes, and OR in capitals between two words when either will do: “mission catholique” Koupéla OR Ouagadougou.',
	orHint:
		'Write OR in capitals between two phrases to find either: mission catholique OR mission protestante.',
	ignored: (words: string) => `Left out, too short to look for: ${words}.`,
	preparing: (done: number, total: number) =>
		`Preparing the text for searching: ${done} of ${total === 1 ? '1 page or part' : `${total} pages or parts`}…`,
	scope: 'Documents',
	wholeProject: 'The whole project',
	filters: 'Filters',
	indexHelp: 'How Kalamu prepares the text for search',
	activeFilters: 'Active filters',
	activeNear: (n: number) =>
		n === 1 ? 'Near (at most 1 word apart)' : `Near (at most ${n} words apart)`,
	activeGenerated: 'Analyses and tables of contents',
	resetFilters: 'Reset filters',
	emptyTitle: 'Search the text read in this project',
	emptyNote:
		'Searches your corrected text on this computer: nothing is sent. Capitals, accents and Arabic vowel marks are ignored.',
	noMatchesFiltered:
		'Active filters are narrowing this search. Reset filters to keep your words and scope.',
	noMatchesHint:
		'Try fewer or different words, switch Find to “All these words” under Filters, or check the coverage below.',
	searchWholeProject: 'Search the whole project',
	tag: 'Tag',
	anyTag: 'Any tag',
	task: 'Results of',
	anyTask: 'Every task',
	review: 'Pages',
	reviewFilter: { any: 'All', reviewed: 'Reviewed', not_reviewed: 'Not yet reviewed' },
	results: 'Readings',
	resultChoice: { preferred: 'The preferred one, where chosen', all: 'Every reading' },
	generated: 'Also search what models wrote about them: analyses and tables of contents',
	searching: 'Searching… The first search of a project prepares its text, which can take a moment.',
	matches: (matches: number, documents: number) =>
		`${matches === 1 ? '1 match' : `${matches} matches`} in ${documents === 1 ? '1 document' : `${documents} documents`}`,
	listedOnly: (listed: number, matches: number) =>
		`The first ${listed} of ${matches} matches are listed. Narrow the search to see the rest.`,
	none: 'Not found in the text searched.',
	coverage: (searched: number, documents: number) =>
		`Searched the text of ${searched} of ${documents === 1 ? '1 document' : `${documents} documents`}.`,
	unread: (n: number) =>
		n === 1
			? '1 document has nothing read yet of the kinds searched: its content is not searched.'
			: `${n} documents have nothing read yet of the kinds searched: their content is not searched.`,
	piecesUnread: (n: number) =>
		n === 1
			? '1 page or part of the results searched is still to read, or could not be read.'
			: `${n} pages or parts of the results searched are still to read, or could not be read.`,
	withoutPreference: (n: number) =>
		n === 1
			? '1 document has several readings and none preferred: every reading was searched.'
			: `${n} documents have several readings and none preferred: every reading was searched.`,
	absence:
		'Finding nothing does not mean the documents never mention it: only the text read and kept is searched, and a model may have misread a name.',
	generatedResult: 'Written by a model',
	writtenByYou: 'Written by you',
	writtenByYouHint: 'You added this name to the answers, or wrote it in your own form.',
	stale: 'Out of date',
	staleHint: 'The text this analysis read has been corrected since.',
	reason: 'reason',
	open: (place: string) => `Open ${place} in the review`,
	rebuild: 'Prepare the text again',
	rebuildHint:
		'The search keeps a copy of your results’ text, prepared for searching, in Kalamu’s data folder. Preparing it again starts from your results and corrections; nothing is lost.',
	rebuilt: 'The text will be prepared again at the next search.',
	moved:
		'The words are no longer where the search found them: the text was corrected since. The search in the review shows where they are now.'
};

/** An answer written from the passages a search by meaning found (#323): one named control
 * under the results, the model and what is sent, then the answer with its passages. */
export const meaningAnswer = {
	open: 'Write an answer from these passages',
	openHint:
		'A model writes a few sentences from the passages found, each one tied to the passages it rests on. Nothing is sent until you press “Write the answer”.',
	title: 'An answer from the passages found',
	sentCloud: (provider: string, passages: number, documents: number, chars: string) =>
		`Sent to ${provider}: your question and the ${passages === 1 ? 'passage' : `${passages} passages`} closest to it, from ${documents === 1 ? '1 document' : `${documents} documents`}, numbered (${chars} characters). No title or file name is sent.`,
	sentServer: (server: string, host: string, passages: number, chars: string) =>
		`Sent to the server “${server}” at ${host}: your question and the ${passages === 1 ? 'passage' : `${passages} passages`} closest to it, numbered (${chars} characters). No title or file name is sent.`,
	sentOffline: (model: string) => `Written on this computer by ${model}; nothing is sent.`,
	costAbout: (usd: string) => `About ${usd}`,
	costStored: 'Asked before: the answer kept is shown again, at no cost.',
	costOffline: 'On this computer, at no cost.',
	costUnknown: 'This model has no published price.',
	noKey: (provider: string) => `Add a key for ${provider} in Settings first.`,
	notInstalled: (model: string) => `Download ${model} in Settings first.`,
	write: 'Write the answer',
	waiting: (model: string) => `Waiting for ${model}…`,
	stop: 'Stop waiting',
	stopped:
		'Stopped waiting. If the answer still comes, it is kept, and asking again costs nothing.',
	ready: 'Answer ready.',
	close: 'Close',
	heading: 'Answer',
	note: (passages: number) =>
		`Written only from the ${passages === 1 ? 'passage' : `${passages} passages`} below, not from every document of the project, nor from what the model knows. Kalamu checked that each quotation stands word for word in its passage.`,
	/** The model's own answer that the passages do not answer, named so it is not taken for
	 * Kalamu's check. */
	notAnswered: (model: string) => `${model} said the passages found do not answer this question.`,
	notAnsweredHint:
		'This does not mean the documents never speak of it: try other words, a search by words, or “Which of these speak of my question?” in the project’s documents to have every document read.',
	/** The model wrote an answer, but none of its quotations passed the word-for-word check. */
	noneChecked: (model: string) =>
		`${model} wrote an answer, but none of its quotations stands word for word in the passages, so none of it is shown.`,
	noneCheckedHint:
		'Kalamu shows only what it could check. Another model, or the question asked in other words, may give an answer that can be checked.',
	unchecked: 'Sentences that could not be checked',
	uncheckedNote:
		'The model wrote these without words that could be found in the passages. They are not part of the answer: do not rely on them.',
	leftOut: (n: number) =>
		n === 1
			? '1 quotation could not be found in the passages and was left out.'
			: `${n} quotations could not be found in the passages and were left out.`,
	passages: 'Passages sent',
	passage: (n: number) => `Passage ${n}`,
	openPassage: (n: number, place: string) => `Open passage ${n}, ${place}, in the review`,
	openQuote: (n: number) => `Open these words of passage ${n} in the review`,
	cost: (usd: string) => `Cost: ${usd}`,
	cached: 'Asked before: shown again at no cost.',
	copy: 'Copy the answer',
	copied: 'The answer and its passages are copied.',
	copyQuestion: (question: string) => `Question: ${question}`,
	copyPassages: 'Passages',
	/** The end of what is copied, after who wrote it. */
	copyNote:
		'The model read only these passages; Kalamu checked that each quotation stands in its passage.'
};

export const meaning = {
	/** The choice above the project's search between its kinds. */
	kind: 'Search by',
	kinds: {
		words: 'Words',
		context: 'Words in context',
		quotations: 'Quotations',
		reuse: 'Reused passages',
		meaning: 'Meaning'
	},
	lede: 'Passages close in meaning to a question or a description, even when they use other words or another language, in the text read from the documents as you corrected it. A model turns each passage into numbers once, when you prepare the project, and each question you type with it. You get passages to read; an answer is written from them only when you ask for one.',
	query: 'Question or description',
	placeholder: 'Quarrels over who leads the Friday prayer…',
	go: 'Search',
	searching: 'Searching…',
	similarity: 'Similarity',
	similarityHint:
		'How close a passage is to your question as this model sees it, from −1 to 1. It is not a probability nor a mark of relevance: compare passages with each other, not with a threshold.',
	found: (listed: number, compared: number) =>
		`The ${listed === 1 ? 'closest document' : `${listed} closest documents`} of ${compared === 1 ? '1 compared' : `${compared} compared`}, closest first`,
	none: 'No passage was compared: prepare the project’s text first.',
	open: (place: string) => `Open ${place} in the review`,
	likeThis: 'Documents like this one',
	includeMedia: 'Include images, audio & video',
	mediaKind: {
		image: 'Image',
		audio: 'Audio',
		video: 'Video'
	},
	mediaPage: (n: number) => `Page ${n}`,
	mediaPart: (n: number) => `Part ${n}`,
	coverage: {
		compared: (compared: number, documents: number) =>
			`Compared the text of ${compared} of ${documents === 1 ? '1 document' : `${documents} documents`}.`,
		mediaCompared: (n: number) =>
			n === 1
				? 'Also compared 1 image, audio window or video segment.'
				: `Also compared ${n} images, audio windows or video segments.`,
		notPrepared: (n: number) =>
			n === 1
				? '1 document has text not yet prepared for this model: it was not compared.'
				: `${n} documents have text not yet prepared for this model: they were not compared.`,
		missing: (n: number) =>
			n === 1
				? '1 page or part is not prepared for this model yet.'
				: `${n} pages or parts are not prepared for this model yet.`,
		changed: (n: number) =>
			n === 1
				? '1 page or part was corrected since it was prepared: it is left out until you update.'
				: `${n} pages or parts were corrected since they were prepared: they are left out until you update.`,
		absence:
			'A passage not listed does not mean the documents never speak of it: only the text prepared is compared, and the model can miss what a word search finds.'
	},
	setup: {
		title: 'Set-up',
		show: 'Show the set-up',
		hide: 'Hide the set-up',
		noModels:
			'No model for the search by meaning is available in this copy of Kalamu yet. The search by words works as before.',
		model: 'Model',
		chooseModel: 'Choose a model…',
		local: 'On this computer: nothing is sent',
		cloud: (provider: string) => `Sent to ${provider}`,
		/** A model of a server of the researcher's own (#373). */
		/** In the list of models, a server's model beside the server it is on (#418). */
		onServer: (model: string, server: string) => `${model} (${server})`,
		serverHere: (server: string) => `On this computer, through ${server}: nothing leaves it`,
		/** A server whose address is on this computer, said to lead to another one (#502). */
		serverElsewhere: (server: string) => `Sent to ${server}, a server on another computer`,
		serverAway: (server: string, host: string) => `Sent to ${server}, a server at ${host}`,
		price: (usd: string) => `${usd} per million tokens`,
		languages: { many: 'many languages', english: 'mainly English' },
		gone: 'The model chosen for this project is no longer offered. Choose another: what the old one prepared is kept until you remove it below.',
		notInstalled:
			'This model is not downloaded yet. Download it in Settings › Offline models, then come back.',
		missingKey: 'No API key is saved for this provider. Save one in Settings › API keys.',
		openOffline: 'Open Offline models',
		openKeys: 'Open API keys',
		consentTitle: (provider: string) => `Send this project’s text to ${provider}?`,
		consentBody: (provider: string) =>
			`To prepare the search by meaning, Kalamu sends the corrected text of this project’s documents to ${provider}, which turns it into numbers. Afterwards, each question you type in the search by meaning is sent to ${provider} too. What ${provider} keeps is set by its own terms. Nothing is sent until you start preparing.`,
		consentServerTitle: (server: string, host: string) =>
			`Send this project’s text to ${server} at ${host}?`,
		consentServerBody: (server: string, host: string) =>
			`To prepare the search by meaning, Kalamu sends the corrected text of this project’s documents to ${server}, a server at ${host}, which turns it into numbers. Afterwards, each question you type in the search by meaning is sent there too. The server is run by whoever set it up, under their rules, not by a company under your account. If its address changes, you are asked again. Nothing is sent until you start preparing.`,
		consentedServer: (server: string, host: string, when: string) =>
			`On ${when} you agreed to send this project’s text and questions to ${server} at ${host}.`,
		consent: 'Agree to send it',
		consented: (provider: string, when: string) =>
			`On ${when} you agreed to send this project’s text and questions to ${provider}.`,
		estimate: 'What preparing will do',
		pieces: (n: number) => (n === 1 ? '1 page or part read' : `${n} pages or parts read`),
		prepared: (n: number) => `${n} already prepared`,
		missing: (n: number) => `${n} not prepared yet`,
		changed: (n: number) =>
			n === 1 ? '1 corrected since it was prepared' : `${n} corrected since they were prepared`,
		chunks: (n: number) => (n === 1 ? '1 passage to send' : `${n} passages to send`),
		chunksLocal: (n: number) => (n === 1 ? '1 passage to prepare' : `${n} passages to prepare`),
		chars: (n: string) => `${n} characters`,
		tokens: (n: string) => `about ${n} tokens`,
		cost: (usd: string) => `about ${usd}`,
		under: (usd: string) => `less than ${usd}`,
		noPrice: 'The price of this model is not known.',
		estimateNote:
			'An estimate: the provider counts tokens its own way. What it bills is recorded as preparing goes.',
		localNote: 'On this computer: nothing is sent and nothing is billed. It can take a while.',
		skipped: (n: number) =>
			n === 1
				? '1 passage with almost no letters (a page number, a stamp) is left out.'
				: `${n} passages with almost no letters (a page number, a stamp) are left out.`,
		nothingRead: 'Nothing has been read yet in this project to prepare.',
		prepare: 'Prepare the text',
		media: {
			title: 'Images, audio & video',
			notDownloaded:
				'To search images, recordings and videos alongside text on this computer, download EmbeddingGemma 2 — images, audio & video (555 MB) in Settings › Offline models.',
			counts: (prepared: number, total: number, missing: number) =>
				missing === 0
					? total === 0
						? 'No images, recordings or videos in this project yet.'
						: `All ${total} ${total === 1 ? 'item' : 'items'} prepared on this computer.`
					: `${prepared} of ${total} ${total === 1 ? 'item' : 'items'} prepared (${missing} to prepare, on this computer).`,
			missingFiles: (n: number) =>
				n === 1
					? '1 original file is missing on disk and was skipped.'
					: `${n} original files are missing on disk and were skipped.`,
			prepare: 'Prepare images, audio & video'
		},
		update: 'Update',
		resume: 'Continue',
		ready: (when: string) => `Everything read is prepared. Last finished on ${when}.`,
		readyNever: 'Everything read is prepared.',
		running: (done: number, total: number) =>
			`Preparing: ${done} of ${total} ${total === 1 ? 'passage' : 'passages'}…`,
		pause: 'Pause',
		cancel: 'Cancel',
		runs: 'Preparations',
		state: {
			running: 'Running',
			paused: 'Paused',
			cancelled: 'Cancelled',
			interrupted: 'Interrupted',
			failed: 'Failed',
			done: 'Finished'
		},
		run: (chunks: number, tokens: string) =>
			`${chunks === 1 ? '1 passage' : `${chunks} passages`}, ${tokens} tokens billed`,
		spent: (usd: string) => `Recorded for this project so far, questions included: ${usd}.`,
		queries: (n: number) => (n === 1 ? '1 question asked' : `${n} questions asked`),
		kept: 'Kept on this computer',
		keptLine: (chunks: number, size: string) =>
			`${chunks === 1 ? '1 passage' : `${chunks} passages`}, ${size}`,
		inUse: 'In use',
		remove: 'Remove',
		removed: 'Removed. Preparing the text again with this model would send it again.',
		lostNote:
			'These numbers are kept in Kalamu’s data folder. Removed or lost, they cost only what preparing the text again costs: your results and corrections are not touched.',
		size: (bytes: number) =>
			bytes >= 1e9
				? `${(bytes / 1e9).toFixed(1)} GB`
				: bytes >= 1e6
					? `${(bytes / 1e6).toFixed(1)} MB`
					: `${Math.max(1, Math.round(bytes / 1e3))} kB`
	},
	map: {
		title: 'Map',
		lede: 'Each document as one point, placed by its text as the model sees it: documents close together have similar wording and subject. Positions are approximate and the axes mean nothing. A long document’s point is the average of everything in it.',
		made: (model: string, when: string) => `Made with ${model}, from the text prepared on ${when}.`,
		madeNever: (model: string) => `Made with ${model}.`,
		shown: (share: string) =>
			`Its two directions show about ${share} of the differences between the documents; the list of nearest documents beside it uses all of them.`,
		placed: (placed: number, documents: number) =>
			`${placed} of ${documents === 1 ? '1 document' : `${documents} documents`} placed.`,
		unread: (n: number) => `${n} with nothing read yet.`,
		notPrepared: (n: number) => `${n} not prepared for this model yet.`,
		changed: (n: number) =>
			n === 1 ? '1 corrected since it was prepared.' : `${n} corrected since they were prepared.`,
		withoutPreference: (n: number) =>
			`${n} with several readings and none preferred: the first reading is placed.`,
		tooFew: (placed: number) =>
			`A map needs at least five documents placed, and ${placed === 0 ? 'none is' : placed === 1 ? 'only 1 is' : `only ${placed} are`}. Prepare more of the project’s text, or add documents.`,
		noModel:
			'The map is drawn from the text prepared for the search by meaning. Choose a model and prepare the text in Search, under Meaning.',
		openSetup: 'Open the search by meaning',
		groupBy: 'Group by',
		groups: { collection: 'Collection', tag: 'Tag' },
		inNone: 'In none',
		others: 'Others',
		legend: 'Legend',
		zoomIn: 'Zoom in',
		zoomOut: 'Zoom out',
		whole: 'Show the whole map',
		canvas:
			'Map of the documents. Arrow keys move from point to point, Enter opens the document, plus and minus zoom.',
		point: (title: string, group: string) => (group ? `${title}, ${group}` : title),
		documents: 'Documents placed',
		selected: 'Selected',
		nearest: 'Nearest documents',
		noneSelected: 'Choose a point, or a document in the list, to see the documents nearest to it.',
		noNeighbours: 'No other document is placed.',
		openDocument: 'Open the document',
		chunks: (n: number) => (n === 1 ? '1 passage averaged' : `${n} passages averaged`)
	}
};
