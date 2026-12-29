// The French interface: a translation looked at beside its original (#679), above it in the
// review and on the job's page. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

const about: Messages['translation']['about'] = {
	paragraphs: (n: number) =>
		n === 1
			? 'Un paragraphe que rien ne semble traduire'
			: `${n} paragraphes que rien ne semble traduire`,
	number: (written: string, instead: string | null) =>
		instead
			? `${written} n’est pas dans la traduction, qui a ici ${instead}`
			: `${written} n’est pas dans la traduction`,
	term: (written: string, translation: string) =>
		`Le glossaire donne ${translation} pour ${written}, que la traduction n’emploie pas`,
	length: (percent: number) =>
		percent === 0
			? 'La traduction est vide'
			: `La page fait ${percent} % de la longueur habituelle ici : une partie manque peut-être, ou figure deux fois`
};

export const translation: Messages['translation'] = {
	about,
	title: (n: number) => (n === 1 ? '1 passage à relire' : `${n} passages à relire`),
	none: 'Plus rien à relire sur cette page',
	hint: 'Ce qui n’est pas listé peut quand même être faux.',
	show: 'Le montrer dans les deux textes',
	right: 'C’est juste',
	rightHint: 'La traduction est juste ici : le passage n’est plus listé. Rien d’autre ne change.',
	foundRight: (n: number) => (n === 1 ? '1 jugé juste' : `${n} jugés justes`),
	again: 'À revoir',
	next: (page: string) => `Suite : ${page}`,
	nextHint: 'La page suivante de ce document qui a un passage à relire',

	job: {
		title: 'Par rapport à l’original',
		toLookAt: (passages: number, pages: number) =>
			`${passages === 1 ? '1 passage' : `${passages} passages`} à relire, sur ${
				pages === 1 ? '1 page ou partie' : `${pages} pages ou parties`
			}`,
		none: (n: number) =>
			n === 1
				? 'Rien à relire sur la page ou partie comparée'
				: `Rien à relire sur les ${n} pages ou parties comparées`,
		look: 'Les relire',
		foundRight: (n: number) => (n === 1 ? '1 jugé juste' : `${n} jugés justes`),
		notCompared: (n: number) =>
			n === 1
				? '1 page ou partie non comparée : son original ne peut pas être lu, ou a changé'
				: `${n} pages ou parties non comparées : leurs originaux ne peuvent pas être lus, ou ont changé`,
		hint: 'Chaque page est comparée à son original sur cet ordinateur : ses paragraphes, ses nombres, les termes du glossaire et sa longueur. Un passage qui n’est pas listé peut quand même être faux. Rien n’est envoyé.',
		save: 'Enregistrer le rapport…',
		saved: 'Le rapport a été enregistré en JSON, avec un tableur Excel et un CSV à côté.',
		fileName: (job: string) => `${job} rapport de traduction`
	}
};
