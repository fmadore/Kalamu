// The English interface: a new job: its files, library, preparation, warnings and tips. Assembled
// with the other parts in `index.ts`.

export const newJob = {
	/** Empties the form kept from an earlier visit. */
	startOver: 'Start over',
	startOverHint: 'Empty the form: files, models and settings',
	then: {
		title: 'Then (optional)',
		hint: 'Once the text is read, Kalamu can analyse it for you: the people and places it names, a summary, its tone.',
		analyse: 'Analyse the text',
		nothing: 'Nothing more',
		check: 'Let me check the text first',
		checkHint:
			'Recommended. Correct what the model misread; the analysis then reads your corrected text.',
		whatHappens: (analysis: string, model: string) =>
			`When the text is read, ${model} analyses it (${analysis}) straight away. Its cost depends on the text, so it is known once the text is read.`,
		whatHappensChecked: (analysis: string, model: string) =>
			`When the text is read, check it in the review, then press Continue: ${model} analyses it (${analysis}). Nothing is sent for the analysis before you do. Its cost depends on the text.`,
		workflowName: (task: string, analysis: string) => `${task}, then ${analysis}`
	},
	title: 'New job',
	lede: 'Choose the files, a model and a prompt. The cost is estimated before anything is sent.',
	taskLabel: 'What do you want to do?',
	/** Badge on a task compatible with the files or videos already added. */
	taskFits: 'Fits these files',
	taskFitsVideos: 'Fits these videos',
	taskCompatibleNote: (count: number, videos: boolean) =>
		videos
			? count === 1
				? '1 task fits these videos. All tasks remain available.'
				: `${count} tasks fit these videos. All tasks remain available.`
			: count === 1
				? '1 task fits these files. All tasks remain available.'
				: `${count} tasks fit these files. All tasks remain available.`,
	compareDisclosure: 'Compare models',
	batchDisclosure: 'Speed and batching',
	batchFastShort: 'Faster',
	batchEconomyShort: 'Cheaper (batch)',
	batchSaveHint: (usd: string) => `Cheaper batch: ${usd}`,
	/** Compact Start summary and inline blockers. */
	summary: {
		inputLabel: 'Input',
		destinationLabel: 'Destination',
		outputLabel: 'Output',
		paceLabel: 'Pace',
		noFilesYet: 'No files yet',
		noVideosYet: 'No videos yet',
		files: (n: number) => (n === 1 ? '1 file' : `${n} files`),
		videos: (n: number) => (n === 1 ? '1 video' : `${n} videos`),
		documentPages: (pages: number) =>
			pages === 1 ? '1 document (1 page)' : `1 document (${pages} pages)`,
		sampleFirst: (n: number) => (n === 1 ? 'sample: first page' : `sample: first ${n} pages`),
		sampleSpread: (n: number) => (n === 1 ? 'sample: 1 page' : `sample: ${n} pages spread`),
		staysHere: 'Stays on this computer',
		staysHereVia: (servers: string) => `Stays on this computer (${servers})`,
		sentTo: (targets: string) => `Will send to ${targets}`,
		linkSentTo: (targets: string) => `YouTube link sent to ${targets}`,
		hereAndSentTo: (targets: string) => `On this computer and sent to ${targets}`,
		hereViaAndSentTo: (servers: string, targets: string) =>
			`On this computer (${servers}) and sent to ${targets}`,
		serverAt: (name: string, where: string) => `${name} (${where})`,
		forMerge: (target: string) => `${target} (combining pages)`,
		forAnalysis: (target: string) => `${target} (following analysis)`,
		noModelChosen: 'No model chosen',
		keptLocked: 'On this computer only',
		keptLockedOf: (name: string) => `On this computer only · ${name}`,
		keptBlocked: 'Blocked: project kept on this computer',
		noFormat: 'No format selected',
		folderNotChosen: 'Folder not chosen yet',
		addFilesForCost: 'Add files to estimate cost.',
		freeHere: 'Nothing to pay',
		needLinks: 'Add at least one YouTube link to start.',
		needFormat: 'Choose at least one output format to start.',
		needModel: 'Choose a model that can read these files to start.',
		/** A prompt that quotes the text, with a scan or a recording that has none yet. */
		needText:
			'The prompt chosen quotes the text, and a scan, a PDF or a recording has none yet. Read these files into text first, then choose Use this text in a new job.',
		openKeys: 'Open Settings › API keys',
		openServers: 'Open Settings › Ollama and other servers',
		shortFormat: {
			txt: '.txt',
			markdown: '.md',
			docx: '.docx',
			json: 'JSON',
			srt: '.srt',
			vtt: '.vtt',
			xlsx: '.xlsx',
			csv: '.csv',
			searchable_pdf: 'Searchable PDF',
			alto: 'ALTO XML',
			page_xml: 'PAGE XML',
			tei: 'TEI XML',
			bibtex: '.bib',
			ris: '.ris',
			csl_json: 'CSL JSON'
		}
	},
	filesTitle: 'Files',
	addFiles: 'Add files',
	addFolder: 'Add a folder',
	dropHint: 'Or drop files and folders anywhere on this window.',
	/** Over New job while files are dragged over the window. */
	dropHere: 'Drop here to add them to the job',
	/** Files and folders added that the task chosen does not read. */
	setAside: {
		files: (names: string, task: string, n: number) =>
			n === 1
				? `Not added: ${names}. ${task} does not read this kind of file.`
				: `Not added: ${names}. ${task} does not read these kinds of file.`,
		folders: (names: string, task: string) =>
			`Nothing added from ${names}: no file in it that ${task} reads.`,
		kinds:
			'Kalamu reads PDFs, images (JPEG, PNG, TIFF, WebP, HEIC), recordings, video files and texts (TXT, Markdown, Word, LibreOffice, RTF, EPUB, HTML, CSV).',
		youtube:
			'Here videos are added by their YouTube link. Recordings and video files on this computer are read by “Transcribe audio”.',
		instead: (task: string) => `${task} instead`,
		insteadHint: 'Switches the task and adds these files to it',
		dismiss: 'Dismiss this message'
	},
	noFiles: 'No files yet.',
	remove: 'Remove',
	pages: (n: number) => (n === 1 ? '1 page' : `${n} pages`),
	/** What is read of a file some pages of which were chosen (#664). A text's pages, or its
	 * passages, are not counted before it is read: `count` is then null. */
	pagesChosen: (pages: string, count: number | null): string => {
		const one = /^\d+$/.test(pages);
		if (count === null) return `${one ? 'page or passage' : 'pages or passages'} ${pages}`;
		return `${one ? 'page' : 'pages'} ${pages} of ${count}`;
	},
	/** At Start: the pages read of those the files have. */
	pagesReadOf: (read: number, count: number) => `${read} of ${count} pages`,
	/** Under a file's row: the pages of it to read. */
	choosePages: {
		open: 'Choose pages…',
		openHint: 'Read only some of this file’s pages',
		label: 'Pages to read',
		hint: (count: number) =>
			`From 1 to ${count}, counted from the start of the file: the number printed on a page may be another. Leave empty to read every page.`,
		hintText:
			'The pages the text marks, or its passages, counted from 1. Leave empty to read all of it.',
		keep: 'Keep',
		every: 'Read every page',
		find: 'Find its bibliography',
		finding: 'Looking in its text…',
		/** After looking for its bibliography, under the file. */
		none: 'No bibliography found in its text: every page will be read. If you know its pages, choose them.',
		noText:
			'This file has no text to look in: every page will be read. If you know the pages of its bibliography, choose them.'
	},
	/** The pages of the files' bibliographies, looked for in the text the files have. */
	bibliographies: {
		title: 'Read only the bibliographies',
		offer: (n: number): string =>
			n === 1
				? 'Kalamu can look in the file’s text, on this computer, for the pages its bibliography is on. The other pages are then neither sent nor paid for.'
				: `Kalamu can look in the text of ${n} files, on this computer, for the pages their bibliographies are on. The other pages are then neither sent nor paid for.`,
		find: (n: number): string => (n === 1 ? 'Find its pages' : 'Find their pages'),
		looking: (at: number, total: number) => `Looking in file ${at} of ${total}…`,
		stop: 'Stop',
		found: (found: number, files: number): string => {
			const where =
				files === 1
					? ''
					: found === files
						? `Found in the ${files} files. `
						: `Found in ${found} of ${files} files. `;
			return `${where}The pages are beside each file’s name: look at them, and choose others where they are wrong.`;
		},
		none: (files: number) =>
			files === 1
				? 'No bibliography was found in the file’s text: every page will be read.'
				: `No bibliography was found in the text of the ${files} files: every page will be read.`,
		every: 'Read every page'
	},
	hoursMinutes: (h: number, min: string) => `${h} h ${min} min`,
	minutes: (min: number) => `${min} min`,
	seconds: (s: number) => `${s} s`,
	evenOut: 'Even out the volume',
	frozenText: 'corrected text, as it is now',
	itemPages: 'an item’s pages, as they are now',
	splitSpreads: 'Split double pages',
	languageTitle: 'Language',
	languageAuto: 'Detect automatically',
	languagePick: 'Choose languages',
	analysisLanguageTitle: 'Language of the answers',
	analysisLanguageAuto: 'Same as the document',
	analysisLanguageHint:
		'Choose a language to have summaries, subjects and reasons written in it, whatever the language of the document. Names stay as the document spells them.',
	contentsLanguageHint:
		'Choose a language to have every entry’s summary written in it, whatever the language of the pages. Titles and names stay as printed.',
	translationLanguageTitle: 'Translate into',
	translationLanguageHint:
		'The text is translated into this language, whatever language or languages it is in. Names of people, places and organisations stay as the text spells them.',
	languageHint:
		'Choosing helps with short or noisy material. Pick several for documents or recordings that mix languages.',
	addLanguage: 'Add a language…',
	findLanguage: 'Type to find a language',
	/** The search field at the top of an open model list. */
	findModel: 'Type to find a model',
	findModelPlaceholder: 'Find by name or provider',
	noModelFound: 'No model matches what you typed.',
	favouriteLanguages: 'Favourites',
	allLanguages: 'All languages',
	noLanguageFound: 'No language by that name.',
	addFavourite: (language: string) => `Add ${language} to favourites`,
	removeFavourite: (language: string) => `Remove ${language} from favourites`,
	favouritesHint: 'Star the languages you use most to find them first.',
	languagesNarrowed: (models: string) => `Only the languages ${models} can read are listed.`,
	/** A language searched for that the chosen models do not have, and the models that do ('' for
	 *  none). */
	languageNotOffered: (language: string, models: string, others: string) =>
		`${language} is not one of the languages of ${models}. Choose ${others || 'another model'} for it.`,
	languageUnsupported: (language: string, models: string) =>
		`${models} cannot use ${language}: remove it or choose another model.`,
	languageOneOnly: (models: string) =>
		`Only one language is passed to ${models}: with several chosen, the language is detected instead.`,
	languageNotWithTimes: (models: string) =>
		`The language is passed to ${models} only when it neither labels speakers nor times the lines; with either, the language is detected.`,
	languageNeedsTwoLetters: (language: string, models: string) =>
		`${models} can be told only languages with a two-letter code, so ${language} is not passed on: the model detects it.`,
	languageNotDetected: (models: string) =>
		`${models} does not detect the language: choose the languages of the documents.`,
	languageDataMissing: (languages: string) =>
		`Language data not yet on this computer: ${languages}. Download it once in Settings, then start.`,
	languageIgnoredAll: (models: string) =>
		`${models} recognises the language on its own, so there is nothing to choose.`,
	languageIgnoredSome: (models: string) =>
		`${models} recognises the language on its own; your choice applies to the other models.`,
	/** The step that chooses the model, before the prompt's. */
	setupsTitle: 'Which model should do the work?',
	setupsHint: 'Add a second model to compare their results side by side.',
	provider: 'Provider',
	model: 'Model',
	/** A prompt list's name where a model and a prompt are chosen together (the review's
	 * passage and region dialogs). */
	prompt: 'Prompt',
	/** The step that chooses the prompt, after the model's. */
	promptStep: {
		/** Its title, in the task's word for what the prompt makes. */
		title: {
			prompt: 'Which prompt should the model follow?',
			analysis: 'Which analysis should the model make?',
			contents: 'What kind of document is it?'
		},
		/** In place of the choice, when no model chosen takes a prompt. */
		none: (models: string, n: number) =>
			n === 1
				? `${models} takes no prompt: it works its own way, so there is nothing to choose here.`
				: `${models} take no prompt: they work their own way, so there is nothing to choose here.`,
		/** In a comparison, models that take none beside others that do. */
		some: (models: string, n: number) =>
			n === 1
				? `${models} takes no prompt: this choice is for the other models.`
				: `${models} take no prompt: this choice is for the other models.`,
		/** In a comparison whose models share the prompt. */
		shared: 'Every model compared gets the same instructions.',
		separate: 'Choose separately for each model',
		together: 'Choose once for every model',
		/** Under *Does it speak of my question?*: Start waits for the question. */
		questionNeeded: 'Write your research question under the analysis chosen.',
		/** A set-up's own prompt list, in a comparison: its letter and its model. */
		forSetup: (siglum: string, model: string) => `${siglum} · ${model}`,
		/** Opens Prompts on the prompt chosen. */
		open: 'Read or change these instructions in Prompts',
		/** After `open`: what happens to the form meanwhile. */
		kept: 'This form stays as you left it, files included.'
	},
	/** How the model fields list models, and the tiers they are grouped under. */
	tiers: {
		listBy: 'List models by',
		by: { provider: 'Provider', tier: 'Tier' },
		/** Headings in a model list. */
		group: { top: 'Most capable', balanced: 'Balanced', light: 'Lightweight' },
		/** Beside the chosen model. */
		one: { top: 'Most capable', balanced: 'Balanced', light: 'Lightweight' },
		local: 'On this computer',
		/** The researcher's own servers, after the offline engines. */
		servers: 'Other servers',
		/** Under a model whose provider has no key yet. */
		noKey: (provider: string) => `No ${provider} key yet: add one in Settings.`
	},
	/** Under a model that documents its languages: opens the list. */
	modelLanguages: (n: number) =>
		n === 1 ? 'The only language it supports' : `The ${n} languages it supports`,
	reasoning: {
		title: 'Thinking',
		suggested: (level: string) => `${level} (suggested)`,
		level: (level: string) =>
			({
				none: 'None',
				minimal: 'Minimal',
				low: 'Low',
				medium: 'Medium',
				high: 'High',
				xhigh: 'Extra high',
				max: 'Maximum'
			})[level] ?? level,
		hint: 'More thinking costs more and takes longer.',
		/** For a model with nothing to pay, on this computer. */
		hintFree: 'More thinking takes longer.'
	},
	label: 'Label',
	compareAdd: 'Compare with another model',
	finds: 'Fills in',
	entryHas: 'Each entry has',
	mergeTitle: 'Combine the pages with',
	mergeHint:
		'Reading each page is the hard part. Combining the pages into entries is easier, so a smaller, cheaper model, from any provider, usually does it well.',
	mergeRow: (model: string) => `${model}, combining the pages`,
	pipelinesTitle: 'Start from a pipeline',
	pipelineSave: 'Save as a pipeline',
	pipelineName: 'Name of the pipeline',
	pipelineSaved: (name: string) => `Saved as “${name}”. It appears at the top of New job.`,
	pipelineReplaceConfirm: (name: string) =>
		`A pipeline is already called “${name}”. Replace it with these settings?`,
	pipelineApplied: (name: string) => `Settings of “${name}” applied. Add the files.`,
	/** New job opened on files to be read as an earlier job read its own (#589). */
	setUpAs: (job: string) => `Set up as “${job}” was. Check it, then click Start.`,
	pipelineDelete: (name: string) => `Delete the pipeline “${name}”`,
	pipelineDeleteConfirm: (name: string) =>
		`Delete the pipeline “${name}”? Jobs already run with it are kept.`,
	pipelineExport: (name: string) =>
		`Export “${name}”: models, settings and full prompts, to cite or share`,
	/** `markdown` is the Markdown file's name, `file.md` unless a file of the researcher's had
	 * that name. */
	pipelineExported: (file: string, markdown: string) =>
		`Saved ${file}.json, to import into Kalamu, and ${markdown}, for a methods section.`,
	pipelineImport: 'Import a pipeline',
	pipelineImported: (name: string) => `Imported “${name}” with its prompts.`,
	linesTitle: 'Line breaks',
	together: {
		title: 'Pages per call',
		one: 'One page at a time',
		one_hint: 'Recommended. Each page is read on its own.',
		several: 'Several pages together',
		several_hint:
			'The model sees an article whole when it continues on the next page. Fewer calls.',
		whole: 'The whole document',
		whole_hint: 'As many pages as the model can write in one answer.',
		pages: 'Pages per call',
		safety:
			'Kalamu never sends more pages together than the model can write in one answer, and splits the answer back into pages for the review. A page the model leaves out, or that its answer cuts short, is read again on its own.',
		economy: 'In the cheaper batch mode, pages are sent one at a time.',
		alone: 'Images, and PDFs whose double pages are split, are read one page at a time.',
		noPrompt: (models: string) => `${models} reads pages one at a time.`
	},
	grouping: {
		title: 'How the images are read',
		separate: 'Separate documents',
		separate_hint: 'Each image is a document of its own, with its own result files.',
		one: 'Pages of one document',
		one_hint:
			'The images are the pages of one document: read in the order below and written as one result.',
		name: 'Name of the document',
		nameHint: 'The result files are named after it, in the folder of the first page.',
		order: 'Order of the pages',
		orderHint:
			'Sorted by the numbers in the file names, page 2 before page 10. Move a page with its buttons, or drag it.',
		/** In place of `orderHint` once a page was moved by hand. */
		orderHintMoved: 'In the order you chose. Move a page with its buttons, or drag it.',
		sorting: 'Putting the pages in order…',
		position: (n: number) => `Page ${n}`,
		moveUp: (name: string) => `Move ${name} up`,
		moveDown: (name: string) => `Move ${name} down`,
		missing: (from: number, to: number) =>
			from === to
				? `No file numbered ${from} before this one`
				: `No files numbered ${from} to ${to} before this one`,
		duplicate: (n: number) => `Another file is also numbered ${n}`,
		naturalOrder: 'Back to the order of the names',
		/** A page's own label (#52), typed beside its file in the order. */
		label: (n: number, name: string) => `Label of page ${n} (${name})`,
		labelPlaceholder: 'Label',
		labelsHint:
			'A label names the page in the review and the result files in place of its number: f. 12v, p. iii, plate 4. Leave it empty to keep the number.',
		/** Beside the hint when the pages come from a digital library, whose labels are shown greyed. */
		labelsHintLibrary:
			'The library’s own labels are shown greyed; they name the pages once you type or take them.',
		labelsAfter: (name: string) => `Number the pages after ${name} from its label`,
		labelsAfterShort: 'Number the next pages',
		labelsCounted: (n: number) => (n === 1 ? '1 page labelled.' : `${n} pages labelled.`),
		labelsNotCounted: (label: string) =>
			`Kalamu cannot count on from “${label}”: end the label with a number, a folio such as 12v, or a Roman figure such as iii.`,
		libraryLabels: 'Take the library’s labels',
		clearLabels: 'Clear the labels',
		labelsCleared: 'Labels cleared.',
		formats:
			'A searchable PDF is written only from a PDF. ALTO and PAGE XML, when the model gives positions, place each page in its own image.',
		refused: 'An analysis reads each image as a document of its own.'
	},
	lines: {
		running_text: 'Running text',
		running_text_hint:
			'Lines joined into paragraphs and words split across lines rejoined. Best for reading and for searching the text.',
		as_on_page: 'As on the page',
		as_on_page_hint:
			'Every line kept where it ends on the page, end-of-line hyphens included. Easiest to check against the scan, but a word split across two lines is harder to find by search.'
	},
	linesNoPromptAll: (models: string) =>
		`${models} takes no instructions and lays out lines its own way, so there is nothing to choose.`,
	linesNoPromptSome: (models: string) =>
		`${models} takes no instructions and lays out lines its own way; this choice applies to the other models.`,
	removeSetup: 'Remove',
	noKey: (provider: string) => `Add a ${provider} key in Settings to use it.`,
	noProvider: 'Nothing can run yet: add an API key or download an offline model in Settings.',
	diarize: 'Label speakers',
	noSpeakers: 'This model cannot label speakers',
	noTimestamps: 'This model cannot give timestamps',
	costly:
		'Very expensive, and most likely more than this task needs: the recommended models read print, handwriting and speech almost as well for a fraction of the cost. Try a sample first.',
	modelReplaced: (model: string, next: string) =>
		`${next} replaces ${model}. This set-up keeps ${model} while its provider serves it, so its results stay comparable with earlier ones.`,
	modelRetired: (model: string) =>
		`Its provider no longer serves ${model}: choose another model to start the job.`,
	useModel: (model: string) => `Use ${model}`,
	notDownloaded: 'This offline model has not been downloaded yet.',
	cannotRunHere: 'This model cannot run on this computer.',
	cannotRunHereStart: (model: string) =>
		`${model} cannot run on this computer: choose another model.`,
	diarisationNotDownloaded:
		'Speaker labelling has not been downloaded yet. Download it in Settings, or turn off Label speakers to transcribe without speakers.',
	openSettings: 'Download in Settings',
	/** Why Start is off: a chosen offline model is not on this computer (#379). */
	notDownloadedStart: (model: string) =>
		`${model} is not on this computer yet: download it in Settings › Offline models, or choose another model.`,
	timestamps: 'Timestamps',
	translate: 'Write it in English',
	translateHint:
		'Whisper writes what is said in English, whatever language is spoken. The transcript is then a translation, which provenance records.',
	glossary: {
		title: 'Glossary',
		placeholder: 'medersa | médersa = madrasa\nTidjaniya = Tijāniyya',
		hint: 'Optional: terms and names with the translation to use, one a line; a bar separates the spellings of one. Each page is sent only the terms found on it, and a term changed later has only the pages that hold it translated again.',
		terms: (n: number) => (n === 1 ? '1 term.' : `${n} terms.`),
		fromProject: (language: string) => `Add this project’s translations into ${language}`,
		noTranslations: (language: string) =>
			`This project’s dictionary has no translation into ${language} yet: open an entry of its Dictionary and give one.`
	},
	vocabulary: {
		title: 'Names and words to spell',
		placeholder: 'Samory Touré\nBobo-Dioulasso\nmadrasa',
		hint: 'People, places and terms as you write them, one a line. The model is given them with each part of the recording and spells them so when it hears them. Whisper, on this computer, uses the first sixty or so; GPT Transcribe receives them with the recording, on OpenAI’s servers, and Voxtral on Mistral’s, the first 6,000 characters or so.',
		fromProject: 'Add the names in this project’s dictionary',
		noProjectNames: 'This project’s dictionary has no names yet: they come from its analyses.'
	},
	sampleTitle: 'Try a sample first',
	sample: (n: number) =>
		n === 1 ? 'Only the first page of each document' : `Only the first ${n} pages of each document`,
	/** New job's suggestion for a long document: a few pages first, then the rest (#215). */
	trySample: {
		title: 'Try on a few pages first',
		offer: (pages: number, n: number) =>
			`${pages} pages is a lot to read at once. Try the model on ${n} pages first: you see how well it reads them and what it costs, then run the rest from the job’s page without paying for these pages again.`,
		one: (n: number) => `Try on ${n} pages`,
		two: (n: number) => `Try on ${n} pages with two models`,
		chosen: (n: number) =>
			`Kalamu will read ${n} pages spread through each document, not the first ones, which are often a cover or a title page. Once you have looked at them, run the rest from the job’s page.`,
		chosenTwo: (n: number) =>
			`Kalamu will read ${n} pages spread through each document with both models, not the first ones, which are often a cover or a title page. Compare them in the review, then run the rest with the one you prefer from the job’s page.`,
		every: 'Read every page',
		/** The sample in the results step, when its pages are spread through each document. */
		spread: (n: number) =>
			n === 1 ? '1 page from each document' : `${n} pages spread through each document`
	},
	outputTitle: 'Results',
	formats: 'Formats',
	subtitlesNeedTimes:
		'Subtitles (SRT, WebVTT) are offered for the translation of a transcript with times, sent here from its job with Use this text in a new job.',
	/** Under the formats when no chosen file is a PDF: the searchable PDF cannot be ticked. */
	searchablePdfNone:
		'A searchable PDF is made only from a PDF, and none of the files chosen is one.',
	/** Under the formats when some chosen files are PDFs and others are not. */
	searchablePdfSome:
		'Only the PDFs get a searchable PDF; the other files are written in the other formats.',
	besideSources: 'Next to the original files',
	inFolder: 'In a folder',
	chooseFolder: 'Choose…',
	estimate: 'Estimated cost',
	estimateUnknown: 'no published price',
	/** A model of a server on the network without a price set in Settings › Ollama and other servers. */
	estimateNotPriced: 'not priced',
	/** A model whose work stays on this computer and costs nothing: an engine of Kalamu's, or
	 *  a server on this computer without a price set in Settings › Ollama and other servers (#412). */
	estimateHere: 'nothing to pay, on this computer',
	estimateNote: 'An estimate from page counts and published prices; actual costs vary.',
	/** A recording or video whose length Kalamu could not read, so it cannot be priced. */
	estimateLength: 'length unknown',
	estimateLengthNote:
		'Kalamu could not read how long a recording lasts, so its cost is known only as the job runs, in Jobs.',
	paceTitle: 'Speed and price',
	pace: {
		fast: 'Faster',
		fast_hint: 'Each page is sent on its own, and results arrive as they are read.',
		economy: 'Cheaper',
		economy_hint:
			'All pages are sent together to the provider’s batch service, at about half the price. Results can take up to a day; Kalamu can be closed in the meantime and collects them when it opens again. With a ceiling below the estimate, the pages go in several batches, one after another: if Kalamu was closed in between, resume the job to send the rest.'
	},
	paceNotBatched: (names: string) =>
		`${names} has no batch service in Kalamu and still runs page by page, at its usual price.`,
	/** A model whose provider batches its work but states no discount for it (Voxtral). */
	paceNoDiscount: (names: string) =>
		`${names} goes to the provider’s batch service at its usual price: the provider states no discount for it. Results can still take up to a day.`,
	paceQuotes: (names: string) =>
		`With ${names}, an analysis that quotes the text is sent at once, at the usual price, so that Kalamu can check each quotation against the text.`,
	paceTimedLines: (names: string) =>
		`With ${names}, a transcript translated line by line is sent at once, at the usual price, so that Kalamu can check that no line is missing.`,
	paceKeepLayout: (names: string) =>
		`With ${names}, OCR correction keeping the layout is sent at once, at the usual price, so that Kalamu can check that every line comes back in its place.`,
	paceWithPage: (names: string) =>
		`With ${names}, a correction sent with each page’s image is sent at once, at the usual price.`,
	paceLink: (names: string) =>
		`With ${names}, a YouTube video is read from its link at once, at the usual price.`,
	/** What *Read a YouTube video* asks of the video (#476). */
	videoAskTitle: 'What to ask of the video',
	videoAsk: {
		transcript: 'Transcript',
		transcriptHint: 'What is said, with timestamps and speakers',
		visual_notes: 'Transcript with visual notes',
		visual_notesHint: 'The transcript, with timed notes of what is seen: text on screen, slides',
		description: 'Visual description',
		descriptionHint: 'What the video shows, scene by scene, with timestamps',
		summary: 'Summary',
		summaryHint: 'What is said and shown, its main parts with timestamps',
		quick_decision: 'Closed questions',
		quick_decisionHint: 'Yes/no, choice or scale questions answered with probabilities'
	},
	videoAskOneCall:
		'Google reads the video itself from its link, sound and picture, in one call, whatever you ask for: nothing is downloaded, and the video is billed by its length. A summary made from a transcript, in a workflow of two steps, costs less but sees only the words. Each choice starts from a ready-made prompt, which you can change below.',
	withPageTitle: 'Page images',
	withPageLabel: 'Send each page’s image alongside its text',
	withPageHint:
		'Lets the model check misread words against the scan. Costs more than correcting text alone, and only models that read images can receive the pages.',
	withPageDisclosure: 'Each page’s image will be sent alongside its text to the model.',
	start: 'Start',
	startShortcut: '↵',
	starting: 'Starting…',
	name: 'Name of the job',
	inspecting: 'Reading files…',
	linksTitle: 'Videos',
	linkField: 'YouTube links',
	linkPlaceholder: 'https://www.youtube.com/watch?v=…',
	addLinks: 'Add',
	linksHint:
		'Paste one link or several, one per line. Watch, youtu.be, Shorts and live links work; playlists and channels do not.',
	openVideo: 'Open on YouTube',
	openVideoNamed: (title: string) => `Open ${title} on YouTube`,
	linksAdded: (added: number, refused: number) =>
		[
			added === 1 ? '1 video added' : `${added} videos added`,
			refused > 0 ? (refused === 1 ? '1 link not added' : `${refused} links not added`) : ''
		]
			.filter(Boolean)
			.join(', '),
	saveIn: 'Save results in',
	linkFolder: 'A video has no folder of its own, so its transcripts and provenance files need one.',
	needFolder: 'Choose a folder for the results before starting.',
	/** Said where Start is, off, when a set-up names an engine off a project kept on this
	 * computer (#282). */
	keptStart: 'This project is kept on this computer: choose an engine on this computer to start.',
	keptStartOf: (name: string) =>
		`These files are documents of “${name}”, a project kept on this computer: choose an engine on this computer to start.`,
	/** Files chosen from anywhere that are a kept project's documents, or texts read from them. */
	keptFiles: (name: string) =>
		`These files are documents of “${name}”, a project kept on this computer, or texts read from them: only engines on this computer are offered.`,
	libraryFolder:
		'Pages fetched from a library are kept in Kalamu’s data folder, so their results need a folder of your choice.',
	/** Said where Start is, which is off, when a text is too long for a model chosen. */
	tooLong: (file: string, model: string, words: string, most: string, others: number) =>
		`${file} is too long for ${model}: about ${words} words, where it reads about ${most} at once${others === 0 ? '' : others === 1 ? ', and so is 1 other text' : `, and so are ${others} other texts`}. Choose another model, or split the text into shorter documents.`,
	estimateVideo:
		'A video’s length is known only once Gemini has read it, so the cost shows in Jobs as it runs.'
};

