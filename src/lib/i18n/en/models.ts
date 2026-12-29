// The English interface: which model read a project's documents with the fewest errors (#588).
// Assembled with the other parts in `index.ts`.

/** Pages, or parts of a recording. */
const count = (n: number, parts: boolean) =>
	`${n} ${parts ? (n === 1 ? 'part' : 'parts') : n === 1 ? 'page' : 'pages'}`;
/** The same after "on": "the page", "the 24 pages". */
const the = (n: number, parts: boolean) =>
	n === 1 ? (parts ? 'the part' : 'the page') : `the ${count(n, parts)}`;

export const models = {
	/** The section of a project, and its heading. */
	title: 'Models',
	lede: 'Which model read these documents with the fewest errors, counted on the pages you corrected or marked as reviewed; errors you did not catch are not counted. A rate depends on the pages as much as on the model, so two models compare only on the pages both read. Nothing is sent and no model is asked anything.',
	loading: 'Counting the errors…',
	empty: 'No model has read text from these documents yet.',

	/** The answer over a table; `{fewer}` and `{more}` are the two models' names. */
	fewer: (
		n: number,
		parts: boolean,
		own: { characters: string; words: string },
		other: { characters: string; words: string }
	) =>
		`On ${the(n, parts)} both read, {fewer} made fewer errors than {more}: ${own.characters} of characters and ${own.words} of words wrong, against ${other.characters} and ${other.words}.`,
	even: (n: number, parts: boolean, own: { characters: string; words: string }) =>
		`On ${the(n, parts)} both read, {fewer} and {more} made as many errors: ${own.characters} of characters and ${own.words} of words wrong.`,
	/** After it, when they are too few. */
	tooFew: (enough: number, parts: boolean) =>
		`That is too few to go by: with fewer than ${count(enough, parts)}, one hard to read decides. Check more of those both read.`,
	/** Two models or more, none of which read the same checked pages. */
	apart:
		'These models read different pages, so their rates cannot be set side by side: one may have had the easier ones.',
	alone: 'Only one model read pages you checked, so there is nothing to compare it with yet.',
	unchecked:
		'None of what these models read was corrected or marked as reviewed, so there are no errors to count yet.',
	/** What to do about it; `button` is a job's own. */
	compare: (button: string) =>
		`To have a second model read the same pages, open a finished job and choose “${button}”.`,

	/** Which of the other models the last column sets each beside. */
	compareWith: 'Compare with',
	columns: {
		model: 'Model',
		checked: (parts: boolean): string => (parts ? 'Parts checked' : 'Pages checked'),
		characters: 'Characters wrong',
		words: 'Words wrong',
		cost: (hour: boolean): string => (hour ? 'Cost an hour' : 'Cost a page'),
		used: 'Last used',
		beside: (model: string, parts: boolean) => `Same ${parts ? 'parts' : 'pages'} as ${model}`
	},
	/** Beside a model's name. */
	ahead: 'Ahead',
	/** Beside how many were checked. */
	few: (parts: boolean): string => (parts ? 'Few parts' : 'Few pages'),
	unscored: (n: number) => `${n} not compared`,
	/** One model's characters wrong, then the other's, on the same pages. */
	against: (own: string, other: string) => `${own} against ${other}`,
	on: (n: number, parts: boolean) => `of characters, on ${count(n, parts)}`,
	noneShared: (parts: boolean): string => (parts ? 'No part in common' : 'No page in common'),
	/** A model on this computer, and one whose price Kalamu does not know. */
	free: 'Nothing to pay',
	notPriced: 'Not known',
	/** The job a model was last used in, on its date. */
	openJob: (day: string, job: string) => `${day}: open “${job}”`,

	/** What a model was asked with, under its name. */
	wordingOf: (day: string) => `as worded from ${day}`,
	options: {
		temperature: (value: string) => `Temperature ${value}`,
		severalPages: 'Several pages a call',
		withPage: 'With each page’s image',
		namesGiven: 'Names given',
		speakers: 'Speakers labelled',
		timestamps: 'Timestamps'
	},

	/** Under a table. */
	aheadNote: (enough: number, parts: boolean) =>
		`Ahead: on ${count(enough, parts)} or more that it and another model both read, none made fewer errors.`,
	fewNote: (enough: number, parts: boolean) =>
		`${parts ? 'Few parts' : 'Few pages'}: fewer than ${enough} checked, so one hard to read weighs heavily in the rates.`,
	unscoredNote:
		'Not compared: parts of a recording you checked in a job that cut it at other places.',

	export: 'Export the table…',
	file: (name: string) => `models - ${name}`,
	exported: 'Exported.'
};
