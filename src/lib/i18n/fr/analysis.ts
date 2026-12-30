// The French interface: analysing texts and interviews: screening, quotations, units, themes and
// memos. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const interview: Messages['interview'] = {
	title: 'Analyser cet entretien',
	lede: 'Kalamu envoie la transcription, telle que vous l’avez corrigée, à un modèle qui en dégage les thèmes, des mots-clés et les passages à citer. Un passage n’est gardé que si ses mots se trouvent dans la transcription.',
	question: 'Sur quoi porte votre recherche ?',
	questionHint:
		'Une phrase ou deux aident le modèle à retenir ce qui compte pour votre travail. Vous pouvez laisser vide.',
	questionPlaceholder:
		'Par exemple : comment les jeunes commerçants trouvent leurs premiers clients, et l’aide que leur apporte leur famille.',
	model: (name: string, provider: string) => `Modèle : ${name} (${provider})`,
	cost: (usd: string) => `Coût estimé : ${usd}`,
	tooLong: (model: string, words: string, most: string) =>
		`Cette transcription est trop longue pour ${model} : environ ${words} mots, alors qu’il en lit environ ${most} à la fois. Choisissez un autre modèle sous Plus de choix.`,
	more: 'Plus de choix',
	start: 'Analyser',
	preparing: 'Préparation de la transcription…',
	jobName: (file: string) => `Analyse d’entretien : ${file}`,
	research: 'Votre recherche',
	researchNew: 'Une nouvelle description',
	keep: 'Garder ce texte pour mes prochains entretiens',
	keptName: 'Nom',
	keptHint: 'Vous pouvez le modifier ou le supprimer dans Prompts.',
	openPrompts: 'Ouvrir Prompts',
	inParts: (n: number) =>
		`Cet entretien est long : il sera lu en ${n} morceaux, puis le tout sera rassemblé.`,
	themes: 'Vos propres thèmes ou votre guide d’entretien',
	themesHint:
		'Facultatif. Un thème par ligne. Ajoutez une définition après un tiret ou deux-points (par ex. Foncier — manière dont les parcelles sont transmises ou disputées). Chaque thème trouvé dit s’il vient de votre liste ou de l’entretien, et les thèmes absents sont listés à part.',
	themesPlaceholder:
		'Par exemple :\nPremiers clients — comment les jeunes commerçants trouvent leurs premiers acheteurs\nL’aide de la famille\nLes tontines',
	presetLabel: 'Approche d’analyse',
	presetNames: {
		'analysis.interview': 'Thèmes et citations',
		'analysis.interview_emic': 'Termes locaux et alternance de codes',
		'analysis.interview_interactional': 'Notes interactionnelles et réflexives',
		'analysis.interview_life_history': 'Récit de vie et liens sociaux',
		'analysis.interview_focus_group': 'Discussion de groupe et consensus',
		'analysis.quasi_identifiers': 'Vérifier les identifiants indirects'
	} as Record<string, string>,
	presetHints: {
		'analysis.interview':
			'Résumé, thèmes (issus du guide ou émergents), mots-clés, personnes/lieux/organisations et citations exactes.',
		'analysis.interview_emic':
			'Termes vernaculaires, expressions et catégories gardés dans leur langue d’origine avec leur contexte et l’alternance de codes.',
		'analysis.interview_interactional':
			'Hésitations, esquives, contradictions, cadrage de l’enquêteur et pistes non approfondies.',
		'analysis.interview_life_history':
			'Tournants biographiques chronologiques, trajectoires et liens familiaux ou institutionnels.',
		'analysis.interview_focus_group':
			'Consensus, désaccords ouverts, voix minoritaires et prises de parole qui orientent le groupe.',
		'analysis.quasi_identifiers':
			'Repère les identifiants indirects qui subsistent après le remplacement des noms : professions, fonctions, liens de parenté, dates ou événements.'
	} as Record<string, string>,
	counterReading:
		'Inclure une contre-lecture (repère les tensions, contre-exemples et silences pour chaque thème)',
	pseudonymisedTitle: 'Analyser cette copie pseudonymisée',
	quasiIdentifiersTitle: 'Vérifier les identifiants indirects de cette copie',
	pseudonymisedLede: (name: string) =>
		`Kalamu n’envoie que la copie que vous venez de lire, sous le nom « ${name} » : jamais le nom ni l’emplacement du fichier d’origine, ni un nom remplacé. Les réponses parlent de Personne 1, Lieu 1, etc.`
};

