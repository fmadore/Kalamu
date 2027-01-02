// The French interface: the review of a job’s results. Assembled with the other parts in
// `index.ts`.

import type { Messages } from '../en/index.js';

export const review: Messages['review'] = {
	title: 'Relecture',
	back: 'Retour au traitement',
	page: (label: string) => `Page ${label}`,
	pageLabelled: (page: string, label: string) => `${page} · ${label}`,
	pageHalf: (n: number, half: 'left' | 'right') =>
		`Page ${n}, moitié ${half === 'left' ? 'gauche' : 'droite'}`,
	pageHalfShort: (n: number, half: 'left' | 'right') => `${n}${half === 'left' ? 'g' : 'd'}`,
	passage: (n: number) => `Passage ${n}`,
	chapter: (n: number, title: string | null, part: number | null) => {
		const base = title ? `Chapitre ${n} · ${title}` : `Chapitre ${n}`;
		return part ? `${base} (partie ${part})` : base;
	},
	turns: (n: number, first: number, last: number) =>
		`Morceau ${n} (prises de parole ${first} à ${last})`,
	segment: (label: string) => `À partir de ${label}`,
	document: 'Document entier',
	video: 'Vidéo entière',
	openVideo: 'Ouvrir sur YouTube',
	originalFile: (name: string) => `Original : ${name}`,
	originalHint: 'Ouvrir l’image d’origine de cette page',
	videoPlayer: 'La vidéo, dans le lecteur de YouTube',
	videoHint: 'Cliquez sur une ligne pour lire la vidéo à partir de là.',
	videoHintOpen: 'Cliquez sur une ligne pour ouvrir la vidéo à ce moment sur YouTube.',
	playVideo: 'Lire la vidéo',
	playVideoNote: 'Lue depuis YouTube, dans son lecteur à confidentialité renforcée.',
	videoBlocked:
		'Cette vidéo ne peut pas être lue ici : son propriétaire ne l’autorise peut-être pas, ou cet ordinateur est hors ligne.',
	videoNotHere:
		'Le lecteur de YouTube ne lit pas les vidéos dans Kalamu sur cet ordinateur. Ouvrez plutôt la vidéo sur YouTube.',
	previous: 'Précédent',
	next: 'Suivant',
	source: 'Source',
	panes: 'Disposition de la relecture',
	split: 'Vue partagée',
	textPane: 'Texte',
	showOriginal: 'Voir le texte de départ',
	showOriginalHint: 'Le texte de la page tel que le modèle l’a reçu, à la place de l’image',
	showPage: 'Voir la page',
	showPageHint: 'L’image de la page, à la place du texte reçu par le modèle',
	itemMenu: (name: string) => `Que faire de « ${name} » ?`,
	renameItem: 'Renommer',
	removeItem: 'Retirer des réponses',
	itemKeys:
		'Marqué dans la source tant qu’il a le focus. Entrée, ou la touche de menu, le renomme ou le retire.',
	pageImage: 'Image de la page : les flèches la déplacent, avec Maj par pas plus longs',
	itemRemoved: (name: string) => `« ${name} » retiré des réponses`,
	itemEverywhere:
		'Modifié dans les réponses corrigées de ce document, pour chaque modèle qui l’a relevé. Les réponses du modèle sont conservées.',
	/** The button at the end of a list answer that opens a field to add to it. */
	addItem: 'Ajouter',
	addTo: (field: string) => `Ajouter à « ${field} »`,
	addName: (field: string) =>
		`Ajouter à « ${field} » : un nom, ou plusieurs séparés par des points-virgules`,
	addChoice: (field: string) => `Choix à ajouter à « ${field} »`,
	addPlaceholder: 'Un nom ; un autre nom',
	addHint:
		'Entrée ajoute et garde le champ ouvert ; Échap le ferme. Ajouté pour chaque modèle qui a lu le document ; les réponses des modèles sont conservées.',
	addEmpty: 'Saisissez un nom à ajouter.',
	allChosen: 'Tous les choix sont déjà dans la liste.',
	itemsAdded: (names: string[]) =>
		names.length === 1
			? `« ${names[0]} » ajouté aux réponses`
			: `${names.map((n) => `« ${n} »`).join(', ')} ajoutés aux réponses`,
	alreadyListed: (names: string[]) =>
		`Déjà dans la liste : ${names.map((n) => `« ${n} »`).join(', ')}`,
	notAChoice: (names: string[]) =>
		`Ne fait pas partie des choix de ce champ : ${names.map((n) => `« ${n} »`).join(', ')}`,
	/** Read after a name the researcher added or renamed, which no model listed. */
	yours: (name: string) => `${name}, votre correction`,
	yoursHint: 'Ajouté ou renommé par vous ; aucun modèle ne l’a relevé',
	choiceKeys:
		'Marqué dans la source tant qu’il a le focus. Entrée, ou la touche de menu, le retire.',
	edit: 'Corriger',
	save: 'Enregistrer la correction',
	discard: 'Abandonner les modifications',
	revert: 'Revenir au texte du modèle',
	reviewed: 'Relu',
	markReviewed: 'Marquer comme relu',
	corrected: 'Corrigé',
	cutOtherwise:
		'A découpé l’enregistrement à d’autres moments : son texte n’est pas comparé à cette partie',
	showItsText: 'Afficher son texte',
	showDiff: 'Mettre en évidence les différences',
	showDifferences: (n: number) =>
		n <= 1 ? `Mettre en évidence ${n} différence` : `Mettre en évidence ${n} différences`,
	scores: 'Scores',
	cer: 'Taux d’erreur par caractère',
	wer: 'Taux d’erreur par mot',
	scoredPages: (n: number) => (n === 1 ? 'sur 1 page relue' : `sur ${n} pages relues`),
	noReference:
		'Corrigez une page, ou marquez-la comme relue, pour évaluer les modèles par rapport à elle. En attendant, la vue montre où ils divergent.',
	agreement: (pct: string) => `${pct} de différence`,
	truncated:
		'La réponse du modèle s’est arrêtée ici à sa longueur maximale : la fin manque peut-être. Vérifiez-la sur la source, ou corrigez-la.',
	truncatedFilter:
		'Le filtre du fournisseur a arrêté ici la réponse du modèle : la fin manque peut-être. Vérifiez-la sur la source, ou corrigez-la ; un autre modèle la lira peut-être en entier.',
	truncatedOther:
		'Le fournisseur a arrêté ici la réponse du modèle avant la fin : la fin manque peut-être. Vérifiez-la sur la source, ou corrigez-la.',
	truncatedRepetition:
		'Kalamu a arrêté ici la réponse du modèle parce qu’il écrivait les mêmes mots encore et encore. Faites relire la page par un autre modèle, ou faites-la d’abord pivoter ou recadrez-la.',
	warningNoSpeakers:
		'Des étiquettes de locuteurs avaient été demandées, mais le modèle n’en a renvoyé aucune pour ce passage.',
	warningEmptyTranscript:
		'Le modèle n’a renvoyé aucun texte parlé pour ce passage. Vérifiez l’enregistrement ou essayez un autre modèle.',
	warningBadTimestamps:
		'Certains repères temporels du modèle reviennent en arrière ou dépassent la fin de ce passage. Vérifiez le minutage à l’écoute.',
	warningUntranslated:
		'Le modèle a rendu ce texte mot pour mot. À moins qu’il ne soit déjà dans la langue demandée, il n’est pas traduit : essayez un autre modèle.',
	wordless: (stretches: string) =>
		`Aucun mot ${stretches}. L’enregistrement est peut-être silencieux à cet endroit, ou le modèle a laissé de côté ce qui s’y dit : écoutez pour vérifier.`,
	fromTo: (from: string, to: string) => `de ${from} à ${to}`,
	moreStretches: (n: number) => (n === 1 ? 'une autre fois' : `${n} autres fois`),
	otherLetters: (found: string) =>
		`Lettres d’un autre alphabet : ${found}. Vérifiez ces mots sur la source.`,
	lettersIn: (alphabet: string, words: string) => `${alphabet} dans ${words}`,
	quotedWord: (word: string) => `« ${word} »`,
	moreWords: (n: number) => (n === 1 ? '1 autre' : `${n} autres`),
	alphabets: {
		latin: 'latin',
		romanian: 'roumain',
		greek: 'grec',
		cyrillic: 'cyrillique',
		arabic: 'arabe',
		hebrew: 'hébreu',
		ethiopic: 'éthiopien',
		devanagari: 'devanagari',
		armenian: 'arménien',
		georgian: 'géorgien',
		chinese: 'chinois',
		japanese: 'japonais',
		korean: 'coréen'
	},
	noPreview: 'Pas d’aperçu pour ce type de fichier.',
	notDone: 'Pas encore lu.',
	saved: 'Enregistré ; les fichiers de résultats suivent dans quelques secondes.',
	pieceReviewed: (label: string) => `${label}, relu`,
	pieceNumbered: (number: string, label: string) => `${number}, ${label}`,
	zoomOutShortcut: '−',
	zoomInShortcut: '+',
	zoomFitShortcut: '0',
	zoomIn: 'Agrandir',
	zoomOut: 'Réduire',
	zoomHint: (key: string) =>
		`${key} + molette : zoomer · glisser : déplacer · double-clic : agrandir`,
	turnLeft: 'Faire pivoter la page vers la gauche',
	turnRight: 'Faire pivoter la page vers la droite',
	regionsShow: 'Afficher les zones de texte',
	regionsHint:
		'Encadre les blocs, les lignes et les mots que le modèle a situés sur la page ; choisissez-en un pour trouver son texte',
	regionsFallback:
		'Ce modèle n’a pas situé le texte sur cette page : comparez le texte à la page entière.',
	regionsLabel: 'Zones de texte de la page : les flèches passent de l’une à l’autre',
	regionMarked: 'Marqué dans le texte.',
	regionNotPlaced:
		'Non marqué dans le texte : ces mots y figurent plusieurs fois, ou pas exactement tels qu’ils ont été lus.',
	regionNotPlacedCorrected:
		'Non marqué dans le texte : la page a été corrigée, et ces mots n’y figurent plus une seule fois tels qu’ils ont été lus.',
	regionEstimated:
		'Approximatif : le modèle n’a situé que le bloc entier, ses lignes et ses mots sont donc estimés.',
	regionClose: 'Fermer',
	regionEdit: {
		ownHint: 'Affiche les zones que vous avez tracées sur la page, et permet d’en tracer d’autres',
		/** The switch where a page has only the researcher's own regions. */
		showOwn: 'Afficher les zones',
		draw: 'Tracer une zone',
		drawHint:
			'Faites glisser sur la page pour encadrer une partie. Appuyez de nouveau pour placer un cadre au milieu de la page et le déplacer avec les flèches.',
		drawing:
			'Faites glisser sur la page pour tracer le cadre, ou appuyez de nouveau sur « Tracer une zone » pour en placer un au milieu. Échap annule.',
		adjusting: (shift: string) =>
			`Faites glisser le cadre pour le déplacer, ou ses coins et ses côtés pour en changer la taille. Au clavier : les flèches le déplacent, ${shift} et les flèches changent sa taille, Entrée enregistre, Échap annule.`,
		box: 'Le cadre de la zone',
		moveResize: 'Déplacer ou changer la taille',
		done: 'Terminé',
		cancel: 'Annuler',
		remove: 'Supprimer',
		putBack: 'Remettre le cadre du modèle',
		adjusted:
			'Vous avez déplacé ce cadre ou changé sa taille. Celui du modèle est conservé et peut être remis.',
		yours: 'Votre zone',
		ownName: (text: string) => (text ? `Votre zone : ${text}` : 'Votre zone'),
		adjustedName: (text: string) => `${text} (votre cadre)`,
		text: 'Ce qui est écrit ici (facultatif)',
		textHint: (keys: string) => `Enregistré quand vous quittez le champ, ou avec ${keys}.`,
		moveCard: 'Déplacer ce panneau',
		moveCardHint:
			'Faites glisser pour écarter ce panneau, ou utilisez les flèches haut et bas. Un double-clic le remet en place.',
		menu: 'Que faire de cette zone',
		copyText: 'Copier son texte',
		read: 'Relire cette zone…',
		saved: 'Zone enregistrée.',
		removed: 'Zone supprimée.',
		putBackDone: 'Le cadre du modèle est remis.',
		noPositions:
			'Ce modèle n’a pas situé le texte sur cette page : comparez le texte à la page entière, ou tracez une zone vous-même.',
		noneYet:
			'Aucune zone sur cette page pour l’instant. Tracez-en une autour d’une partie à noter.',
		said: {
			right: 'Déplacé à droite',
			left: 'Déplacé à gauche',
			up: 'Déplacé vers le haut',
			down: 'Déplacé vers le bas',
			wider: 'Plus large',
			narrower: 'Plus étroit',
			taller: 'Plus haut',
			shorter: 'Moins haut'
		}
	},
	play: 'Lire',
	pausePlayback: 'Pause',
	position: 'Position dans ce segment',
	noAudio: 'Ce segment n’a pas pu être lu.',
	lines: 'Lignes de la transcription',
	noTimings:
		'Ce modèle n’a pas donné de minutage : les lignes ne peuvent pas suivre l’enregistrement.',
	reviewedOf: (n: number, total: number) => `${n} relu${n > 1 ? 's' : ''} sur ${total}`,
	readingText: 'Texte lu',
	correcting: 'Correction',
	noText: '(aucun texte)',
	speakers: 'Locuteurs',
	speakersHint:
		'Donnez de vrais noms aux étiquettes du modèle. Ils les remplacent ici et dans chaque fichier ; le texte du modèle lui-même est conservé.',
	speakerPlaceholder: 'Nom',
	speakerName: (label: string) => `Nom pour ${label}`,
	speakerRole: (label: string) => `Rôle pour ${label}`,
	speakerRoles: {
		none: 'Sans rôle',
		interviewer: 'Enquêteur / Enquêtrice',
		interlocutor: 'Interlocuteur / Interlocutrice',
		interpreter: 'Interprète',
		other: 'Autre participant'
	},
	saveNames: 'Enregistrer les noms',
	namesSaved: 'Noms enregistrés ; les fichiers de résultats suivent dans quelques secondes.',
	speakersPieces:
		'Cet enregistrement a été envoyé en plusieurs segments : une même étiquette peut désigner une personne différente dans chacun. Les noms s’appliquent à tout l’enregistrement.',
	yourCorrections: 'Vos corrections',
	answers: 'Réponses',
	noneFound: 'Rien de relevé',
	onePerLine: 'Un par ligne.',
	reviewedShortcut: '↵',
	markNotReviewed: 'Marquer comme non relu',
	pages: 'Pages',
	differences: (n: number) => (n <= 1 ? `${n} différence` : `${n} différences`),
	noDifferences: 'Les modèles concordent',
	noneChanged: 'Aucun mot changé',
	previousDifference: 'Différence précédente',
	nextDifference: 'Différence suivante',
	differenceOf: (n: number, total: number) => `${n} sur ${total}`,
	disagree: 'Les modèles lisent ce passage différemment',
	corrected_here: 'Vous avez corrigé ce passage',
	useReading: 'Mettre dans le texte',
	wordsChanged:
		'Les mots de cet endroit venaient d’être modifiés : cette lecture n’a pas été mise dans le texte. Choisissez-la de nouveau.',
	showReadings: 'Afficher les versions à cet endroit',
	copyCompared: 'Copier tout le texte comparé',
	compareMenu: 'Que faire dans le texte comparé',
	inUse: 'Dans le texte',
	ownReading: 'Votre propre lecture',
	ownReadingPlaceholder: 'Ce que porte la source',
	apply: 'Appliquer',
	readingKept: 'Le texte du modèle est conservé ; votre choix est enregistré comme correction.',
	modelText: (label: string) => `${label}, texte du modèle`,
	models: 'Modèles',
	legendDiffer: 'Les modèles divergent',
	legendCorrected: 'Votre correction',
	fitWidth: 'Ajuster à la largeur',
	compare: 'Comparer',
	compareWith: 'Texte comparé',
	closeCompare: 'Fermer la comparaison',
	resizeSource: 'Redimensionner la source et le texte',
	resizeCompare: 'Redimensionner le texte et le texte comparé',
	addedHere: 'Un autre modèle ajoute des mots ici',
	leftOutHere: 'Ce modèle omet des mots ici',
	pickReading: 'Choisir la bonne version',
	moveReadings: 'Déplacer cette boîte (faites-la glisser ou utilisez les flèches)',
	original: 'Texte d’origine',
	changedHere: 'La correction a modifié ce passage',
	legendChanged: 'Modifié par rapport à l’original',
	originalSiglum: 'O',
	contentsTitle: 'Table des matières',
	entries: (n: number) => (n <= 1 ? `${n} entrée` : `${n} entrées`),
	entryPages: 'Pages',
	entryTitle: 'Titre',
	addEntry: 'Ajouter une entrée',
	removeEntry: 'Retirer cette entrée',
	goToPage: (page: string) => `Afficher la page ${page}`,
	pageReading: 'Lu sur cette page',
	pageNote: 'Aussi sur cette page',
	notCombined: 'Les pages n’ont pas encore été regroupées.',
	editEntries: 'Corriger les entrées',
	search: 'Rechercher',
	searchShortcut: 'F',
	table: 'Tableau',
	copyText: 'Copier le texte',
	copyTextHint: 'Copier le texte : le texte affiché, en texte brut, avec vos corrections',
	copyMenu: 'Autres façons de copier le texte',
	copyShown: 'Copier le texte affiché',
	copyDocument: 'Copier le texte de tout le document',
	textCopied: 'Texte copié.',
	documentCopied: 'Le texte de tout le document est copié.',
	searchText: 'Rechercher dans ce document',
	searchEntries: 'Rechercher dans les entrées',
	found: (n: number) => (n <= 1 ? `${n} trouvé` : `${n} trouvés`),
	foundAt: (at: number, n: number) => `${at} sur ${n}`,
	notFound: 'Introuvable',
	previousMatch: 'Occurrence précédente',
	nextMatch: 'Occurrence suivante',
	listMatches: 'Liste',
	listMatchesHint: 'Lister les occurrences par page',
	matches: 'Occurrences',
	moreMatches: (shown: number, n: number) => `Les ${shown} premières sur ${n} sont listées.`,
	closeSearch: 'Fermer la recherche',
	entriesFound: (n: number, total: number) => `${n} ${n <= 1 ? 'entrée' : 'entrées'} sur ${total}`,
	noEntryFound: 'Aucune entrée ne contient ces mots.',
	searchAnswers: 'Rechercher dans les réponses',
	searchAnswersAndText: 'Rechercher dans les réponses et le document',
	answersFound: (n: number, total: number) =>
		`${n} ${n <= 1 ? 'réponse' : 'réponses'} sur ${total}`,
	inDocument: (n: number) => `${n} dans le document`,
	noAnswerFound: 'Aucune réponse ne contient ces mots.',
	rowsTitle: 'Lignes de cette page',
	rows: (n: number) => (n <= 1 ? `${n} ligne` : `${n} lignes`),
	rowNumber: 'N°',
	rowActions: 'Ligne',
	noRows: 'Aucune entrée n’a été relevée sur cette page.',
	rowsNotRead:
		'Cette page n’a pas pu être lue : ses entrées manquent. Relancez-la depuis la page du traitement.',
	addRow: 'Ajouter une ligne',
	insertRow: (n: number) => `Ajouter une ligne après la ligne ${n}`,
	removeRow: (n: number) => `Retirer la ligne ${n}`,
	cell: (column: string, n: number) => `${column}, ligne ${n}`,
	noChoice: 'Aucun',
	rowsBy: 'Lignes relevées par',
	rowsKept:
		'Chaque modification est enregistrée aussitôt, à part des lignes du modèle, qui restent telles quelles. Séparez les noms d’une liste par des points-virgules.'
};

