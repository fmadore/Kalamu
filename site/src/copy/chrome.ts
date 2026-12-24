// The words around every page: the header, the footer, the language switch.

import type { Language } from '../paths.ts';

const en = {
	name: 'English',
	skip: 'Skip to the content',
	home: 'Kalamu, home page',
	site: 'Site',
	features: 'Features',
	guide: 'Guide',
	download: 'Download',
	search: 'Search the guide',
	otherLanguage: 'Français',
	otherLanguageTitle: 'Lire cette page en français'
};

type Chrome = typeof en;

const fr: Chrome = {
	name: 'Français',
	skip: 'Aller au contenu',
	home: 'Kalamu, page d’accueil',
	site: 'Site',
	features: 'Fonctions',
	guide: 'Guide',
	download: 'Télécharger',
	search: 'Chercher dans le guide',
	otherLanguage: 'English',
	otherLanguageTitle: 'Read this page in English'
};

export const chrome: Record<Language, Chrome> = { en, fr };
