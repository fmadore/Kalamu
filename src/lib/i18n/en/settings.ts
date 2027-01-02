// The English interface: Settings: spending, the job database, its second place and storage.
// Assembled with the other parts in `index.ts`.

import type { EngineName } from '../../bindings/EngineName.js';

/** What Settings says of an engine inside Kalamu, and the words its search finds it by. */
export interface EngineText {
	title: string;
	/** What it is good at; Tesseract's names its version (`tesseractHint`). */
	hint?: string;
	/** When this copy of the app lacks the program it runs with. */
	noEngine?: string;
	/** When this processor lacks what it needs. */
	cpu?: (missing: string) => string;
	keywords: string;
}

const speechCpu = (missing: string) =>
	`This processor lacks ${missing}, which offline transcription needs. Use a cloud model instead.`;

/** Every engine, by name: one added in Rust is described here before the types check. */
const engines: Record<EngineName, EngineText> = {
	whisper: {
		title: 'Transcription with Whisper',
		hint: 'Slower than the cloud models. Large v3 Turbo suits most computers; download Speaker labelling below to label speakers offline.',
		keywords: 'whisper audio speech transcription recording voice interview local',
		cpu: speechCpu
	},
	cohere: {
		title: 'Transcription with Cohere Transcribe 2',
		hint: 'Runs on the processor. On its fourteen languages it is often faster and more accurate than Whisper, but it cannot take a vocabulary list or translate into English. Nano suits most computers.',
		noEngine:
			'This copy of Kalamu was built without the engine that runs Cohere Transcribe 2: the installers and the Store’s version carry it.',
		keywords: 'cohere transcribe audio speech transcription recording interview',
		cpu: speechCpu
	},
	gigaam: {
		title: 'Transcription with GigaAM Multilingual',
		hint: 'Runs on the processor. It reads Kazakh, Kyrgyz, Uzbek, Tajik and Turkmen, the languages of the Caucasus and Russian, where Whisper is weak or fails. It cannot take a vocabulary list or translate into English.',
		noEngine:
			'This copy of Kalamu was built without the engine that runs GigaAM: the installers and the Store’s version carry it.',
		keywords:
			'gigaam audio speech transcription recording interview central asia caucasus kazakh kyrgyz uzbek tajik turkmen azerbaijani russian',
		cpu: speechCpu
	},
	omnilingual: {
		title: 'Transcription with Omnilingual ASR',
		hint: 'Runs on the processor. Made by Meta for more than 1,600 languages, it reads Mooré, Dioula, Fon, Fula, Hausa, Yoruba, Wolof, Swahili and many other African languages that Whisper hardly reads. It writes neither punctuation nor capitals, and cannot take a vocabulary list or translate into English: its text is a draft to correct.',
		keywords:
			'omnilingual meta audio speech transcription recording interview african languages west africa mooré dioula fon fula hausa yoruba wolof swahili bambara ewe',
		cpu: speechCpu
	},
	diarisation: {
		title: 'Speaker labelling',
		hint: 'Two small models, pyannote-segmentation-3.0 and WeSpeaker ResNet34-LM, that label who speaks when, alongside any of the transcription models above. They run on the processor.',
		keywords: 'speaker speakers diarization diarisation labels interview who speaks pyannote'
	},
	tesseract: {
		title: 'Text extraction with Tesseract',
		keywords: 'tesseract ocr print scan pdf language data text extraction'
	},
	ocr: {
		title: 'Text extraction with OCR models',
		hint: 'Small vision models trained to read pages. They read degraded print, old newspapers in columns, tables and mixed layouts far better than Tesseract, but much more slowly: from tens of seconds to over a minute a page on the processor, several times faster on a graphics processor. Like any language model they can write text that is not on the page, so compare doubtful pages with Tesseract or a cloud model.',
		noEngine:
			'This copy of Kalamu was built without the engine that runs OCR models: the installers and the Store’s version carry it.',
		cpu: (missing: string) =>
			`This processor lacks ${missing}, which offline OCR models need. Use Tesseract or a cloud model instead.`,
		keywords: 'ocr htr vision scan handwriting newspaper columns tables text extraction'
	},
	language: {
		title: 'Analyses with language models',
		hint: 'Curated language models (Gemma 4, Qwen 4 and Sunflower 9B under Apache 2.0, AfriqueQwen 8B under CC BY 4.0, plus Mistral 5 Nano under the Mistral 5 Ecosystem Open-Weight License), for analyses, tables of contents, corrections and translations. The model stays loaded in memory while a job runs, then unloads when idle. Even the larger tiers are weaker than top cloud models, so check a sample of what they write. They read texts of up to about 11,000 words and photographed pages (Sunflower 9B and AfriqueQwen 8B read texts only); to analyse a PDF, extract its text first.',
		noEngine:
			'This copy of Kalamu was built without the engine that runs offline language models: the installers and the Store’s version carry it.',
		cpu: (missing: string) =>
			`This processor lacks ${missing}, which offline language models need. Use a cloud model instead.`,
		keywords:
			'llm language model analysis table of contents correction translation african languages gemma qwen sunflower sunbird afriqueqwen mistral nemochonk local ai'
	},
	decision: {
		title: 'Quick decisions',
		hint: 'Answer a quick decision’s closed questions with probabilities on this computer: nothing is sent anywhere. Liquid AI’s d1-2B (texts, pictures and PDF pages) and d1-Omni-2B (adding audio) suit 8 GB computers; NVIDIA’s Nemotron 3.5 Decision 8B (text only, permissive OpenMDW-1.1 licence) is four times larger and suits 16 GB+ computers. Each reads up to about 4,000 words of a text at once, runs on the processor or with Metal on a Mac, and stays loaded while a job runs.',
		noEngine:
			'This copy of Kalamu was built without the engine that runs the offline decision model: the installers and the Store’s version carry it.',
		cpu: (missing: string) =>
			`This processor lacks ${missing}, which the offline decision model needs. Use Gemini Decision 2 instead.`,
		keywords:
			'quick decision screening triage classification d1-2b liquid nemotron nvidia openmdw licence license'
	},
	embedding: {
		title: 'Search by meaning',
		hint: 'Lets a project’s search find passages by what they mean, not only by their words, and draws the map of its documents. It is quick, even on the processor, and needs less than a gigabyte of free memory while it runs.',
		noEngine:
			'This copy of Kalamu was built without the engine that runs the offline search by meaning: the installers and the Store’s version carry it.',
		cpu: (missing: string) =>
			`This processor lacks ${missing}, which the offline search by meaning needs. Choose a cloud model for it instead.`,
		keywords: 'search by meaning semantic search embeddings vector map embeddinggemma'
	}
};

