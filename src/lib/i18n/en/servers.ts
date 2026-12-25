// The English interface: the researcher’s own servers, and Ollama on this computer. Assembled with
// the other parts in `index.ts`.

/** Asked once for each cloud provider, before the first job, workflow run or dictionary
 *  proposal sends the researcher's files to it. */
/** Settings › Ollama and other servers: a server of the researcher's own (Ollama, a university's
 *  service), found at its address, each model tried before it is offered. */
export const servers = {
	title: 'Ollama and other servers',
	intro:
		'Use the models of a server you or your institution run: a service your university or computing centre offers its members, or Ollama on this computer or another one in your office. Kalamu tries each model before offering it, and your files go only to the server you add.',
	guide: 'How to add a server',
	empty: 'No server added yet.',
	/** At launch: the list of servers could not be read. */
	setAside: (path: string) =>
		`The list of your servers could not be read, so none is in use. The old file is kept as ${path}. Add your servers again in Settings › Ollama and other servers.`,
	add: 'Add a server',
	addTitle: 'Add a server',
	editTitle: (name: string) => `Change “${name}”`,
	name: 'Name',
	nameHint: 'Your own name for it, shown wherever a provider’s name is.',
	address: 'Address',
	addressHint:
		'Where the server answers. Ollama on this computer answers at http://localhost:11434.',
	/** Shown only for an address on this computer by its host (#502). */
	anotherComputer: 'This address leads to another computer (for example an SSH tunnel)',
	anotherComputerHint:
		'Tick it when this address reaches Ollama on another computer, for example through an SSH tunnel. Kalamu then treats the server as on the network: it asks before sending your files there, and a project kept on this computer is not sent there.',
	/** Beside the box, once ticked: the figure Ollama does not give. */
	memory: 'The server’s memory',
	memoryHint:
		'In GB, if you know it: Kalamu suggests models for it, since Ollama does not say. On a Mac, give all of its memory; on a PC with a graphics card, the card’s memory.',
	memoryOut: (least: string, most: string) => `From ${least} to ${most} GB.`,
	asksKey: 'This server asks for a key',
	key: 'Key',
	keyHint: (keychain: string) => `Kept in ${keychain} and sent only to this server.`,
	keyKept: (keychain: string) => `A key is saved in ${keychain}. Leave the field empty to keep it.`,
	keyRetype: 'The saved key was given for the address as it was: type it again for this address.',
	connect: 'Connect',
	connecting: 'Connecting…',
	/** Under Connect, once the server has not answered for a while. */
	stillConnecting:
		'Still no answer. A server that starts only when it is asked can take a few minutes.',
	/** What answered, in one line. `where` is `thisComputer` or `network`. */
	foundOllama: (version: string, where: string) => `Ollama ${version}, ${where}.`,
	foundOpenAi: (where: string) => `An OpenAI-style server, ${where}.`,
	thisComputer: 'on this computer',
	/** A server whose address is on this computer, said to lead to another one. */
	anotherComputerWhere: 'on another computer',
	network: (host: string) => `on the network at ${host}`,
	unencrypted:
		'This address starts with http://: your files travel over the network unencrypted. Use it only on a network you trust, or ask whoever runs the server for an https:// address.',
	unencryptedKey:
		'This address starts with http://: your files and the key travel over the network unencrypted. Use it only on a network you trust, or ask whoever runs the server for an https:// address.',
	modelsTitle: 'Models on this server',
	modelsHint: 'Tick the models to use. Kalamu tries each one before offering it.',
	/** Ticks every model that may be ticked, or none when all are. */
	selectAll: 'Select all the models',
	noModels: 'This server has no models yet. Add one on the server, then connect again.',
	/** What the server says of a model, beside its name. */
	readsImages: 'reads images, the server says',
	noImages: 'does not read images, the server says',
	imagesUnknown: 'the server does not say whether it reads images',
	elsewhere: (host: string) => `Runs at ${host}, not on this server, so it cannot be added.`,
	/** Beside a model's size on disk: its size in parameters, as the server writes it. */
	parameters: (size: string) => `${size} parameters`,
	loaded: 'loaded',
	notLoaded: 'not loaded',
	/** The models the server says write no answer, listed apart and never tried. */
	apartTitle: 'Not offered for work',
	apartHint:
		'The server says these models write no answer, so they can neither read a page nor fill a form.',
	apart: {
		embeddings: 'An embedding model: it turns texts into numbers for searching.',
		speech: 'A speech model: it hears recordings and writes no answer.',
		other: 'It writes no answer, the server says.'
	},
	added: 'Added',
	more: 'More choices',
	/** Below the models: the server's own, apart from the last model's (#418). */
	serverMore: 'More choices for this server',
	context: 'Reads up to',
	maxOutput: 'Longest answer',
	tokens: 'tokens',
	contextHint: 'In tokens, the answer included. More takes more of the server’s memory.',
	maxOutputHint: 'In tokens.',
	/** Before `contextHint`, where the server says what the model was trained to read. */
	contextTrained: (tokens: string) => `Trained to read up to ${tokens} tokens.`,
	pictureSide: 'Largest side of a picture',
	pictureSideHint: (least: string, most: string) =>
		`In pixels, from ${least} to ${most}. A page is made smaller to fit before it is sent: smaller takes less of the server’s memory, but small writing may be lost.`,
	pictureSideOut: (least: string, most: string) => `From ${least} to ${most} pixels.`,
	/** Under a model's two limits, as they are typed: what saving would refuse. */
	limitsNoAnswer: '“Longest answer” must be more than 0 tokens.',
	limitsTooSmall:
		'This model must read more tokens than its longest answer: raise “Reads up to”, or lower “Longest answer”.',
	/** In the form, under a model added before whose digest on the server is not its trial's. */
	changedSince: (day: string | null) =>
		day
			? `Changed on the server since its trial on ${day}, so “Try and save” tries it again.`
			: 'Changed on the server since its trial, so “Try and save” tries it again.',
	priceIn: 'Price per million tokens read',
	priceOut: 'Price per million tokens written',
	priceHint:
		'In US dollars. With one of the two alone, the other counts as 0. Left empty, a job’s cost reads as nothing to pay for a server on this computer, and as not priced for one on the network, which may cost something.',
	atOnce: 'Requests at the same time',
	atOnceHint: (most: string) =>
		`From 1 to ${most}. More is faster only if the server answers several at once.`,
	tryAndAdd: 'Try and add',
	/** The same, for a server already added and being changed (#418). */
	tryAndSave: 'Try and save',
	trying: 'Trying… a model can take a few minutes to load the first time.',
	waiting: 'Waits its turn.',
	stop: 'Stop',
	stopped: 'Stopped, so it is not added.',
	/** The two results of a trial, each yes or no, with what follows. */
	readsPages: 'Reads pages',
	fillsForms: 'Fills an analysis’s form',
	yes: 'Yes',
	no: 'No',
	readsPagesYes: 'offered for text extraction',
	readsPagesNo: 'not offered for text extraction',
	/** Between the two, for a model shown to say where each block of a page sits (#84). */
	placesText: 'Says where its text sits',
	placesTextYes: 'its pages can also be saved as ALTO XML, PAGE XML and a searchable PDF',
	fillsFormsYes: 'offered for analyses, corrections and translations',
	fillsFormsNo: 'not offered for analyses, corrections and translations',
	both: 'With both, it is offered for tables of contents too.',
	neither: 'Not offered: it did neither.',
	/** The result of an audio transcription trial on an OpenAI-style server (#283 / #466). */
	transcribesAudio: 'Transcribes recordings',
	transcribesAudioYes: 'offered for audio transcription',
	/** The result of a decision model's trial: a quick decision of known answers. */
	decides: 'Answers quick decisions',
	decidesYes: 'offered for quick decisions on texts',
	decidesPicturesYes: 'offered for quick decisions on texts, pictures and PDF pages',
	/** Beside a model's name, before its trial, when its server says it is a decision model. */
	decidesAbout: 'A decision model, the server says: tried for quick decisions too.',
	/** The result of an embedding model's trial (#373). */
	embeds: 'For the search by meaning',
	embedsYes: (n: number) =>
		`turned the trial’s text into ${n} numbers: offered for the search by meaning, the documents’ neighbours and their map, and for nothing else`,
	/** Beside an embedding model's name, before its trial. */
	embedsAbout: (n: number | null) =>
		n
			? `An embedding model: it turns texts into ${n} numbers, the server says. Tried for the search by meaning only.`
			: 'An embedding model: it turns texts into numbers. Tried for the search by meaning only.',
	/** Under an embedding model's *Reads up to*. */
	embedsContextHint:
		'In tokens: the longest passage it is sent at once. Kalamu cuts the text to fit, counting two tokens a character.',
	noAnswer: (reason: string) => `No answer from the model. ${reason}`,
	said: 'The server said:',
	kept: (day: string) => `Tried on ${day} at this address: kept as it was.`,
	notSaved:
		'The server is not saved: none of its models read the trial’s picture, filled its form, transcribed its recording, turned its text into numbers or answered its quick decision. Tick other models, or check them on the server, then try again.',
	saved: (name: string) =>
		`“${name}” is saved. Its models are offered in New job for what they did in their trial.`,
	done: 'Done',
	/** The list of servers saved. */
	listTitle: 'Your servers',
	onThisComputer: 'On this computer',
	onNetwork: 'On the network',
	onAnotherComputer: 'On another computer',
	keySaved: 'Key saved',
	offered: {
		pages: 'text extraction',
		forms: 'analyses, corrections and translations',
		both: 'text extraction, analyses, tables of contents, corrections and translations',
		audio: 'audio transcription',
		meaning: 'the search by meaning',
		decisions: 'quick decisions'
	},
	offeredFor: (what: string) => `Offered for ${what}`,
	triedOn: (day: string) => `tried on ${day}`,
	tryAgain: 'Try again',
	tryAgainLabel: (model: string) => `Try ${model} again`,
	edit: 'Edit',
	remove: 'Remove',
	removeAsk: (name: string) =>
		`Remove the server “${name}”? Its jobs and results stay. A job paused or interrupted on it cannot be finished, and saved pipelines and workflows that use it will fail: a server added again is a new server, whose models are chosen again.`,
	removed: (name: string) => `“${name}” removed.`,
	gone: (model: string) => `${model} is no longer on this server, so it was not tried.`,
	/** In the list, under a model whose digest on the server is not its trial's. */
	changedList: (day: string | null) =>
		day
			? `Changed on the server since it was tried on ${day}: the model under this name is not the one tried. Choose “Try again” before using it.`
			: 'Changed on the server since it was tried: the model under this name is not the one tried. Choose “Try again” before using it.',
	/** Above the result of Try again on such a model. */
	wasChanged:
		'The model under this name had changed on the server since its last trial: this trial is of the model there now.',
	/** Under a trial's results: why the model was not found to do what was asked, from the
	 *  trial's reasons (#372). `words` are the model's or the server's own, shortened. */
	reasons: {
		no_pictures: () => 'Its server says this model reads no pictures.',
		picture_misread: (words: string) =>
			`It did not read the number in the picture; it answered: “${words}”`,
		picture_failed: (words: string) => `It could not read the picture: ${words}`,
		form_wrong: (words: string) => `It did not fill the form right; it answered: “${words}”`,
		form_failed: (words: string) => `It could not fill the form: ${words}`,
		text_failed: (words: string) =>
			`It did not answer the text question (${words}), but it reads pages.`,
		page_failed: (words: string) =>
			`It could not read the trial’s page block by block, to say where its text sits: ${words}`,
		decision_failed: (words: string) => `It did not answer the quick decision: ${words}`,
		decision_wrong: (words: string) =>
			`It did not answer the quick decision’s questions as expected; it answered: “${words}”`,
		decision_no_pictures: () =>
			'Its server does not say it reads pictures, so it is offered quick decisions on texts only.',
		decision_picture_wrong: (words: string) =>
			`It did not answer the questions on the trial’s picture as expected; it answered: “${words}”. Offered quick decisions on texts only.`,
		decision_picture_failed: (words: string) =>
			`It could not answer the questions on the trial’s picture: ${words}. Offered quick decisions on texts only.`
	},
	/** Where a model was in the list, once Try again has left it out. */
	removedAfterTrial: (model: string) =>
		`${model} was taken off this server’s list after trying it again. What the trial found:`,
	/** Before a job starts or goes on with a model changed on the server since its trial. */
	changedBeforeJob: (models: string, count: number) =>
		`${models} changed on the server since ${count === 1 ? 'its trial' : 'their trials'}: the model under ${count === 1 ? 'this name is' : 'these names is'} not the one tried, and may not read pages or fill forms as the trial found. Try ${count === 1 ? 'it' : 'them'} again in Settings › Ollama and other servers first, or start anyway.`,
	startAnyway: 'Start anyway',
	tryFirst: 'Try again first',
	/** Above a job whose pages failed, its model changed on the server since its trial. */
	changedFailed: (models: string, count: number) =>
		`${models} changed on the server since ${count === 1 ? 'its trial' : 'their trials'}: the model under ${count === 1 ? 'this name is' : 'these names is'} not the one tried, which may be why pages failed. Try ${count === 1 ? 'it' : 'them'} again in Settings › Ollama and other servers before retrying.`,
	openServers: 'Open Ollama and other servers',
	/** A model and its server, in the two sentences above. */
	modelOn: (model: string, server: string) => `“${model}” on “${server}”`,
	/** Added where a text is said to be too long for a model of the researcher's server. */
	raiseContext: (model: string, server: string) =>
		`To let ${model} read more, raise its “Reads up to” in Settings › Ollama and other servers: Edit “${server}”, Connect, then More choices.`,
	/** A server's model in the model lists, which give it no description. */
	summaryOllama: (where: string) => `Ollama ${where}`,
	summaryOpenAi: (where: string) => `An OpenAI-style server ${where}`,
	/** Under a review's request to a server's model without a price. */
	noPrice: 'Not priced: no price is set for this model.'
};

