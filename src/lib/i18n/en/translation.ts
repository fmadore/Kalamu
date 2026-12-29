// The English interface: a translation looked at beside its original (#679), above it in the
// review and on the job's page. Assembled with the other parts in `index.ts`.

/** What a passage is to be read again for. */
const about = {
	paragraphs: (n: number) =>
		n === 1
			? 'A paragraph that nothing seems to translate'
			: `${n} paragraphs that nothing seems to translate`,
	/** `instead`: the numbers the translation has there and the original does not. */
	number: (written: string, instead: string | null) =>
		instead
			? `${written} is not in the translation, which has ${instead} there`
			: `${written} is not in the translation`,
	term: (written: string, translation: string) =>
		`The glossary has ${translation} for ${written}, which the translation does not use`,
	length: (percent: number) =>
		percent === 0
			? 'The translation is empty'
			: `The page is ${percent}% as long as usual here: a part may be missing, or said twice`
};

export const translation = {
	about,
	/** Over the list, for the page shown. */
	title: (n: number) => (n === 1 ? '1 passage to read again' : `${n} passages to read again`),
	none: 'Nothing left to read again on this page',
	hint: 'What is not listed may still be wrong.',
	show: 'Show it in both texts',
	right: 'It is right',
	rightHint:
		'The translation is right here: the passage is no longer listed. Nothing else changes.',
	/** Of those found right, listed on request, and taken back one by one. */
	foundRight: (n: number) => `${n} found right`,
	again: 'Look at it again',
	/** To the next page of the document that has some: `page` is its name. */
	next: (page: string) => `Next: ${page}`,
	nextHint: 'The next page of this document with a passage to read again',

	job: {
		title: 'Against the original',
		toLookAt: (passages: number, pages: number) =>
			`${passages === 1 ? '1 passage' : `${passages} passages`} to read again, on ${
				pages === 1 ? '1 page or part' : `${pages} pages or parts`
			}`,
		none: (n: number) =>
			`Nothing to read again on ${n === 1 ? 'the page or part' : `the ${n} pages or parts`} compared`,
		look: 'Read them',
		foundRight: (n: number) => `${n} found right`,
		notCompared: (n: number) =>
			n === 1
				? '1 page or part not compared: its original cannot be read, or has changed'
				: `${n} pages or parts not compared: their originals cannot be read, or have changed`,
		hint: 'Each page is compared with its original on this computer: its paragraphs, its numbers, the glossary’s terms and its length. A passage that is not listed may still be wrong. Nothing is sent.',
		save: 'Save the report…',
		saved: 'The report was saved as JSON, with an Excel spreadsheet and a CSV beside it.',
		/** The file's name, offered in the save dialog. */
		fileName: (job: string) => `${job} translation report`
	}
};
