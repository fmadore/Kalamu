// The English interface: a quick decision in New job (its question set and level of detail)
// and its answers on the job's page. Assembled with the other parts in `index.ts`.

export const decisions = {
	/** New job, in place of the prompt. */
	setTitle: 'Question set',
	setHint: 'The questions asked of every file. The model answers each one and says how sure it is.',
	/** A saved set in the list: its name and how many questions it holds. */
	setOption: (name: string, count: string) => `${name} (${count})`,
	/** No saved set yet: what one is and where to make it. */
	noSet:
		'A question set is a short list of closed questions, such as “Is this page handwritten?”, saved under a name. Make one in Prompts › Question sets, then come back here.',
	makeSet: 'Make a question set',
	changeSets: 'Make or change question sets',
	/** The model, when there is only one to choose. */
	modelOne: (name: string) => `Answered by ${name}.`,
	/** Under the form's further settings. */
	moreOptions: 'More options',
	detailTitle: 'Level of detail',
	/** By what is read: a video is billed the same at low and medium, and about three times as
	 * much at high (the tokens Google gives each second of it, its sound included). */
	detailHint: {
		pages:
			'How finely each picture or PDF page is read. A higher level reads finer detail and costs more.',
		videos:
			'How finely the video’s picture is read, once a second. Low and medium are the same for a video. High makes out small writing on screen and costs about three times as much.',
		both: 'How finely each picture, PDF page and second of video is read. A higher level reads finer detail and costs more; for a video, low and medium are the same.'
	},
	details: {
		low: 'Low',
		medium: 'Medium (usual)',
		high: 'High'
	} as Record<string, string>,
	/** Starting without a set. */
	chooseSet: 'Choose a question set before starting.',

	/** The job's page. */
	title: 'Answers',
	about:
		'Each answer comes with how sure the model is of it, from 0 to 1. This is the model’s own estimate, not a certainty. For a file of several pages, a yes or no shows the page most likely to say yes: it is not a probability for the whole file.',
	file: 'File',
	sortBy: (column: string) => `Sort by ${column}`,
	yes: 'Yes',
	no: 'No',
	meanLevel: (mean: string) => `mean level ${mean}`,
	notAnswered: 'Not answered yet',
	page: (n: number) => `page ${n}`,
	pageHalf: (n: number, half: string) => `page ${n} (${half})`,
	halves: { left: 'left', right: 'right' } as Record<string, string>,
	passage: (n: number) => `passage ${n}`,
	chapter: (n: number, title: string | null) =>
		title ? `chapter ${n} (${title})` : `chapter ${n}`,
	whole: 'whole file',
	standing: {
		read: 'Answered',
		waiting: 'Not read yet',
		failed: 'Failed',
		blocked: 'Refused by the provider'
	},
	/** In a file's row, its pieces that could not be read. */
	blockedCount: (n: number) =>
		n === 1 ? '1 page refused by the provider' : `${n} pages refused by the provider`,
	failedCount: (n: number) => (n === 1 ? '1 page failed' : `${n} pages failed`),
	show: (file: string) => `Show each page of ${file}`,
	hide: (file: string) => `Hide the pages of ${file}`,
	pieces: (file: string) => `Each page of ${file}`,
	piece: 'Page',
	/** The model's own setup, in a comparison. */
	setupOf: (label: string) => `Answers of ${label}`,
	none: 'No answer yet.',
	exportTitle: 'Export the answers',

	/** The two ways to look at the answers; the table first. */
	lookTitle: 'Show the answers',
	looks: {
		table: { label: 'Table', hint: 'One row per file, every answer in its own column.' },
		sort: {
			label: 'Sort and decide',
			hint: 'Sort the files by one question or several, then keep or set aside many at once.'
		}
	},
	/** Sort and decide. */
	sortTitle: 'Sort and decide',
	sortSetup: 'Answers of',
	sortQuestion: 'Sort by',
	/** The answer a question is sorted by: a choice's, or the yes or the no of a yes or no. */
	sortOption: 'Option',
	sortAnswer: 'Answer',
	sortHelp:
		'Files at or above the upper threshold are kept, files below the lower one are set aside, and those in between are left for you to check. Moving a threshold only changes these counts until you apply them. Each probability is the model’s own estimate, not a certainty.',
	sortHelpScale:
		'For a scale, the thresholds are mean levels, from 1 (the first level) up. Files at or above the upper threshold are kept, files below the lower one are set aside, and those in between are left for you to check. Each probability is the model’s own estimate, not a certainty.',
	/** With several questions: said once above them, and under a scale's own number. */
	sortHelpSeveral:
		'Each question has its own thresholds. It keeps the files at or above the upper one, sets aside those below the lower one, and leaves those in between for you to check. Moving a threshold only changes these counts until you apply them. Each probability is the model’s own estimate, not a certainty.',
	scaleNote: 'For a scale, the thresholds are mean levels, from 1 (the first level) up.',
	anotherQuestion: 'Sort by another question too',
	questionNumber: (n: number) => `Question ${n}`,
	remove: 'Remove',
	removeQuestion: (n: number) => `Remove question ${n}`,
	/** Over how many files one question puts in each group, the others left out. */
	alone: 'This question alone',
	/** What several questions say of a file together. */
	togetherTitle: 'Keep a file when',
	together: {
		every: 'every question keeps it',
		any: 'at least one question keeps it'
	},
	togetherHelp: {
		every:
			'A file is set aside as soon as one question sets it aside. The rest is left for you to check.',
		any: 'A file is set aside only when every question sets it aside. The rest is left for you to check.'
	},
	keepAt: 'Keep at or above',
	setAsideBelow: 'Set aside below',
	thresholds: 'Thresholds',
	counts: (kept: string, check: string, aside: string) =>
		`Kept: ${kept} · To check: ${check} · Set aside: ${aside}`,
	groups: { kept: 'Kept', check: 'To check', set_aside: 'Set aside' } as Record<string, string>,
	why: {
		uncertain: 'Between the thresholds',
		no_answer: 'No answer',
		unread: 'Some pages not read'
	} as Record<string, string>,
	filterTitle: 'Show',
	filters: {
		all: 'All files',
		check: 'To check only',
		kept: 'Kept only',
		set_aside: 'Set aside only'
	} as Record<string, string>,
	files: 'Files, highest first',
	none_in_group: 'No file here at these thresholds.',
	/** What a card's number measures. */
	valueYes: (p: string) => `Yes: ${p}`,
	valueNo: (p: string) => `No: ${p}`,
	valueOption: (option: string, p: string) => `${option}: ${p}`,
	valueLevel: (mean: string) => `Mean level ${mean}`,
	valueNone: 'No answer',
	/** With several questions, each one's under its number. */
	valueNumbered: (n: number, value: string) => `${n}. ${value}`,
	/** The decision a document carries now. */
	decisionNow: {
		keep: 'Kept',
		set_aside: 'Set aside',
		both: 'Kept and set aside: choose one'
	} as Record<string, string>,
	byHand: 'by hand',
	keep: 'Keep',
	setAside: 'Set aside',
	keepThis: (file: string) => `Keep ${file}`,
	setAsideThis: (file: string) => `Set aside ${file}`,
	showPages: (file: string) => `Pages and probabilities of ${file}`,
	pagesButton: 'Pages',
	textFile: 'Text file',
	/** No project to tag. */
	noProject:
		'Keeping and setting aside need the files in a project. Add this job to one from the project’s page (Add an existing job); the counts here stay yours meanwhile.',
	inProjects: (names: string) => `The decisions go to the documents of ${names}.`,
	/** Once some are kept: to the project's *Reviewed selection*. */
	continueIn: (name: string) => `Continue with the documents kept in “${name}”`,
	modelsMixed: (models: string) =>
		`These answers came from more than one exact model (${models}). A threshold set on one does not carry to the other.`,
	/** The thresholds checked on a sample decided by hand. */
	check: {
		open: 'Check the thresholds on a sample…',
		close: 'Back to every file',
		title: 'Check the thresholds on a sample',
		help: 'Decide a few files yourself, and see how many the thresholds get right. The files are drawn evenly from the lowest answer to the highest, and shown without the model’s answer so that it does not sway you. Nothing is sent.',
		/** Sorted by several questions: what to decide each file for, as the choice *Keep a file
		 * when* has it. */
		together: {
			every: 'Keep a file only if every question should keep it.',
			any: 'Keep a file if at least one question should keep it.'
		},
		size: 'Files to decide',
		files: (n: number) => (n === 1 ? '1 file' : `${n} files`),
		mostWrong: 'Accept at most this share wrong',
		decided: (decided: string, sampled: string, from: string) =>
			`${decided} of ${sampled} decided, drawn from ${from}.`,
		keptAt: (at: string) => `Kept, at or above ${at}`,
		setAsideAt: (at: string) => `Set aside, below ${at}`,
		between: 'Left to check',
		side: (of: string, wrong: number, most: string) =>
			`${wrong === 0 ? 'None' : wrong} of ${of} wrong; among all your files, no more than ${most} are likely to be (95% confidence)`,
		sideNone: 'No file of the sample',
		suggested: (keepAt: string, below: string, wrong: number, check: number) =>
			`Keep at ${keepAt} and set aside below ${below}: on this sample, ${wrong} wrong and ${check} left to check, the fewest for the share you accept.`,
		suggestedSeveral: (thresholds: string, wrong: number, check: number) =>
			`Suggested together (${thresholds}): on this sample, ${wrong} wrong and ${check} left to check, the fewest for the share you accept.`,
		suggestedOne: (n: number, label: string, keepAt: string, below: string) =>
			`${n}. ${label}: keep at ${keepAt}, set aside below ${below}`,
		use: 'Use these thresholds',
		noneSuggested:
			'No thresholds to suggest yet: decide files of both kinds, or accept a larger share of wrong ones.',
		table: 'Every threshold',
		threshold: 'Threshold',
		aboveRight: 'At or above, right',
		aboveWrong: 'At or above, wrong',
		belowRight: 'Below, right',
		belowWrong: 'Below, wrong',
		list: 'Files of the sample',
		colleague: {
			title: 'Compare with a colleague',
			help: 'Export the sample as a blank CSV for a second person to decide without seeing the model’s answers or yours, or export your own decisions. Load their file here to measure agreement (Cohen’s κ) and inspect disagreements. Nothing is sent.',
			exportBlank: 'Export blank sample…',
			exportMine: 'Export my decisions…',
			compare: 'Compare with a colleague’s file…',
			clear: 'Clear',
			exportedBlank: (n: number, file: string) =>
				`Wrote ${n === 1 ? '1 sample file' : `${n} sample files`} (blank) to ${file}.`,
			exportedMine: (n: number, file: string) =>
				`Wrote ${n === 1 ? '1 sample file' : `${n} sample files`} with your decisions to ${file}.`,
			loaded: (file: string) => `Compared with ${file}`,
			noneBoth: (onlyFirst: number, onlySecond: number) =>
				`No sample file was decided by both people (${onlyFirst} only by you, ${onlySecond} only in the file).`,
			summary: (both: string, sampled: string, pct: string, same: string, kappa: string | null) =>
				kappa
					? `${both} of ${sampled} decided by both: ${pct} agreement (${same} of ${both}), Cohen’s κ = ${kappa}.`
					: `${both} of ${sampled} decided by both: ${pct} agreement (${same} of ${both}).`,
			breakdown: (kept: string, aside: string, disagreed: string) =>
				`Both kept: ${kept} · Both set aside: ${aside} · Disagreed: ${disagreed}`,
			oneOnly: (onlyFirst: number, onlySecond: number) =>
				`Decided by one person only: ${onlyFirst} by you, ${onlySecond} in the colleague’s file.`,
			unmatched: (n: number) =>
				n === 1
					? '1 row in the file matched no file of this sample.'
					: `${n} rows in the file matched no file of this sample.`,
			disagreementsTitle: 'Disagreements',
			disagreement: (you: string, colleague: string) => `You: ${you} · Colleague: ${colleague}`,
			onlyDisagreements: 'Show disagreements only'
		}
	},
	apply: 'Apply…',
	applyTitle: 'Keep and set aside these documents?',
	applyBody: (kept: number, aside: number, names: string, count: (n: number) => string) =>
		`In ${names}, ${kept === 1 ? '1 document' : `${count(kept)} documents`} will be tagged Kept and ${aside === 1 ? '1' : count(aside)} Set aside. The files to check keep the decision they have.`,
	applyAfter:
		'You can change any of these tags afterwards on the project’s page. Nothing is sent: the answers are already on this computer. What you decided is kept as a memo on this job in the project.',
	overwriteByHand: 'Also replace the decisions I gave by hand',
	clearCheck: 'Take Keep or Set aside off the files to check',
	applyConfirm: 'Apply',
	cancel: 'Cancel',
	applied: (kept: number, aside: number, left: number) =>
		`${kept} kept and ${aside} set aside.` +
		(left === 1
			? ' One decision you gave by hand was left as it was.'
			: left > 1
				? ` ${left} decisions you gave by hand were left as they were.`
				: ''),

	/** Document review of a quick decision: source beside its questions, answers and probabilities. */
	review: {
		paneLabel: 'Quick decision answers',
		pieceAnswers: (piece: string) => `Answers for ${piece}`,
		wholeDocument: 'Whole document',
		goToPiece: (piece: string) => `Go to ${piece}`,
		comparing: (n: number) => `${n} models compared`,
		openTable: 'Answers table',
		inProject: (names: string) => `Decision in ${names}`,
		detail: (level: string) => `Detail: ${level}`,
		estimateNote: 'Probabilities are the model’s own estimate, not a certainty.',
		noAnswers: 'No quick decision answers for this document yet.'
	}
};
