// The English interface: projects, their references and the project file. Assembled with the other
// parts in `index.ts`.

export const projects = {
	title: 'Projects',
	lede: 'Your documents, grouped as you like, with everything read from each.',
	newProject: 'New project',
	name: 'Name',
	description: 'Description',
	descriptionHint: 'What the project is about, for you and for colleagues.',
	create: 'Create',
	cancel: 'Cancel',
	save: 'Save',
	empty:
		'No project yet. A project keeps your documents together, in collections, with every transcription, extraction and analysis made of them.',
	showArchived: 'Show archived projects',
	archived: 'Archived',
	counts: (documents: number, collections: number, jobs: number) =>
		`${documents === 1 ? '1 document' : `${documents} documents`} · ${
			collections === 1 ? '1 collection' : `${collections} collections`
		} · ${jobs === 1 ? '1 job' : `${jobs} jobs`}`,
	updated: (date: string) => `Changed ${date}`,
	back: 'Projects',
	projectMenu: 'Project',
	projectMenuLabel: (name: string) => `Project actions for “${name}”`,
	edit: 'Edit',
	archive: 'Archive',
	restore: 'Restore',
	archivedNotice:
		'This project is archived. Nothing in it has changed; restore it to list it again.',
	/** A project kept on this computer (#282). */
	keep: 'Keep on this computer',
	lift: 'Lift the lock',
	keptBadge: 'On this computer only',
	keptNotice: (date: string) =>
		`Kept on this computer since ${date}. Its documents are read only by engines on this computer: Tesseract, Whisper, the vision and analysis models Kalamu downloads, and a server of your own at an address on this computer, unless you said that address leads to another computer. New job, workflows, the dictionary’s proposals, the review and the search by meaning offer nothing else, and Kalamu refuses any other.`,
	liftConfirm: (name: string) =>
		`Lift the lock on “${name}”? Its documents could then be sent to a company’s service or to a server on the network, by you or by anyone using this computer, once a model there is chosen. What was read on this computer stays as it was. Keep it on this computer again at any time.`,
	keptChoices: 'This project is kept on this computer: only engines on this computer are offered.',
	/** Where a job's work is asked outside the project's page: a passage or region asked
	 * from the review, a sample's next step, a workflow started. */
	keptChoicesOf: (name: string) =>
		`The project “${name}” is kept on this computer: only engines on this computer are offered.`,
	keptNone:
		'No engine on this computer can do this, and the project’s documents are sent nowhere else. A server of your own at an address on this computer may: add it in Settings › Ollama and other servers.',
	keptRestNone:
		'The sample’s model is not on this computer, so reading the rest with it is not offered.',
	keptSteps: (name: string) =>
		`The project “${name}” is kept on this computer, and a step of this workflow sends to a model off it. Change the workflow so that every step uses an engine on this computer to run it on this project’s documents.`,
	delete: 'Delete project',
	deleteConfirm: (name: string, copied: number) =>
		copied === 0
			? `Delete the project “${name}”? Its collections and documents are removed from Kalamu. The files on your computer are kept, and the jobs and their results stay under Jobs.`
			: `Delete the project “${name}”? Its collections and documents are removed from Kalamu, with ${copied === 1 ? 'the file' : `the ${copied} files`} in its own folder, in Kalamu’s data folder: the originals copied there when you opened the project file, and any result files jobs wrote there. Your own files elsewhere are kept, and the jobs and their results stay under Jobs, showing those originals as missing.`,
	allDocuments: 'All documents',
	collections: 'Collections',
	newCollection: 'New collection',
	collectionName: 'Name of the collection',
	renameCollection: 'Rename',
	deleteCollection: 'Delete collection',
	deleteCollectionConfirm: (name: string) =>
		`Delete the collection “${name}”? Its documents stay in the project.`,
	activity: 'Activity',
	activityLede: 'The jobs that read this project’s documents, newest first.',
	noActivity:
		'No job has read these documents yet. Select documents and choose “New job with these”.',
	activityFilters: 'Filter the jobs',
	filterBy: {
		task: 'Task',
		status: 'State',
		model: 'Model',
		workflow: 'Workflow',
		period: 'Started'
	},
	anyTask: 'Any task',
	anyStatus: 'Any state',
	anyModel: 'Any model',
	anyWorkflow: 'In a workflow or not',
	period: {
		any: 'Any time',
		week: 'Past 7 days',
		month: 'Past 30 days',
		year: 'Past year'
	},
	clearFilters: 'Show all',
	noActivityMatch: 'No job matches these filters.',
	activityShown: (shown: number, total: number) =>
		shown === total ? (total === 1 ? '1 job' : `${total} jobs`) : `${shown} of ${total} jobs`,
	activityCost: (cost: string) => `${cost} spent`,
	activityUnpriced: (n: number) =>
		`${n === 1 ? '1' : n} without a price (offline or not yet answered)`,
	addFiles: 'Add files',
	addMenu: 'Add',
	addMenuLabel: 'Add to this project',
	addFolder: 'Add a folder',
	addedFiles: (n: number) => (n === 1 ? '1 document added' : `${n} documents added`),
	/** Over the project while files are dragged over the window. */
	dropHere: 'Drop here to add them to the project',
	removedFromCollection: (n: number, collection: string) =>
		`${n === 1 ? '1 document' : `${n} documents`} removed from “${collection}”`,
	notReadable: (n: number) =>
		n === 1
			? '1 file could not be read and was left out.'
			: `${n} files could not be read and were left out.`,
	attachJob: 'Add an existing job',
	noDocuments:
		'No documents here yet. Add files, or add a job you ran before: its results come with it, without being paid for again.',
	/** In a project with no documents yet, in place of the table: what to do first. */
	start: {
		title: 'Start by adding your documents',
		first: (files: string, folder: string, job: string, addMenu: string) =>
			`Choose “${files}” to start. Open “${addMenu}” to choose “${folder}” or “${job}”. Reusing results costs nothing.`,
		rest: 'Nothing else has to be filled in. The other sections fill themselves as jobs read your documents: the search, the map, what to check, the dictionary and the activity.',
		/** Above a project's search while nothing in it has been read. */
		nothingToSearch:
			'Nothing has been read in this project yet. Once a job has read its documents, their text can be searched here, by words or by meaning.'
	},
	search: 'Find a document',
	clearDocumentFilters: 'Clear filters',
	noMatch: 'No document matches.',
	sortBy: 'Sort by',
	sortTitle: 'Title',
	sortAdded: 'Date added',
	sortRun: 'Last read',
	columnTitle: 'Document',
	columnKind: 'Kind',
	columnCollections: 'Collections and tags',
	anyTag: 'Any tag',
	tagFilter: 'Tag',
	tagCount: (tag: string, n: number) => `${tag} (${n})`,
	addTag: 'Add a tag',
	addTagHint: 'A new tag, or one already used',
	tagButton: 'Tag',
	removeTag: 'Remove a tag…',
	removeTagFrom: (tag: string) => `Remove the tag ${tag}`,
	renameTag: 'Rename tag',
	renameTagTo: (tag: string) => `New name for “${tag}”`,
	tagRenamed: (n: number) => (n === 1 ? 'Renamed on 1 document.' : `Renamed on ${n} documents.`),
	describe: {
		title: 'Source and fieldwork description',
		lede: 'Archival provenance and fieldwork context, written by you and never changed by a model. A field left empty inherits the project’s shared value.',
		projectTitle: 'Shared by its documents',
		projectLede:
			'Parts of the description every document shares, such as the repository, fonds or field site. A document’s own value takes their place.',
		archivalGroup: 'Archival description',
		fieldworkGroup: 'Fieldwork and interview context',
		fields: {
			repository: 'Repository',
			fonds: 'Fonds or collection',
			series: 'Series',
			file: 'Box or folder',
			shelfmark: 'Shelfmark or call number',
			creator: 'Creator',
			date: 'Date',
			url: 'Web address',
			citation: 'Citation',
			rights: 'Rights',
			interlocutor: 'Interlocutor (or pseudonym)',
			interlocutor_role: 'Social position or role',
			site: 'Field site',
			setting: 'Setting and conditions',
			interview_languages: 'Languages spoken',
			interpreter: 'Interpreter',
			consent: 'Consent and access',
			interview_number: 'Interview number'
		},
		fromProject: 'From the project',
		save: 'Save description',
		saved: 'Description saved.',
		export: 'Export descriptions',
		exported: 'The descriptions were saved as JSON, with an Excel spreadsheet and a CSV beside it.'
	},
	profiles: {
		title: 'Export descriptions',
		/** The file's name the save dialog suggests. */
		fileName: (project: string) => `${project} descriptions`,
		lede: 'Kalamu’s own export gives every part of each description with where it came from. A profile writes the columns you choose, in your order and under your headings, for a spreadsheet or another tool’s import. It is kept for every project and holds none of this one’s values.',
		columns: 'Columns',
		kalamu: 'Every part, with where it came from',
		newProfile: 'New profile',
		starters: {
			every: 'From every column',
			dublin_core: 'From Dublin Core terms'
		},
		import: 'Import a profile…',
		imported: (name: string) => `Profile “${name}” imported.`,
		edit: 'Edit',
		duplicate: 'Duplicate',
		copyName: (name: string) => `${name} (copy)`,
		share: 'Share…',
		shareFixed:
			'Include the fixed texts? They may belong to this project. Without them the columns stay, their texts left empty.',
		shared: 'The profile was saved as a file another Kalamu can import.',
		delete: 'Delete',
		deleteConfirm: (name: string) =>
			`Delete the profile “${name}”? Files already exported stay as they are.`,
		name: 'Name',
		heading: 'Heading',
		value: 'Value',
		fixedText: 'Text in every row',
		groups: {
			document: 'The document',
			parts: 'Its description',
			from: 'Where each part came from',
			result: 'Its result for a task',
			other: 'Other'
		},
		tasks: {
			text_extraction: 'Text extraction',
			text_correction: 'Text correction',
			translation: 'Translation',
			audio_transcription: 'Transcription',
			analysis: 'Analysis',
			contents: 'Table of contents',
			quick_decision: 'Quick decision'
		},
		resultValues: {
			status: (task: string) => `${task}: how far reviewed`,
			model: (task: string) => `${task}: model`,
			text: (task: string) => `${task}: text, as corrected`
		},
		answer: 'Analysis: an answer',
		labelled: 'Analysis: an answer, under the dictionary’s labels',
		answerKey: 'Field',
		resultHint:
			'A result’s column reads the document’s preferred result for the task, or its only one. When it has several and none is preferred, the cell is left empty: choose one on the document’s page. Under the dictionary’s labels, each name an entry gathers is written under its label, and a name no entry holds as the model gave it.',
		values: {
			document_id: 'Document id',
			title: 'Title',
			file_name: 'File name',
			path: 'Path',
			project: 'Project name',
			collections: 'Collections',
			tags: 'Tags',
			citation_key: 'Citation key',
			fixed: 'A fixed text'
		},
		fromPart: (part: string) => `${part}: where it came from`,
		moveUp: (n: number) => `Move column ${n} up`,
		moveDown: (n: number) => `Move column ${n} down`,
		remove: (n: number) => `Remove column ${n}`,
		addColumn: 'Add a column',
		separator: 'Between the items of a list',
		separatorHint: 'In a CSV cell; JSON keeps lists as lists.',
		missing: 'What an empty cell holds',
		missingHint: 'Nothing if left blank; JSON writes null.',
		joinLines: 'Line breaks inside a value made a space',
		problems: {
			no_name: 'Give the profile a name.',
			no_columns: 'Add at least one column.',
			unnamed: (column: number) => `Column ${column} needs a heading.`,
			bad_heading: (column: number) => `The heading of column ${column} must fit on one line.`,
			duplicate: (column: number, first: number) =>
				`Column ${column} has the same heading as column ${first}; capitals do not tell them apart.`,
			bad_separator: 'The list separator cannot be empty or hold a line break.',
			bad_value: (column: number) =>
				`Column ${column} asks for what Kalamu cannot give: a text from a task that writes one, or an answer named by its field.`
		},
		save: 'Save profile',
		saved: 'Profile saved.',
		cancel: 'Cancel',
		export: 'Export…',
		close: 'Close'
	},
	columnResults: 'Results',
	columnDate: 'Added',
	selectAll: 'Select all documents shown',
	select: (title: string) => `Select ${title}`,
	selected: (n: number) => (n === 1 ? '1 selected' : `${n} selected`),
	clearSelection: 'Clear',
	organise: 'Organise',
	organiseTitle: (n: number) => (n === 1 ? 'Organise 1 document' : `Organise ${n} documents`),
	moreActions: 'More',
	moreActionsLabel: (n: number) =>
		n === 1 ? 'More actions for 1 selected document' : `More actions for ${n} selected documents`,
	addTo: 'Add to a collection…',
	removeFromCollection: 'Remove from this collection',
	newJobWith: 'New job with these',
	workflowWith: 'Run a workflow',
	documentMenu: (title: string) => `Actions for “${title}”`,
	openDocument: 'Open document',
	newJobForDocument: 'New job',
	removeDocuments: 'Remove from project',
	removeDocumentConfirm: (title: string) =>
		`Remove “${title}” from the project? The original file, the jobs that read it and their results stay.`,
	removeDocumentsConfirm: (n: number) =>
		`Remove ${n === 1 ? 'this document' : `these ${n} documents`} from the project? The files, the jobs that read them and their results stay.`,
	missing: 'File missing',
	missingHint:
		'The file is not where it was added, or this project came from another computer without its files. Its results are kept; put the file back, or find it with Find the files… on the project’s page, to read it again.',
	sameContent: (n: number) => (n === 1 ? 'Same content as 1 other' : `Same content as ${n} others`),
	noResults: 'Not read yet',
	kind: {
		pdf: 'PDF',
		image: 'Image',
		audio: 'Recording',
		video: 'Video',
		text: 'Text',
		youtube: 'YouTube'
	},
	/** A task's marks in the table's Results column, in words. */
	taskResults: (task: string, n: number, reviewed: number, preferred: boolean) =>
		`${task}: ${n === 1 ? '1 result' : `${n} results`}${reviewed > 0 ? `, ${reviewed} reviewed` : ''}${preferred ? (n === 1 ? ', preferred' : ', one of them preferred') : ''}`,
	resultCount: (n: number) => (n === 1 ? '1 result' : `${n} results`),
	reviewedMark: (n: number) => (n === 1 ? '1 reviewed' : `${n} reviewed`),
	preferredMark: 'Preferred: the result relied on for this document',
	fromProject: (name: string) =>
		`Started from the project “${name}”: the job’s files become its documents, and its results theirs.`,
	linkFailed: (name: string) =>
		`The job started, but could not be added to the project “${name}”. Add it from the project with “Add an existing job”.`,
	attach: {
		title: 'Add an existing job',
		lede: 'Its results join the documents they were read from. Nothing is sent again.',
		job: 'Job',
		chooseJob: 'Choose a job',
		file: 'File',
		document: 'Document',
		newDocument: 'A new document',
		skip: 'Leave out',
		proposed: (title: string) => `${title} (the same file)`,
		sameContent: (title: string) => `${title} (same content, another file)`,
		already: (title: string) => `${title} (already added)`,
		sameContentHint:
			'Files with the same content may be copies of one item, or two items that happen to match. Choose for each.',
		confirm: 'Add',
		attached: (n: number) =>
			n === 1 ? '1 file added to the project' : `${n} files added to the project`
	},
	document: {
		back: (project: string) => project,
		source: 'Original',
		reveal: 'Show in folder',
		collections: 'Collections',
		notInCollection: 'In no collection.',
		tags: 'Tags',
		noTags: 'No tag yet. Tags are labels of your own, to find documents across collections.',
		rename: 'Rename',
		title: 'Title',
		results: 'Results',
		noResults: 'Nothing has been read from this document yet.',
		job: 'Job',
		setup: 'Model',
		progress: 'Read',
		reviewed: 'Reviewed',
		cost: 'Cost',
		preferred: 'Preferred',
		prefer: 'Make preferred',
		preferHint: 'The result you rely on for this task. A newer run never replaces it.',
		open: 'Review',
		openJob: 'Job page',
		readingRegion: 'Review',
		openReading: 'Open review',
		openReadingLabel: (task: string, model: string) => `Open review: ${task}, ${model}`,
		notReviewed: 'Not reviewed',
		reviewedSummary: (reviewed: number, total: number, corrected: number) =>
			`${reviewed} of ${total} reviewed${corrected > 0 ? `, ${corrected} corrected` : ''}`,
		readSummary: (finished: number, total: number, failed: number) =>
			`${finished} of ${total} read${failed > 0 ? `, ${failed} failed` : ''}`,
		allResults: (n: number) => `All results (${n})`,
		seeResults: (n: number) => (n === 1 ? 'See result' : `See results (${n})`),
		chooseReading: 'Choose a reading',
		chooseReadingLabel: 'Choose a reading to review',
		severalPreferred: (n: number) => `${n} preferred results. Choose which reading to open.`,
		severalReviewed: (n: number) =>
			`${n} reviewed results, none preferred. Choose a reading or mark one preferred below.`,
		severalUnreviewed: (n: number) =>
			`${n} results, none preferred or reviewed. Choose a reading or compare them below.`,
		onlyDecisions: (n: number) =>
			n === 1 ? '1 quick decision result.' : `${n} quick decision results.`,
		missingOriginalReview:
			'The original is missing: saved readings still open, without the source.',
		missingOriginalUnread:
			'Not read yet. The original is missing: find it on the project’s page to read it.',
		detach: 'Untie',
		detachConfirm: 'Untie this result from the document? The job and its results stay.',
		pieces: (finished: number, total: number, failed: number) =>
			`${finished} of ${total}${failed > 0 ? `, ${failed} failed` : ''}`,
		reviewedCount: (reviewed: number, total: number, corrected: number) =>
			`${reviewed} of ${total}${corrected > 0 ? `, ${corrected} corrected` : ''}`,
		sameContentTitle: 'Same content',
		sameContentLede:
			'These documents have exactly the same content. If they are one item, merge them: their results and collections come together, and nothing is read again.',
		merge: 'Merge into this one',
		mergeConfirm: (other: string) =>
			`Merge “${other}” into this document? Its results, collections, tags and memos move here, its description fills the parts left empty in this one, and it is removed.`
	}
};

