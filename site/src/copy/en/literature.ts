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

	passages: {
		heading: 'Answers with the words they rest on',
		lede: 'A summary can credit an article with surveys it only discusses, or an author with someone else’s finding. A second analysis, <b>Evidence for a literature review</b>, sets each answer beside the passages it rests on. Kalamu checks that the words are in the text. Whether they support the answer is for you to judge.',
		answer: 'What the model answers',
		passage: 'What the text says',
		page: (n: number) => `Page ${n}`,
		caption: `An article invented for this page, with the two mistakes a summary hides best, corrected here in blue. An answer that no words of the text show is set apart. You can ask <a href="${guide('analyse', 'answers-with-the-passages-that-show-them')}">your own questions</a> this way.`
	},

	first: {
		heading: 'What to read first',
		steps: [
			[
				'Put the publications in a project',
				'PDFs, Word, LibreOffice, RTF, EPUB or HTML files, or scans that Kalamu reads into text beforehand.'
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

	compare: {
		heading: 'The ones you keep, side by side',
		lede: 'The publications you kept go to your analysis together. A table then sets their answers next to one another. Opening it sends nothing.',
		alt: 'The comparison table: a row for each publication, and one answer opened. The authors read the registers of two mosques, and only mention the archives of a ministry. Each source has its passage and its page.',
		points: [
			[
				'Used, or only mentioned',
				'Ask for the works whose authors went to the archives. Those that only cite them are left out.'
			],
			[
				'From an answer to its words',
				'Open an answer to read its passages. One more click shows them in the text, where you correct what is wrong.'
			],
			[
				'A gap is not a finding',
				'A page missing from a scan, a text not read yet, a question left unanswered: each is marked as what it is.'
			],
			[
				'Your own tables',
				`The comparison and its passages go to Excel, with your citation keys. <a href="${guide('projects', 'compare-documents-side-by-side')}">Comparing documents</a>, in the guide.`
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
				'The works they cite',
				`A model reads the <a href="${guide('references')}">bibliography</a> of a publication, and you check each reference beside its page. The list then opens in Zotero.`
			],
			[
				'Nothing to connect',
				'Kalamu and Zotero exchange files on your computer. No Zotero account is asked for.'
			]
		]
	},

	quotations: {
		heading: 'Do your quotations match?',
		lede: 'Give Kalamu your draft as a Word, LibreOffice or RTF file. It looks for each quotation of five words or more in the texts of your project, notes included, and tells you what differs. This happens on your computer, without any model.',
		cited: (n: number) => `p. ${n}`,
		otherPage: (cited: number, found: number) =>
			`The draft says page ${cited}. The words are on page ${found}.`,
		caption: `Four quotations of <a href="${page('newspapers', 'en')}">an article of 1911</a>, with the slips a draft gathers, written for this page and checked by Kalamu. <a href="${guide('search', 'check-your-quotations')}">Checking quotations</a>, in the guide.`
	},

	models: {
		heading: 'Which model to start with',
		lede: 'An article is long to read and short to answer, so even a hundred of them cost little. For the fourteen questions, a longer text such as a thesis needs a model that can take it whole. An analysis with passages reads it in parts.',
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
				'Asked about a whole book, a model keeps the main lines, and what is said once may be missing. Split it by chapter, or ask for passages.'
			],
			[
				'Your library’s licences',
				'Some do not allow a publisher’s PDF to be sent to an online model. Read yours, or work with a model on your own computer.'
			]
		]
	},

	guide: 'In the guide'
};
