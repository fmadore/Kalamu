// The words around a chapter of the guide.

import type { Language } from '../paths.ts';
import { french } from './french.ts';

const en = {
	/** Also the end of every chapter's title, in a tab and in search results. */
	title: 'Kalamu guide',
	chapters: 'Chapters',
	allChapters: 'All chapters',
	onThisPage: 'On this page',
	previous: 'Previous',
	next: 'Next',
	pager: 'Next and previous chapters',
	changed: (day: string) => `Last changed on ${day}.`,
	mistake: 'Something wrong or missing?',
	report: 'Tell us',
	source: 'See the source of this page',
	enlarge: 'Enlarge the picture',
	close: 'Close',
	copy: 'Copy',
	copied: 'Copied',
	linkTo: (heading: string) => `Link to “${heading}”`
};

type Words = typeof en;

const fr: Words = french({
	title: 'Guide de Kalamu',
	chapters: 'Chapitres',
	allChapters: 'Tous les chapitres',
	onThisPage: 'Sur cette page',
	previous: 'Précédent',
	next: 'Suivant',
	pager: 'Chapitres précédent et suivant',
	changed: (day: string) => `Dernière modification le ${day}.`,
	mistake: 'Une erreur, un manque ?',
	report: 'Signalez-le',
	source: 'Voir la source de cette page',
	enlarge: 'Agrandir l’image',
	close: 'Fermer',
	copy: 'Copier',
	copied: 'Copié',
	linkTo: (heading: string) => `Lien vers « ${heading} »`
});

export const guideWords: Record<Language, Words> = { en, fr };
