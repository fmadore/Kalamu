// The French interface: a project's comparison table (#675), its documents side by side with
// what its analyses answered of each. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

const documents = (n: number) => (n <= 1 ? `${n} document` : `${n} documents`);

export const matrix: Messages['matrix'] = {
	title: 'Tableau comparatif',
	lede: 'Ce que vos analyses ont répondu, une ligne par document. Ouvrez une réponse pour lire les passages sur lesquels elle repose. Ouvrir ce tableau n’envoie rien et n’interroge aucun modèle.',
	loading: 'Réunion des réponses…',
	empty: (prompt) =>
		`Aucune analyse n’a encore lu ces documents. Lancez-en une, par exemple « ${prompt} », et ses réponses figureront ici côte à côte.`,

	decisions: {
		kept: (n) => `Gardés (${n})`,
		set_aside: (n) => `Écartés (${n})`,
		undecided: (n) => `Sans décision (${n})`,
		all: (n) => `Tous (${n})`
	},
	analyses: 'Analyses comparées',
	readOf: (read, all) => `${read} lu${read <= 1 ? '' : 's'} sur ${all}`,
	stands: 'Plusieurs lectures',
	standsFor: (analysis) => `Plusieurs lectures par « ${analysis} »`,
	standsHint:
		'Quand un document a été lu plusieurs fois, la lecture dont les réponses sont comparées.',
	oneByOne: 'Je choisis',
	kind: (model, prompt, n) => `${model}${prompt ? `, ${prompt}` : ''} (${n})`,
	newestPrompt: 'le prompt le plus récent',
	promptOf: (day) => `le prompt du ${day}`,
	askedBefore: (day) => `La question vient du prompt du ${day}, modifié depuis.`,

	statesLegend: 'N’afficher que les documents',
	states: {
		read: 'Lu',
		to_choose: 'Lecture à choisir',
		waiting: 'En attente',
		failed: 'En échec',
		not_read: 'Non lu',
		incomplete: 'Texte incomplet',
		changed: 'Source modifiée',
		earlier_version: 'Prompt antérieur',
		to_review: 'Non relu',
		reviewed: 'Relu'
	},
	stateHints: {
		read: 'Ses réponses figurent dans le tableau.',
		to_choose: 'Il a été lu plusieurs fois, et aucune lecture n’est encore choisie.',
		waiting: 'Un traitement l’a reçu et ne l’a pas encore lu.',
		failed: 'Un traitement l’a reçu et n’a pas pu le lire.',
		not_read: 'Aucun traitement de cette analyse ne l’a reçu.',
		incomplete: 'Il manque des pages au texte qui a été lu, ou il n’a pas été lu jusqu’au bout.',
		changed: 'Son texte ou son fichier n’est plus celui qui a été lu.',
		earlier_version: 'Il a été lu avec une version antérieure du prompt.',
		to_review: 'Vous n’avez pas marqué ses réponses comme relues.',
		reviewed: 'Vous avez marqué ses réponses comme relues.'
	},

	find: 'Chercher dans le tableau',
	findPlaceholder: 'Un mot, un auteur, un lieu…',
	withAnswer: 'Avec la réponse…',
	answersOf: (column, own) => `${column} : ${own}`,
	counted: (value, n) => `${value} (${n})`,
	withoutAnswer: 'Sans réponse dans',
	answerIs: (field, value) => `${field} : ${value}`,
	noAnswerIn: (field) => `${field} : sans réponse`,
	stopAsking: (asked) => `Ne plus demander « ${asked} »`,
	sameEntry:
		'Les réponses demandées dans une même colonne sont cherchées dans une seule et même entrée.',
	orders: { title: 'Titre', author: 'Auteur', year: 'Année' },
	columns: (shown, all) => (shown === all ? `Colonnes (${all})` : `Colonnes (${shown} sur ${all})`),
	columnsLegend: 'Colonnes affichées',
	everyColumn: 'Afficher toutes les colonnes',
	answeredBy: (n) => `une réponse dans ${documents(n)}`,
	shown: (kept, all) => (kept === all ? documents(all) : `${kept} sur ${documents(all)}`),
	noDocument: 'Aucun document ne porte ici cette décision ou cette étiquette.',
	noMatch: 'Aucun document ne correspond.',
	clear: 'Tous les afficher',

	document: 'Document',
	reading: 'Lecture',
	memos: (n) => (n <= 1 ? `${n} mémo` : `${n} mémos`),
	addMemo: 'Ajouter un mémo',
	memosOn: (title) => `Mémos sur « ${title} »`,
	noAnswer: 'Sans réponse',
	notAsked: 'Non demandé',
	corrected: 'Corrigé par vous',
	passages: (n) => (n <= 1 ? `${n} passage` : `${n} passages`),
	moreEntries: (n) => (n <= 1 ? `et ${n} autre` : `et ${n} autres`),
	apart: (n) => (n <= 1 ? `${n} mise à part` : `${n} mises à part`),
	readBy: (model, day) => `${model}, ${day}`,
	openReview: 'Ouvrir la relecture',
	openReviewOf: (title) => `Ouvrir la relecture de « ${title} »`,
	otherReadings: (n) => (n <= 1 ? `${n} autre lecture` : `${n} autres lectures`),
	otherReadingsOf: (n, title) =>
		n <= 1 ? `${n} autre lecture de « ${title} »` : `${n} autres lectures de « ${title} »`,
	missing: (n, list) => (n <= 1 ? `Page ${list} manquante` : `Pages ${list} manquantes`),
	partsFailed: (n, list) => (n <= 1 ? `Partie ${list} non lue` : `Parties ${list} non lues`),
	reworded: 'Autre formulation auparavant',
	differs: 'Sa formulation ou ses choix ont changé d’une version du prompt à l’autre.',
	keys: 'Les flèches passent d’une réponse à l’autre, Entrée en ouvre une, Échap la referme.',

	why: {
		to_choose: (n) => `Lu ${n} fois. Choisissez la lecture à comparer :`,
		waiting: (job) => `« ${job} » ne l’a pas encore lu.`,
		failed: (job) => `« ${job} » n’a pas pu le lire.`,
		not_read: 'Cette analyse ne l’a pas lu.'
	},
	chosenHint:
		'La lecture que vous choisissez devient celle que le projet retient pour ce document.',

	noAnswerHint:
		'Le modèle n’a rien répondu ici. Ce n’est pas un résultat : ce qu’il n’a pas vu peut se trouver dans le texte. Lisez le document avant d’écrire que l’auteur n’en dit rien.',
	notAskedHint:
		'Le prompt qui a lu ce document ne posait pas cette question : une autre version la pose. Relisez le document pour avoir une réponse.',
	noPassageHint:
		'Cette réponse ne cite aucun passage du texte : rien ici ne montre d’où elle vient. Vérifiez-la dans le document.',
	reason: 'La raison donnée par le modèle',
	setApart: (n) =>
		n <= 1
			? `${n} autre réponse est mise à part dans la relecture : aucun mot du texte ne l’appuie.`
			: `${n} autres réponses sont mises à part dans la relecture : aucun mot du texte ne les appuie.`,
	from: (model, day, job) => `Lu par ${model} le ${day}, dans « ${job} ».`,
	inTable: 'Dans le tableau',
	preferred: 'Retenue',
	showOneOf: (said) => `Voir dans le texte de sa relecture : ${said}`,

	lacking: (n) =>
		n <= 1
			? `Il reste ${n} document à lire, ou modifié depuis.`
			: `Il reste ${n} documents à lire, ou modifiés depuis.`,
	outdated: (n) =>
		n <= 1
			? `${n} document a été lu avec un prompt antérieur.`
			: `${n} documents ont été lus avec un prompt antérieur.`,
	read: (n) => (n <= 1 ? 'Le lire…' : `Lire ces ${n} documents…`),
	readAgain: (n) => (n <= 1 ? 'Le relire…' : `Relire ces ${n} documents…`),
	readHint:
		'Ouvre la sélection vérifiée avec ces seuls documents : ce qui est lu et ce que cela coûte s’affichent avant tout envoi.',
	savePipeline: (job) =>
		`Aucune configuration enregistrée ne pose encore ces questions. Enregistrer les réglages de « ${job} » comme configuration, pour les lire avec elle ?`,

	exportMenu: 'Exporter',
	exportMenuLabel: 'Exporter le tableau comparatif',
	exportTable: 'Tableau comparatif…',
	exportTableHint:
		'Les documents et les colonnes affichés, une ligne par document : un classeur Excel, avec un fichier CSV à côté.',
	exportPassages: 'Passages à l’appui…',
	exportPassagesHint:
		'Une ligne par passage à l’appui des réponses affichées, reliée au tableau par document_id : un classeur Excel, avec un fichier CSV à côté.',
	noPassages: 'Aucune colonne affichée ne cite son texte.',
	exportProfile: (name) => `Avec le profil « ${name} »…`,
	exportProfileHint:
		'Les documents affichés, dans les colonnes de votre profil d’export : un fichier JSON, avec un classeur Excel et un fichier CSV à côté.',
	exportedTable: 'Tableau comparatif exporté.',
	exportedPassages: 'Passages à l’appui exportés.',
	tableName: (project) => `${project} - comparaison`,
	passagesName: (project) => `${project} - passages`,
	profileName: (project, profile) => `${project} - ${profile}`
};