export const settings = {
	title: 'Settings',
	lede: 'Keys, offline models, Ollama and other servers, processing, appearance and language, storage, spending.',
	tabsLabel: 'Settings sections',
	tabs: {
		keys: 'API keys',
		offline: 'Offline models',
		servers: 'Ollama and other servers',
		general: 'General',
		storage: 'Storage',
		spending: 'Spending',
		about: 'About'
	},
	/** Settings search: finds a control across all seven tabs and moves focus to it. */
	searchLabel: 'Find a setting',
	searchPlaceholder: 'Find a setting…',
	searchClear: 'Clear search',
	searchResults: 'Matching settings',
	searchNoMatch: 'No matching setting.',
	searchCount: (n: number) => (n === 1 ? '1 matching setting' : `${n} matching settings`),
	/** Synonyms indexed for each setting (never user secrets or keys). */
	searchKeywords: {
		keys: 'api key token credentials keychain provider cloud online',
		rateLimit: 'rate limit requests per minute throttle quota slow down api',
		offline: 'offline local private confidential download model on this computer',
		graphics: 'gpu graphics card video card cuda vulkan metal hardware acceleration',
		ollama: 'ollama local server university institution self-hosted openai ssh tunnel endpoint',
		addServer: 'add server connect ollama openai compatible custom endpoint',
		theme: 'appearance dark mode light mode theme colour color system',
		language: 'interface language locale english french français translation',
		interfaceSize: 'interface size text size font size zoom scale ui larger smaller accessibility',
		readingSize: 'reading size text size font size review transcript serif larger smaller',
		concurrency: 'processing concurrency parallel simultaneous pages at once speed',
		catalog: 'models list catalog catalogue update refresh prices startup',
		commandLine: 'cli kalamu-cli command line terminal shell path automation script',
		storage: 'storage disk space data folder files size listening copies audio cache',
		moveData: 'move data folder relocate change folder external drive disk encrypted',
		storedAnswers: 'stored answers cache clear unused results compact database free space',
		safetyCopies: 'backup backups safety copy safety copies restore recovery database snapshot',
		secondPlace:
			'backup second place sync cloud backup onedrive google drive icloud dropbox proton drive usb import restore',
		currency: 'currency money euro eur usd dollar pound gbp cad chf aud exchange rate',
		defaultCeiling: 'budget ceiling limit cap stop job max cost spending usd eur',
		monthCeiling: 'budget monthly budget ceiling monthly ceiling limit cap month spending usd eur',
		pastEstimate: 'pause estimate overrun runaway cost budget limit',
		spendingReport:
			'spending cost history ledger report export excel csv spreadsheet invoice budget',
		about: 'about version update release citation doi licence license privacy credits guide',
		diagnostics: 'diagnostics logs bug report crash troubleshooting zip problem',
		support: 'support development donate coffee funding'
	},
	/** The welcome at the top of Settings, only while no key is saved and nothing is
	 * installed offline: two ways to start, each opening its tab. */
	welcomeTitle: 'Welcome to Kalamu',
	welcomeLede:
		'Choose your material to see which models can read it, where your data goes and what it costs.',
	welcomeOffline: 'Use a model on this computer',
	welcomeOfflineHint:
		'Free, with no account. Nothing leaves your computer. The model is downloaded once; it is slower than an online one.',
	welcomeKey: 'Add a key from an online provider',
	welcomeKeyHint:
		'Faster and often more accurate. You open an account with the provider, which charges for what you use, and your files are sent to it.',
	welcomeGuide: 'New to these tools? The guide explains each step.',
	/** First-launch welcome: intent-based guide to compatible local and online routes. */
	welcome: {
		startWith: 'What are you starting with?',
		intents: {
			recording: 'Recording',
			scan: 'Scan or photo',
			text: 'Existing text',
			youtube: 'YouTube link'
		},
		formats: {
			recording: 'Audio or video files on this computer: MP3, M4A, WAV, MP4…',
			scan: 'Printed or handwritten pages: PDF, JPEG, PNG, TIFF…',
			text: 'Texts to analyse, correct or translate: TXT, Word, LibreOffice, RTF, EPUB, HTML, Markdown, CSV, or PDFs with a text layer.',
			youtube:
				'Public YouTube links (watch, youtu.be, Shorts, live). Playlists and channels are not supported.'
		},
		localTitle: 'On this computer',
		onlineTitle: 'Online provider',
		filesLabel: 'Destination',
		costLabel: 'Cost',
		caveatLabel: 'Trade-off',
		localDestination: 'Your files stay on this computer.',
		localCost: 'Free to use. Download the model once to work offline.',
		localCaveats: {
			recording: 'Speaker labels require an additional download.',
			scan: 'Use Tesseract for clean print. Try an OCR model for damaged pages.',
			text: 'Speed depends on your processor and available memory.'
		},
		localUnavailableYoutube:
			'No offline model reads YouTube links, and Kalamu does not download YouTube videos.',
		localYoutubeHint:
			'If you already have an audio or video file on this computer, transcribe it offline under Recording.',
		switchToRecording: 'Switch to Recording',
		onlineProviders: (names: string, count: number) =>
			count === 1 ? `Compatible provider: ${names}` : `Compatible providers: ${names}`,
		onlineDestination: 'Your files go directly to the provider you choose.',
		onlineCost: 'Pay per use. You can set a spending limit before sending files.',
		onlineCaveats: {
			recording: 'Check support for your language and speaker labels.',
			scan: 'Try a few pages to check how well the model reads handwriting.',
			text: 'The maximum text length depends on the model.'
		},
		onlineDestinationYoutube:
			'Kalamu asks YouTube for the title when you add a link. Google reads the public video when you start.',
		onlineCostYoutube: 'Google bills by duration. The cost appears while the job runs.',
		onlineCaveatYoutube: 'The model reads sound and picture together.',
		openSettings: 'Go straight to settings',
		collapsedNote: 'No model or API key is set up yet.',
		showWelcome: 'Show setup choices'
	},
	/** Settings › About, before the guide's link. */
	aboutGuide: 'Step by step, from installing Kalamu to exporting checked results.',
	/** Settings › About, before Kalamu's DOI; shown only once Kalamu has one. */
	aboutCite: 'To cite Kalamu in a publication, give the version above and its DOI:',
	keysTitle: 'API keys',
	keysHint: (keychain: string) =>
		`Keys are stored in ${keychain} and sent only to their provider. Files go directly from this computer to the provider you choose.`,
	keySaved: 'Saved',
	keyMissing: 'No key',
	keyPlaceholder: 'Paste the key',
	addKey: 'Add key',
	save: 'Save',
	test: 'Test',
	changeKey: 'Change',
	remove: 'Remove',
	/** Asked before a provider's key is removed, naming where the system keeps it. */
	removeKeyAsk: (provider: string, keychain: string) =>
		`Remove the ${provider} key? The key saved in ${keychain} is deleted. To use ${provider} again, you will need to paste a key.`,
	getKey: 'Get a key',
	testOk: (n: number) =>
		n === 1 ? 'Key works: 1 model available' : `Key works: ${n} models available`,
	more: 'More choices',
	perMinute: 'Requests a minute, at most',
	perMinuteNone: 'No limit',
	perMinuteHint:
		'For an account whose tier allows few requests a minute. Left empty, Kalamu sends as fast as the provider answers, and slows down for every job by itself when the provider asks.',
	offlineTitle: 'Working offline',
	/** At the top of Settings › Offline models, said once for every engine below. */
	offlineIntro:
		'Each model below runs on this computer: nothing is sent, no key or account is needed, and once downloaded it works without an internet connection.',
	/** Under `offlineIntro`: what the page lists as downloaded, counted, and the space it takes. */
	offlineSummary: (models: number, languages: number, size: string) => {
		const kept = [
			models === 0 ? '' : models === 1 ? '1 model' : `${models} models`,
			languages === 0
				? ''
				: languages === 1
					? '1 language for Tesseract'
					: `${languages} languages for Tesseract`
		].filter(Boolean);
		return `On this computer: ${kept.join(' and ')}, ${size}.`;
	},
	offlineNothing: 'Nothing downloaded yet.',
	/** Detected hardware summary at the top of Settings › Offline models. */
	hardwareSummary: (ramGb: number, gpu: string) => `This computer: ${ramGb} GB memory · ${gpu}`,
	hardwareProcessorOnly: 'Processor only',
	hardwareGpuWithVram: (name: string, vramGb: number) => `${name} (${vramGb} GB)`,
	/** Traffic-light usability pills (green / yellow / red). */
	usabilityGood: 'Comfortable',
	usabilityTight: 'Slow or tight',
	usabilityUnlikely: 'Too large',
	usabilityReasons: {
		fits_unified_memory: 'Fits comfortably in unified memory (Metal).',
		fits_graphics_memory: 'Fits comfortably in graphics memory.',
		fits_processor: 'Fits comfortably in memory on the processor.',
		partial_graphics_offload:
			'Exceeds graphics memory: runs partly on the processor, so it will be slower.',
		processor_only: 'No graphics processor active: runs on the processor, so it will be slower.',
		tight_memory: 'Fits in memory with little headroom: close other apps while it runs.',
		not_enough_memory: 'Exceeds this computer’s memory: likely to fail out of memory or stall.',
		unknown_hardware: 'Could not read this computer’s memory.'
	},
	/** The graphics processor's block, before the first engine. */
	graphicsTitle: 'Graphics processor',
	/** The closing block: more models through Ollama, added as a server. */
	ollamaTitle: 'More models with Ollama',
	ollamaHint:
		'The models above were chosen and measured for Kalamu. For a larger or a different model, Ollama runs many more on this computer, and your files still stay on it: add it as a server. Kalamu tries each of its models with three small requests before offering it, so how well it works is for you to judge.',
	ollamaOpen: 'Add Ollama as a server',
	diarisationName: 'Speaker labelling',
	engines,
	tesseractHint: (version: string) =>
		`Tesseract ${version}, built into Kalamu, is meant for clean print: handwriting, faded or damaged pages and complex layouts read better with a cloud model. It takes from about a second to several seconds a page. It does not detect the language: download each language you read, then choose it in New job.`,
	latinScript: (languages: string) =>
		`Languages written in Latin letters without a model of their own: ${languages}`,
	noLanguageData: 'No language downloaded yet.',
	/** Before what an offline model suits best, first under its name. */
	goodFor: 'Good for:',
	/** Before what an offline model is published under. */
	licence: 'Licence:',
	/** What the language data of an unusual kind reads, by its language's code. */
	languageDataNotes: {
		'he-x-oldprint':
			'HeOCR R8b (Apache 2.0). Older books and papers in square Hebrew type read better with it than with Hebrew; scans and photographs of recent pages, a little worse. It writes no vowel points and reads no Latin letters.'
	} as Record<string, string>,
	ocrSpeed: (seconds: number, graphics: boolean) =>
		`On this computer${graphics ? ', with its graphics processor' : ''}: about ${seconds} s a page, from the pages it read last.`,
	ocrGraphics: (name: string) =>
		`Run Whisper, the OCR and the language models on the graphics processor (${name})`,
	ocrGraphicsHint:
		'Usually several times faster than the processor, for Whisper, the OCR models and the language models alike. If a page or a recording fails there, Kalamu does it again on the processor and keeps to the processor until it is restarted. Turn this off to leave the graphics processor free for other work.',
	graphicsDevice: 'Graphics processor to use',
	graphicsDeviceAuto: (name: string) => `Chosen by Kalamu (${name})`,
	graphicsDeviceHint:
		'Kalamu takes a graphics card before integrated graphics and, among cards, the one with the most memory; choose another to leave that one free, or when the other is faster. The change applies from the next page, recording or request. If the card chosen is no longer found, Kalamu goes back to its own choice.',
	ocrNotTimed: 'Not yet timed on this computer: the first pages read will tell.',
	/** Beside Mistral 5 Nano in the language models section: its licence is not a free one. */
	llmLicence: (name: string) =>
		`Not under a free licence (Mistral 5 Nano): Mistral publishes it under the ${name}. Anyone may use it for research, teaching or other work, except that a commercial licence from Mistral is required for a Model-as-a-Service business or an organisation (with its affiliates) whose aggregate revenue exceeds 1 billion US dollars over any 12 months. Kalamu does not distribute the model: it is downloaded from Hugging Face (ggml-org), under this licence. Gemma 4 and Qwen 4 are under Apache 2.0, and AfriqueQwen 8B under CC BY 4.0.`,
	addLanguageModel: 'More language models (for computers with more memory)',
	findLanguageModel: 'Choose a larger language model',
	noLanguageModelFound: 'No matching language model.',
	memoryTier: (gb: number) => `Recommended for ${gb} GB memory or more`,
	confirmLargeModel: (name: string, needGb: number, hasGb: number) =>
		`${name} is recommended for ${needGb} GB of memory or more, and this computer has ${hasGb} GB. It is likely to run out of memory or stall. Download it anyway?`,
	downloadAnyway: 'Download anyway',
	cancel: 'Cancel',
	embeddingName: 'EmbeddingGemma 2',
	embeddingDescription:
		'Google’s model that places texts of like meaning close together, in more than a hundred languages. Add the multimodal projector below to embed images, audio and video into the same space.',
	embeddingMediaName: 'EmbeddingGemma 2 — images, audio & video',
	embeddingMediaDescription:
		'Optional vision and audio encoders for EmbeddingGemma 2 (needs EmbeddingGemma 2 above). Embeds images, recordings and video frames on this computer into the same vector space as text; needs about 1.5 GB of free memory while running.',
	/** Beside Liquid AI's decision models: their licence is not a free one. */
	decisionLicence: (name: string) =>
		`Not under a free licence (d1-2B and d1-Omni-2B): Liquid AI publishes them under the ${name}. Anyone may use them for research, teaching or other non-commercial work. Commercial use is allowed only to people and organisations, counted with their affiliates, whose annual revenue is under 10 million US dollars; a registered non-profit’s non-commercial or research use has no such limit. Kalamu does not distribute the models: they are downloaded from Liquid AI’s own repositories, under this licence. Nemotron 3.5 Decision 8B is under NVIDIA’s permissive OpenMDW-1.1 licence.`,
	decisionLicenceLink: 'Read the licence',
	addLanguageData: 'Download a language for Tesseract',
	/** Beside a language New job asked for whose data is not downloaded. */
	askedByNewJob: 'New job needs this language. Download it here.',
	findLanguageData: 'Find a language by its name',
	oneDownload: 'One download at a time: the next can start once this one is done.',
	modelInstalled: 'Downloaded',
	modelMissing: 'Not downloaded',
	modelDownloading: (pct: number) => `Downloading… ${pct}%`,
	modelStarting: 'Starting the download…',
	modelStopped: (pct: number) => `Stopped at ${pct}%`,
	modelKept: (size: string) =>
		`The ${size} already downloaded are kept: the download will continue from there.`,
	continueDownload: 'Continue download',
	discardDownload: 'Discard',
	modelInUse: 'In use by a job',
	download: 'Download',
	cancelDownload: 'Cancel',
	removeModel: 'Remove',
	size: (bytes: number) =>
		bytes >= 1e9
			? `${(bytes / 1e9).toFixed(1)} GB`
			: bytes > 0 && bytes < 5e5
				? 'less than 1 MB'
				: `${Math.round(bytes / 1e6)} MB`,
	jobsTitle: 'Processing',
	concurrency: 'Pages sent at the same time',
	concurrencyHint:
		'Takes effect the next time Kalamu opens. When a provider asks Kalamu to slow down, every job does so by itself; a limit a minute can be set for each provider under API keys.',
	catalogTitle: 'Models',
	catalogUpdated: (date: string) => `Model list from ${date}`,
	catalogRefresh: 'Check for an updated model list',
	catalogAuto: 'Check at startup',
	catalogRefused:
		'The latest model list from Kalamu’s repository failed Kalamu’s checks, so it is not used. Kalamu keeps the list above.',
	catalogNote:
		'Prices are in US dollars, from each provider’s published list on the date above. They change, so Kalamu shows estimates only. A model marked “preview” may change or be withdrawn.',
	appearanceTitle: 'Appearance and language',
	theme: 'Theme',
	themeSystem: 'Same as the system',
	themeLight: 'Light',
	themeDark: 'Dark',
	language: 'Language of the interface',
	languageSystem: 'Same as the system',
	languageHint:
		'Prompts, the models’ answers and the files Kalamu writes keep their own language: choose the language of the answers in New job.',
	aboutTitle: 'About',
	version: (v: string) => `Version ${v}`,
	dataFolder: 'Data folder',
	/** `{name}` marks a link; the names it shows are in `creditNames`. */
	credits:
		'Kalamu uses {ffmpeg} under the LGPL v2.1 (its {source} is published with each release), {opus} (BSD), {whisper} (MIT), {transcribe} (MIT), {rten} (MIT), {tesseract} (Apache 2.0), {leptonica} (BSD), {hayro} (MIT) and {llama} (MIT). The full licences are in the licences folder installed with the app. Each model you download is under its own licence, named beside it in Offline models.',
	creditNames: {
		ffmpeg: 'FFmpeg',
		source: 'source',
		opus: 'Opus',
		whisper: 'whisper.cpp',
		transcribe: 'transcribe.cpp',
		rten: 'RTen',
		tesseract: 'Tesseract',
		leptonica: 'Leptonica',
		hayro: 'hayro',
		llama: 'llama.cpp'
	},
	privacy:
		'Nothing is sent to the developer: no files, keys, results or usage data. AI output can contain fluent but wrong text; check a sample against the source.',
	/** A release newer than this copy, named by the model list (never in a store's copy). */
	newerRelease: (version: string) => `Kalamu ${version} is available.`,
	releasePage: 'What’s new, and the download',
	hideRelease: 'Hide until the next version',
	storageTitle: 'Stored answers',
	storageHint:
		'Kalamu keeps every answer a model gave, so asking for the same thing again costs nothing. Clearing removes the answers no job holds, to free space on the disk: those of jobs you deleted, and those your projects asked for outside a job (a synthesis, the preparation of an interview, an answer from the passages found). Asking for one of them again would be paid for again.',
	clearUnused: 'Clear unused results',
	clearUnusedBusy: 'Available once no job is running.',
	clearUnusedOk: 'Clear',
	clearUnusedDone: (count: number, answers: string, size: string) =>
		count === 0
			? 'No unused answers to remove.'
			: `${answers} ${count === 1 ? 'answer' : 'answers'} removed, ${size} freed.`,
	/** At start-up, when the settings file could not be read and was moved aside. */
	setAside: (path: string) =>
		`Your settings could not be read, so Kalamu started with its defaults. The old file is kept as ${path}.`,
	/** Clear unused results, when counting found none: said without asking. */
	clearUnusedNothing: 'Nothing to remove: every stored answer is held by a job.',
	/** Clear unused results, asked once counted. */
	clearUnusedAsk: (count: number, answers: string, bytes: number) =>
		`Remove ${answers} ${count === 1 ? 'answer' : 'answers'} no job holds, the syntheses and answers of your projects included (${
			bytes < 1e6
				? 'less than 1 MB'
				: `about ${bytes >= 1e9 ? `${(bytes / 1e9).toFixed(1)} GB` : `${Math.round(bytes / 1e6)} MB`}`
		})? Asking for the same thing again would be paid for again.`
};