/** Settings › Ollama and other servers: Ollama found on this computer, and a model downloaded there (#374). */
export const ollamaHere = {
	running: 'Ollama is running on this computer.',
	add: 'Add it',
	/** The name the form is filled with; the researcher may change it. */
	name: 'Ollama on this computer',
	install: 'Ollama on this computer: how to install it',
	/** The guide's section on installing Ollama, as the guide in this language names it. */
	installSection: 'before-you-start',
	downloadTitle: 'Download a model',
	downloadIntro:
		'Models Kalamu suggests, by how much memory the computer has. Ollama downloads the model from ollama.com, not Kalamu, and keeps it on this computer; Kalamu then tries it, as any model.',
	/** `about` is where the system shows its memory: `os.about`. */
	memory: (about: string) =>
		`Kalamu does not know how much memory this computer has: ${about}. Choose a model that leaves room to spare.`,
	allThere: 'Every model Kalamu suggests is already on this computer.',
	/** The same, for a server on another computer (#502). */
	downloadIntroServer:
		'Models Kalamu suggests. The server’s Ollama downloads the model from ollama.com, not Kalamu, and keeps it on the server’s own disk; Kalamu cannot see how much room is left there. Kalamu then tries it, as any model.',
	serverMemory: (gb: number) =>
		`Chosen for the server’s ${gb} GB of memory, as you gave it above. Choose a model that leaves room to spare.`,
	serverMemoryUnknown:
		'Ollama does not say how much memory the server has, so Kalamu recommends none: give the server’s memory above, or choose a model that leaves room to spare.',
	fits: 'fits the server’s memory',
	tooBig: 'needs more memory than the server has',
	allThereServer: 'Every model Kalamu suggests is already on the server.',
	pulledServer: (model: string) => `${model} is on the server. Kalamu tries it now.`,
	pulledTriedServer: (model: string) =>
		`${model} is on the server and was tried: the list above says what it does.`,
	/** What a model is suggested for; `list` joins the tasks below. */
	forTasks: (list: string) => `Suggested for ${list}`,
	tasks: {
		read_pages: 'reading pages',
		analyse: 'analyses, corrections and translations',
		search_by_meaning: 'the search by meaning',
		quick_decision: 'quick decisions'
	},
	downloadSize: (size: string) => `${size} to download`,
	forMemory: (gb: number) => `for a computer with ${gb} GB of memory or more`,
	thinks: 'thinks before it answers, so it is slower',
	download: 'Download',
	downloadLabel: (model: string) => `Download ${model}`,
	stop: 'Stop',
	stage: {
		starting: 'Asking ollama.com for the model…',
		downloading: (done: string, total: string) => `Downloading… ${done} of ${total}`,
		checking: 'Ollama is checking what it downloaded…',
		finishing: 'Ollama is finishing…',
		done: 'Downloaded.'
	},
	stopped:
		'Stopped. Ollama keeps what it downloaded: Download again goes on from where it stopped.',
	/** Once downloaded, before its trial in the list above. */
	pulled: (model: string) => `${model} is on this computer. Kalamu tries it now.`,
	/** Once its trial is over: what it showed is in the list above. */
	pulledTried: (model: string) =>
		`${model} is on this computer and was tried: the list above says what it does.`
};
