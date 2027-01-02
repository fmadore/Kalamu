// The French interface: the queue and the list of jobs. Assembled with the other parts in
// `index.ts`.

import type { Messages } from '../en/index.js';

export const queue: Messages['queue'] = {
	title: 'À vérifier',
	lede: 'Cette liste utilise les résultats enregistrés. Rien n’est envoyé à un modèle. Vous décidez quelles pages marquer comme relues.',
	scope: 'Documents',
	wholeProject: 'Tout le projet',
	selection: (n: number) =>
		n === 1 ? 'Le document sélectionné' : `Les ${n} documents sélectionnés`,
	checkSelection: 'Ce qu’il faut vérifier',
	loading: 'Recherche de ce qui est à vérifier…',
	coverage: {
		documents: (read: number, total: number) =>
			`${read} ${read <= 1 ? 'document lu' : 'documents lus'} sur ${total}`,
		pieces: (processed: number, pieces: number) =>
			`${processed} ${processed <= 1 ? 'page ou partie lue' : 'pages ou parties lues'} sur ${pieces}`,
		unprocessed: (n: number) =>
			n <= 1 ? `${n} en échec ou pas encore lue` : `${n} en échec ou pas encore lues`,
		reviewed: (reviewed: number, processed: number) =>
			`${reviewed} ${reviewed <= 1 ? 'relue' : 'relues'} sur ${processed}`,
		flagged: (flagged: number, unresolved: number) =>
			`${flagged} ${flagged <= 1 ? 'signalée' : 'signalées'}, ${unresolved} encore en suspens`
	},
	coverageHint:
		'Compté sur tous les résultats lus ci-dessous, quel que soit l’affichage. Seules les pages relues sont vérifiées ; les pages signalées ne sont pas un échantillon de l’ensemble.',
	results: 'Résultats lus',
	resultsExcluded: (n: number) => (n === 1 ? '1 écarté' : `${n} écartés`),
	resultsHint:
		'Là où vous avez retenu un résultat pour un document, seul celui-ci est lu. Ailleurs, chaque résultat est lu et listé ici : écartez ceux que vous ne voulez pas vérifier. Le projet garde ce que vous écartez pour cette liste, et les pages sont tirées au hasard sans eux. Un document lu par plusieurs modèles reste un seul document.',
	preferred: (n: number) =>
		n === 1
			? '1 document lu à travers son résultat retenu'
			: `${n} documents lus à travers leur résultat retenu`,
	resultChoice: (label: string, job: string, documents: number) =>
		`${label}, ${job} (${documents === 1 ? '1 document' : `${documents} documents`})`,
	show: 'Afficher',
	reason: {
		failed: 'En échec',
		not_read: 'Non lu',
		truncated: 'Tronqué',
		wordless: 'Minutes sans paroles',
		passages: 'Passages à vérifier',
		references: 'Références à vérifier',
		translation: 'Traduction à vérifier',
		register_checks: 'Contrôles de registre',
		disagrees: 'Les modèles divergent',
		stale: 'Source modifiée',
		not_reviewed: 'Non relu'
	},
	showResolved: 'Inclure les pages relues',
	resetFilters: 'Réinitialiser les filtres',
	showUnreviewed: (n: number) => `Afficher les éléments non relus (${n})`,
	showWholeProject: 'Afficher tout le projet',
	processing: 'En échec ou non lu',
	processingHint:
		'Ouvrez le traitement pour le démarrer ou réessayer les pages en échec. Cliquez sur la ligne pour consulter la source.',
	answers: 'Réponses à vérifier',
	allFlaggedResolved: 'Tous les éléments signalés ici sont relus.',
	nothingFlagged: 'Rien n’est signalé ici.',
	none: 'Rien ne demande votre attention pour les motifs affichés.',
	empty:
		'Rien n’a encore été lu ici. Une fois ces documents lus par un traitement, cette liste montre les pages en échec ou tronquées, celles que deux modèles lisent différemment, et celles qui ne sont pas encore relues.',
	detail: {
		failed: (error: string | null) => (error ? `En échec : ${error}` : 'En échec'),
		notRead: 'Pas encore lu',
		neverStarted: 'Pas encore lancé',
		truncated: 'Arrêté à la longueur maximale du modèle : la fin manque peut-être',
		truncatedFilter: 'Arrêté par le filtre du fournisseur : la fin manque peut-être',
		truncatedOther: 'Arrêté avant la fin par le fournisseur : la fin manque peut-être',
		truncatedRepetition: 'Arrêté parce qu’il se répétait : rien de la réponse n’a été gardé',
		wordless: (stretches: number, from: string, to: string) =>
			stretches === 1
				? `Aucun mot de ${from} à ${to}`
				: `Aucun mot à ${stretches} moments, le plus long de ${from} à ${to}`,
		leftOut: (n: number) =>
			n <= 1 ? `Aucun passage n’appuie ${n} réponse` : `Aucun passage n’appuie ${n} réponses`,
		unsure: (n: number) =>
			n <= 1
				? `${n} passage figure à plusieurs endroits`
				: `${n} passages figurent à plusieurs endroits`,
		references: (n: number) =>
			n <= 1 ? `${n} référence à vérifier` : `${n} références à vérifier`,
		untranslated: (n: number) =>
			n === 1
				? '1 paragraphe que rien ne semble traduire'
				: `${n} paragraphes que rien ne semble traduire`,
		numbers: (n: number) =>
			n === 1 ? '1 nombre absent de la traduction' : `${n} nombres absents de la traduction`,
		terms: (n: number) =>
			n === 1 ? '1 terme du glossaire non employé' : `${n} termes du glossaire non employés`,
		length: (percent: number) =>
			percent === 0 ? 'Une traduction vide' : `${percent} % de la longueur habituelle`,
		registerBroken: (n: number) =>
			n === 1 ? '1 règle de registre enfreinte' : `${n} règles de registre enfreintes`,
		registerIncomplete: (n: number) =>
			n === 1 ? '1 donnée de registre incomplète' : `${n} données de registre incomplètes`,
		disagreesWords: (labels: string, words: number) =>
			`Lit autrement que ${labels} : ${words <= 1 ? `${words} mot` : `${words} mots`}`,
		disagreesFields: (labels: string, fields: string) =>
			`Répond autrement que ${labels} : ${fields}`,
		stale: 'A lu un texte corrigé depuis',
		gone: 'A lu un texte dont le traitement a été supprimé depuis',
		unitChanged: 'A lu une pièce dont les pages ont changé depuis',
		unitGone: 'A lu une pièce supprimée depuis',
		notReviewed: 'Pas encore relu'
	},
	wholeResult: 'Le résultat entier',
	correctedBadge: 'Corrigé',
	reviewedBadge: 'Relu',
	answered: (when: string) => `Réponse du ${when}`,
	answeredHint:
		'La date d’enregistrement de la réponse. Une nouvelle réponse est à relire de nouveau.',
	open: (document: string, place: string) => `Ouvrir ${document}, ${place}, en relecture`,
	openJob: 'Ouvrir le traitement',
	openJobLabel: (job: string) => `Ouvrir le traitement ${job}`,
	more: (n: number) => `Afficher ${n} de plus`,
	export: 'Exporter la liste',
	exported: 'La liste a été enregistrée en JSON, avec un tableur Excel et un CSV à côté.',
	fileName: (project: string) => `${project} liste à vérifier`,
	sample: {
		title: 'Tirées au hasard',
		hint: 'Des pages tirées au hasard parmi celles que rien ne signale, pour voir comment se lit le reste de ces documents. Les pages signalées ont été retenues pour un problème : ce que vous y trouvez ne dit rien de l’ensemble.',
		size: 'Pages',
		draw: 'Tirer au hasard',
		drawAgain: 'Tirer de nouveau',
		drawAgainHint:
			'Un nouveau numéro de tirage, donc d’autres pages. Les pages tirées jusqu’ici ne seront plus marquées.',
		remove: 'Retirer le tirage',
		summary: (drawn: number, candidates: number) =>
			`${drawn} sur ${candidates === 1 ? '1 page' : `${candidates} pages`} que rien ne signale`,
		seed: (seed: number) => `Tirage n° ${seed}`,
		seedHint:
			'Le même numéro tire les mêmes pages dans les mêmes documents : notez-le pour citer ce tirage.',
		drawnOn: (when: string) => `tiré le ${when}`,
		reviewed: (reviewed: number, drawn: number) =>
			`${reviewed} ${reviewed <= 1 ? 'relue' : 'relues'} sur ${drawn}`,
		none: 'Aucune page ici n’est à la fois lue et sans signalement : il n’y a rien à tirer.',
		badge: 'Tirée au hasard',
		seedField: 'Numéro de tirage',
		seedFieldHint:
			'Laissez vide pour un nouveau tirage, ou tapez le numéro d’un tirage, lu dans une liste exportée ou un article, pour retrouver les mêmes pages.',
		seedInvalid: 'Un numéro de tirage a six chiffres au plus.'
	},
	keep: {
		action: 'Mettre de côté',
		label: (document: string, place: string) => `Mettre de côté ${document}, ${place}`,
		note: 'Note',
		notePlaceholder: 'Pourquoi, et quoi faire plus tard',
		save: 'Mettre de côté',
		cancel: 'Annuler',
		putBack: 'Remettre dans la liste',
		badge: 'Mis de côté',
		earlier: 'Mis de côté avec une réponse précédente',
		earlierHint: (note: string) =>
			`La réponse a changé depuis que vous l’avez mise de côté${note ? ` (« ${note} »)` : ''} : celle-ci est listée avec les autres.`,
		section: 'Mis de côté',
		sectionHint:
			'Ce que vous avez mis de côté pour plus tard, avec votre note. Ces éléments restent dans la liste et attendent toujours votre relecture : mettre de côté ne règle rien.'
	},
	banner: {
		position: (at: number, total: number) => `${at} sur ${total} à vérifier`,
		previous: 'Précédent à vérifier',
		next: 'Suivant à vérifier',
		back: 'Retour à la liste'
	}
};

