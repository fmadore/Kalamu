// The French interface: which model read a project's documents with the fewest errors (#588).

import type { Messages } from '../en/index.js';

/** Pages, or parts of a recording. */
const count = (n: number, parts: boolean) =>
	`${n} ${parts ? (n <= 1 ? 'partie' : 'parties') : n <= 1 ? 'page' : 'pages'}`;
/** The same after "sur": "la page", "les 24 pages". */
const the = (n: number, parts: boolean) =>
	n <= 1 ? (parts ? 'la partie' : 'la page') : `les ${count(n, parts)}`;

export const models: Messages['models'] = {
	title: 'Modèles',
	lede: 'Quel modèle a lu ces documents avec le moins d’erreurs, comptées sur les pages que vous avez corrigées ou marquées comme relues ; celles qui vous ont échappé ne sont pas comptées. Un taux dépend des pages autant que du modèle : deux modèles ne se comparent donc que sur les pages que les deux ont lues. Rien n’est envoyé et aucun modèle n’est interrogé.',
	loading: 'Décompte des erreurs…',
	empty: 'Aucun modèle n’a encore lu le texte de ces documents.',

	fewer: (n, parts, own, other) =>
		`Sur ${the(n, parts)} que les deux ont ${n <= 1 ? 'lue' : 'lues'}, {fewer} a fait moins d’erreurs que {more} : ${own.characters} des caractères et ${own.words} des mots erronés, contre ${other.characters} et ${other.words}.`,
	even: (n, parts, own) =>
		`Sur ${the(n, parts)} que les deux ont ${n <= 1 ? 'lue' : 'lues'}, {fewer} et {more} ont fait autant d’erreurs : ${own.characters} des caractères et ${own.words} des mots erronés.`,
	tooFew: (enough, parts) =>
		`C’est trop peu pour s’y fier : à moins de ${count(enough, parts)}, une seule difficile à lire décide. Vérifiez-en d’autres parmi celles que les deux ont lues.`,
	apart:
		'Ces modèles ont lu des pages différentes : leurs taux ne se comparent pas, car l’un a pu avoir les plus faciles.',
	alone:
		'Un seul modèle a lu des pages que vous avez vérifiées : il n’y a encore rien à quoi le comparer.',
	unchecked:
		'Rien de ce que ces modèles ont lu n’a été corrigé ni marqué comme relu : il n’y a pas encore d’erreurs à compter.',
	compare: (button) =>
		`Pour qu’un second modèle lise les mêmes pages, ouvrez un traitement terminé et choisissez « ${button} ».`,

	compareWith: 'Comparer avec',
	columns: {
		model: 'Modèle',
		checked: (parts) => (parts ? 'Parties vérifiées' : 'Pages vérifiées'),
		characters: 'Caractères erronés',
		words: 'Mots erronés',
		cost: (hour) => (hour ? 'Coût d’une heure' : 'Coût d’une page'),
		used: 'Dernière utilisation',
		beside: (model, parts) => `Mêmes ${parts ? 'parties' : 'pages'} que ${model}`
	},
	ahead: 'En tête',
	few: (parts) => (parts ? 'Peu de parties' : 'Peu de pages'),
	unscored: (n) => (n <= 1 ? `${n} non comparée` : `${n} non comparées`),
	against: (own, other) => `${own} contre ${other}`,
	on: (n, parts) => `des caractères, sur ${count(n, parts)}`,
	noneShared: (parts) => (parts ? 'Aucune partie en commun' : 'Aucune page en commun'),
	free: 'Rien à payer',
	notPriced: 'Non connu',
	openJob: (day, job) => `${day} : ouvrir « ${job} »`,

	wordingOf: (day) => `dans sa version du ${day}`,
	options: {
		temperature: (value) => `Température ${value}`,
		severalPages: 'Plusieurs pages par appel',
		withPage: 'Avec l’image de chaque page',
		namesGiven: 'Noms fournis',
		speakers: 'Locuteurs indiqués',
		timestamps: 'Horodatage'
	},

	aheadNote: (enough, parts) =>
		`En tête : sur ${count(enough, parts)} ou plus lues aussi par un autre modèle, aucun n’a fait moins d’erreurs.`,
	fewNote: (enough, parts) =>
		`${parts ? 'Peu de parties' : 'Peu de pages'} : moins de ${enough} vérifiées, si bien qu’une seule difficile à lire pèse lourd dans les taux.`,
	unscoredNote:
		'Non comparées : des parties d’enregistrement que vous avez vérifiées dans un traitement qui le découpait à d’autres endroits.',

	export: 'Exporter le tableau…',
	file: (name) => `modèles - ${name}`,
	exported: 'Exporté.'
};
