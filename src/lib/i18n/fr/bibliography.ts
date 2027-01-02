// The French interface: the works a publication cites (#664), in the review of what was read of
// its bibliography and on the job's page, where they are written as one file. Assembled with the
// other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const bibliography: Messages['bibliography'] = {
	title: 'Références',
	inDocument: 'Dans ce document',
	found: (n: number) => (n <= 1 ? `${n} référence` : `${n} références`),
	toCheck: (n: number) => `${n} à vérifier`,
	checkedAll: 'Aucune à vérifier',
	previousToCheck: 'Référence à vérifier précédente',
	nextToCheck: 'Référence à vérifier suivante',
	nextDocument: 'Document suivant',
	nextDocumentHint: 'Le document suivant du traitement qui a des références à vérifier',
	nothingLeft: 'Il ne reste aucune référence à vérifier dans ce traitement.',
	readBy: 'Références lues par',
	none: 'Aucune référence n’a été relevée ici.',
	notRead:
		'Cette partie n’a pas pu être lue : les travaux qu’elle cite manquent. Relancez-la depuis la page du traitement.',
	saved:
		'Chaque modification est enregistrée aussitôt, à part de ce que le modèle a lu. Séparez les noms par des points-virgules.',
	page: (n: string) => `page ${n}`,
	passage: (n: string) => `passage ${n}`,
	chapter: (n: string) => `chapitre ${n}`,
	named: (n: number, start: string) => `Référence ${n} : ${start}`,
	printed: (n: number) => `Référence ${n} telle qu’imprimée`,
	printedRest: (n: number, place: string) =>
		`Référence ${n} telle qu’imprimée, la suite (${place})`,
	part: (label: string, n: number) => `${label}, référence ${n}`,
	putBack: (label: string) => `${label} : remettre ce que le modèle a lu`,
	putBackPrinted: 'Remettre les mots lus par le modèle',
	standsFor: (names: string) => `lu comme ${names}`,
	goesOn: (place: string) => `Suite : ${place}`,
	restOf: (place: string, start: string) =>
		`La suite d’une référence qui commence ailleurs (${place}) : « ${start} »`,
	show: (place: string) => `Afficher : ${place}`,
	separate: 'Pas la même référence',
	addedByYou: 'Ajoutée par vous',
	reasons: 'Pourquoi la vérifier',
	check: 'Marquer comme vérifiée',
	checked: 'Vérifiée',
	checkHint: 'Vous l’avez relue sur sa page : elle n’est plus à vérifier',
	uncheckHint: 'Revenir dessus : la référence est de nouveau à vérifier',
	leaveOut: 'Écarter',
	leaveOutHint:
		'La laisser hors des fichiers : une note, un titre courant, autre chose qu’une référence',
	putIn: 'Remettre',
	leftOut: 'Hors des fichiers',
	key: 'Sa clé dans les fichiers',
	more: (n: number) => `Autres actions pour la référence ${n}`,
	join: 'Joindre à la référence précédente',
	split: 'Séparer en deux…',
	addAfter: 'Ajouter une référence après celle-ci…',
	remove: 'Retirer',
	empty: (n: number) => (n <= 1 ? `${n} partie vide` : `${n} parties vides`),
	splitWhere: 'Choisissez le premier mot de la seconde référence.',
	splitKeys:
		'Les flèches gauche et droite vont d’un mot à l’autre, Entrée sépare la référence à cet endroit.',
	splitWords: 'Mots de la référence',
	add: 'Ajouter une référence',
	addLabel: 'La référence telle qu’imprimée',
	addHint:
		'Rien n’est envoyé à un modèle : vous remplissez ses parties une fois la référence ajoutée.',
	addNow: 'Ajouter',
	doubt: {
		said: (words: string) => `Le modèle dit : ${words}`,
		missing: (part: string) => `Manque : ${part}`,
		unclassified: 'Nature de l’ouvrage inconnue',
		repeated: (part: string) => `${part} : un tiret, lu comme ceux de la référence précédente`,
		unresolved: (part: string) => `${part} : un tiret, et rien ne dit pour qui`,
		notPrinted: (part: string) => `${part} : pas parmi les mots imprimés`,
		malformed: (part: string) => `${part} : pas sous la forme attendue`,
		inTwo: (part: string) => `${part} : deux morceaux mis bout à bout`,
		several: 'Peut-être plusieurs références lues comme une seule',
		gap: (from: number, to: number) =>
			from === to
				? `Le numéro ${from} de la liste manque avant elle`
				: `Les numéros ${from} à ${to} de la liste manquent avant elle`,
		startMissing: 'Commence peut-être sur la page précédente, qui n’a pas été lue',
		endMissing: 'Sa fin manque peut-être'
	},
	said: {
		leftOut: 'Hors des fichiers.',
		putIn: 'De nouveau dans les fichiers.',
		joined: 'Jointe à la référence précédente.',
		separated: 'C’est maintenant une référence à part.',
		split: 'Séparée en deux références.',
		added: 'Référence ajoutée.',
		removed: 'Référence retirée.'
	},
	job: {
		title: 'Références',
		counted: (found: number, documents: number) =>
			`${found <= 1 ? `${found} référence relevée` : `${found} références relevées`} dans ${
				documents <= 1 ? `${documents} document` : `${documents} documents`
			}`,
		leftOut: (n: number) => `${n} hors des fichiers`,
		toCheck: (n: number) => `${n} encore à vérifier`,
		corrected: (n: number) => (n <= 1 ? `${n} corrigée` : `${n} corrigées`),
		pagesWithout: (n: number) =>
			n <= 1 ? `${n} page sans aucune référence` : `${n} pages sans aucune référence`,
		pagesNotRead: (n: number) =>
			n <= 1
				? `${n} page non lue : ce qu’elle cite manque`
				: `${n} pages non lues : ce qu’elles citent manque`,
		none: 'Aucune référence lue pour l’instant.',
		check: 'Les vérifier',
		format: 'Les écrire au format',
		formats: {
			bibtex: 'BibTeX (.bib), pour Zotero et LaTeX',
			ris: 'RIS (.ris), pour Zotero, EndNote et Mendeley',
			csl_json: 'CSL JSON (.json), pour Zotero et Pandoc',
			xlsx: 'Tableau (.xlsx et .csv)'
		},
		exportAll: 'Exporter…',
		exportHint:
			'Un fichier pour tout le traitement, avec vos corrections. Un tableau à côté dit où chaque référence a été lue. Rien n’est envoyé.',
		fileName: (job: string) => `${job} références`,
		written: (n: number) =>
			n <= 1 ? `Fichier écrit, avec ${n} référence.` : `Fichier écrit, avec ${n} références.`,
		lost: 'Ce que ce format ne pouvait pas garder tel que lu ; le tableau à côté du fichier le contient :',
		losses: {
			unclassified: (n: number) =>
				n <= 1
					? `${n} dont le format ne distingue pas la nature : écrite sous sa forme la plus générale`
					: `${n} dont le format ne distingue pas la nature : écrites sous leur forme la plus générale`,
			unknownAuthors: (n: number) =>
				n <= 1
					? `${n} dont les auteurs sont un tiret que rien n’explique : écrite sans eux`
					: `${n} dont les auteurs sont un tiret que rien n’explique : écrites sans eux`,
			untitled: (n: number) => `${n} sans titre : les mots imprimés sont dans la note`,
			yearLetters: (n: number) =>
				`${n} avec une lettre après l’année (2019a) : seule l’année est gardée`,
			accessDates: (n: number) =>
				`${n} dont la date de consultation n’est pas écrite comme le format la prend`,
			namesWithComma: (n: number) =>
				`${n} avec un nom d’institution qui contient une virgule : un logiciel peut le prendre pour celui d’une personne`,
			ownColumns: (n: number) => `${n} avec des valeurs dans des colonnes à vous`
		}
	}
};