export const jobs: Messages['jobs'] = {
	title: 'Traitements',
	empty: 'Pas encore de traitement. Lancez-en un depuis Nouveau traitement.',
	resume: 'Reprendre',
	pause: 'Mettre en pause',
	cancel: 'Annuler',
	cancelling: 'Annulation en cours : les pages déjà envoyées se terminent d’abord, et sont payées.',
	pausing:
		'Mise en pause : les pages en cours se terminent d’abord, et sont gardées. Arrêter maintenant interrompt aussitôt le travail sur cet ordinateur ou sur l’un de vos serveurs ; il est refait à la reprise.',
	stopNow: 'Arrêter maintenant',
	save: 'Enregistrer',
	retry: 'Relancer les pages en échec',
	delete: 'Supprimer',
	deleteConfirm: (name: string) =>
		`Supprimer « ${name} » ? Les fichiers déjà écrits restent sur le disque.`,
	review: 'Relire',
	summarise: 'Analyser les résultats',
	analyseSetup: 'Texte de',
	derivedChanged:
		'Le texte lu par cette analyse a été corrigé depuis. Ses réponses restent telles quelles ; analysez de nouveau le texte pour tenir compte des corrections.',
	derivedAgain: 'Analyser le texte corrigé',
	derivedGone:
		'Le traitement dont provient ce texte a été supprimé. Le texte lu est conservé, et ses réponses restent telles quelles.',
	noTextOutputs:
		'Ce traitement n’a écrit aucun fichier texte à analyser. Ajoutez Texte (.txt) à ses formats et exportez de nouveau.',
	openFolder: 'Afficher dans le dossier',
	openFile: 'Ouvrir dans son application',
	rename: 'Renommer',
	nameLabel: 'Nom du traitement',
	progress: (done: number, total: number) =>
		`${done} ${done <= 1 ? 'segment' : 'segments'} sur ${total}`,
	failed: (n: number) => `${n} en échec`,
	truncated: (n: number) => (n <= 1 ? `${n} tronqué` : `${n} tronqués`),
	truncatedNote:
		'La réponse du modèle s’est arrêtée avant la fin, à sa longueur maximale ou par le filtre du fournisseur : la fin de ces segments manque peut-être. La relecture les signale et dit pourquoi ; vérifiez-les sur la source.',
	files: 'Fichiers',
	filesShown: 'Fichiers affichés',
	allFiles: (n: number) => `Tous les fichiers (${n})`,
	failedFiles: (n: number) => `Fichiers en échec (${n})`,
	failedListed: (n: number, total: number) =>
		n <= 1
			? `${n} fichier en échec affiché sur ${total}`
			: `${n} fichiers en échec affichés sur ${total}`,
	exportAgain: {
		format: 'Format',
		button: 'Exporter…',
		written: (n: number) => (n === 1 ? '1 fichier écrit.' : `${n} fichiers écrits.`),
		replaceConfirm: (names: string, count: number, named: number) =>
			count === 1
				? `${names} est déjà dans ce dossier. Le remplacer ?`
				: count === named
					? `${names} sont déjà dans ce dossier. Les remplacer ?`
					: `${count} fichiers du même nom sont déjà dans ce dossier, dont ${names}. Les remplacer ?`,
		replace: 'Remplacer'
	},
	livePreview: 'Dernier résultat',
	livePreviewCorrected: 'Tel que corrigé dans la relecture',
	outputs: 'Écrits',
	unplaced: (formats: string, models: string, n: number) =>
		`Pas de fichier ${formats} pour ${models} : ${n === 1 ? 'ce modèle n’indique pas l’emplacement de son' : 'ces modèles n’indiquent pas l’emplacement de leur'} texte sur la page.`,
	unplacedFiles: (formats: string, n: number) =>
		n === 1
			? `Pas de fichier ${formats} pour 1 fichier : son texte est arrivé sans son emplacement sur la page.`
			: `Pas de fichier ${formats} pour ${n} fichiers : leur texte est arrivé sans son emplacement sur la page.`,
	unplacedHint:
		'Pour les obtenir, laissez Tesseract placer les mots et un autre modèle les corriger.',
	placedFormat: { searchable_pdf: 'PDF interrogeable', alto: 'ALTO XML', page_xml: 'PAGE XML' },
	created: 'Créé',
	task: 'Tâche',
	models: 'Modèles',
	pieces: 'Segments',
	cost: 'Dépensé',
	ceilingAhead: (limit: string) => `Se met en pause à ${limit}, son plafond`,
	interruptedNotice:
		'Ce traitement s’est arrêté avant la fin, à la fermeture de l’application ou parce qu’une clé a cessé de fonctionner. Les segments terminés sont enregistrés : la reprise continue là où il s’était arrêté, et rien n’est envoyé ni payé deux fois.',
	pausedNotice: 'En pause. Reprenez pour continuer là où il s’était arrêté.',
	/** Above the files a finished job could not write, each with its reason. */
	unwrittenNotice: 'Certains fichiers n’ont pas pu être écrits :',
	/** A job Kalamu paused itself, after calls failed in a row for want of a connection. */
	unreachableNotice: (provider: string) =>
		`Mis en pause par Kalamu : ${provider} n’a pas pu être joint, donc plus rien n’a été envoyé. Le traitement reprend de lui-même dès que ${provider} répond de nouveau ; Reprendre essaie tout de suite. Les segments terminés sont enregistrés, et rien n’est envoyé ni payé deux fois.`,
	noConsentNotice: (provider: string) =>
		`Mis en pause par Kalamu : votre accord est nécessaire pour envoyer des fichiers à ${provider}, donc plus rien n’a été envoyé. Reprendre vous permet de le donner et de continuer là où le traitement s’était arrêté. Les segments terminés sont enregistrés, et rien n’est envoyé ni payé deux fois.`,
	notDownloadedNotice: (model: string) =>
		`Mis en pause par Kalamu : ${model} n’est pas téléchargé sur cet ordinateur, le traitement ne peut donc pas continuer. Téléchargez-le dans Paramètres › Modèles hors ligne, puis Reprendre. Les segments terminés sont enregistrés.`,
	languageDataNotice: (languages: string) =>
		`Mis en pause par Kalamu : les données de langue (${languages}) ne sont pas téléchargées sur cet ordinateur, le traitement ne peut donc pas continuer. Téléchargez-les dans Paramètres › Modèles hors ligne, puis Reprendre. Les segments terminés sont enregistrés.`,
	diskFullNotice: (folder: string | null, free: string | null) =>
		`Mis en pause par Kalamu : ${folder ? `le disque qui contient ${folder}` : 'le disque qui contient les données de Kalamu'} est ${free ? `trop plein pour travailler (${free} libres)` : 'plein'}. Libérez de la place, puis Reprendre. Les segments terminés sont enregistrés ; Paramètres › Stockage montre ce que Kalamu garde.`,
	waitingNotice: (n: number, due: string) =>
		`${n === 1 ? '1 segment est' : `${n} segments sont`} au service de traitement par lots du fournisseur, avec une réponse au plus tard le ${due}. Kalamu peut être fermé entre-temps : il récupère les réponses à sa prochaine ouverture.`,
	restWaits:
		'Les autres segments du traitement attendent leur retour : envoyés maintenant, ils pourraient coûter plus que ce qu’il peut dépenser.',
	heldNotice: (n: number) =>
		`${n === 1 ? '1 segment est' : `${n} segments sont`} encore au service de traitement par lots du fournisseur. Reprenez pour récupérer les réponses ; rien n’est envoyé ni payé deux fois.`,
	pace: 'Rapidité',
	paceName: { fast: 'Plus rapide', economy: 'Moins cher (par lots)' },
	sample: {
		first: (n: number) =>
			n === 1
				? 'Un essai : la première page de chaque document.'
				: `Un essai : les ${n} premières pages de chaque document.`,
		spread: (n: number) =>
			n === 1
				? 'Un essai : 1 page prise dans chaque document.'
				: `Un essai : ${n} pages prises ici et là dans chaque document.`,
		next: 'Une fois que vous les avez regardées, lancez le reste, ou essayez un autre modèle sur les mêmes pages.',
		runRest: (model: string) => `Lancer le reste avec ${model}`,
		left: (n: number) => (n <= 1 ? `${n} page restante` : `${n} pages restantes`),
		about: (cost: string) => `environ ${cost}`,
		free: (n: number) =>
			n === 1 ? 'La page déjà lue ne coûte rien.' : `Les ${n} pages déjà lues ne coûtent rien.`,
		restName: (name: string) => `${name} (toutes les pages)`,
		compareStart: 'Lancer',
		compareName: (name: string) => `${name} (comparaison)`
	},
	compare: {
		lede: (models: string) =>
			`Un autre modèle lit les mêmes documents, à côté de ${models}. Seul le nouveau modèle est payé : ce qui a déjà été lu vient de ce que Kalamu a conservé.`,
		other: 'Autres réglages',
		otherHint:
			'Pour comparer un modèle avec lui-même autrement réglé, choisissez le même modèle ci-dessus, puis un autre prompt ou un autre niveau de réflexion ici.',
		prompt: 'Prompt',
		sameModel:
			'Ce modèle a déjà lu ces documents. Pour le comparer avec lui-même, changez son prompt ou sa réflexion sous Autres réglages.',
		sameModelOnly:
			'Ce modèle a déjà lu ces documents, et il n’a ni prompt ni réflexion à changer. Choisissez un autre modèle.',
		scope: 'Documents',
		scopeReviewed: (n: number) => `Seulement les documents corrigés ou relus (${n})`,
		scopeAll: (n: number) => `Tous les documents (${n})`,
		selected: (n: number) =>
			n === 1 ? 'Sur le document sélectionné.' : `Sur les ${n} documents sélectionnés.`,
		scoredOn: (n: number, amount: string, documents: string) =>
			n === 1
				? `Évalué par rapport à la ${amount.replace(/^1\s+/, '')} que vous avez corrigée ou marquée comme relue, dans ${documents}.`
				: `Évalué par rapport aux ${amount} que vous avez corrigées ou marquées comme relues, dans ${documents}.`,
		noReference:
			'Rien n’a été corrigé ni marqué comme relu dans ces documents : la comparaison montrera où les modèles diffèrent, mais pas de taux d’erreur.',
		cost: (cost: string, model: string) => `Environ ${cost} pour ${model}.`,
		costHere: (model: string) => `Rien à payer pour ${model} : il tourne sur cet ordinateur.`,
		costUnknown: (model: string) => `${model} n’a pas de prix publié.`,
		free: (models: string) =>
			`Les résultats de ${models} ne coûtent rien : ils viennent de ce que Kalamu a conservé.`,
		retired: (models: string, n: number) =>
			n === 1
				? `${models} n’est plus proposé par son fournisseur : ses résultats viennent seulement de ce que Kalamu a conservé.`
				: `${models} ne sont plus proposés par leurs fournisseurs : leurs résultats viennent seulement de ce que Kalamu a conservé.`,
		readAgain: (n: number, amount: string) =>
			n === 1
				? `${amount} déjà lue n’est plus conservée, ou il lui manque quelque chose : elle sera lue de nouveau avec le modèle précédent, au prix de ce modèle, en plus du prix ci-dessus.`
				: `${amount} déjà lues ne sont plus conservées, ou il leur manque quelque chose : elles seront lues de nouveau avec le modèle précédent, au prix de ce modèle, en plus du prix ci-dessus.`,
		readAgainRetired: (n: number, amount: string) =>
			n === 1
				? `${amount} déjà lue n’est plus conservée, ou il lui manque quelque chose : un modèle encore proposé la lit de nouveau, à son propre prix, en plus du prix ci-dessus, et un modèle qui ne l’est plus la laisse telle quelle.`
				: `${amount} déjà lues ne sont plus conservées, ou il leur manque quelque chose : un modèle encore proposé les lit de nouveau, à son propre prix, en plus du prix ci-dessus, et un modèle qui ne l’est plus les laisse telles quelles.`,
		pages: (n: number) => (n === 1 ? '1 page' : `${n} pages`),
		parts: (n: number) => (n === 1 ? '1 partie' : `${n} parties`),
		documents: (n: number) => (n === 1 ? '1 document' : `${n} documents`),
		whyNot: {
			several_jobs:
				'Les textes de ces documents ont été lus par des traitements différents. Choisissez des documents lus par un même traitement.',
			undecided: (titles: string, n: number) =>
				n === 1
					? `${titles} a été lu plusieurs fois, sans lecture retenue. Choisissez-en une dans le document d’abord.`
					: `${titles} ont été lus plusieurs fois, sans lecture retenue. Choisissez-en une dans chaque document d’abord.`,
			no_text: (titles: string) => `Aucun texte n’a encore été lu dans ${titles}.`
		}
	},
	empty_new: 'Lancer un traitement'
};