/** Add from a digital library (IIIF) (#286): a IIIF manifest read, its pages fetched. */
export const library = {
	open: 'Add from a digital library (IIIF)',
	openHint:
		'Read a volume a digital library serves through IIIF, from its manifest’s address, as one document of pages.',
	title: 'Add from a digital library (IIIF)',
	lede: 'Paste the address of a IIIF manifest: the link a digital library gives for a volume, often beside a IIIF logo or under “IIIF”. Kalamu lists its pages, then fetches those you choose.',
	addressLabel: 'Manifest address',
	addressPlaceholder: 'https://…/manifest.json',
	read: 'Read the address',
	reading: 'Reading the manifest…',
	privacy:
		'Kalamu asks the library’s server for this address, then for the thumbnails and the pages you choose. The library sees your computer’s address and what you read, as when you visit its site. None of your files is sent, and nothing goes to Kalamu’s developer.',
	collection: (label: string) => `“${label}” holds several volumes. Choose one.`,
	collectionWithin: 'A collection',
	back: 'Back',
	rightsTitle: 'Rights',
	rightsNone:
		'The manifest gives no rights statement. Check the library’s terms on its site before you use these images.',
	licence: 'Licence or rights statement',
	attribution: 'Attribution',
	responsible: 'You remain responsible for using these images within the library’s terms.',
	descriptionTitle: 'Description from the manifest',
	fromManifest: (from: string) => `From the manifest (${from})`,
	fromParts: {
		provider: 'its provider',
		rights: 'its rights',
		address: 'its address'
	},
	useDescription: 'Fill the document’s description with the values ticked',
	pagesTitle: (n: number) => (n === 1 ? '1 page' : `${n} pages`),
	all: 'All pages',
	range: 'Pages',
	rangeFrom: 'from',
	rangeTo: 'to',
	pieces: (n: number) => `${n} images: the one covering the page is fetched`,
	noImage: 'No image to fetch',
	sizeNote:
		'Each page is fetched at about 3,000 pixels on its long side, within what the library allows, and kept in Kalamu’s data folder. Nothing is fetched before you press the button.',
	confirmMany: (n: number) =>
		`Yes, fetch all ${n} pages: this takes a while and room in Kalamu’s data folder.`,
	fetch: (n: number) => (n === 1 ? 'Fetch 1 page' : `Fetch ${n} pages`),
	fetching: (done: number, total: number) => `Fetching pages: ${done} of ${total}`,
	stop: 'Stop',
	stopping: 'Stopping: the pages already asked for are finishing.',
	stopped:
		'Stopped. The pages already fetched are kept: fetch again to go on from where it stopped.',
	failed: (n: number) =>
		n === 1 ? '1 page could not be fetched:' : `${n} pages could not be fetched:`,
	failedPage: (label: string) => `Page “${label}”`,
	retry: 'Fetch again',
	addFetched: (n: number) => (n === 1 ? 'Add the page fetched' : `Add the ${n} pages fetched`),
	cancel: 'Cancel',
	added: (n: number) =>
		n === 1 ? '1 page added from the library' : `${n} pages added from the library`
};

