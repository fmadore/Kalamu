import type { Case } from '../../components/Choose.astro';
import { chapter, page } from '../../paths.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'en', anchor);

export const newspapers = {
	heading: 'Old newspapers, read article by article',
	lede: 'Narrow columns, worn type, a word cut at the end of every other line. Kalamu has a model read each article in its order, online or on your own computer, and sets the text beside the page for you to check.',

	article: {
		heading: 'The text behind the scan is often wrong',
		lede: 'Digitised newspapers often come with a text already made by a machine. This is the one delivered with a page of <i>The Daily Nebraskan</i> of 5 April 1911. Search it for <i>Guilfoil</i>, the man this article is about, and you find nothing.',
		scan: 'A short article printed in one narrow column in 1911, headed “Mumps for smallpox”',
		supplied: 'The text supplied with the scan',
		printed: 'What the page prints',
		caption: (wrong: number) =>
			`In yellow, the ${wrong} places where the text supplied is wrong. The page has a misprint of its own, <i>cotnagious</i>, and Kalamu asks the model to keep it: a transcription is not a correction.`,
		points: [
			[
				'Article by article',
				'The headline, the byline, then the body down its columns; one article is finished before the next begins.'
			],
			[
				'Running text',
				'Lines are joined into paragraphs, and a word cut at the end of a line is put back together: <i>choré-</i> and <i>graphiques</i> become <i>chorégraphiques</i>. You can also keep every line as it stands on the page.'
			],
			[
				'Nothing put right',
				'The spelling of the time and the printer’s mistakes stay. What cannot be read is marked <code>[illegible]</code>, and a doubtful word <code>[Kpémé?]</code>.'
			],
			[
				'The whole page',
				'Captions, boxes, notices and advertisements are read too, in Latin, Arabic and other scripts.'
			],
			[
				'A text you already have',
				`<a href="${guide('correct')}">Correct existing text</a> repairs the one supplied by a library, page by page, with each page’s image beside it if you want, and shows you every change.`
			],
			[
				'Instructions you can read',
				`The <a href="${guide('ready-made-prompts', 'text-extraction-newspaper')}">prompt for newspapers and magazines</a> ships with Kalamu. Change it, or write your own.`
			]
		]
	},

	issue: {
		heading: 'A whole issue as a table of contents',
		lede: 'One model reads each page and lists what is on it. A second, cheaper one puts the pages together into one list, each article with its title, its pages, its authors if you want them and a summary. An article that goes on in another column or on another page is one entry.',
		scan: 'The first page of The Daily Nebraskan, 24 May 1911, with one article marked over two columns',
		page: 'p.',
		entries: (n: number) => `${n} entries in the issue`,
		caption:
			'The first entries of an issue of 24 May 1911, as Kalamu listed them. Choose one to see its article on the page; the yellow was laid by hand for this website. The first title has lost a word: the page says <i>before board</i>. That is what the review is for.',
		after: `Each entry can then become an item of its own, whose pages are read, analysed or exported apart from the rest: <a href="${guide('contents')}">the detailed table of contents</a>, in the guide.`
	},

	steps: {
		heading: 'From a folder of scans to a text you can cite',
		steps: [
			[
				'Add the issues',
				`PDFs, photographs of the pages, or a volume fetched from a library through its <a href="${guide('prepare-files', 'a-volume-from-a-digital-library')}">IIIF address</a>. Kalamu looks at them on your computer first, and warns you of two pages photographed as one, a skewed page or a resolution too low.`
			],
			[
				'Choose what you want',
				'In <b>New job</b>, <b>Extract text</b> gives the whole text and <b>Detailed table of contents</b> the list of articles. For pages in columns, take the prompt <b>Newspaper or magazine</b>.'
			],
			[
				'Try a few pages',
				'<b>Try on 3 pages with two models</b> takes them from different places in the document, not from its cover. You see what each model gives and what it costs, then run the rest without paying for these pages again.'
			],
			[
				'Check',
				`The words two models read differently are in yellow, page after page. A column badly read can be <a href="${guide('review', 'your-own-regions-over-a-scan')}">boxed on the scan</a> and read again on its own. Once you have corrected a few pages, each model has an error rate on your own newspaper.`
			],
			[
				'Take it with you',
				`Word, plain text or Excel; a searchable PDF, ALTO or PAGE XML with models that say where each word stands. <a href="${guide('export')}">All the formats</a>.`
			]
		]
	},

	models: {
		heading: 'Which model to start with',
		lede: 'There is no best model for every newspaper. These are the ones to try first; your own pages decide.',
		cases: [
			{
				for: 'Worn print, close columns',
				models: [
					['gemini-helium', 'The one Kalamu recommends: fast, and good on print and handwriting.'],
					[
						'mistral-ocr-4-1',
						'Made for OCR. It says where the text stands on the page, for a searchable PDF, and takes no instructions.'
					],
					['gemini-4-carbon', 'Google’s strongest, for the pages the others misread.']
				]
			},
			{
				for: 'Clean print, in quantity',
				models: [
					['gemini-3.5-flash-lite', 'The cheapest Gemini.'],
					['claude-haiku-5-5', 'The cheapest Claude.']
				]
			},
			{
				for: 'Nothing may leave your computer',
				models: ['lightonocr-3-1b', 'lightonocr-3-4b', 'tesseract-5']
			},
			{
				for: 'Arabic, Urdu, African languages',
				models: ['nuqta-ocr-0.8b', 'urdu-nastaliq-2b', 'soma-1x-lite']
			}
		] as Case[],
		free: 'free',
		note: (date: string) =>
			`Price of a hundred newspaper pages, in US dollars, estimated as Kalamu does before a job from the prices published on ${date}. The cheaper mode halves it for these models, with an answer within a day. <a href="${guide('models')}">Every model and its price</a>.`
	},

	wrong: {
		heading: 'What goes wrong, and how you find out',
		points: [
			[
				'Columns read across',
				'On a crowded page a model can pass from one article to its neighbour. The text then stops making sense in the middle of a sentence. Box the article on the scan and have it read alone.'
			],
			[
				'A likely word in place of a worn one',
				'A model writes good sentences, even where the ink is gone. Compare two of them on a sample: where they differ, at least one is wrong.'
			],
			[
				'An article cut in two',
				'When an article runs on over several pages, check that its entry has them all. The review shows each entry beside its first page.'
			],
			[
				'A page that failed',
				'It is marked, with the reason, and only the pages that failed are sent again.'
			]
		]
	},

	then: {
		heading: 'Once the pages are read',
		points: [
			[
				'Search the whole run',
				`By word, with the words around it and how often it occurs year by year, or by meaning. <a href="${page('home', 'en')}#corpus">An example</a>`
			],
			[
				'Reprints',
				'The article or the communiqué that several papers printed, set side by side with what each one changed.'
			],
			['People and places', 'Listed from every article, their spellings gathered into one entry.'],
			[
				'Your question, asked of everything',
				'<i>Which of these speak of my question?</i> rates each document, with its reasons and the passages it rests on. You keep it or set it aside.'
			],
			[
				'Another language',
				'Translate the articles you need, with a glossary for the terms that matter to you.'
			],
			[
				'Quotations',
				`Every quotation of your draft <a href="${page('literature', 'en')}#quotations">checked against the pages</a> before you send it.`
			]
		]
	},

	guide: 'In the guide'
};