export const allJobs: Messages['allJobs'] = {
	title: 'Tous les traitements',
	count: (n: number) => (n <= 1 ? `${n} traitement` : `${n} traitements`),
	link: (n: number) => `Tous les traitements (${n})`,
	search: 'Chercher dans les noms et les fichiers',
	anyTask: 'Toutes les tâches',
	anyStatus: 'Tous les états',
	sortBy: 'Trier par',
	sortNewest: 'Les plus récents',
	sortOldest: 'Les plus anciens',
	sortName: 'Nom',
	columnName: 'Nom',
	columnTask: 'Tâche',
	columnStatus: 'État',
	columnPieces: 'Segments',
	columnCost: 'Dépensé',
	columnDate: 'Créé le',
	files: (n: number) => (n <= 1 ? `${n} fichier` : `${n} fichiers`),
	videos: (n: number) => (n <= 1 ? `${n} vidéo` : `${n} vidéos`),
	noMatch: 'Aucun traitement ne correspond à ces filtres.',
	selectAll: 'Sélectionner tous les traitements affichés',
	select: (name: string) => `Sélectionner « ${name} »`,
	selected: (n: number) => (n <= 1 ? `${n} sélectionné` : `${n} sélectionnés`),
	clearSelection: 'Désélectionner',
	actions: 'Actions',
	addTo: 'Ajouter à un projet…',
	addedTo: (n: number, project: string) =>
		`${n <= 1 ? `${n} traitement ajouté` : `${n} traitements ajoutés`} au projet « ${project} ».`,
	delete: 'Supprimer',
	deleteConfirm: (n: number) =>
		`Supprimer ${n <= 1 ? 'ce traitement' : `ces ${n} traitements`} ? Les fichiers déjà écrits restent sur le disque.`,
	runningKept:
		'Un traitement en cours ne peut pas être supprimé : mettez-le en pause ou annulez-le d’abord.'
};