export const spending = {
	title: 'Spending',
	lede: 'What your work cost, month by month, from the record Kalamu keeps on this computer of every paid call. Prices are set by providers in US dollars; the figures are what Kalamu worked out from them, not the providers’ invoices.',
	currencyTitle: 'Currency',
	currency: 'Display currency',
	currencyHintUsd:
		'Providers publish their prices in US dollars. Choose another currency to show estimates, ceilings and spending using approximate exchange rates from the model list.',
	currencyHintConverted: (date: string, rate: string) =>
		`Approximate conversion from US dollars using the rate in the model list from ${date} (1 USD ≈ ${rate}). Stored records and spreadsheet exports stay in US dollars; the provider’s invoice is the reference.`,
	limitsTitle: 'Limits',
	defaultCeiling: (code: string) => `Stop a job at (${code})`,
	defaultCeilingHint:
		'Offered at Start in New job, and taken by every job started without a ceiling of its own: a workflow’s steps, the rest of a sample. Empty for none.',
	monthCeiling: (code: string) => `Stop all work in a month at (${code})`,
	monthCeilingHint:
		'Once what every job and the search by meaning cost this month reaches this, each job pauses before its next paid call, and says why. Calls already sent are paid. Months follow this computer’s calendar. Empty for none.',
	pastEstimate: 'Pause a job whose cost runs well past its estimate',
	pastEstimateHint:
		'A job that has cost half as much again as its estimate, and at least ten cents more, pauses and says why. Resume lets it go on.',
	reportTitle: 'What was spent',
	year: 'Year',
	allYears: 'Every year',
	month: 'Month',
	cost: 'Cost',
	notPriced: 'Not priced',
	/** Calls on this computer without a cost: nothing to pay (#412). */
	here: 'On this computer',
	hereShare: 'On this computer, nothing to pay',
	byProvider: 'By provider',
	byProject: 'By project',
	noProject: 'No project',
	calls: (n: number) => (n === 1 ? '1 call' : `${n} calls`),
	total: (amount: string) => `${amount} in all`,
	unpricedNote:
		'Calls on this computer, to an engine of Kalamu’s or to a server of your own there given no price, have nothing to pay and are counted apart. Calls to a server of your own on the network given no price are not priced: they are counted apart and never added in as nothing.',
	earlierNote: (day: string) =>
		`Spending before ${day} was counted from the jobs and projects Kalamu held that day; jobs deleted before then are not counted.`,
	nothing: 'Nothing spent yet.',
	export: 'Export as a spreadsheet…',
	exportTitle: 'Every paid call of the year shown, as an Excel workbook with a CSV file beside it.',
	exportName: 'Kalamu spending',
	exported: 'Spending exported.',
	/** New job's Start. */
	ceiling: (code: string) => `Stop at (${code})`,
	ceilingHint:
		'The job pauses once its cost reaches this; calls already sent are paid, and a batch already sent is paid when it comes back. Empty for no ceiling.',
	ceilingAnalysis:
		'Each job of the reading and the analysis after it takes the ceiling set in Settings › Spending.',
	/** A job Kalamu paused at its ceiling, or past its estimate. */
	ceilingNotice: (limit: string, spent: string) =>
		`Paused by Kalamu: this job has cost ${spent}, which reached its ceiling of ${limit}. Nothing more was sent; finished pieces are saved, and nothing is sent or paid for twice. To go on, set a higher ceiling or none.`,
	newCeiling: (code: string) => `New ceiling (${code})`,
	resumeWith: 'Resume with this ceiling',
	resumeWithout: 'Resume without a ceiling',
	ceilingAbove: (spent: string) => `Set a ceiling above ${spent}, what the job has cost.`,
	pastEstimateNotice: (estimate: string, spent: string) =>
		`Paused by Kalamu: this job has cost ${spent}, well past its estimate of ${estimate}. Look at the cost of the pieces finished before going on. Resume lets it go on, and it is not paused for this again.`,
	/** A job Kalamu paused at the month's ceiling, set in Settings › Spending. */
	monthNotice: (limit: string, spent: string) =>
		`Paused by Kalamu: your work has cost ${spent} this month, which reached the monthly ceiling of ${limit} set in Settings › Spending. Nothing more was sent; finished pieces are saved, and nothing is sent or paid for twice. To go on, raise the monthly ceiling or remove it; it applies to every job.`,
	/** The same, when the ceiling is reached only with what other jobs' batches will cost. */
	monthWithBatchesNotice: (limit: string, spent: string, batches: string) =>
		`Paused by Kalamu: your work has cost ${spent} this month, and the batches of other jobs, sent and not back yet, are estimated at ${batches}: together they reach the monthly ceiling of ${limit} set in Settings › Spending. Nothing more was sent; finished pieces are saved, and nothing is sent or paid for twice. To go on, resume once those batches are back, or raise the monthly ceiling or remove it; it applies to every job.`,
	newMonthCeiling: (code: string) => `New monthly ceiling (${code})`,
	resumeWithMonth: 'Resume with this monthly ceiling',
	resumeWithoutMonth: 'Resume without a monthly ceiling',
	monthCeilingAbove: (spent: string) =>
		`Set a monthly ceiling above ${spent}, what this month has cost.`,
	monthCeilingAboveBatches: (reached: string) =>
		`Set a monthly ceiling above ${reached}, what this month has cost with those batches.`
};

