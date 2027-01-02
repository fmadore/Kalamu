// L’interface en français : les textes d’un projet lus dans leur ensemble. Voir `../en/reading.ts`.

import type { Messages } from '../index.js';

const documents = (n: number) => (n < 2 ? `${n} document` : `${n} documents`);
const occurrences = (n: number) => (n < 2 ? `${n} occurrence` : `${n} occurrences`);

export const coverage: Messages['coverage'] = {
	read: (read, of) => `Texte de ${read} sur ${documents(of)} lu.`,
	withoutText: (n) => `${documents(n)} sans texte pour l’instant.`,
	undated: (n): string =>
		n < 2
			? `${n} document laissé de côté : aucune date n’a pu y être lue.`
			: `${n} documents laissés de côté : aucune date n’a pu y être lue.`,
	undecided: (n) =>
		n < 2
			? `${n} document laissé de côté : il a plusieurs lectures et aucune retenue. Choisissez-en une dans le document pour l’inclure.`
			: `${n} documents laissés de côté : chacun a plusieurs lectures et aucune retenue. Choisissez-en une dans chaque document pour l’inclure.`,
	piecesUnread: (n) =>
		n < 2
			? `${n} page ou partie reste à lire, ou n’a pas pu l’être.`
			: `${n} pages ou parties restent à lire, ou n’ont pas pu l’être.`
};

export const concordance: Messages['concordance'] = {
	lede: 'Chaque endroit où un mot figure dans les documents, une ligne par occurrence avec les mots qui l’entourent, et sa fréquence par document et dans le temps. Chaque document est lu une fois, dans sa lecture retenue. Rien n’est envoyé.',
	query: 'Mot à relever',
	placeholder: 'laïcité, imam*, « mission catholique »…',
	go: 'Relever',
	hint: 'Les mots entiers sont relevés et les accents comptent : * remplace n’importe quelles lettres (imam* trouve imams et imamat), et OU en capitales entre deux mots trouve l’un ou l’autre.',
	options: 'Options',
	near: 'Mots proches les uns des autres',
	nearWords: 'mots d’écart',
	anyAccent: 'Ignorer les accents',
	case: 'Distinguer les capitales',
	oldSpelling:
		'Graphies des imprimés anciens (u et v, i et j, ſ et s, mots coupés en fin de ligne)',
	context: 'Mots affichés de chaque côté',
	order: 'Ordre',
	orders: {
		document: 'Par document',
		before: 'Par le mot qui précède',
		after: 'Par le mot qui suit',
		found: 'Par le mot trouvé'
	},
	text: 'Texte lu',
	ownText: 'Les mots mêmes des documents',
	from: 'Datés de',
	to: 'à',
	anyDate: 'toute date',
	dateHint: 'Une année, un mois et une année, ou un jour : 1985, mars 1985, 12 mars 1985',
	reading: 'Lecture des textes…',
	total: (n, of, words) => `${occurrences(n)} dans ${documents(of)}, parmi ${words} mots`,
	none: 'Ce mot ne figure pas dans le texte lu.',
	noneHint:
		'Les accents comptent, sauf si vous les ignorez, et seuls les mots entiers sont trouvés : ajoutez * pour les autres terminaisons. Un modèle a aussi pu mal lire le mot.',
	listed: (shown, total) =>
		`${shown} lignes affichées sur ${total}, prises dans chaque document à tour de rôle. L’export les écrit toutes.`,
	lines: 'Lignes',
	place: 'Endroit',
	open: (title, place) => `Ouvrir ${title}, ${place}, en relecture`,
	overTime: 'Dans le temps',
	overTimeNote: 'Occurrences pour 10 000 mots, selon la date de la description de chaque document.',
	step: 'Barres',
	steps: { year: 'Par année', decade: 'Par décennie' },
	bar: (period, count, rate, inDocuments) =>
		`${period} : ${occurrences(count)}, ${rate} pour 10 000 mots, ${documents(inDocuments)} lus`,
	outside: (count, of) =>
		`${occurrences(count)} hors du graphique : ${documents(of)} sans date, ou dont la date couvre plus d’une barre ou n’a pas pu être lue.`,
	noDates:
		'Aucun document lu n’a de date qui puisse être placée : ajoutez des dates à leurs descriptions.',
	byDocument: 'Par document',
	columns: {
		document: 'Document',
		date: 'Date',
		count: 'Occurrences',
		words: 'Mots',
		rate: 'Pour 10 000 mots'
	},
	company: 'Mots souvent à côté',
	companyNote:
		'Mots qui se trouvent à cinq mots au plus de lui plus souvent qu’ailleurs sur les mêmes pages.',
	companyCount: (near, times) =>
		times ? `${near} fois à côté, ${times} fois plus qu’ailleurs` : `${near} fois à côté`,
	exportLines: 'Exporter les lignes…',
	exportCounts: 'Exporter les fréquences…',
	linesFile: (word) => `concordance - ${word}`,
	countsFile: (word) => `fréquences - ${word}`,
	exported: 'Exporté.'
};