export const screening: Messages['screening'] = {
	action: 'Lesquels parlent de ma question ?',
	title: 'Lesquels de ces documents parlent de ma question ?',
	lede: 'Kalamu envoie le texte de chaque document, tel que vous l’avez corrigé, à un modèle qui dit s’il parle de votre question, pourquoi, et avec quels passages. Un passage n’est gardé que si ses mots se trouvent dans le document. « Incertain » est une réponse honnête que le modèle peut donner.',
	question: 'Votre question de recherche',
	questionHint: 'En une phrase ou deux, comme vous la poseriez à un collègue.',
	questionPlaceholder:
		'Par exemple : ce que les commerçantes du marché ont demandé au conseil municipal, et ce qu’il a répondu, de 1950 à 1960.',
	documents: (n: number) => (n === 1 ? '1 document sera lu.' : `${n} documents seront lus.`),
	noText: (titles: string, n: number) =>
		n === 1
			? `Laissé de côté, pas encore lu en texte : ${titles}. Lisez-le d’abord avec Nouveau traitement.`
			: `Laissés de côté, pas encore lus en texte : ${titles}. Lisez-les d’abord avec Nouveau traitement.`,
	undecided: (titles: string) =>
		`Laissés de côté, lus plusieurs fois sans lecture retenue : ${titles}. Choisissez-en une dans le document d’abord.`,
	nothing:
		'Aucun de ces documents n’a encore été lu en texte. Lisez-les d’abord avec Nouveau traitement, puis revenez ici.',
	model: (name: string, provider: string) => `Modèle : ${name} (${provider})`,
	cost: (usd: string) => `Coût estimé : ${usd}`,
	tooLong: (files: string, model: string, n: number) =>
		n === 1
			? `Laissé de côté, trop long pour ${model} même lu en morceaux : ${files}. Un autre modèle, sous Plus de choix, pourra peut-être le lire.`
			: `Laissés de côté, trop longs pour ${model} même lus en morceaux : ${files}. Un autre modèle, sous Plus de choix, pourra peut-être les lire.`,
	more: 'Plus de choix',
	start: 'Lancer',
	preparing: 'Préparation des textes…',
	filter: 'Filtrer selon une réponse',
	anyAnswer: 'Toutes les réponses',
	answerCount: (answer: string, n: number) => `${answer} (${n})`,
	group: (field: string, job: string) => `${field} · ${job}`,
	exportTable: 'Exporter tout le tableau',
	exportTableHint:
		'Tous les documents à qui la question a été posée, quelle que soit leur réponse, en tableur et en CSV.',
	exported: 'Tableau exporté, en tableur et en CSV.',
	keep: 'Garder',
	setAside: 'Écarter',
	keptTag: 'Gardé',
	setAsideTag: 'Écarté',
	decided: (tag: string, n: number) =>
		n === 1 ? `1 document étiqueté « ${tag} »` : `${n} documents étiquetés « ${tag} »`,
	docReadInParts: (n: number) =>
		`Ce document était long : il a été lu en ${n} morceaux, puis le tout a été rassemblé.`,
	docPagesNotRead: (first: number, last: number) =>
		first === last
			? `La page ${first} n’a pas pu être lue : la réponse la laisse de côté.`
			: `Les pages ${first} à ${last} n’ont pas pu être lues : la réponse les laisse de côté.`,
	docPassagesNotRead: (first: number, last: number) =>
		`Les passages ${first} à ${last} n’ont pas pu être lus : la réponse les laisse de côté.`,
	passagesOf: (title: string) => `Passages cités de « ${title} »`,
	keepThis: (title: string) => `Garder « ${title} »`,
	setAsideThis: (title: string) => `Écarter « ${title} »`,
	decisionTakenOff: (tag: string) => `Étiquette « ${tag} » retirée`,
	decisionConflict: 'Gardé et écarté : à trancher',
	notReadAgainst: (n: number, question: string) =>
		n === 1
			? `1 document n’a pas encore été lu avec la question « ${question} ».`
			: `${n} documents n’ont pas encore été lus avec la question « ${question} ».`,
	askAgain: 'Poser cette question aux nouveaux documents',
	readAgainSince: (n: number, question: string) =>
		n === 1
			? `1 document a été relu depuis qu’il a été lu avec la question « ${question} » : sa réponse porte sur le texte d’avant.`
			: `${n} documents ont été relus depuis qu’ils ont été lus avec la question « ${question} » : leurs réponses portent sur les textes d’avant.`,
	askAgainAll: 'Leur poser cette question',
	askedSince: (when: string) => `posée la première fois le ${when}`,
	promptChanged:
		'Le prompt a changé depuis que cette question a été posée. Les nouvelles réponses seront rangées à part des précédentes, dans le filtre comme dans le tableau exporté.'
};