/** The copies of the job database (Settings › Storage) and what a launch did to it. */
export const database = {
	title: 'Safety copies',
	hint: 'Kalamu keeps copies of its job database, which holds your jobs, your corrections, your projects and the answers you paid for: one each day you open Kalamu, the last three kept, and one before an update changes it. They stay on this computer, in this folder:',
	show: {
		windows: 'Show in File Explorer',
		macos: 'Show in Finder',
		linux: 'Show in File Manager'
	},
	none: 'No copy yet: the first is made a moment after Kalamu opens.',
	listLabel: 'Copies kept',
	kinds: {
		daily: 'Daily copy',
		before_update: 'Before an update',
		set_aside: 'Set aside',
		brought_in: 'From another folder'
	},
	/** A copy's line: its date, what it is, its size. */
	line: (date: string, kind: string, size: string) => `${date} · ${kind} · ${size}`,
	setAsideHint:
		'A file set aside is your job database as it was when a copy took its place, or when it could not be read. Kalamu never deletes it: you can delete it yourself once you no longer need it.',
	open: 'Open this copy…',
	openBusy: 'Available once no job is running.',
	openAsk: (date: string) =>
		`Open the copy of ${date} in place of your job database? Kalamu will restart. Your database as it is now is kept in the copies folder, so nothing is deleted, but what you did after ${date} will not show.`,
	openOk: 'Open and restart',
	skipped: (free: string) =>
		`No copy was made this time: the disk would have been left with too little free space (${free} free). Free some space so that Kalamu can make copies again.`,
	damaged:
		'Kalamu found damage in its job database a moment after it opened. Open the newest copy below to go back to it.',
	damagedAsk: (date: string) =>
		`Kalamu found damage in its job database. Open the copy of ${date} in its place? Kalamu will restart. The damaged file is kept in the copies folder, so nothing is deleted, but what you did after ${date} will not show.`,
	damagedNoCopy:
		'Kalamu found damage in its job database, and there is no copy of it yet. Export what matters to you now; Kalamu’s logs say more.',
	later: 'Not now',
	restored: (date: string) =>
		`The copy of ${date} is open in place of your job database. The database it replaced is kept in the copies folder.`,
	restoreFailed:
		'The copy you chose could not be opened, so Kalamu opened your job database as it was. Kalamu’s logs say why.',
	startedEmpty:
		'Your job database could not be read, so Kalamu started with an empty list. The damaged file is kept in the copies folder.',
	/** At start-up: jobs whose record this version cannot read, left out of the list. */
	unreadable: (names: string, count: number) =>
		count === 1
			? `One job could not be read by this version of Kalamu, so it is not listed: ${names}. Its record is kept as it is; a newer version of Kalamu may read it.`
			: `${count} jobs could not be read by this version of Kalamu, so they are not listed: ${names}. Their records are kept as they are; a newer version of Kalamu may read them.`
};