/** References from a bibliography file exported from Zotero (#217), filling descriptions. */
export const references = {
	open: 'Fill descriptions from Zotero',
	openHint:
		'Read a bibliography file exported from Zotero and fill the descriptions of the documents it matches. Nothing is sent.',
	title: 'Fill descriptions from Zotero',
	lede: {
		windows:
			'In Zotero, right-click the collection and choose Export Collection…, then the format BibTeX, RIS or CSL JSON. BibTeX is best: it names each reference’s PDF, so Kalamu finds the document by its file name. RIS names it only if you tick Export Files; CSL JSON is matched by title only.',
		macos:
			'In Zotero, Control-click the collection and choose Export Collection…, then the format BibTeX, RIS or CSL JSON. BibTeX is best: it names each reference’s PDF, so Kalamu finds the document by its file name. RIS names it only if you tick Export Files; CSL JSON is matched by title only.',
		linux:
			'In Zotero, right-click the collection and choose Export Collection…, then the format BibTeX, RIS or CSL JSON. BibTeX is best: it names each reference’s PDF, so Kalamu finds the document by its file name. RIS names it only if you tick Export Files; CSL JSON is matched by title only.'
	},
	privacy:
		'Kalamu reads the file on this computer. Nothing is sent anywhere, and nothing is written before you confirm.',
	fileType: 'Bibliography (BibTeX, RIS, CSL JSON)',
	choose: 'Choose the file…',
	chooseAnother: 'Choose another file…',
	reading: 'Reading the file…',
	formats: { bibtex: 'BibTeX', csl_json: 'CSL JSON', ris: 'RIS' },
	summary: (matched: number, references: number, format: string) =>
		`${format} file: ${references === 1 ? '1 reference' : `${references} references`}, ${matched === 1 ? '1 matches a document' : `${matched} match a document`}.`,
	none: 'No reference in the file matches a document of this project. Check below what was left.',
	matchesTitle: 'Matches',
	matchesLede:
		'Untick what you do not want. A part you already wrote is kept; nothing else of the project changes.',
	byFileName: 'Same file name',
	byTitle: 'Same title',
	untitled: 'Untitled reference',
	reference: (title: string, creator: string | null, year: string | null) =>
		[title, [creator, year].filter(Boolean).join(', ')].filter(Boolean).join(' — '),
	key: (key: string) => `Citation key: ${key}`,
	kept: (value: string) => `Kept: yours (“${value}”)`,
	replacesShared: 'Replaces the project’s value for this document',
	titleLabel: 'Title',
	/** The reference itself, kept beside the description. */
	wholeLabel: 'Reference',
	whole: 'Kept whole, for your exports',
	keptKey: (key: string) => `Reference kept from your library, citation key ${key}`,
	keptNoKey: 'Reference kept from your library, without a citation key',
	forget: 'Forget this reference',
	nothingNew: 'Nothing to fill: every part is already written.',
	severalTitle: (n: number) =>
		n === 1
			? '1 document fits more than one reference'
			: `${n} documents fit more than one reference`,
	severalLede: 'Kalamu does not choose: describe these on each document’s page.',
	documentsAloneTitle: (n: number) =>
		n === 1 ? '1 document with no reference' : `${n} documents with no reference`,
	referencesAloneTitle: (n: number) =>
		n === 1 ? '1 reference with no document' : `${n} references with no document`,
	setAsideTitle: (n: number) =>
		n === 1 ? '1 entry could not be read' : `${n} entries could not be read`,
	entry: (place: number, line: number | null, key: string | null, reason: string) =>
		`Entry ${place}${line != null ? `, line ${line}` : ''}${key ? ` (${key})` : ''}: ${reason}`,
	reasons: {
		not_an_item: 'not a reference',
		empty: 'no title and no name',
		field: (field: string) => `the field “${field}” cannot be read`,
		unclosed: 'a brace or a quote is never closed',
		unreadable: 'it cannot be read past some point'
	},
	fill: (n: number) => (n === 1 ? 'Fill 1 description' : `Fill ${n} descriptions`),
	filled: (n: number) => (n === 1 ? '1 description filled.' : `${n} descriptions filled.`),
	filledNone: 'Nothing was left to fill.',
	undoLede:
		'Undo takes out what was just filled, except what you have changed since. Once this window is closed, edit a description on its document’s page.',
	undo: 'Undo',
	undone: (n: number) =>
		n === 1 ? '1 description put back as it was.' : `${n} descriptions put back as they were.`,
	cancel: 'Cancel',
	close: 'Close'
};