export const cited: Messages['cited'] = {
	listen: 'Écouter',
	listenTo: (said: string) => `Écouter : ${said}`,
	showInText: 'Voir dans le texte',
	showInTextOf: (said: string) => `Voir dans le texte : ${said}`,
	openPage: 'Ouvrir la page',
	openPageOf: (said: string) => `Ouvrir la page : ${said}`,
	quotes: 'Citations',
	checked:
		'Kalamu a retrouvé chacun de ces passages dans le texte, mot pour mot. C’est à vous de dire s’ils appuient la réponse : lisez-les, puis cliquez sur Confirmer.',
	noQuote: 'Aucun passage n’appuie cette réponse.',
	noQuoteYet:
		'Aucun passage n’appuie encore cette réponse. Sélectionnez-en un dans le texte, puis faites un clic droit dessus pour l’ajouter ici.',
	unsure:
		'Ces mots figurent à plusieurs endroits, et le modèle n’a pas dit lequel. Vérifiez que c’est le bon.',
	changedSince: 'Le texte a été corrigé à cet endroit depuis que l’analyse l’a lu.',
	notInText: 'Le modèle a cité des mots qui ne sont pas dans le texte :',
	alsoNotInText: 'Le modèle a aussi cité des mots qui ne sont pas dans le texte :',
	modelWrote: (label: string, value: string) => `${label}, selon le modèle : ${value}`,
	confirm: 'Confirmer',
	confirmEntry: (title: string) => `Confirmer « ${title} »`,
	confirmThis: 'Confirmer cette entrée',
	confirmHint: 'Vous avez lu les passages, et ils appuient ce qui est dit ici',
	unconfirmHint: 'Revenir sur votre confirmation',
	confirmedByYou: 'Confirmée par vous',
	leftOutTitle: (n: number) => (n === 1 ? '1 réponse sans passage' : `${n} réponses sans passage`),
	leftOutHint: (n: number) =>
		n === 1
			? 'Le modèle l’a donnée, mais aucun mot du texte ne l’appuie. Remettez-la pour la garder, puis ajoutez-lui un passage.'
			: 'Le modèle les a données, mais aucun mot du texte ne les appuie. Remettez celle que vous voulez garder, puis ajoutez-lui un passage.',
	nothingQuoted: 'Le modèle n’a rien cité pour elle.',
	putBack: 'Remettre',
	putBackOne: (title: string) => `Remettre « ${title} »`,
	putBackDone: (title: string) => `« ${title} » remise parmi les réponses`,
	edit: 'Modifier',
	editEntry: (title: string) => `Modifier « ${title} »`,
	editThis: 'Modifier cette entrée',
	remove: 'Retirer',
	removeEntry: (title: string) => `Retirer « ${title} »`,
	removeThis: 'Retirer cette entrée',
	removeQuote: (start: string) => `Retirer la citation « ${start} »`,
	quoteRemoved: 'Citation retirée des réponses',
	entryRemoved: (title: string) => `« ${title} » retiré des réponses`,
	thisRemoved: 'Entrée retirée des réponses',
	leftOut: (n: number) =>
		n === 1
			? '1 citation n’a pas été retrouvée dans le texte et a été laissée de côté.'
			: `${n} citations n’ont pas été retrouvées dans le texte et ont été laissées de côté.`,
	dropped: (n: number) =>
		n === 1
			? '1 entrée a été laissée de côté : aucune de ses citations n’a été retrouvée dans le texte.'
			: `${n} entrées ont été laissées de côté : aucune de leurs citations n’a été retrouvée dans le texte.`,
	inCards:
		'Ces réponses et leurs citations se modifient dans leurs cartes, en dehors de cet éditeur.',
	readInParts: (n: number) =>
		`Cette transcription était longue : elle a été lue en ${n} morceaux, puis le tout a été rassemblé.`,
	partNotRead: (from: string | null, to: string | null, first: number, last: number) =>
		from && to
			? `Le passage de ${from} à ${to} n’a pas pu être lu : les réponses le laissent de côté.`
			: from
				? `Le passage de ${from} jusqu’à la fin n’a pas pu être lu : les réponses le laissent de côté.`
				: `Les prises de parole ${first} à ${last} n’ont pas pu être lues : les réponses les laissent de côté.`,
	readAgain: 'Le relire',
	readingAgain: 'Le passage est relu.',
	addQuotation: 'Ajouter comme citation',
	quoteAdded: (title: string) => `Citation ajoutée à « ${title} »`,
	addedByYou: 'Ajoutée par vous',
	turnsRange: (from: number, to: number) => `prises ${from}–${to}`,
	addEntry: 'Ajouter une entrée',
	addEntryTo: (field: string) => `Ajouter une entrée dans « ${field} »`,
	newEntryWithSelection: 'Nouvelle entrée avec ce passage…',
	entryAdded: (title: string) => `« ${title} » ajoutée aux réponses`
};