/** New job's *Turn or crop…* (#53): a page of a photograph turned, cut to the part kept, its
 * fold between two pages moved; kept for the photograph, which is never changed. */
export const prepare = {
	open: 'Turn or crop…',
	openHint:
		'Turn a page, cut off its edges or move the fold between two pages. Your photo itself is never changed.',
	title: (name: string) => `Turn or crop ${name}`,
	pageOf: (page: number, pages: number) => `Page ${page} of ${pages}`,
	previous: 'Previous page',
	next: 'Next page',
	turnLeft: 'Turn left',
	turnRight: 'Turn right',
	crop: 'Crop the edges',
	cropBox: 'Part kept',
	cropHint: (shift: string) =>
		`Drag the box or its corners. With the box selected, the arrow keys move it, and ${shift} and the arrow keys change its size.`,
	twoPages: 'Two pages side by side',
	fold: 'Where the two pages meet',
	foldValue: (percent: number) => `${percent}% from the left`,
	photographed: 'As photographed',
	photographedHint: 'Put this page back as it was photographed',
	keep: 'Keep',
	what: 'What will be read is drawn on the photo: the part kept and the fold between two pages. What is cut off stays visible here, greyed out.',
	kept: 'Kept for this photo: later jobs read it the same way, and only the pages you changed are read again.',
	picture: (name: string) => `${name}, as photographed`,
	prepared: (n: number) => (n === 1 ? '1 page turned or cropped' : `${n} pages turned or cropped`),
	saved: (name: string) => `Changes kept for ${name}`,
	same: 'Do the same for pages',
	sameFirst: 'First page',
	sameLast: 'Last page',
	sameTo: 'to',
	sameHint: (page: number, from: number, to: number) =>
		`Pages ${from} to ${to} will be turned, cropped and split as page ${page} is. Pages you changed outside them keep their own changes.`,
	sameAsPhotographed: (from: number, to: number) =>
		`Pages ${from} to ${to} will be read as photographed.`,
	sameOrder: 'The first page must come before the last.',
	sameOthers: (n: number) =>
		n === 1 ? 'Do the same for the other photo' : `Do the same for the ${n} other photos`,
	sameOthersHint: (n: number): string =>
		n === 1
			? 'It will be turned, cropped and split as the page shown is, and kept for its own photo.'
			: 'They will be turned, cropped and split as the page shown is, each kept for its own photo.',
	/** The same, for the photos lying on their side as the one shown does (#607). */
	sameLying: (n: number) =>
		n === 1
			? 'Do the same for the other photo turned on its side'
			: `Do the same for the ${n} other photos turned on their side`,
	sameLyingHint: (n: number): string =>
		n === 1
			? 'Look at it once it is turned: if it was lying the other way, it is upside down now, which Kalamu does not see.'
			: 'Look at them once they are turned: one that was lying the other way is upside down now, which Kalamu does not see.',
	sameOthersPhotographed: (n: number): string =>
		n === 1 ? 'It will be read as photographed.' : 'They will be read as photographed.',
	savedOthers: (name: string, n: number) =>
		n === 1
			? `Changes kept for ${name} and 1 other photo`
			: `Changes kept for ${name} and ${n} other photos`
};