/** Settings › Storage › Safety copies: the newest copy kept in a second place, a folder the
 * researcher chooses, and a copy opened from another folder (#304). */
export const secondPlace = {
	title: 'A copy in a second place',
	hint: 'These copies are on this computer, so a lost, stolen or broken computer takes them with it. Kalamu can also put the newest copy in a folder you choose: one that OneDrive, Google Drive, iCloud Drive, Dropbox or Proton Drive keeps in sync, or a USB drive.',
	choose: 'Also keep a copy in another folder…',
	refused: {
		not_absolute: 'Choose a folder.',
		missing: 'This folder cannot be found. Choose another one.',
		inside_data:
			'This folder is inside Kalamu’s data folder, so it would be lost with this computer too. Choose another one.',
		redirected:
			'This folder is part of the place this computer keeps for Kalamu itself, which no service syncs. Choose another one.'
	},
	/** A second place refused while projects are kept on this computer (#282). */
	keptHere: (names: string, count: number) =>
		count === 1
			? `The project ${names} is kept on this computer, so no copy of your job database may leave it: a copy holds every project.`
			: `The projects ${names} are kept on this computer, so no copy of your job database may leave it: a copy holds every project.`,
	/** The question before a folder is used, in parts: where, who syncs it, what a copy holds. */
	askWhere: (folder: string) =>
		`Each day you open Kalamu, it will put the newest copy of your job database in this folder, and remove the copy it put there before:\n\n${folder}`,
	askService: (service: string) =>
		`${service} syncs this folder, so the copy will also be kept on ${service}’s servers.`,
	askUnnamed: 'A cloud service syncs this folder, so the copy will also be kept on its servers.',
	askMaybe: (service: string) =>
		`${service} may sync this folder, if you turned that on. The copy will then also be kept on its servers.`,
	askUnknown:
		'Kalamu cannot tell whether a service syncs this folder. If it is on this computer’s own disk and nothing syncs it, the copy will be lost with the computer.',
	askWhat:
		'The copy holds everything: the text of your sources, your transcripts and corrections, your projects and your dictionary.',
	ok: 'Keep a copy there',
	sending: 'Putting the newest copy there…',
	done: 'A copy is now kept there too.',
	/** The toast once a folder is chosen but no copy went there yet, with why (#381). */
	chosenNoCopy: (why: string) => `Kalamu will put its copies in this folder from now on. ${why}`,
	on: 'The newest copy is also kept in this folder:',
	/** The copy there: the date of the database it holds, its size. */
	there: (date: string, size: string) => `Copy there: ${date} · ${size}`,
	noneYet: 'No copy there yet: the next one is put there a moment after Kalamu opens.',
	unreachable:
		'This folder cannot be reached just now (a drive not plugged in, or a service signed out), so no copy was put there. Kalamu tries again the next time it opens.',
	skipped: (needed: string, free: string) =>
		`No copy was put there: its disk must keep 1 GB free beyond the copy (${needed}), and it has ${free} free.`,
	failed:
		'No copy could be put there. Kalamu’s logs say why; it tries again the next time it opens.',
	/** The newest copy is there, but one Kalamu put there earlier could not be removed (#381). */
	earlierLeft:
		'An older copy Kalamu put there could not be removed yet (its sync service may still be using it). Kalamu tries again the next time it opens.',
	heldBack: (names: string, count: number) =>
		count === 1
			? `No copy is put there while the project ${names} is kept on this computer. The copy already there stays: delete it yourself if it must not be kept there.`
			: `No copy is put there while the projects ${names} are kept on this computer. The copy already there stays: delete it yourself if it must not be kept there.`,
	stop: 'Stop keeping a copy there',
	stopAsk: (folder: string) =>
		`Stop putting copies in ${folder}? The copy already there stays: delete it yourself if you no longer want it there.`,
	stopOk: 'Stop',
	bringIn: 'Open a copy from another folder…',
	bringInHint:
		'On a new computer, or after a loss: open the copy you kept in another folder. Kalamu checks it before offering to open it.',
	bringing: 'Checking the copy…',
	bringRefused: {
		not_kalamu: 'This file is not a copy of Kalamu’s job database.',
		newer: 'This copy was made by a newer version of Kalamu. Update Kalamu, then open it again.',
		damaged:
			'This copy cannot be read whole: it may not be fully downloaded yet, or it was damaged. Try again once your service has finished syncing it, or choose another copy.',
		too_little_room: (needed: string, free: string) =>
			`There is not enough free space to bring this copy in: it takes ${needed}, and 1 GB must stay free beyond it (${free} free).`
	}
};