export const units: Messages['units'] = {
	tab: 'Pièces',
	lede: 'Chaque article, lettre ou pièce, sous la forme de pages de ce document, à lire, analyser ou exporter séparément. La table des matières reste telle quelle.',
	make: 'Créer les pièces à partir des entrées',
	makeHint:
		'Une pièce par entrée, avec son titre, ses pages et ses champs. Les pièces sont ensuite à vous de corriger : corriger les entrées par la suite ne les modifie pas.',
	made: (n: number) => (n === 1 ? '1 pièce créée.' : `${n} pièces créées.`),
	unknownPages: (entry: number, pages: string) =>
		`L’entrée ${entry} indique ${pages}, que ce document ne comporte pas.`,
	unreadPages: (entry: number, pages: string) =>
		`Les pages de l’entrée ${entry} (« ${pages} ») n’ont pas pu être lues : indiquez les pages de la pièce.`,
	count: (n: number) => (n === 1 ? '1 pièce' : `${n} pièces`),
	selected: (n: number, total: number) =>
		n <= 1 ? `${n} sur ${total} sélectionnée` : `${n} sur ${total} sélectionnées`,
	select: (title: string) => `Sélectionner « ${title} »`,
	selectAll: 'Sélectionner toutes les pièces',
	untitled: 'Sans titre',
	noPages: 'Pas encore de pages',
	shares: (page: string, titles: string) => `${page} contient aussi ${titles}.`,
	precision:
		'Une pièce se compose de pages entières : quand deux pièces partagent une page, chacune la prend en entier, et un modèle qui lit l’une voit aussi l’autre.',
	title: 'Titre',
	pages: 'Pages',
	pagesHint: 'Dans l’ordre de lecture, selon la numérotation de ce document : 1, 3-5, 8 (gauche).',
	halves: { left: 'gauche', right: 'droite' },
	edit: 'Corriger',
	editItem: (title: string) => `Corriger « ${title} »`,
	save: 'Enregistrer',
	cancel: 'Annuler',
	add: 'Ajouter une pièce',
	remove: 'Retirer',
	removeItem: (title: string) => `Retirer « ${title} »`,
	joinNext: 'Joindre à la suivante',
	joinHint:
		'Les pages de la pièce suivante sont ajoutées après celles-ci : un article et sa suite.',
	split: 'Scinder',
	splitHint:
		'Deux pièces qu’une entrée a prises pour une seule : la seconde commence à la page choisie.',
	splitAt: (page: string) => `${page} et suivantes`,
	extract: 'Extraire le texte',
	extractHint:
		'Un nouveau traitement lit seulement les pages des pièces sélectionnées, chaque pièce comme un fichier distinct.',
	analyse: 'Analyser',
	analyseHint:
		'Une nouvelle analyse lit les pages de chaque pièce sélectionnée comme un seul document.',
	export: 'Exporter',
	exportHint:
		'Les pages de chaque pièce sélectionnée en PDF, dans un dossier de votre choix, avec la liste des pièces en tableur Excel, en CSV et en JSON.',
	exported: (n: number) => (n === 1 ? '1 fichier écrit.' : `${n} fichiers écrits.`),
	pdfOnly: 'Pour l’instant, seules les pièces d’un PDF peuvent être lues ou exportées séparément.',
	notCombined:
		'Les pièces sont créées à partir des entrées regroupées : menez d’abord le traitement à son terme.'
};