/** What each operating system calls the places Kalamu uses; `platform.ts` picks one. */
/** A project saved as one file, to open on another computer or give to a colleague. */
export const projectFile = {
	save: 'Save to a file…',
	title: 'Save this project to a file',
	lede: 'One file with this project, to open it on another computer, give it to a colleague, or keep it somewhere safe.',
	reading: 'Looking at what the file will hold…',
	inFile: 'In the file',
	documents: (documents: number, jobs: number) =>
		`${documents === 1 ? '1 document' : `${documents} documents`} and what ${
			jobs === 1 ? '1 job' : `${jobs} jobs`
		} read from them`,
	yourWork:
		'Your corrections and what you marked as checked, the collections, tags and descriptions, and the dictionary',
	never: 'Never in the file: your API keys, your settings, or anything from your other projects.',
	originals: 'Include the original files (scans, recordings)',
	originalsHint: (files: number, size: string) =>
		`${files === 1 ? '1 file' : `${files} files`}, ${size}. Without them, the file holds the text and your work on it, and the pages and recordings stay on this computer.`,
	noOriginals: 'This project has no original files on this computer.',
	originalsMissing: (n: number) =>
		n === 1
			? '1 original file can no longer be found on this computer and will be left out.'
			: `${n} original files can no longer be found on this computer and will be left out.`,
	size: (size: string) => `The file will take ${size}.`,
	/** A size as the sentences around it read it: `about` is in the size, so that none says
	 * “about less than 1 MB”. */
	bytes: (bytes: number) =>
		bytes < 1e6
			? 'less than 1 MB'
			: bytes < 1e9
				? `about ${Math.round(bytes / 1e6)} MB`
				: `about ${(bytes / 1e9).toFixed(1)} GB`,
	saveButton: 'Save…',
	cancel: 'Cancel',
	close: 'Close',
	saving: 'Saving the project…',
	leftOut: (n: number) =>
		n === 1
			? '1 original file was left out: it could not be found, or it changed since it was read.'
			: `${n} original files were left out: they could not be found, or they changed since they were read.`,
	show: {
		windows: 'Show in File Explorer',
		macos: 'Show in Finder',
		linux: 'Show in File Manager'
	},
	fileType: 'Kalamu project',
	open: 'Open a project file…',
	opening: 'Opening the project file…',
	opened: (name: string, documents: number, jobs: number) =>
		`“${name}” is open, with ${documents === 1 ? '1 document' : `${documents} documents`} and ${
			jobs === 1 ? '1 job' : `${jobs} jobs`
		}. It is a new project beside your others: nothing of theirs was changed.`,
	openedWithout:
		'The original files were not saved in it: the text, your corrections and the exports are all here. The pages and recordings will show once their files are found on this computer (Find the files… on the project’s page), or once the project is saved again with its original files.',
	openedPreparations: (n: number, kept: number) =>
		`${
			n === 1
				? 'The way 1 photographed page was turned or cropped came with it'
				: `The way ${n} photographed pages were turned or cropped came with it`
		}, for the next jobs on them.${
			kept === 0
				? ''
				: kept === 1
					? ' This computer had already prepared 1 of those pages its own way: that one was kept as it was.'
					: ` This computer had already prepared ${kept} of those pages its own way: those were kept as they were.`
		}`,
	missingTexts: (n: number) =>
		n === 1
			? 'One corrected text that a job read was not in the file: the job and its results are here, without the text it read.'
			: `${n} corrected texts that jobs read were not in the file: the jobs and their results are here, without the texts they read.`,
	missingText: (what: string, jobs: string) => `${what}, read by ${jobs}`,
	check: 'Check a project file…',
	checkTitle: 'Check a project file',
	checkLede:
		'Kalamu reads the file and checks that everything in it is intact. It does not open it as a project and changes nothing.',
	checking: 'Checking the file…',
	verdict: {
		whole: 'This file is whole: everything in it can be opened.',
		incomplete: 'This file opens, but some texts are missing from it.',
		damaged:
			'This file is damaged: parts of it no longer match what was saved, so it cannot be opened. Ask for it again, or save it again.'
	},
	checkedFile: (name: string, date: string, version: string) =>
		`“${name}”, saved on ${date} by Kalamu ${version}.`,
	textsWhole: (n: number) =>
		n === 1
			? 'The corrected text the jobs read is in it, intact.'
			: `The ${n} corrected texts the jobs read are in it, intact.`,
	checkMissingTexts: (n: number) =>
		n === 1
			? 'One corrected text that a job read is not in the file: opening it brings back the job and its results, without the text it read.'
			: `${n} corrected texts that jobs read are not in the file: opening it brings back the jobs and their results, without the texts they read.`,
	damagedParts: (n: number): string =>
		n === 1
			? 'This part no longer matches what was saved:'
			: 'These parts no longer match what was saved:',
	originalsIn: (n: number) =>
		n === 1 ? '1 original file is in it, intact.' : `${n} original files are in it, intact.`,
	originalsNotChosen:
		'It was saved without the original files (scans, recordings): the text and your work on it are all in it.',
	originalsNotCarried: (n: number) =>
		n === 1
			? '1 original file could not be put in it: it could not be found, or it changed since it was read.'
			: `${n} original files could not be put in it: they could not be found, or they changed since they were read.`,
	toFind: (n: number, missing: string) =>
		n === 1
			? `On another computer, this document will show as “${missing}” until its file is found again:`
			: `On another computer, these ${n} documents will show as “${missing}” until their files are found again:`,
	renamed: (n: number) =>
		n === 1
			? 'Opened on this computer, 1 original file would take another name, because this system does not accept its name as it is, or another file already has it:'
			: `Opened on this computer, ${n} original files would take another name, because this system does not accept their names as they are, or another file already has them:`,
	renamedFile: (documents: string, from: string, to: string) =>
		`${documents ? `${documents}: ` : ''}${from} becomes ${to}`,
	savedChecked: (path: string) =>
		`The project is saved in ${path} and checked: everything in it can be opened.`
};

