import type { Case } from '../../components/Choose.astro';
import { chapter } from '../../paths.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'en', anchor);

export const handwriting = {
	heading: 'Handwritten documents, transcribed and checked',
	lede: 'Letters, registers, diaries, petitions, manuscripts in Arabic script. No model has to be trained on the hand first: you start with your own pages, online or on your own computer, and Kalamu shows you where to doubt what it reads.',

	collation: {
		heading: 'Two readings, seven differences',
		lede: 'One model read this page of 1755 twice, on two days. Its readings agree except in seven places. Four come down to a letter or a sign, two to a word. One changes where the ship went down.',
		place: 'On the page',
		first: 'First reading',
		second: 'Second reading',
		what: 'What differs',
		scan: (n: number) => `Place ${n} on the page, its words under a highlighter`,
		differences: [
			'The word.',
			'The word.',
			'One letter.',
			'The latitude. Neither is right.',
			'Two dots over the <i>u</i>.',
			'An apostrophe.',
			'A capital.'
		],
		page: 'The page has',
		caption:
			'A report on the wreck of the <i>Dodington</i>, 1755 (Bibliothèque nationale de France). Neither reading gave any sign of doubt. Kalamu finds the places where two models differ and takes you from one to the next; you decide, and your correction is kept apart from what each model wrote.'
	},

	marks: {
		heading: 'What is written, and nothing else',
		lede: `Kalamu tells the model to keep the writer’s spelling, abbreviations and mistakes, and to mark what it cannot read instead of guessing. These are the signs it asks for. <a href="${guide('ready-made-prompts', 'text-extraction-handwritten')}">Read the whole prompt</a>, or change it.`,
		marks: [
			['[Kankan?]', 'A word read with doubt'],
			['[illegible]', 'A word or a passage that cannot be read'],
			['[struck through: …]', 'Words crossed out that can still be read'],
			['[margin: …]', 'A note beside the text'],
			['[stamp: …]  [seal: …]', 'A stamp or a seal of the document’s own time'],
			['[BLANK PAGE]', 'A page with no writing on it']
		],
		points: [
			[
				'Each passage in its script',
				'A phrase in Arabic inside a letter in French stays in Arabic. Ajami keeps its extra letters, and vowel marks appear only where the writer put them.'
			],
			[
				'Additions in their place',
				'A word added above the line or in the margin goes where the writer’s mark sends it.'
			],
			[
				'Lines or paragraphs',
				'As on the page, to check against the scan and to cite a line. Joined together, to read and to search.'
			]
		]
	},

	steps: {
		heading: 'From photographs to a transcription',
		steps: [
			[
				'Bring in your photographs',
				`A folder of photographs can be read as the pages of one document. <a href="${guide('prepare-files')}">Turn, crop or split them</a> in Kalamu; the originals are never changed. When two photographs look like the same page, or one is blurred, it shows them to you side by side.`
			],
			[
				'Name the folios',
				'Write <i>f. 12v</i> beside the first page, and Kalamu numbers those after it, recto and verso. The names follow the text into every file.'
			],
			[
				'Choose the prompt',
				'<b>Handwritten document or manuscript</b> suits most hands. Duplicate it to add what you know: the language, the years, names that keep coming back.'
			],
			[
				'Try three pages, with two models',
				'Three pages, spread through the document, show you which model reads this hand better, and what the rest will cost.'
			],
			[
				'Check against the ink',
				`Start with the places where the models differ, then read the rest. Correct in the text, or <a href="${guide('review', 'your-own-regions-over-a-scan')}">box a passage on the scan</a> and have it read again alone.`
			]
		]
	},

	models: {
		heading: 'Which model to start with',
		lede: 'Handwriting is where models differ most, and where the strongest are worth their price. Try two on your own pages before you choose.',
		cases: [
			{
				for: 'A hand that is hard to read',
				models: [
					['gemini-4-carbon', 'Google’s strongest, on difficult hands and damaged pages.'],
					[
						'claude-fable-5-2',
						'Anthropic’s strongest. A good second reading beside another company’s.'
					]
				]
			},
			{
				for: 'A clear hand, many pages',
				models: [
					['gemini-helium', 'The one Kalamu recommends to begin with.'],
					['claude-opus-5-6', 'Good on several languages in one document.']
				]
			},
			{
				for: 'Nothing may leave your computer',
				models: [
					[
						'lightonocr-3-4b',
						'Historical handwriting in European languages. 4.8 GB, with 16 GB of memory.'
					],
					[
						'soma-1x-lite',
						'Hausa, Yoruba, Wolof, Swahili, Lingala and other African languages. 2.7 GB.'
					],
					[
						'german-handwriting-1b',
						'Letters, minutes and registers in German, mostly of the 19th century. 1.5 GB.'
					]
				]
			}
		] as Case[],
		free: 'free',
		note: (date: string) =>
			`Price of a hundred pages, in US dollars, estimated as Kalamu does before a job from the prices published on ${date}. The cheaper mode halves it, with an answer within a day. On your own computer, expect more mistakes: on two pages of Swiss minutes, the German model had 16% and 31% of the characters wrong. For manuscripts in Arabic script, prefer an online model. <a href="${guide('offline', 'models-for-one-script')}">What Kalamu’s own tests showed</a>.`
	},

	wrong: {
		heading: 'Where to be careful',
		points: [
			[
				'Figures, dates and names',
				'The rest of the sentence helps a model with a verb, not with a number or a surname. Check every one you mean to cite.'
			],
			[
				'A fluent mistake',
				'A wrong word often makes a good sentence. Reading the text alone will not show it; reading it beside the page will.'
			],
			[
				'A line left out',
				'Choose <b>As on the page</b> under <b>Line breaks</b>. Every line of ink then has its line of text, and a missing one shows.'
			],
			[
				'Spelling put right',
				'A model may modernise in spite of its instructions. Look at a few words you know the writer spells in their own way.'
			]
		]
	},

	then: {
		heading: 'What you can do with the text',
		points: [
			[
				'An edition',
				'TEI XML with its pages, paragraphs and lines. The signs above become gaps and unclear readings; names and dates are left for you to encode.'
			],
			[
				'A table',
				`A register or a list, <a href="${guide('analyse', 'a-register-or-a-directory-as-a-table')}">one row per entry</a>, in the columns you choose.`
			],
			['A translation', 'Page by page beside the original, with your own glossary.'],
			[
				'A project',
				'With its archive, its shelfmark and its date, searched with everything else you have read.'
			],
			[
				'A method you can state',
				'The model, the prompt, the date and what you corrected, in a file beside each result.'
			],
			['A Word file', 'To read, to share, or to go on writing in.']
		]
	},

	guide: 'In the guide'
};