/** Comment un modèle tourne sur son serveur, tel que le serveur le dit une fois le modèle
 * chargé (#375) : après l’essai d’un modèle dans Paramètres › Ollama et autres serveurs, et sur la page
 * d’un traitement en cours ; et le temps qu’une page y a pris, sous l’estimation de Nouveau
 * traitement. Tailles et heures arrivent mises en forme. */
export const modelLoad: Messages['modelLoad'] = {
	graphics: (model: string, size: string) =>
		`${model} tient entièrement dans la mémoire graphique (${size}) : la façon la plus rapide dont ce serveur peut le faire tourner.`,
	partly: (model: string, percent: string, size: string) =>
		`Seuls ${percent} de ${model} (${size}) tiennent dans la mémoire graphique ; le reste tourne sur le processeur, ce qui ralentit chaque page. Un modèle plus petit, ou un « Lit jusqu’à » plus bas, l’y fait tenir.`,
	processor: (model: string, size: string) =>
		`${model} tourne sur le processeur (${size}), sans mémoire graphique : comme sur un ordinateur sans carte graphique. Les pages y prennent plus de temps qu’avec une carte, et rien n’est en défaut ; un modèle plus petit lit plus vite.`,
	gigabytes: (size: string) => `${size} Go`,
	megabytes: (size: string) => `${size} Mo`,
	context: (tokens: string) => `lit jusqu’à ${tokens} jetons`,
	until: (time: string) => `reste chargé jusqu’à ${time}`,
	pace: (seconds: string) => `environ ${seconds} s par page sur ce serveur`,
	paceLoading: (seconds: string, loading: string) =>
		`environ ${seconds} s par page sur ce serveur, et ${loading} s de plus pour la première, le temps de charger le modèle`
};
