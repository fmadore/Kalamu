import type { Case } from '../../components/Choose.astro';
import { chapter, page } from '../../paths.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'en', anchor);

export const literature = {
	heading: 'Articles, books and theses, for a literature review',
	lede: 'Ask every publication the same questions, and compare the answers in one table that keeps your Zotero citation keys. Kalamu helps you decide what to read closely. Then it checks that you quote it right.',

	questions: {
		heading: (n: string) => `${n} questions, the same for every text`,
		number: 'Fourteen',
		lede: 'This analysis ships with Kalamu, for history and the social sciences. Each question is a column of your table. Change one, take one out, or write your own.',
		caption: `When a text does not answer a question, the model is told to leave it empty and not to guess. <a href="${guide('ready-made-prompts', 'analysis-summary-publication')}">Read the whole prompt</a>.`
	},

	first: {
		heading: 'What to read first',
		steps: [
			[
				'Put the publications in a project',
				'PDFs, Word or LibreOffice files, or scans that Kalamu reads into text beforehand.'
			],
			[
				'Ask them your question',
				'<b>Which of these speak of my question?</b> Each text comes back relevant, partly relevant, not relevant or unsure, with the reason and the passages that say so, word for word and with their pages.'
			],
			[
				'Decide yourself',
				'<b>Keep</b> it or <b>Set aside</b>. Your decision is recorded apart from the model’s answer, and the whole table can be exported to show how the texts were chosen.'
			],
			[
				'Come back when there are more',
				'Only the publications you have added since are read against your question.'
			]
		]
	},

	zotero: {
		heading: 'With your Zotero library',
		points: [
			[
				'From Zotero',
				`Export a collection as BibTeX, RIS or CSL JSON. Kalamu matches each reference to its PDF and <a href="${guide('describe-sources', 'fill-descriptions-from-zotero')}">fills in</a> authors, date, DOI and citation. What you wrote yourself is kept.`
			],
			[
				'Back to Zotero',
				'The table of answers has a column with each citation key, so every row leads back to its reference.'
			],
			[
				'Nothing to connect',
				'The file is read on your computer. No Zotero account is asked for, and nothing is sent.'
			]
		]
	},

	quotations: {
		heading: 'Do your quotations match?',
		lede: 'Give Kalamu your draft as a Word or LibreOffice file. It looks for each quotation of five words or more in the texts of your project, notes included, and tells you what differs. This happens on your computer, without any model.',
		cited: (n: number) => `p. ${n}`,
		otherPage: (cited: number, found: number) =>
			`The draft says page ${cited}. The words are on page ${found}.`,
		caption: `Four quotations of <a href="${page('newspapers', 'en')}">an article of 1911</a>, with the slips a draft gathers, written for this page and checked by Kalamu. <a href="${guide('search', 'check-your-quotations')}">Checking quotations</a>, in the guide.`
	},

	models: {
		heading: 'Which model to start with',
		lede: 'An article is long to read and short to answer, so even a hundred of them cost little. A longer text, such as a thesis, needs a model that can take it whole.',
		cases: [
			{
				for: 'To begin with',
				models: [
					['gemini-helium', 'The one Kalamu recommends for analyses.'],
					[
						'mistral-large-4-0',
						'Mistral’s flagship, from a European company. Reads very long texts.'
					]
				]
			},
			{
				for: 'Dense arguments, whole books',
				models: [
					['claude-opus-5-6', 'Good on difficult material and on several languages.'],
					['gemini-4-neon', 'Deeper analysis, and very long documents.']
				]
			},
			{
				for: 'Nothing may leave your computer',
				models: [
					['gemma-4-e4b', 'On an ordinary laptop. Reads about 11,000 words at once. 6.1 GB.'],
					['gemma-4-12b', 'Stronger, in several languages. 7.2 GB, with 16 GB of memory.']
				]
			}
		] as Case[],
		free: 'free',
		note: (date: string) =>
			`Price of a hundred articles of 25 pages, all the questions above answered, in US dollars, estimated as Kalamu does before a job from the prices published on ${date}. The cheaper mode halves it, with an answer within a day. <a href="${guide('models')}">Every model and its price</a>.`
	},

	wrong: {
		heading: 'Where to be careful',
		points: [
			[
				'A summary flattens',
				'Use the table to choose and to compare. Before you write about a text, open it: the review sets the answers beside its pages.'
			],
			[
				'What a text leaves unsaid',
				'A model may fill a gap with what such studies usually say. Be wary of a table with no empty cell.'
			],
			[
				'Books and theses',
				'A text too long for the model you chose is named before anything is sent. Choose another model, or split the text by chapter.'
			],
			[
				'Your library’s licences',
				'Some do not allow a publisher’s PDF to be sent to an online model. Read yours, or work with a model on your own computer.'
			]
		]
	},

	guide: 'In the guide'
};