/** Settings › Storage: the data folder, what each part takes, and moving it (#288). */
export const storage = {
	title: 'Storage',
	hint: 'Everything Kalamu keeps is in its data folder, on this computer:',
	show: {
		windows: 'Show in File Explorer',
		macos: 'Show in Finder',
		linux: 'Show in File Manager'
	},
	measuring: 'Measuring what each part takes…',
	total: (size: string, files: string) => `${size} in ${files} files.`,
	free: (size: string) => `${size} free on this disk.`,
	unreadable: (count: number) =>
		count === 1
			? 'One folder or file could not be read and is left out.'
			: `${count} folders or files could not be read and are left out.`,
	listLabel: 'What each part takes',
	parts: {
		models: 'Offline models',
		originals: 'Original files from project files',
		job_database: 'Jobs, answers and corrections',
		frozen: 'Frozen texts and items’ pages',
		libraries: 'Pages fetched from a library',
		search_index: 'Word search index',
		vectors: 'Search by meaning',
		safety_copies: 'Safety copies',
		logs: 'Logs',
		working: 'Working copies',
		other: 'Settings, prompts and the rest'
	},
	/** What clearing each part costs, and where it is cleared. */
	costs: {
		models:
			'Remove a model in Settings › Offline models; downloading it again costs nothing but the time.',
		originals:
			'Removed with the project that brought them. Its jobs then show those files as missing.',
		job_database:
			'Your work: never cleared here. Clear unused results, below, shrinks it; deleting a job removes its corrections.',
		frozen:
			'Kept: the jobs that read them would no longer find their text. Removed when Kalamu is uninstalled.',
		libraries: 'Kept: the jobs that read them would no longer find their pages.',
		search_index:
			'Made again from your results, on this computer and for nothing: Prepare the text again, in a project’s search.',
		vectors:
			'Made again only by sending the text to be embedded again, which is paid for again: kept unless you remove a project’s preparation.',
		safety_copies:
			'The last three daily copies and one before an update are kept and replaced by themselves. A file set aside may be deleted once you no longer need it.',
		logs: 'Removed by themselves after thirty days.',
		working:
			'Copies of recordings converted for listening are made again when played; the rest is removed when done.',
		other: 'Small: your settings, prompts, pipelines, workflows and the window’s own data.'
	},
	clearListening: 'Clear the copies for listening',
	clearListeningDone: (size: string) => `${size} freed.`,
	moveTitle: 'Move the data folder',
	moveHint:
		'To a larger disk, or an encrypted one. Kalamu copies everything and checks each file, then uses the new folder from the next time it opens. The old folder stays as it was until you remove it.',
	move: 'Move…',
	moveBusy: 'Available once no job is running.',
	moveStoreBuild:
		'The Mac App Store’s Kalamu keeps its data in the folder macOS gives it, which it cannot move. The copy from Kalamu’s disk image can.',
	/** Asked once the destination is checked. */
	moveAsk: (to: string, size: string, free: string) =>
		`Copy ${size} into ${to}? That disk has ${free} free. Kalamu checks each file, then uses the new folder from the next time it opens; until then nothing changes, and you can cancel.`,
	moveWarning: (service: string) =>
		`${service} may sync this folder. A synced folder can damage the job database while Kalamu writes to it: choose a folder outside it unless you know it is not synced.`,
	moveOk: 'Copy',
	refused: {
		not_absolute: 'Choose a folder.',
		same: 'This is the data folder already.',
		inside_current: 'This folder is inside the data folder: choose one elsewhere.',
		holds_current: 'This folder holds the data folder: choose one elsewhere.',
		synced: (service: string | null) =>
			`${service ?? 'A cloud service'} syncs this folder. A synced folder can damage the job database while Kalamu writes to it: choose a folder outside it.`,
		redirected:
			'Windows keeps this folder for the Microsoft Store’s apps, and removes it with them: choose a folder outside AppData.',
		moved_from: (folder: string) =>
			`${folder} is where Kalamu’s data was before it was moved, left as it was. To come back to this place, rename that folder or move it elsewhere (keep it until you are sure you no longer need it: anything done there while the moved folder could not be found is only in it), then choose this place again. Kalamu copies the data folder in use there and uses it from the next time it opens.`,
		not_empty: (folder: string) =>
			`${folder} already holds files: choose an empty folder, or another place.`,
		too_little_room: (needed: string, free: string) =>
			`That disk has ${free} free; the copy needs ${needed}, a gigabyte to spare included.`,
		unreachable: (detail: string) => `That folder cannot be reached (${detail}).`,
		unreadable: (path: string, detail: string) =>
			`${path} cannot be read (${detail}), so a move would leave it behind. Nothing was moved: make it readable, or delete it if you no longer need it, then try again.`
	},
	copying: (done: string, total: string, files: string, totalFiles: string) =>
		`Copying and checking: ${done} of ${total}, ${files} of ${totalFiles} files…`,
	stop: 'Stop',
	copied: (to: string) => `Copied and checked. Kalamu uses ${to} from the next time it opens.`,
	restart: 'Restart now',
	cancelMove: 'Cancel the move',
	stopped: 'The copy was stopped and removed. Nothing changed.',
	copyFailed: (reason: string) => `The copy failed and was removed; nothing changed. (${reason})`,
	copyFull: 'That disk filled during the copy, which was removed. Nothing changed.',
	movedFrom: (from: string) =>
		`The data folder was moved when Kalamu opened. The old folder, ${from}, is left as it was: remove it once you have checked that your work is here.`,
	previous: (from: string) =>
		`The previous data folder, ${from}, is no longer used. You may remove it.`,
	failed: (to: string) =>
		`The move to ${to} could not be finished when Kalamu opened, so the old folder is still in use and the copy was removed. Kalamu’s logs say why.`,
	missing: (folder: string) =>
		`The moved data folder, ${folder}, was not found when Kalamu opened, so Kalamu opened with the folder on this computer. Connect its disk and restart Kalamu to use it again.`
};