export const warning = {
	double_page_spread: (pages: string) =>
		`Two pages side by side (page ${pages}): models may read across both. Split them before running.`,
	low_resolution: (dpi: number, pages: string) =>
		`Low resolution, about ${dpi} dpi (page ${pages}): small print and handwriting may be misread. Rescan at 300 dpi or more if you can.`,
	/** The same, on pages turned or cropped (#53): what the crop keeps is too small. */
	low_resolution_prepared: (dpi: number, pages: string) =>
		`Low resolution once cropped, about ${dpi} dpi (page ${pages}): small print and handwriting may be misread. Crop less in Turn or crop…, or photograph the page closer.`,
	/** Two pages side by side on pages turned or cropped but not split (#53). */
	double_page_spread_prepared: (pages: string) =>
		`Two pages side by side as turned or cropped (page ${pages}): models may read across both. In Turn or crop…, tick Two pages side by side.`,
	has_text_layer: (n: number) =>
		`This PDF already contains text on ${n} of the first pages. Extraction may not be needed, or the existing text can serve for comparison.`,
	unreadable_text_layer: (pages: string) =>
		`Text layer cannot be read (page ${pages}): wrong encoding, words run together, garbled OCR, or letters drawn as shapes. Correcting or translating it would spend on nonsense — use Extract text instead.`,
	useExtractText: 'Extract text',
	/** A text file read as older Windows programs save Western European text. */
	not_utf8:
		'This text is not saved as UTF-8. Kalamu reads it as Windows-1252, as older Windows programs save Western European languages. For another language, save it as UTF-8 and add it again.',
	/** What a word processor's file holds beside its words, said after its name and not as a
	 * problem: the words are all read. */
	only_words: (pictures: number, comments: number) => {
		const held = [
			pictures > 0 && (pictures === 1 ? '1 picture' : `${pictures} pictures`),
			comments > 0 && (comments === 1 ? '1 comment' : `${comments} comments`)
		];
		return `${held.filter(Boolean).join(' and ')} not read`;
	},
	unsupported_image: (detail: string) => detail,
	large_file: 'This file is large; it will be split before sending.',
	tool_missing:
		'Reading this file needs FFmpeg, which was not found next to the app. Reinstall Kalamu, or convert the file to MP3.',
	no_sound_track: 'This file has no audio track, so there is nothing to transcribe.',
	long_recording: (length: string, pieces: number) =>
		`Long recording (${length}): it will be sent in ${pieces} pieces, cut at pauses. Speaker labels may differ from one piece to the next.`,
	quiet_recording: (db: number) =>
		`Very quiet recording (about ${db} dB): quiet speech may be missed. Evening out the volume usually helps.`,
	same_page: (first: string, second: string) => `${first} and ${second} look like the same page`,
	blurred: (name: string) => `${name} looks blurred`,
	/** Pages lying on their side (#607), then what to do about them. `lookedAt` is how many of the
	 * file's pages were looked at, when it was not all of them. */
	sideways: (pages: string, lookedAt: number | null) =>
		`Looks turned on its side (page ${pages}): its lines run from top to bottom. Models misread such a page, in words that look right.${
			lookedAt === null ? '' : ` ${lookedAt} of the file’s pages were looked at: others may be too.`
		}`,
	sidewaysTurn: 'Turn it upright in Turn or crop…, unless it is written that way.',
	sidewaysPdf:
		'Kalamu cannot turn the pages of a PDF: turn them upright in a PDF editor, then add the file again, unless they are written that way.',
	sidewaysChecking: 'Looking for pages turned on their side…',
	/** The check of photographs against each other: retakes of one page, blurred photos. */
	photos: {
		checking: 'Looking for photos taken twice, blurred or turned on their side…',
		sharper: (name: string) => `${name} is sharper. Sending both would pay for the page twice.`,
		asSharp: 'Both look about as sharp. Sending both would pay for the page twice.',
		blurredWhy: 'Blurred letters are often misread. Retake it if you can.',
		stays: 'Leaving a photo out changes only this job’s list: the file stays on your computer.',
		keepSharper: 'Keep the sharper one',
		keepOnly: (name: string) => `Keep only ${name}`,
		keepBoth: 'Keep both',
		keepIt: 'Keep it',
		leaveOut: 'Leave it out',
		sharperMark: 'Sharper',
		closeUp: (name: string) => `${name}, close-up`,
		whole: (name: string) => `${name}, whole photo`,
		leftOut: (name: string) => `${name} left out of this job`
	}
};