/** A project's missing original files found again in a folder, by their content (#213). */
export const originals = {
	notice: (n: number) =>
		n === 1
			? '1 file missing: results are kept, pages cannot be shown or read again.'
			: `${n} files missing: results are kept, pages cannot be shown or read again.`,
	find: 'Find the files…',
	title: 'Find the missing files',
	lede: 'Choose a folder: Kalamu looks through it and its sub-folders for files with exactly the same content as the missing ones, whatever their names. Nothing is moved, copied or changed.',
	choose: 'Choose a folder…',
	another: 'Choose another folder…',
	looking: (n: number) => (n === 1 ? 'Looking… 1 file looked at' : `Looking… ${n} files looked at`),
	stop: 'Stop',
	looked: (folder: string, n: number) =>
		`In ${folder}: ${n === 1 ? '1 file' : `${n} files`} looked at.`,
	stopped: 'You stopped the search: here is what it found until then.',
	cutShort:
		'The folder holds too many files, or folders too deep, to look through at once: some were not looked at. Choose a folder closer to the files.',
	found: (n: number) => (n === 1 ? 'Found: 1 file' : `Found: ${n} files`),
	foundAt: (documents: string, path: string) => `${documents}: ${path}`,
	different: 'Same name, other content: not used',
	differentHint:
		'These files have the name of a missing file, but what they hold is not the same, so Kalamu does not use them.',
	missing: (n: number) => (n === 1 ? 'Still missing: 1 file' : `Still missing: ${n} files`),
	none: 'None of the missing files is in this folder.',
	use: (n: number) => (n === 1 ? 'Use this file' : `Use these ${n} files`),
	used: (n: number) =>
		n === 1
			? '1 document uses the file found: its pages show again.'
			: `${n} documents use the files found: their pages show again.`,
	close: 'Close'
};