export const themes: Messages['themes'] = {
	tab: 'Thèmes',
	title: 'Thèmes entre entretiens',
	lede: 'Comparez les thèmes rapprochés d’un entretien à l’autre, consultez chaque citation dans sa case, rédigez vos mémos analytiques et exportez vers un tableur ou REFI-QDA.',
	filter: 'Filtrer les thèmes',
	filterPlaceholder: 'Un thème, un locuteur, un lieu…',
	empty:
		'Aucune analyse d’entretien dans ce projet pour l’instant. Lancez une analyse d’entretien sur une transcription pour voir apparaître ici ses thèmes et citations.',
	themeColumn: 'Thème',
	casesColumn: (n: number) => (n <= 1 ? `${n} cas` : `${n} cas`),
	quotesColumn: (n: number) => (n <= 1 ? `${n} citation` : `${n} citations`),
	originGuide: 'Guide',
	originEmerged: 'Émergé',
	originMixed: 'Mixte',
	absentSection: 'Thèmes du guide absents de certains entretiens',
	absentIn: (n: number) => (n <= 1 ? `absent de ${n} entretien` : `absent de ${n} entretiens`),
	quotationsFor: (theme: string) => `Citations pour « ${theme} »`,
	closeDrawer: 'Fermer',
	openReview: 'Ouvrir dans la relecture',
	exportMenu: 'Exporter',
	exportMenuLabel: 'Exporter les thèmes du projet',
	exportMatrix: 'Exporter la matrice…',
	exportQuotations: 'Exporter les citations…',
	exportQda: 'Exporter le projet (.qdpx)…',
	matrixFileName: (project: string) => `Matrice thèmes ${project}`,
	quotationsFileName: (project: string, theme: string | null) =>
		theme ? `${project} - ${theme}` : `Citations thèmes ${project}`,
	qdaFileName: (project: string) => project,
	exported: 'Tableau enregistré en Excel et en CSV.',
	exportedQda: 'Paquet projet REFI-QDA enregistré.',
	synthesise: 'Synthétiser entre entretiens…',
	synthesising: 'Synthèse en cours…',
	counterReading: 'Comparer les tensions et contre-exemples (contre-lecture)',
	nextBrief: 'Préparer le prochain entretien…',
	preparingBrief: 'Préparation de la note…',
	keptNotice:
		'Ce projet est gardé sur cet ordinateur : choisissez un modèle local ou un serveur local pour lancer les synthèses IA entre entretiens.',
	estimateLine: (
		items: number,
		chars: string,
		usd: string | null,
		offline: boolean,
		kept: boolean
	) => {
		const count = items <= 1 ? `${items} passage` : `${items} passages`;
		if (kept) return `${count} (${chars} car.) · Déjà écrite : montrée de nouveau sans frais`;
		return offline
			? `${count} (${chars} car.) · Exécution locale sans coût`
			: usd
				? `${count} (${chars} car.) · Coût estimé : ${usd}`
				: `${count} (${chars} car.)`;
	},
	sendSynthesis: 'Générer la synthèse vérifiée',
	sendBrief: 'Générer la note de préparation',
	stopWaiting: 'Ne plus attendre',
	stopped:
		'Vous n’attendez plus. Si la réponse arrive quand même, elle est gardée, et redemander ne coûtera rien.',
	notAnswered: 'Selon le modèle, ces citations ne permettent pas une synthèse de ce thème.',
	noneChecked:
		'Le modèle a écrit une synthèse, mais aucune de ses citations ne se trouve mot pour mot dans les passages : rien n’en est donc montré.',
	uncheckedWarning: (n: number) =>
		n <= 1
			? `${n} phrase ne s’appuyait sur aucune citation vérifiée.`
			: `${n} phrases ne s’appuyaient sur aucune citation vérifiée.`,
	leftOut: (n: number) =>
		n <= 1
			? `${n} citation non vérifiée laissée de côté.`
			: `${n} citations non vérifiées laissées de côté.`,
	passage: (n: number) => `Passage ${n}`,
	wellCovered: 'Bien couverts dans les entretiens',
	underExplored: 'Thèmes du guide peu ou pas explorés',
	followUpProbes: 'Pistes de relance suggérées',
	emergentLeads: 'Pistes émergentes',
	researchQuestion: 'Question de recherche (facultatif)',
	guideLabel: 'Guide d’entretien (un thème par ligne)',
	briefLeads: 'Pistes ou notes de terrain (une par ligne)'
};

