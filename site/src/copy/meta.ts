// What a search engine and a shared link show of each page outside the guide, whose chapters carry
// their own in docs/guide/. Titles fit in about 60 characters, descriptions in about 155.

import type { Language, PageName } from '../paths.ts';
import { french } from './french.ts';

interface Meta {
	/** The whole title in a browser's tab and in search results. */
	title: string;
	/** The page's name in a social card and in the trail of a search result. */
	name: string;
	description: string;
}

type Metas = Record<Exclude<PageName, 'guide'>, Meta>;

const en: Metas = {
	home: {
		title: 'Kalamu: free app to read archives and transcribe interviews',
		name: 'Read archives, transcribe interviews, and check every line against its source',
		description:
			'Free desktop app for Windows, Mac and Linux. It reads handwriting and print, transcribes recordings, and sets every line beside its source for you to check.'
	},
	features: {
		title: 'Features: OCR, HTR, transcription and analysis · Kalamu',
		name: 'What Kalamu does',
		description:
			'Everything Kalamu does: read handwriting, print and newspapers, transcribe recordings, analyse, translate, compare models, search a collection, export and cite.'
	},
	download: {
		title: 'Download Kalamu for Windows, Mac and Linux',
		name: 'Download Kalamu',
		description:
			'Free download for Windows 11, macOS 14 on Apple silicon, Ubuntu, Debian and other Linux systems, from a store, a package manager or an installer.'
	},
	about: {
		title: 'About Kalamu, its licence and how to cite it',
		name: 'About Kalamu',
		description:
			'Who makes Kalamu and why, its open-source licence, how to cite the software and a text made with it, and what this website records about you: nothing.'
	},
	handwriting: {
		title: 'Transcribe handwritten documents with AI (HTR) · Kalamu',
		name: 'Read handwritten documents',
		description:
			'Transcribe letters, diaries and registers in many languages, with cloud models or offline. Compare two readings and check each line against the scan.'
	},
	newspapers: {
		title: 'OCR for old newspapers and magazines · Kalamu',
		name: 'Read newspapers and magazines',
		description:
			'Turn scanned newspapers and magazines into text article by article, then into a table of contents with pages and summaries. Free app, cloud or offline.'
	},
	interviews: {
		title: 'Transcribe and analyse research interviews · Kalamu',
		name: 'Transcribe and analyse interviews',
		description:
			'Transcribe interviews with speakers and times, offline if they are confidential, check them against the sound, and draw out themes with exact quotations.'
	},
	literature: {
		title: 'Read articles and books for a literature review · Kalamu',
		name: 'Read the scholarly literature',
		description:
			'Ask the same questions of every article or thesis: argument, method, sources, findings. Get one table, keep your Zotero references, check each answer.'
	}
};

const fr: Metas = french({
	home: {
		title: 'Kalamu : lire des archives et transcrire des entretiens',
		name: 'Lisez des archives, transcrivez des entretiens et vérifiez chaque ligne face à sa source',
		description:
			'Application gratuite pour Windows, Mac et Linux : elle lit manuscrits et imprimés, transcrit les enregistrements et place chaque ligne face à sa source.'
	},
	features: {
		title: 'Fonctions : OCR, HTR, transcription, analyse · Kalamu',
		name: 'Ce que fait Kalamu',
		description:
			'Tout ce que fait Kalamu : lire manuscrits, imprimés et journaux, transcrire, analyser, traduire, comparer des modèles, chercher dans un fonds, exporter et citer.'
	},
	download: {
		title: 'Télécharger Kalamu pour Windows, Mac et Linux',
		name: 'Télécharger Kalamu',
		description:
			'Gratuit pour Windows 11, macOS 14 sur puce Apple, Ubuntu, Debian et d’autres systèmes Linux, depuis un store, un gestionnaire de paquets ou un installateur.'
	},
	about: {
		title: 'À propos de Kalamu, sa licence et comment le citer',
		name: 'À propos de Kalamu',
		description:
			'Qui développe Kalamu et pourquoi, sa licence libre, comment citer le logiciel et un texte qu’il a produit, et ce que ce site retient de vous : rien.'
	},
	handwriting: {
		title: 'Transcrire des manuscrits avec l’IA (HTR) · Kalamu',
		name: 'Lire des documents manuscrits',
		description:
			'Transcrire lettres, journaux intimes et registres dans de nombreuses langues, en ligne ou hors ligne, comparer deux lectures et vérifier face au scan.'
	},
	newspapers: {
		title: 'OCR de journaux et magazines anciens · Kalamu',
		name: 'Lire des journaux et des magazines',
		description:
			'Des journaux et magazines numérisés mis en texte article par article, puis en table des matières avec pages et résumés. Gratuit, en ligne ou hors ligne.'
	},
	interviews: {
		title: 'Transcrire et analyser des entretiens · Kalamu',
		name: 'Transcrire et analyser des entretiens',
		description:
			'Des entretiens transcrits avec qui parle et quand, hors ligne s’ils sont confidentiels, vérifiés à l’écoute, puis analysés avec des citations exactes.'
	},
	literature: {
		title: 'Lire articles et livres pour un état de l’art · Kalamu',
		name: 'Lire la littérature scientifique',
		description:
			'Posez les mêmes questions à chaque article ou thèse : argument, méthode, sources, résultats. Un seul tableau, vos références Zotero, chaque réponse à vérifier.'
	}
});

export const meta: Record<Language, Metas> = { en, fr };
