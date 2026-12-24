// The guide's reference pages, made from the app's own data rather than written by hand: a model
// added to the catalogue, a shortcut or a word of the glossary is on the site at its next build.

import { french } from '../copy/french.ts';
import type { Language } from '../paths.ts';

export type ReferenceSlug = 'models' | 'glossary' | 'shortcuts' | 'ready-made-prompts';

interface Reference {
	title: string;
	nav?: string;
	lede: string;
	description: string;
	/** The files it is made from, which date it. */
	sources: string[];
}

const SOURCES: Record<ReferenceSlug, Record<Language, string[]>> = {
	models: {
		en: ['crates/catalog/catalog.json'],
		fr: ['crates/catalog/catalog.json']
	},
	glossary: {
		en: ['src/lib/i18n/en/help.ts'],
		fr: ['src/lib/i18n/fr/help.ts']
	},
	shortcuts: {
		en: ['src/lib/glossary.ts', 'src/lib/i18n/en/help.ts'],
		fr: ['src/lib/glossary.ts', 'src/lib/i18n/fr/help.ts']
	},
	'ready-made-prompts': {
		en: ['crates/prompts/defaults'],
		fr: ['src/lib/i18n/prompts/fr', 'crates/prompts/defaults']
	}
};

type Words = Record<ReferenceSlug, Omit<Reference, 'sources'>>;

const words: Record<Language, Words> = {
	en: {
		models: {
			title: 'Models and what they cost',
			nav: 'Models and prices',
			lede: 'Every model Kalamu offers, what it is good for, and about what it charges for the same hundred pages or the same hour.',
			description:
				'Prices of the AI models Kalamu offers for OCR, transcription and analysis, per 100 pages and per hour, and the free models that run on your own computer.'
		},
		glossary: {
			title: 'Glossary',
			lede: 'The words these tools use, in plain language.',
			description:
				'OCR, HTR, LLM, token, prompt, hallucination, character error rate, embeddings, ground truth: the words of AI transcription explained for historians.'
		},
		shortcuts: {
			title: 'Keyboard shortcuts',
			lede: 'By where they work, for Windows and Linux and for the Mac.',
			description:
				'Every keyboard shortcut of Kalamu on Windows, Linux and macOS: reviewing a page, stepping through differences, searching, zooming on a scan.'
		},
		'ready-made-prompts': {
			title: 'The prompts Kalamu ships',
			nav: 'Ready-made prompts',
			lede: 'Exactly what a model is told, word for word, when you choose one of the prompts that come with Kalamu.',
			description:
				'The full text of the prompts Kalamu sends for printed pages, handwriting, newspapers, interviews, registers, tables of contents, corrections and translations.'
		}
	},
	fr: french({
		models: {
			title: 'Les modèles et ce qu’ils coûtent',
			nav: 'Modèles et tarifs',
			lede: 'Chaque modèle que propose Kalamu, ce pour quoi il est bon, et ce qu’il demande à peu près pour les mêmes cent pages ou la même heure.',
			description:
				'Les prix des modèles d’IA que propose Kalamu pour l’OCR, la transcription et l’analyse, pour 100 pages ou une heure, et les modèles gratuits sur votre ordinateur.'
		},
		glossary: {
			title: 'Glossaire',
			lede: 'Les mots de ces outils, en langage courant.',
			description:
				'OCR, HTR, LLM, token, prompt, hallucination, taux d’erreur, vérité terrain, plongements : les mots de la transcription par IA expliqués aux historiens.'
		},
		shortcuts: {
			title: 'Raccourcis clavier',
			lede: 'Par endroit où ils agissent, pour Windows et Linux et pour le Mac.',
			description:
				'Tous les raccourcis clavier de Kalamu sous Windows, Linux et macOS : relire une page, passer d’une différence à l’autre, chercher, zoomer sur un scan.'
		},
		'ready-made-prompts': {
			title: 'Les prompts fournis avec Kalamu',
			nav: 'Prompts fournis',
			lede: 'Exactement ce qui est demandé à un modèle, mot pour mot, quand vous choisissez l’un des prompts fournis avec Kalamu.',
			description:
				'Le texte complet des prompts de Kalamu pour l’imprimé, l’écriture manuscrite, les journaux, les entretiens, les registres, les tables des matières et la traduction.'
		}
	})
};

export function reference(language: Language): Record<ReferenceSlug, Reference> {
	const pages = Object.entries(words[language]) as [ReferenceSlug, Words[ReferenceSlug]][];
	return Object.fromEntries(
		pages.map(([slug, page]) => [slug, { ...page, sources: SOURCES[slug][language] }])
	) as Record<ReferenceSlug, Reference>;
}