/** Settings › General › Command line: where `kalamu-cli` is and how a terminal reaches it
 * (docs/decisions/2026-12-15-the-command-line-in-the-app.md). */
export const commandLine = {
	title: 'Command line',
	intro:
		'kalamu-cli runs saved pipelines on files, follows jobs and exports results from a terminal, without the window. It uses this data folder and works alongside Kalamu when the app is open.',
	guide: 'The command line, in the guide',
	program: 'Program',
	copyPath: 'Copy its path',
	copied: 'The path of kalamu-cli is copied.',
	/** Why this copy of Kalamu has none, by system where the words differ. */
	absent: {
		store: {
			windows:
				'This copy of Kalamu from the Microsoft Store does not include the command line. Update Kalamu in the Microsoft Store, or install it from Kalamu’s website.',
			macos:
				'The Mac App Store’s sandbox does not allow a command-line tool alongside the app. Install Kalamu from the disk image on Kalamu’s website or through Homebrew to have kalamu-cli.',
			linux: 'This copy of Kalamu does not include the command line.'
		},
		app_image:
			'The AppImage does not include the command line: a program inside it cannot be called from a terminal. Install the .deb package instead, or build kalamu-cli from the source code.',
		development:
			'This copy of Kalamu has no command line beside it, as when it is built from the source code. Build it with cargo build -p kalamu-cli.'
	},
	/** Whether a terminal finds it by name, by system where the words differ. */
	onPath: 'The package put it on the PATH: type kalamu-cli in a terminal.',
	added: {
		windows: (at: string) =>
			`Its folder, ${at}, is on your PATH: terminals opened from now on find kalamu-cli by name. A terminal already open does not.`,
		macos: (at: string) => `A link, ${at}, lets every terminal find kalamu-cli by name.`,
		linux: (at: string) => `It is reachable from a terminal through ${at}.`
	},
	addable: {
		windows: (at: string) =>
			`Add its folder, ${at}, to your PATH so a terminal finds kalamu-cli by name. Only your account’s PATH changes, and you can remove it here.`,
		macos: (at: string) =>
			`Make a link, ${at}, so every terminal finds kalamu-cli by name. You can remove it here.`,
		linux: (at: string) => `It can be reached through ${at}.`
	},
	elsewhere: (at: string) =>
		`The link ${at} leads to another copy of Kalamu, or to one that was moved or deleted.`,
	taken: (at: string) =>
		`${at} belongs to another program, so Kalamu leaves it alone. Call kalamu-cli by the path above.`,
	manual:
		'It is not on the PATH: call it by the path above, or add its folder to your PATH yourself.',
	password: 'macOS asks for an administrator’s name and password first.',
	put: { windows: 'Add to the PATH', macos: 'Make the link', linux: 'Add to the PATH' },
	putAgain: 'Make it lead here',
	take: {
		windows: 'Remove from the PATH',
		macos: 'Remove the link',
		linux: 'Remove from the PATH'
	},
	/** What macOS's own password dialog says, after its own first line. */
	promptPut: 'Kalamu wants to link kalamu-cli into /usr/local/bin, so a terminal finds it.',
	promptTake: 'Kalamu wants to remove its kalamu-cli link from /usr/local/bin.',
	putDone: {
		windows: 'Added. Open a new terminal and type kalamu-cli --help.',
		macos: 'Linked. Type kalamu-cli --help in a terminal.',
		linux: 'Added.'
	},
	takeDone: {
		windows: 'Removed from your PATH.',
		macos: 'The link is removed.',
		linux: 'Removed.'
	}
};
