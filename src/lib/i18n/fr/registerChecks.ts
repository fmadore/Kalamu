// The French interface: pre-export register checks (#678). Assembled with the other parts in
// `index.ts`.

import type { Messages } from '../en/index.js';

export const registerChecks: Messages['registerChecks'] = {
	title: 'Contrôles de registre',
	hint: 'Contrôles facultatifs exécutés en local sur les valeurs littérales corrigées : rien n’est envoyé à un modèle, les valeurs déduites ne sont jamais substituées et les irrégularités historiques ne sont jamais réécrites.',
	chooseSet: 'Jeu de contrôles',
	noSet: 'Aucun (désactivé)',
	newSet: 'Nouveau jeu de contrôles',
	editSet: 'Modifier le jeu',
	preview: 'Aperçu de la correspondance',
	runAndAttach: 'Lancer et attacher les contrôles',
	detach: 'Désactiver les contrôles',
	recheck: 'Revérifier',
	exportExceptions: 'Exporter les anomalies…',
	fileName: (job: string) => `${job} — anomalies de registre.json`,
	saved: (path: string) => `Anomalies écrites dans ${path}`,
	openFirst: 'Ouvrir la première page signalée',
	summary: {
		broken: (n: number) => (n === 1 ? '1 règle enfreinte' : `${n} règles enfreintes`),
		incomplete: (n: number) => (n === 1 ? '1 donnée incomplète' : `${n} données incomplètes`),
		acknowledged: (n: number) => (n === 1 ? '1 acceptée' : `${n} acceptées`),
		deferred: (n: number) => (n === 1 ? '1 reportée' : `${n} reportées`),
		none: 'Aucune anomalie ouverte sur le registre actuel.',
		version: (name: string, v: number) => `${name} (v${v})`
	},
	view: {
		label: 'Lignes contrôlées',
		original_rows: 'Lignes d’origine (page par page)',
		joined_entries: 'Entrées logiques réunies (à travers les sauts de page)'
	},
	previewBox: {
		title: 'Aperçu de la correspondance',
		counts: (orig: number, joined: number, continued: number) =>
			`${orig} lignes d’origine · ${joined} entrées logiques (${continued} poursuivies sur la page suivante)`,
		unread: (n: number) =>
			n === 1
				? '1 page non lue (signalée à part comme donnée incomplète)'
				: `${n} pages non lues (signalées à part comme données incomplètes)`,
		inferred: (n: number) =>
			n === 1
				? '1 cellule porte une valeur déduite : les contrôles ne lisent que les valeurs littérales corrigées.'
				: `${n} cellules portent des valeurs déduites : les contrôles ne lisent que les valeurs littérales corrigées.`,
		unmatched: (cols: string) => `Colonnes absentes de ce schéma : ${cols}`,
		mapped: (col: string, label: string) => `${col} → ${label}`,
		unmatchedCol: (col: string) => `${col} → absente du schéma`
	},
	editor: {
		name: 'Nom',
		description: 'Description',
		addRule: 'Ajouter une règle',
		save: 'Enregistrer le jeu',
		cancel: 'Annuler',
		removeRule: 'Supprimer la règle',
		ruleKind: 'Type de règle',
		ruleLabel: 'Libellé de la règle',
		column: 'Colonne',
		keyColumns: 'Colonnes de clé (séparées par des virgules)',
		groupBy: 'Grouper par (facultatif, séparées par des virgules)',
		resetOn: 'Réinitialiser à chaque changement de (facultatif, virgules)',
		allowedValues: 'Valeurs autorisées (séparées par des virgules)',
		caseSensitive: 'Respecter la casse',
		step: 'Pas',
		flagGaps: 'Signaler les sauts',
		flagRepeats: 'Signaler les doublons',
		amountColumn: 'Colonne de montant',
		totalColumn: 'Colonne de total',
		rowKindColumn: 'Colonne de type de ligne (facultatif)',
		totalMarker: 'Marqueur de ligne de total (facultatif)',
		unit: 'Unité (obligatoire)',
		decimalPlaces: 'Décimales',
		rounding: 'Règle d’arrondi',
		tolerance: 'Écart maximal',
		kinds: {
			required: 'Cellule obligatoire',
			allowed_values: 'Valeurs autorisées',
			unique_key: 'Clé unique dans le groupe',
			sequence: 'Suite numérotée (sauts et doublons)',
			subtotal: 'Sous-total (facultatif)'
		},
		roundings: {
			exact: 'Exact',
			half_up: 'Arrondi au plus proche (supérieur)',
			half_even: 'Arrondi au pair le plus proche',
			truncate: 'Troncature',
			tolerance: 'Tolérance'
		}
	},
	finding: {
		pageHeading: (n: number) =>
			n === 1
				? '1 anomalie de registre sur cette page'
				: `${n} anomalies de registre sur cette page`,
		brokenBadge: 'Règle enfreinte',
		incompleteBadge: 'Donnée incomplète',
		open: 'Ouverte',
		acknowledged: 'Acceptée en l’état',
		deferred: 'Reportée',
		observed: 'Observé',
		expected: 'Attendu',
		group: 'Groupe',
		pages: 'Pages',
		related: 'Lignes liées',
		blank: '(vide)',
		rowAt: (file: string, page: string, row: number | null) =>
			row === null ? `${file}, p. ${page}` : `${file}, p. ${page}, ligne ${row}`,
		acknowledge: 'Accepter tel qu’écrit',
		defer: 'Reporter',
		reopen: 'Rouvrir',
		noteLabel: 'Note expliquant pourquoi la valeur est conservée telle quelle',
		notePlaceholder: 'Ex. : le numéro 11 a été sauté dans le registre original',
		deferPlaceholder: 'Note facultative pour la suite',
		confirm: 'Enregistrer la décision',
		cancel: 'Annuler',
		filterAll: 'Toutes',
		filterOpen: 'Ouvertes',
		filterBroken: 'Règles enfreintes',
		filterIncomplete: 'Données incomplètes'
	}
};
