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
	detailHint:
		'How finely each picture or PDF page is read. A higher level reads finer detail and costs more.',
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
	exportFormat: 'Format',
	exportButton: 'Export…',
	exported: (n: number) => (n === 1 ? '1 file written.' : `${n} files written.`)
};