export const tips = {
	title: 'Tips for better results',
	scanning:
		'One page per image or PDF page, not an open double-page spread; upright, flat and fully in frame; even light without shadows or flash glare; 300–400 dpi; colour or greyscale rather than black and white for faded or handwritten material.',
	recording:
		'Microphone close to the speakers, a quiet room, one recording per interview, and a short spoken introduction with names and date.',
	youtubePublic:
		'Only public videos can be read: private and unlisted ones are refused. Kalamu asks YouTube for each video’s title when you add it; Google then reads the video itself, and nothing is downloaded to this computer.',
	youtubePreview:
		'Reading YouTube links is a preview feature of Gemini, and Google may change its limits. A free key reads up to 8 hours of video a day. Each video is read in one go, whatever you ask for, which suits videos up to about two hours.',
	results:
		'Try a sample before a whole folder, compare two models on difficult material, check names, numbers and dates against the source, and keep the originals.',
	analysisUnit:
		'One file per document: a PDF of several pages is read as a whole and gets one set of answers. Put each article, letter or report in its own file. Several documents in one file get mixed answers, and one document spread over several files gets several partial ones.',
	analysisInput:
		'Scans and text both work: the model reads a PDF’s pages itself. For faded print or handwriting, extracting and correcting the text first means every answer rests on a reading you have checked.',
	analysisFields:
		'Describe each field as you would to a research assistant, give choices that do not overlap, and ask for a reason. Try it on a few documents first, and compare two models where the answer is a judgement, such as tone.',
	referencesUnit:
		'One file per publication: an article, a book, a thesis. Each work is listed with the page it is printed on, so a work cited by two publications is listed twice, once for each.',
	referencesPages:
		'Read only the pages of the bibliography where you can: it costs less, and a work named in the text or in a note is not taken for one of the list.',
	referencesCheck:
		'In the review, start with the references to check: those the model was unsure of, those with a part missing, and those cut by the end of a page.',
	contentsUnit:
		'One file per issue, archival file or volume: it is read page by page, then the pages are combined. Put photographs of one archival file together into a single PDF first.',
	contentsCheck:
		'Try the first pages as a sample, then check the page ranges and the articles that run over several pages: the review shows each entry beside its first page.',
	correctionInput:
		'Kalamu corrects the text already in the file: a PDF’s own text layer, or a text file from a digital library (Gallica, Europeana, Internet Archive…). A scan without a text layer needs Extract text instead.',
	correctionCheck:
		'The review highlights every change against the original text. Check names, numbers and dates, which machine reading gets wrong most often.',
	translationInput:
		'Kalamu translates text that already exists: a text, Word, LibreOffice, RTF, EPUB or HTML file, a PDF’s own text layer, or the text of an earlier extraction, transcription or correction through Use this text in a new job. Correct a machine-read text first: the translation is only as good as the text it reads.',
	translationCheck:
		'The review shows each page of the text beside its translation. Check names, figures and dates, and the words the model marked as unsure, such as [word?].'
};

