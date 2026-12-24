import { DOI } from '../../data/doi.ts';
import { chapter, ENGLISH_ONLY } from '../../paths.ts';
import { AUTHOR, ISSUES, REPOSITORY, SUPPORT } from '../../site.ts';
import type { Row } from '../row.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'en', anchor);

export const about = {
	heading: 'About Kalamu',
	lede: '<i lang="sw">Kalamu</i> is Swahili for pen, from the Arabic <i lang="ar-Latn">qalam</i>. It is a free desktop app that reads documents and recordings for research, and lets you check what it read.',
	toCite: 'How to cite it',

	author: {
		heading: 'Who makes it',
		text: [
			`Kalamu is developed by <a href="${AUTHOR.url}">${AUTHOR.name}</a> (<a href="${AUTHOR.orcid}">ORCID</a>), of the University of Bayreuth, as an independent project.`,
			'It is made for historians and social scientists with scans, recordings or texts to work through. Using it takes no programming.',
			'Two things guide it. The source is always beside the text, because a model can be fluent and wrong. And what a model wrote is kept as it was, beside what you corrected, so that anyone can tell one from the other.',
			`It is free, and every feature stays free. If Kalamu is useful to your work, you can <a href="${SUPPORT}">support its development</a>.`
		]
	},

	cite: {
		heading: 'Citing Kalamu',
		before: 'Cite the version you used. <b>Settings › About</b> shows it, with the DOI.',
		reference: (version: string, year: number) =>
			`Madore, F. (${year}). <i>Kalamu</i> (Version ${version}) [Computer software]. https://doi.org/${DOI}`,
		after: `This DOI stands for every version. Its <a href="https://doi.org/${DOI}">page on Zenodo</a> lists the DOI of each one.`
	},

	method: {
		heading: 'Citing a text made with it',
		before: 'Name the model, and say how many pages you checked. For example:',
		sentence:
			'The pages were transcribed with [model] ([provider], [month and year]) using Kalamu [version], with the prompt given in the appendix. [N] pages of [M] were checked against the scans and corrected by the author; the uncorrected and corrected texts are both preserved.',
		after: `Every export comes with these details in a file, <code>provenance.json</code>. The model, the settings and the full prompts can also be exported as a document, for the appendix: <a href="${guide('export', 'citing-your-method')}">Citing your method</a>.`
	},

	licence: {
		heading: 'Licence',
		text: [
			`Kalamu is open source, under the <a href="${REPOSITORY}/blob/main/LICENSE">MIT licence</a>: you may use it, change it and share it, for any purpose. The code is <a href="${REPOSITORY}">on GitHub</a>.`,
			`The models have terms of their own. For an online model, they are its provider’s. For one you download, the <a href="${guide('models', 'on-this-computer')}">list of models</a> names the licence.`
		]
	},

	help: {
		heading: 'Problems and contributions',
		rows: [
			[
				'Something goes wrong',
				`<a href="${guide('help')}">Help</a> covers the usual cases. For anything else, <a href="${ISSUES}">open an issue</a> on GitHub.`
			],
			[
				'A model wrote something harmful',
				`<a href="${REPOSITORY}/issues/new?template=output.yml">Report it</a>, so that others can be warned. A misreading needs no report: correct it in the review.`
			],
			[
				'A security flaw',
				`<a href="${REPOSITORY}/security/advisories/new">Report it privately</a>, on GitHub.`
			],
			[
				'You would like to help',
				`A translation, a prompt or an account of how Kalamu did on your own archive is welcome. <a href="${REPOSITORY}/blob/main/CONTRIBUTING.md">How to contribute</a>`
			]
		] as Row[]
	},

	sources: {
		heading: 'The documents on this site',
		lede: 'The readings shown are what models answered in Kalamu, mistakes included.',
		rows: [
			[
				'The report of 1755',
				'On the wreck of the <i>Dodington</i>. Bibliothèque nationale de France, <a href="https://gallica.bnf.fr/ark:/12148/btv1b53168804x">btv1b53168804x</a>. Public domain.'
			],
			[
				'The newspaper of 1911',
				'<i>The Daily Nebraskan</i>, Lincoln. Library of Congress, Chronicling America, <a href="https://www.loc.gov/item/sn96080312/">sn96080312</a>, through the University of Nebraska–Lincoln. Public domain.'
			],
			['The interview', 'Invented for Kalamu, and read by two synthetic voices. CC0.'],
			[
				'The typefaces',
				'Instrument Sans, Source Serif 4 and IBM Plex Mono, under the <a href="/fonts.txt">SIL Open Font License</a>.'
			]
		] as Row[]
	},

	site: {
		heading: 'What this site records',
		text: [
			'The pages set no cookies, count no visits and load nothing from another company. The search runs in your browser.',
			'GitHub, which hosts them, <a href="https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages#data-collection">logs visitors’ IP addresses</a> for security.',
			`What the app sends, and to whom, is in its <a href="${ENGLISH_ONLY.privacy}">privacy policy</a>.`
		]
	}
};
