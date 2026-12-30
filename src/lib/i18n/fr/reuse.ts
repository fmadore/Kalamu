// L’interface en français : les passages que partagent les documents d’un projet. Voir
// `../en/reuse.ts`.

import type { Messages } from '../index.js';

const documents = (n: number) => (n < 2 ? `${n} autre document` : `${n} autres documents`);

export const reuse: Messages['reuse'] = {
	lede: 'Les passages qu’un document partage avec les autres, mot pour mot ou presque : une reprise, un abrégé, un communiqué paru dans plusieurs journaux. Kalamu les met côte à côte et vous laisse conclure : il ne dit jamais lequel est venu le premier ni qui a repris l’autre. Rien n’est envoyé.',
	document: 'Document dont les passages sont cherchés',
	placeholder: 'Titre d’un document…',
	noDocument: 'Aucun document avec ces mots.',
	first: (shown, of) =>
		`Les ${shown} premiers documents sur ${of} : tapez une partie du titre pour en trouver un autre.`,
	noText: 'Pas encore de texte lu',
	another: 'Choisir un autre document',
	backToReview: 'Retour à la relecture',
	onlyThis: 'Seul ce passage est cherché',
	whole: 'Chercher tout le document',
	least: 'Mots en commun au minimum',
	automatic: 'Automatique',
	leastHint:
		'Automatique : 25 mots, ou la moitié d’un passage court. En dessous, on trouve surtout des titres, des formules et des noms d’institutions.',
	total: (found, of): string =>
		found < 2
			? `${found} passage partagé avec ${documents(of)}`
			: `${found} passages partagés avec ${documents(of)}`,
	none: 'Aucun passage partagé avec les documents lus.',
	noneHint:
		'Un passage plus court se trouve avec moins de mots en commun, sous Options. L’un des deux textes a aussi pu être mal lu.',
	tolerances: (least, gap) =>
		`Chacun a au moins ${least} mots en commun, avec au plus ${gap} autres mots entre deux parties identiques. Les accents, les capitales et la ponctuation ne sont pas comparés ; un mot qui diffère d’une lettre ou deux compte comme presque identique, et il est marqué.`,
	more: (n) => `En afficher ${n} de plus`,
	unlisted: (n): string =>
		n < 2
			? `${n} autre passage n’est pas dans la liste : demandez plus de mots en commun.`
			: `${n} autres passages ne sont pas dans la liste : demandez plus de mots en commun.`,
	words: (same, nearly): string =>
		`${same} mots identiques${nearly > 0 ? `, ${nearly} presque` : ''}`,
	pages: (from, to) => `Pages ${from}-${to}`,
	share: (percent) => `${percent} % du document`,
	shareOfPassage: (percent) => `${percent} % du passage`,
	alsoIn: (n) => `aussi dans ${documents(n)}`,
	quoted: 'entre guillemets',
	begins: 'Le document commence ici',
	ends: 'Le document finit ici',
	lacking: 'Mots que l’autre document a ici',
	open: 'Ouvrir en relecture',
	wholePassage: 'Afficher tout le passage',
	less: 'Réduire',
	decide: 'Votre décision',
	verdicts: {
		likely_reuse: 'Reprise probable',
		boilerplate: 'Formule',
		unrelated: 'Sans rapport',
		undecided: 'Non tranché'
	},
	verdictHints: {
		likely_reuse: 'L’un a sans doute été repris de l’autre, ou les deux d’un troisième texte.',
		boilerplate:
			'Le nom d’un journal, une formule, un avis : des mots qui figurent dans beaucoup de textes. Les recherches suivantes les mettent en dernier.',
		unrelated: 'Semblables par hasard, ou parce qu’ils parlent de la même chose.',
		undecided: 'Regardé, et pas tranché.'
	},
	known: 'Formule ailleurs',
	knownHint:
		'Vous avez dit d’un autre passage, presque avec les mêmes mots, que c’est une formule.',
	note: 'Votre note sur ce passage',
	notePlaceholder: 'Note…',
	changed: 'L’un des deux textes a changé depuis que vous l’avez dit.',
	confirm: 'C’est toujours vrai',
	export: 'Exporter la liste…',
	file: (title) => `passages repris - ${title}`,
	exported: 'Exporté.',
	decided: 'Ce que vous avez dit des passages',
	noneDecided:
		'Choisissez un document pour voir ce qu’il partage avec les autres. Ce que vous dites de chaque passage figure ensuite ici.',
	show: 'Afficher',
	all: 'Tous',
	with: (own, other) => `${own} et ${other}`,
	changedShort: 'Texte changé depuis',
	exportDecisions: 'Exporter les décisions…',
	decisionsFile: 'passages repris - décisions',
	ofDocument: 'Chercher ses passages repris',
	elsewhere: 'Chercher ailleurs',
	elsewhereHint: 'Chercher les mots sélectionnés dans les autres documents du projet',
	inOthers: 'Chercher dans les autres documents',
	inProject: (project) => `Chercher dans les autres documents de « ${project} »`
};
