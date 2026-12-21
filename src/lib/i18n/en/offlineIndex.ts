// The English interface: Settings › Offline models: task index, filters, active and interrupted
// downloads summary, and authoritative per-task suggestion metadata. Assembled in `index.ts`.

export const offlineIndex = {
	downloadsLabel: 'Active and interrupted downloads',
	downloadsTitle: 'Downloads',
	bytesOf: (received: string, total: string) => `${received} of ${total}`,
	showInList: 'Show',
	showInListLabel: (name: string) => `Show ${name} in the list`,
	interruptedCount: (n: number) =>
		n === 1 ? '1 interrupted download' : `${n} interrupted downloads`,
	navLabel: 'Jump to a task',
	filterLabel: 'Filter offline models',
	filters: {
		all: 'All',
		installed: 'Installed',
		available: 'Available',
		interrupted: 'Interrupted'
	},
	indexTitle: 'By task',
	suggested: 'Suggested',
	installedCount: (n: number) => (n === 1 ? '1 installed' : `${n} installed`),
	interruptedShort: (n: number) => (n === 1 ? '1 interrupted' : `${n} interrupted`),
	tasks: {
		audio_transcription: 'Transcribe audio',
		text_extraction: 'Extract text',
		analysis: 'Analyse texts',
		quick_decision: 'Quick decision',
		meaning: 'Search by meaning'
	},
	hardwareLink: 'Graphics processor',
	ollamaLink: 'Ollama',
	sizeRange: (min: string, max: string) => `${min}–${max} per language`,
	speedTimed: (seconds: number, graphics: boolean) =>
		`~${seconds} s/page (${graphics ? 'graphics processor' : 'processor'})`,
	speedUntimed: (graphics: boolean) =>
		`Not yet timed (${graphics ? 'graphics processor' : 'processor'})`,
	device: {
		cpu: 'Processor',
		graphics: 'Graphics processor'
	},
	limits: {
		languages: (n: number) => (n === 1 ? '1 language' : `${n} languages`),
		multilingual: 'Multilingual',
		maxWords: (words: string) => `Up to ~${words} words`,
		maxChars: (chars: string) => `Up to ${chars} characters`,
		maxQuestions: (n: number) => (n === 1 ? 'Up to 1 question' : `Up to ${n} questions`),
		maxAudioMinutes: (n: number) => `Up to ${n} min`,
		maxPages: (n: number) => (n === 1 ? 'Up to 1 page' : `Up to ${n} pages`),
		noPdf: 'Text and images (extract PDFs first)',
		noLanguageDetect: 'Choose language manually',
		licence: (name: string) => `Licence: ${name}`,
		blockedCpu: (missing: string) => `Processor lacks ${missing}`,
		blockedEngine: 'Engine not bundled'
	},
	emptyInstalled: 'No offline models or languages downloaded yet.',
	emptyAvailable: 'Every offline model on this page is already downloaded.',
	emptyInterrupted: 'No interrupted downloads.',
	showAll: 'Show all'
};