export const memos: Messages['memos'] = {
	title: 'Mémos analytiques et notes de terrain',
	empty: 'Aucun mémo ici pour l’instant.',
	newMemo: 'Nouveau mémo',
	titleLabel: 'Titre',
	titlePlaceholder: 'Observation, hypothèse de travail, note réflexive…',
	bodyLabel: 'Note',
	bodyPlaceholder: 'Écrivez votre observation de terrain ou votre mémo analytique…',
	save: 'Enregistrer le mémo',
	edit: 'Modifier',
	delete: 'Supprimer',
	deleteConfirm: (title: string) => `Supprimer le mémo « ${title} » ?`,
	cancel: 'Annuler',
	exportAll: 'Exporter les mémos (.md)…',
	exportFileName: (project: string) => `Mémos ${project}`,
	exported: 'Mémos exportés en Markdown.',
	saved: 'Mémo enregistré.',
	deleted: 'Mémo supprimé.',
	noteQuotation: 'Mémo sur cette citation'
};

/** Paramètres › Dépenses (#281). */
export const qda: Messages['qda'] = {
	title: 'Pour NVivo, MAXQDA ou ATLAS.ti',
	lede: 'Un projet REFI-QDA (.qdpx) que ces logiciels importent : chaque texte, et chaque citation comme un passage codé sous cette analyse, son champ et son thème. Chaque passage indique que le modèle l’a proposé, et si vous l’avez vérifié. Fait à partir de ce que Kalamu garde ; rien n’est envoyé.',
	export: 'Exporter comme projet REFI-QDA…',
	exportOf: (label: string) => `Exporter ${label} comme projet REFI-QDA…`,
	exported:
		'Projet REFI-QDA enregistré. Dans votre logiciel, ses codes sont rangés sous un code au nom de l’analyse : vérifiez-les avant de vous y fier.',
	savedWithout: (n: number) =>
		n === 1 ? 'Enregistré sans 1 document :' : `Enregistré sans ${n} documents :`,
	nothingSaved: 'Rien n’a été enregistré, car aucun document ne peut figurer dans le fichier :',
	leftOut: {
		no_answer: (names: string, _n: number) => `Sans réponse dans cette analyse : ${names}.`,
		no_text: (names: string, n: number) =>
			n === 1
				? `Pas encore lu en texte : ${names}. Lisez-le d’abord avec Nouveau traitement.`
				: `Pas encore lus en texte : ${names}. Lisez-les d’abord avec Nouveau traitement.`,
		undecided: (names: string, n: number) =>
			n === 1
				? `Lu plusieurs fois sans lecture retenue : ${names}. Choisissez-en une dans le document d’abord.`
				: `Lus plusieurs fois sans lecture retenue : ${names}. Choisissez-en une dans chaque document d’abord.`,
		changed: (names: string, n: number) =>
			n === 1
				? `Fichier modifié depuis sa lecture : ${names}. Lancez un nouveau traitement pour le lire tel qu’il est maintenant.`
				: `Fichiers modifiés depuis leur lecture : ${names}. Lancez un nouveau traitement pour les lire tels qu’ils sont maintenant.`,
		unreadable: (names: string, n: number) =>
			n === 1
				? `Fichier illisible, peut-être déplacé ou supprimé : ${names}.`
				: `Fichiers illisibles, peut-être déplacés ou supprimés : ${names}.`
	}
};
