// The words around every page: the header, the search, the footer.

import type { Language } from '../paths.ts';
import { french } from './french.ts';

const en = {
	locale: 'en_GB',
	skip: 'Skip to the content',
	home: 'Kalamu, home page',
	site: 'Site',
	features: 'Features',
	guide: 'Guide',
	download: 'Download',
	otherLanguage: 'Français',
	otherLanguageTitle: 'Lire cette page en français',
	search: {
		button: 'Search',
		title: 'Search the guide and the site',
		placeholder: 'A word, or a few',
		close: 'Close the search',
		none: 'No page speaks of “%”.',
		one: '1 page',
		many: '% pages',
		failed: 'The search could not be loaded. Check your connection and try again.'
	},
	footer: {
		title: 'All parts of the site',
		kalamu: 'Kalamu',
		releases: 'Release notes',
		about: 'About and citing',
		sources: 'For your sources',
		handwriting: 'Handwritten documents',
		newspapers: 'Newspapers and magazines',
		interviews: 'Interviews',
		literature: 'Scholarly literature',
		guide: 'Guide',
		project: 'Project',
		code: 'Source code',
		issues: 'Report a problem',
		privacy: 'Privacy policy',
		support: 'Support development',
		licence: [
			'Kalamu is free and open source under the MIT licence, developed by',
			'(University of Bayreuth) as an independent project. Supporting development is optional and does not unlock additional features.'
		],
		marks:
			'Google Gemini and YouTube are trademarks of Google LLC; OpenAI is a trademark of OpenAI OpCo, LLC; Claude is a trademark of Anthropic, PBC; Mistral AI is a trademark of Mistral AI. Kalamu is not affiliated with or endorsed by any of them.',
		/** Where a French page leads to one written in English. */
		inEnglish: ''
	}
};

type Chrome = typeof en;

const fr: Chrome = french({
	locale: 'fr_FR',
	skip: 'Aller au contenu',
	home: 'Kalamu, page d’accueil',
	site: 'Site',
	features: 'Fonctions',
	guide: 'Guide',
	download: 'Télécharger',
	otherLanguage: 'English',
	otherLanguageTitle: 'Read this page in English',
	search: {
		button: 'Rechercher',
		title: 'Rechercher dans le guide et le site',
		placeholder: 'Un mot ou quelques-uns',
		close: 'Fermer la recherche',
		none: 'Aucune page ne parle de « % ».',
		one: '1 page',
		many: '% pages',
		failed: 'La recherche n’a pas pu être chargée. Vérifiez votre connexion et réessayez.'
	},
	footer: {
		title: 'Toutes les parties du site',
		kalamu: 'Kalamu',
		releases: 'Notes de version',
		about: 'À propos et citation',
		sources: 'Pour vos sources',
		handwriting: 'Documents manuscrits',
		newspapers: 'Journaux et magazines',
		interviews: 'Entretiens',
		literature: 'Littérature scientifique',
		guide: 'Guide',
		project: 'Projet',
		code: 'Code source',
		issues: 'Signaler un problème',
		privacy: 'Politique de confidentialité',
		support: 'Soutenir le développement',
		licence: [
			'Kalamu est un logiciel libre et gratuit sous licence MIT, développé par',
			'(Université de Bayreuth) comme projet indépendant. Soutenir le développement est facultatif et ne débloque aucune fonctionnalité supplémentaire.'
		],
		marks:
			'Google Gemini et YouTube sont des marques de Google LLC ; OpenAI est une marque d’OpenAI OpCo, LLC ; Claude est une marque d’Anthropic, PBC ; Mistral AI est une marque de Mistral AI. Kalamu n’est affilié à aucune de ces sociétés ni approuvé par elles.',
		inEnglish: '(en anglais)'
	}
});

export const chrome: Record<Language, Chrome> = { en, fr };