/** Corriger avec un modèle un passage sélectionné dans la vérification d’un texte. */
export const passage: Messages['passage'] = {
	menu: 'Que faire du texte sélectionné',
	copy: 'Copier',
	correct: 'Corriger ce passage avec un modèle…',
	button: 'Corriger avec un modèle…',
	buttonHint:
		'Demander à un modèle de corriger le texte sélectionné. Rien ne change tant que vous n’acceptez pas sa proposition.',
	title: 'Corriger un passage avec un modèle',
	passage: 'Passage sélectionné',
	context: 'Contexte envoyé avec lui, à ne pas modifier',
	chars: (n: number) => (n <= 1 ? `${n} caractère` : `${n} caractères`),
	sentCloud: (provider: string, context: number) =>
		`Envoyé à ${provider} : le passage sélectionné et jusqu’à ${context} caractères avant et après lui, pris sur la même page ou partie et signalés comme contexte que le modèle ne doit pas modifier. Rien d’autre du document n’est envoyé.`,
	sentOffline: (model: string) => `Lu sur cet ordinateur par ${model} ; rien n’est envoyé.`,
	sentServer: (server: string, host: string, context: number) =>
		`Envoyé au serveur « ${server} » à l’adresse ${host} : le passage sélectionné et jusqu’à ${context} caractères avant et après, pris dans la même page ou partie et signalés comme un contexte que le modèle ne doit pas modifier. Rien d’autre du document n’est envoyé.`,
	cut: 'La sélection débordait du texte de cette page ou partie : seul ce texte est pris.',
	tooShort: (n: number) => `Sélectionnez au moins ${n} lettres ou chiffres.`,
	tooLong: (n: number, max: number) =>
		`La sélection compte ${n} caractères. ${max} au plus sont envoyés à la fois, pour que le passage corrigé revienne entier en une seule réponse ; corrigez un texte plus long avec un traitement de correction.`,
	costAbout: (usd: string) => `Environ ${usd}`,
	costStored: 'Déjà demandé : la proposition gardée est montrée de nouveau, sans frais.',
	costOffline: 'Sur cet ordinateur, sans frais.',
	costUnknown: 'Ce modèle n’a pas de prix publié.',
	noKey: (provider: string) => `Ajoutez d’abord une clé pour ${provider} dans Paramètres.`,
	notInstalled: (model: string) => `Téléchargez d’abord ${model} dans Paramètres.`,
	ask: 'Demander une proposition',
	waiting: (model: string) => `En attente de ${model}…`,
	stop: 'Ne plus attendre',
	stopped:
		'Vous n’attendez plus. Si la réponse arrive quand même, elle est gardée, et redemander ne coûtera rien.',
	ready: 'Proposition prête.',
	proposal: 'Correction proposée, modifications signalées',
	removed: 'supprimé',
	added: 'ajouté',
	notes: {
		context_removed: 'Le modèle a renvoyé une partie du contexte ; elle a été retirée.',
		commentary_removed:
			'Le modèle a ajouté ses propres mots autour du passage ; ils ont été retirés.',
		length_changed:
			'La proposition est bien plus longue ou plus courte que le passage : vérifiez-la de près.',
		unchanged: 'Le modèle n’a rien trouvé à corriger.'
	},
	accept: 'Accepter',
	edit: 'Modifier avant d’accepter',
	editLabel: 'Correction proposée, à modifier',
	discard: 'Écarter',
	failed: (reason: string) =>
		`Pas de proposition (${reason}). Une réponse qui n’est pas une correction du passage n’est pas proposée : réessayez, ou essayez un autre modèle ou un autre prompt.`,
	changed:
		'Le texte sélectionné a changé pendant que le modèle répondait : la proposition n’a pas été appliquée.',
	lookAgain: 'Revoir le texte',
	accepted: 'Passage corrigé ; les fichiers de résultats suivent dans quelques secondes.',
	undone: 'Correction du passage annulée.'
};