export const quotations: Messages['quotations'] = {
	lede: 'Vérifie des citations dans les documents du projet : où chacune se trouve, si elle est mot pour mot et, sinon, quels mots diffèrent. Votre brouillon est seulement lu et rien n’est envoyé.',
	one: 'Une citation',
	placeholder: 'Collez une citation ici…',
	oneHint:
		'Mettez [...] là où la citation est coupée. Les capitales, la ponctuation et les espaces ne sont pas comparées.',
	check: 'La vérifier',
	draft: 'Vérifier un brouillon…',
	draftHint:
		'Lit un fichier Word, LibreOffice ou RTF (.docx, .odt, .rtf) : ce qui est entre guillemets, à partir de cinq mots, et les paragraphes détachés comme des citations, dans le texte et dans les notes.',
	fileType: 'Document Word, LibreOffice ou RTF',
	checking: 'Vérification…',
	of: (name) => `Citations de ${name}`,
	noneInDraft:
		'Aucune citation de cinq mots ou plus dans ce brouillon : ni entre guillemets, ni dans un paragraphe détaché.',
	summary: (n) => (n < 2 ? `${n} citation` : `${n} citations`),
	show: 'Afficher',
	all: 'Toutes',
	verdicts: { exact: 'Exacte', close: 'Proche', differs: 'Diffère', not_found: 'Introuvable' },
	verdictHints: {
		exact: 'Tous les mots, dans l’ordre.',
		close: 'Quelques mots diffèrent.',
		differs: 'C’est bien ce passage, changé à plusieurs endroits.',
		not_found: 'Elle vient peut-être d’un ouvrage hors du projet, ou d’une page non lue ou mal lue.'
	},
	paragraph: (n) => `Paragraphe ${n}`,
	footnote: (n) => `Note de bas de page ${n}`,
	endnote: (n) => `Note de fin ${n}`,
	yours: 'Votre brouillon',
	source: 'La source',
	leftOut: 'Mots omis ici',
	added: 'Mots que la source n’a pas ici',
	open: 'Ouvrir en relecture',
	cited: (cited) => `Référence donnée : ${cited}`,
	pages: {
		agrees: 'La page concorde.',
		shifted:
			'La page concorde : les pages de ce document sont numérotées autrement que son fichier.',
		differs: (place) =>
			`Une autre page que celle de la référence : trouvée à la page ${place} du fichier.`,
		unsure: (place) =>
			`Trouvée à la page ${place} du fichier : vérifiez si c’est sa numérotation ou la référence qui diffère.`
	},
	quotedThere: 'Ce document la cite aussi : elle y est entre guillemets.',
	alsoIn: 'Aussi dans',
	export: 'Exporter la liste et un rapport…',
	file: (name) => `citations - ${name}`,
	exported: 'Exporté : un classeur, un CSV et un rapport Word.'
};

export const timeline: Messages['timeline'] = {
	title: 'Chronologie',
	show: 'Voir ces documents sur la chronologie',
	lede: 'Les documents selon la date de leur description. Une date n’est jamais devinée : celles qui manquent ou n’ont pas pu être lues sont listées plus bas.',
	compare: 'Comparer',
	addCollection: 'Ajouter une collection',
	addTag: 'Ajouter une étiquette',
	whole: 'Tout le projet',
	remove: (name) => `Retirer ${name}`,
	full: 'Cinq groupes au plus sont comparés.',
	step: 'Barres',
	measure: 'Afficher',
	measures: { count: 'Documents', share: 'Part de chaque groupe' },
	certain: 'Date donnée',
	uncertain: 'Date incertaine (vers, point d’interrogation ou crochets)',
	range: 'Période plus longue',
	bar: (period, n, uncertain) =>
		`${period} : ${documents(n)}${uncertain > 0 ? `, dont ${uncertain} de date incertaine` : ''}`,
	shareOf: (share) => `${share} des documents datés du groupe`,
	decade: (start) => `${start} à ${start + 9}`,
	keys: 'Les flèches vont d’une barre à l’autre et Entrée liste ses documents.',
	documentsIn: (name, period) => `${name}, ${period}`,
	ranges: (n) => `Datés sur une période plus longue (${n})`,
	undated: (n) => `Sans date (${n})`,
	unread: (n) => `Date non lue (${n})`,
	unreadNote:
		'Écrite d’une façon que Kalamu ne lit pas : ouvrez le document pour écrire sa date autrement.',
	nothing:
		'Aucun document n’a encore de date à placer. Ajoutez des dates aux descriptions des documents ou remplissez-les depuis un fichier bibliographique.',
	export: 'Exporter les nombres…',
	file: (name) => `chronologie - ${name}`,
	exported: 'Exporté.',
	close: 'Fermer la liste'
};
