// The French interface: the documents of a project that were kept, given to a saved pipeline
// (#671), and what went on before. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

const documents = (n: number) => (n <= 1 ? `${n} document` : `${n} documents`);
const hand = (n: number) => (n > 0 ? ` (${n} à la main)` : '');
const kept = (n: number) => (n <= 1 ? `${n} gardé` : `${n} gardés`);
const aside = (n: number) => (n <= 1 ? `${n} écarté` : `${n} écartés`);
const behind = (n: number) => `${n} laissé${n <= 1 ? '' : 's'} de côté`;

export const handoff: Messages['handoff'] = {
	tab: 'Sélection vérifiée',
	title: 'Continuer avec la sélection vérifiée',
	lede: 'Confie les documents que vous avez gardés à l’une de vos configurations enregistrées. Vous voyez ce qu’elle lira, ce qui reste de côté, où cela part et ce que cela coûte avant que rien ne soit créé ni envoyé. La réponse d’un modèle ne fait jamais avancer un document : seule votre décision le fait.',
	scope: 'Documents de',
	wholeProject: 'Tout le projet',
	onlyThese: (n) =>
		n <= 1
			? 'Seul le document choisi dans le tableau comparatif est pris.'
			: `Seuls les ${n} documents choisis dans le tableau comparatif sont pris.`,
	everyDocument: 'Prendre tous les documents',
	pipeline: 'Configuration enregistrée',
	choosePipeline: 'Choisir une configuration…',
	noPipeline:
		'Vous n’avez pas encore de configuration enregistrée. Dans Nouveau traitement, choisissez ce qu’il faut faire des documents gardés (la tâche, le modèle, le prompt), puis Enregistrer comme configuration.',
	openNewJob: 'Ouvrir Nouveau traitement',
	with: (model, prompt) => `${model} avec « ${prompt} »`,
	reads: 'Ce qu’elle lit de chaque document',
	readsWhat: {
		texts: 'Son texte, tel que lu et corrigé',
		files: 'Le fichier lui-même'
	},
	question: 'Réponses affichées à côté de vos décisions',
	noQuestion: 'Aucune',
	questionOf: (text, model, asked) => `${text} (${model}, ${asked})`,
	sorts: (n) =>
		n === 1 ? 'Seuils que vous avez appliqués' : `Seuils que vous avez appliqués, ${n} fois`,
	sortOn: (day) => `Appliqués le ${day}`,
	counts: (all, k, a, undecided) =>
		`${documents(all)} : ${kept(k)}, ${aside(a)}, ${undecided} sans décision`,
	countsByHand: (all, k, keptByHand, a, asideByHand, undecided) =>
		`${documents(all)} : ${kept(k)}${hand(keptByHand)}, ${aside(a)}${hand(asideByHand)}, ${undecided} sans décision`,
	noDecision:
		'Aucun document n’est encore gardé ni écarté ici. Filtrez les documents par une réponse, ou triez les fichiers d’une décision rapide, puis gardez ceux avec lesquels continuer.',
	loading: 'Calcul de ce qui continue…',

	groups: {
		reads: 'À lire',
		not_chosen: 'Gardés, lus plusieurs fois : choisissez une lecture',
		cannot_read: 'Gardés, mais impossibles à lire',
		read_before: 'Gardés, déjà lus par cette configuration',
		undecided: 'Sans décision',
		set_aside: 'Écartés'
	},
	groupsThen: {
		reads: 'Lus par le traitement',
		not_chosen: 'Gardés, sans lecture choisie',
		cannot_read: 'Gardés, impossibles à lire',
		read_before: 'Gardés, lus par un traitement antérieur',
		undecided: 'Sans décision',
		set_aside: 'Écartés'
	},
	hints: {
		reads: '',
		not_chosen:
			'Ces documents ont été lus plus d’une fois, et Kalamu ne choisit pas à votre place. Celle que vous choisissez devient la lecture retenue pour ce document.',
		cannot_read: '',
		read_before:
			'La dernière sélection les a confiés à la même configuration, et rien n’a changé depuis : ils ne sont ni relus, ni payés une seconde fois.',
		undecided:
			'Vous ne les avez ni gardés ni écartés : ils restent où ils sont. Ce que le modèle a répondu est sa suggestion, pas votre décision.',
		set_aside: ''
	},
	again: 'Les relire',
	columns: {
		document: 'Document',
		decision: 'Votre décision',
		answer: 'La réponse du modèle',
		input: 'Ce qui est lu'
	},
	decided: {
		keep: 'Gardé',
		set_aside: 'Écarté',
		both: 'Gardé et écarté'
	},
	byHand: 'à la main',
	chosenThere: 'Sans décision : choisi dans le tableau comparatif',
	byThresholds: 'par les seuils',
	asked: {
		none: 'Question non posée',
		failed: 'Sans réponse possible',
		waiting: 'Pas encore de réponse'
	},
	changed: 'Modifié depuis cette réponse',
	changedHint:
		'Le texte ou le fichier sur lequel le modèle a répondu n’est plus celui de ce document : il a été corrigé, relu ou remplacé depuis.',
	reading: (job, model) => `Le texte de « ${job} » (${model})`,
	ownFile: 'Son propre fichier',
	notRead: (pages, list) =>
		pages.length === 1 ? `Page ou partie ${list} non lue` : `Pages ou parties ${list} non lues`,
	waiting: 'Ce traitement ne l’a pas encore lu : reprenez-le plutôt.',
	openWaiting: 'Ouvrir ce traitement',
	why: {
		no_text: 'Rien n’en a encore été lu sous forme de texte.',
		other_kind: 'Cette configuration ne lit pas les fichiers de ce type.',
		file_missing: 'Son fichier n’est plus à l’endroit où il a été ajouté.',
		file_changed: 'Son fichier n’est plus celui qui a été ajouté.',
		too_long: 'Son texte est trop long pour le modèle.'
	},
	useReading: 'Utiliser cette lecture',
	useReadingOf: (job, model, title) => `Utiliser la lecture de « ${job} » (${model}) pour ${title}`,
	readIntoText: (n) =>
		n === 1
			? 'Le lire sous forme de texte dans Nouveau traitement'
			: `Lire ces ${n} documents sous forme de texte dans Nouveau traitement`,
	since: (day) => `Depuis la sélection du ${day}`,
	mark: {
		added: 'Nouveau depuis la dernière sélection',
		changed: 'Modifié depuis la dernière sélection',
		unread: 'Confié la dernière fois, jamais lu'
	},
	added: (n) => (n <= 1 ? `${n} ajouté` : `${n} ajoutés`),
	changedInputs: (n) => (n <= 1 ? `${n} modifié` : `${n} modifiés`),
	unchanged: (n) => (n <= 1 ? `${n} inchangé` : `${n} inchangés`),
	unread: (n) => (n <= 1 ? `${n} confié alors et jamais lu` : `${n} confiés alors et jamais lus`),
	removed: (n) => (n <= 1 ? `${n} ne continue plus` : `${n} ne continuent plus`),
	removedWhy: {
		set_aside: 'écarté depuis',
		undecided: 'sans décision à présent',
		not_readable: 'impossible à lire à présent',
		gone: 'n’est plus parmi ces documents'
	},
	moreRemoved: (n) => (n === 1 ? 'et 1 autre' : `et ${n} autres`),
	pipelineChanged:
		'La configuration a changé depuis (son modèle, son prompt ou ses réglages) : les documents qu’elle avait lus auparavant sont relus.',
	nothingBefore: 'Cette configuration n’a lu aucune sélection antérieure de ces documents.',

	start: 'Avant de lancer',
	costUnknown:
		'inconnu : un modèle n’a pas de tarif publié, ou la durée d’un enregistrement n’a pas pu être lue',
	firstTime: (n) =>
		n === 1
			? '1 de ces documents quitte cet ordinateur pour la première fois.'
			: `${n} de ces documents quittent cet ordinateur pour la première fois.`,
	results: 'Résultats',
	chooseFolder: 'Choisir un dossier…',
	ownPlace: 'Là où la configuration le prévoit',
	name: 'Nom du traitement',
	nothing:
		'Il n’y a rien à lire : aucun document gardé ici n’a de nouveauté pour cette configuration.',
	noFolder: 'Choisissez un dossier pour les résultats : ces fichiers n’en ont pas.',
	leaveBehind: (n) =>
		n === 1
			? 'Continuer sans le document gardé qui ne peut pas suivre'
			: `Continuer sans les ${n} documents gardés qui ne peuvent pas suivre`,
	mustLeave:
		'Choisissez une lecture, ou faites lire ce qui n’a pas encore de texte ; cochez pour continuer sans.',
	go: (n) => (n === 1 ? 'Continuer avec 1 document' : `Continuer avec ${n} documents`),
	going: 'Lancement…',
	changedNotice:
		'Quelque chose a changé après cet affichage : rien n’a donc été créé ni envoyé. Voici la sélection telle qu’elle est à présent : revoyez-la, puis continuez.',

	before: 'Ce qui a continué auparavant',
	beforeNone: 'Aucune sélection de ce projet n’a encore continué.',
	went: (n, pipeline) => `${documents(n)} vers « ${pipeline} »`,
	of: (collection) => `de « ${collection} »`,
	chosenBefore: (n) =>
		n <= 1 ? '(choisi dans le tableau comparatif)' : '(choisis dans le tableau comparatif)',
	left: (b, a, undecided) => `${behind(b)}, ${aside(a)}, ${undecided} sans décision`,
	readBefore: (n) => `${n} lu${n <= 1 ? '' : 's'} par un traitement antérieur`,
	job: (name) => `Ouvrir le traitement « ${name} »`,
	jobGone: 'Son traitement a été supprimé.',
	show: 'Afficher les documents',
	hide: 'Masquer les documents',
	export: 'Exporter…',
	exportHint:
		'Ce qui a continué, document par document : vos décisions, les lectures et lequel des fichiers du traitement chacun est devenu. Un fichier JSON, accompagné d’un classeur Excel et d’un CSV.',
	exported: 'Sélection exportée.',
	fileName: (job) => `${job} - sélection`,

	madeFrom: (project, day) =>
		`Créé à partir de la sélection vérifiée de « ${project} », le ${day}.`,
	madeOf: (k, b, a, undecided) =>
		`${documents(k)} ${k <= 1 ? 'gardé' : 'gardés'} ; ${behind(b)}, ${aside(a)}, ${undecided} sans décision.`,
	see: 'Voir la sélection'
};