export const regionReading: Messages['regionReading'] = {
	title: 'Relire cette zone',
	picture: 'La partie de la page qui sera lue',
	noPicture: 'La partie de la page à l’intérieur du cadre sera lue.',
	readBy: (model: string) => `Lu par ${model}`,
	change: 'Choisir un autre modèle',
	defaultPrompt: 'Par défaut',
	sentCloud: (provider: string) =>
		`Seule cette partie de la page est envoyée à ${provider}, sous forme d’image. Rien d’autre du document n’est envoyé.`,
	sentOffline: 'Lu sur cet ordinateur ; rien n’est envoyé.',
	sentServer: (server: string, host: string) =>
		`Seule cette partie de la page est envoyée au serveur « ${server} » à l’adresse ${host}, sous forme d’image. Rien d’autre du document n’est envoyé.`,
	costAbout: (usd: string) => `Environ ${usd}.`,
	costOffline: 'Gratuit, sur cet ordinateur.',
	costStored: 'Déjà lu : sans frais.',
	costUnknown: 'Ce modèle n’a pas de prix publié.',
	noKey: (provider: string) => `Ajoutez d’abord une clé pour ${provider} dans Paramètres.`,
	notInstalled: (model: string) => `Téléchargez d’abord ${model} dans Paramètres.`,
	noModel:
		'Aucun de vos modèles ne lit les images de pages. Ajoutez une clé dans Paramètres, ou téléchargez un modèle qui fonctionne sur cet ordinateur.',
	read: 'Lire',
	waiting: (model: string) => `${model} lit cette partie de la page…`,
	stop: 'Arrêter',
	stopped: 'Arrêté. Si la réponse arrive quand même, elle est gardée, et relire ne coûtera rien.',
	ready: 'Lecture prête.',
	answer: 'Ce que le modèle a lu',
	replaced: 'Les mots actuels du texte de la page, et les nouveaux',
	removed: 'supprimé',
	added: 'ajouté',
	useRegion: 'En faire le texte de cette zone',
	useText: 'Remplacer ces mots dans le texte de la page',
	edit: 'Modifier d’abord',
	editLabel: 'Ce que le modèle a lu, à modifier',
	copy: 'Copier',
	copied: 'Copié.',
	discard: 'Écarter',
	close: 'Fermer',
	nowhere:
		'Kalamu ne sait pas exactement où se trouvent les mots de cette zone dans le texte de la page : vous pouvez copier cette lecture, mais pas la mettre dans le texte.',
	failed: (reason: string) =>
		`Rien à proposer (${reason}). Réessayez, ou choisissez un autre modèle.`,
	changed: 'Les mots du texte de la page ont changé pendant la lecture : rien n’a été remplacé.',
	lookAgain: 'Revoir le texte',
	acceptedRegion: 'Le texte de la zone est enregistré.',
	acceptedText: 'Mots remplacés ; les fichiers de résultats suivent dans quelques secondes.',
	undone: 'Lecture de la zone annulée.'
};