/** Records read with the page before (#54): New job's choice, what the review shows of it. */
export const pageBefore = {
	title: 'Entries that run over a page',
	label: 'Read each page with the page before',
	hint: 'For a register or a list whose entries run from one page to the next. Each page is sent with the last entry read on the page before: an entry cut by the page break is marked as continued, and a date such as “the 14th of the said month” is completed beside what is written, with the words it comes from. The pages of a document are then read one after another, which takes longer.',
	/** For the works a publication cites (#664), whose pages are always read so. */
	bibliography:
		'Each page is always sent with the last reference read on the page before, so that a reference cut by the page break can be put together again. The pages of a document are read one after another.',
	cost: (tokens: string, price: string | null) =>
		price
			? `Each page sends and writes about ${tokens} more tokens: about ${price} more for this job.`
			: `Each page sends and writes about ${tokens} more tokens.`,
	pace: (names: string) =>
		`With ${names}, pages read with the page before are sent at once, at the usual price, since each page needs the answer to the one before it.`,
	readWith: {
		first: 'First page of the document: there is no page before.',
		read: 'Read with the last entry of the page before.',
		no_entries: 'The page before has no entry: this page was read alone.',
		not_in_job: 'The page before is not in this job: this page was read alone.',
		not_read: 'The page before could not be read: this page was read alone.',
		cut_off: 'The page before was cut off: this page was read alone.',
		alone: 'This page was read alone.'
	},
	leftOut: (n: number) =>
		n === 1
			? '1 inferred value was left out: its words could not be found.'
			: `${n} inferred values were left out: their words could not be found.`,
	continues: (page: string) => `Continues the last entry of page ${page}`,
	notContinued: 'Not a continuation',
	markContinued: 'Mark as continuing the page before',
	inferred: 'Inferred',
	fromBefore: (page: string, words: string) => `from page ${page}: “${words}”`,
	fromHere: (words: string) => `from this page: “${words}”`,
	dropInferred: (column: string, row: number) =>
		`Remove the value inferred for ${column}, row ${row}`
};
