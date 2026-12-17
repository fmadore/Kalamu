// The French interface: a quick decision in New job (its question set and level of detail)
// and its answers on the job's page. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const decisions: Messages['decisions'] = {
	setTitle: 'Jeu de questions',
	setHint:
		'Les questions posées à chaque fichier. Le modèle répond à chacune et dit à quel point il en est sûr.',
	setOption: (name: string, count: string) => `${name} (${count})`,
	noSet:
		'Un jeu de questions est une courte liste de questions fermées, par exemple « Cette page est-elle manuscrite ? », enregistrée sous un nom. Créez-en un dans Prompts › Jeux de questions, puis revenez ici.',
	makeSet: 'Créer un jeu de questions',
	changeSets: 'Créer ou modifier des jeux de questions',
	modelOne: (name: string) => `Réponses données par ${name}.`,
	moreOptions: 'Plus d’options',
	detailTitle: 'Niveau de détail',
	detailHint:
		'La finesse avec laquelle chaque image ou page de PDF est lue. Un niveau plus élevé lit les petits détails et coûte plus cher.',
	details: {
		low: 'Bas',
		medium: 'Moyen (habituel)',
		high: 'Élevé'
	},
	chooseSet: 'Choisissez un jeu de questions avant de lancer.',

	title: 'Réponses',
	about:
		'Chaque réponse indique à quel point le modèle en est sûr, de 0 à 1. C’est l’avis du modèle, pas une certitude. Pour un fichier de plusieurs pages, un oui ou non montre la page qui a le plus de chances de dire oui : ce n’est pas une probabilité pour le fichier entier.',
	file: 'Fichier',
	sortBy: (column: string) => `Trier par ${column}`,
	yes: 'Oui',
	no: 'Non',
	meanLevel: (mean: string) => `niveau moyen ${mean}`,
	notAnswered: 'Pas encore de réponse',
	page: (n: number) => `page ${n}`,
	pageHalf: (n: number, half: string) => `page ${n} (${half})`,
	halves: { left: 'gauche', right: 'droite' },
	passage: (n: number) => `passage ${n}`,
	whole: 'fichier entier',
	standing: {
		read: 'Répondu',
		waiting: 'Pas encore lu',
		failed: 'Échec',
		blocked: 'Refusé par le fournisseur'
	},
	blockedCount: (n: number) =>
		n === 1 ? '1 page refusée par le fournisseur' : `${n} pages refusées par le fournisseur`,
	failedCount: (n: number) => (n === 1 ? '1 page en échec' : `${n} pages en échec`),
	show: (file: string) => `Afficher chaque page de ${file}`,
	hide: (file: string) => `Masquer les pages de ${file}`,
	pieces: (file: string) => `Chaque page de ${file}`,
	piece: 'Page',
	setupOf: (label: string) => `Réponses de ${label}`,
	none: 'Pas encore de réponse.',
	exportTitle: 'Exporter les réponses',
	exportFormat: 'Format',
	exportButton: 'Exporter…',
	exported: (n: number) => (n === 1 ? '1 fichier écrit.' : `${n} fichiers écrits.`)
};
