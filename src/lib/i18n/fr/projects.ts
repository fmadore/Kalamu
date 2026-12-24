// The French interface: projects, their references and the project file. Assembled with the other
// parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const projects: Messages['projects'] = {
	title: 'Projets',
	lede: 'Vos documents, regroupés comme vous l’entendez, avec tout ce qui en a été lu.',
	newProject: 'Nouveau projet',
	name: 'Nom',
	description: 'Description',
	descriptionHint: 'L’objet du projet, pour vous et pour vos collègues.',
	create: 'Créer',
	cancel: 'Annuler',
	save: 'Enregistrer',
	empty:
		'Aucun projet pour l’instant. Un projet rassemble vos documents, en collections, avec chaque transcription, extraction et analyse qui en a été faite.',
	showArchived: 'Afficher les projets archivés',
	archived: 'Archivé',
	counts: (documents: number, collections: number, jobs: number) =>
		`${documents === 1 ? '1 document' : `${documents} documents`} · ${
			collections === 1 ? '1 collection' : `${collections} collections`
		} · ${jobs === 1 ? '1 traitement' : `${jobs} traitements`}`,
	updated: (date: string) => `Modifié le ${date}`,
	back: 'Projets',
	projectMenu: 'Projet',
	projectMenuLabel: (name: string) => `Actions du projet « ${name} »`,
	edit: 'Modifier',
	archive: 'Archiver',
	restore: 'Restaurer',
	archivedNotice:
		'Ce projet est archivé. Rien n’y a changé ; restaurez-le pour qu’il figure de nouveau dans la liste.',
	keep: 'Garder sur cet ordinateur',
	lift: 'Lever le verrou',
	keptBadge: 'Sur cet ordinateur seulement',
	keptNotice: (date: string) =>
		`Gardé sur cet ordinateur depuis le ${date}. Ses documents ne sont lus que par des moteurs sur cet ordinateur : Tesseract, Whisper, les modèles de vision et d’analyse que Kalamu télécharge, et un serveur à vous à une adresse de cet ordinateur, sauf si vous avez dit que cette adresse mène à un autre ordinateur. Nouveau traitement, les chaînes de traitement, les propositions du dictionnaire, la relecture et la recherche par le sens ne proposent rien d’autre, et Kalamu refuse tout autre moteur.`,
	liftConfirm: (name: string) =>
		`Lever le verrou de « ${name} » ? Ses documents pourraient alors être envoyés au service d’une entreprise ou à un serveur du réseau, par vous ou par quiconque utilise cet ordinateur, dès qu’un modèle y est choisi. Ce qui a été lu sur cet ordinateur reste tel quel. Vous pouvez le garder de nouveau sur cet ordinateur à tout moment.`,
	keptChoices:
		'Ce projet est gardé sur cet ordinateur : seuls les moteurs sur cet ordinateur sont proposés.',
	keptChoicesOf: (name: string) =>
		`Le projet « ${name} » est gardé sur cet ordinateur : seuls les moteurs sur cet ordinateur sont proposés.`,
	keptNone:
		'Aucun moteur sur cet ordinateur ne peut le faire, et les documents du projet ne sont envoyés nulle part ailleurs. Un serveur à vous à une adresse de cet ordinateur le pourra peut-être : ajoutez-le dans Paramètres › Ollama et autres serveurs.',
	keptRestNone:
		'Le modèle de l’échantillon n’est pas sur cet ordinateur : lire la suite avec lui n’est donc pas proposé.',
	keptSteps: (name: string) =>
		`Le projet « ${name} » est gardé sur cet ordinateur, et une étape de cette chaîne de traitement envoie à un modèle hors de cet ordinateur. Pour la lancer sur les documents de ce projet, modifiez la chaîne afin que chaque étape utilise un moteur sur cet ordinateur.`,
	delete: 'Supprimer le projet',
	deleteConfirm: (name: string, copied: number) =>
		copied === 0
			? `Supprimer le projet « ${name} » ? Ses collections et ses documents sont retirés de Kalamu. Les fichiers sur votre ordinateur sont conservés, et les traitements et leurs résultats restent dans Traitements.`
			: `Supprimer le projet « ${name} » ? Ses collections et ses documents sont retirés de Kalamu, avec ${copied === 1 ? 'le fichier' : `les ${copied} fichiers`} de son propre dossier, dans le dossier de données de Kalamu : les originaux copiés à l’ouverture du fichier de projet, et les fichiers de résultats que des traitements y ont écrits. Vos propres fichiers ailleurs sont conservés, et les traitements et leurs résultats restent dans Traitements, où ces originaux apparaîtront comme manquants.`,
	allDocuments: 'Tous les documents',
	collections: 'Collections',
	newCollection: 'Nouvelle collection',
	collectionName: 'Nom de la collection',
	renameCollection: 'Renommer',
	deleteCollection: 'Supprimer la collection',
	deleteCollectionConfirm: (name: string) =>
		`Supprimer la collection « ${name} » ? Ses documents restent dans le projet.`,
	activity: 'Activité',
	activityLede:
		'Les traitements qui ont lu les documents de ce projet, du plus récent au plus ancien.',
	noActivity:
		'Aucun traitement n’a encore lu ces documents. Sélectionnez des documents et choisissez « Nouveau traitement avec ceux-ci ».',
	activityFilters: 'Filtrer les traitements',
	filterBy: {
		task: 'Tâche',
		status: 'État',
		model: 'Modèle',
		workflow: 'Chaîne',
		period: 'Lancé'
	},
	anyTask: 'Toute tâche',
	anyStatus: 'Tout état',
	anyModel: 'Tout modèle',
	anyWorkflow: 'Dans une chaîne ou non',
	period: {
		any: 'Toute période',
		week: '7 derniers jours',
		month: '30 derniers jours',
		year: 'Dernière année'
	},
	clearFilters: 'Tout afficher',
	noActivityMatch: 'Aucun traitement ne correspond à ces filtres.',
	activityShown: (shown: number, total: number) =>
		shown === total
			? total === 1
				? '1 traitement'
				: `${total} traitements`
			: `${shown} ${shown <= 1 ? 'traitement' : 'traitements'} sur ${total}`,
	activityCost: (cost: string) => `${cost} dépensés`,
	activityUnpriced: (n: number) => `${n} sans prix (hors ligne ou pas encore de réponse)`,
	addFiles: 'Ajouter des fichiers',
	addMenu: 'Ajouter',
	addMenuLabel: 'Ajouter à ce projet',
	addFolder: 'Ajouter un dossier',
	addedFiles: (n: number) => (n === 1 ? '1 document ajouté' : `${n} documents ajoutés`),
	dropHere: 'Déposez-les ici pour les ajouter au projet',
	removedFromCollection: (n: number, collection: string) =>
		`${n === 1 ? '1 document retiré' : `${n} documents retirés`} de « ${collection} »`,
	notReadable: (n: number) =>
		n === 1
			? '1 fichier n’a pas pu être lu et a été laissé de côté.'
			: `${n} fichiers n’ont pas pu être lus et ont été laissés de côté.`,
	attachJob: 'Ajouter un traitement existant',
	noDocuments:
		'Pas encore de documents ici. Ajoutez des fichiers, ou un traitement lancé auparavant : ses résultats l’accompagnent, sans être payés une seconde fois.',
	/** In a project with no documents yet, in place of the table: what to do first. */
	start: {
		title: 'Commencez par ajouter vos documents',
		first: (files: string, folder: string, job: string, addMenu: string) =>
			`Choisissez « ${files} » pour commencer. Ouvrez « ${addMenu} » pour choisir « ${folder} » ou « ${job} ». Réutiliser des résultats ne coûte rien.`,
		rest: 'Rien d’autre n’est à remplir. Les autres sections se remplissent d’elles-mêmes à mesure que des traitements lisent vos documents : la recherche, la carte, ce qui est à vérifier, le dictionnaire et l’activité.',
		/** Above a project's search while nothing in it has been read. */
		nothingToSearch:
			'Rien n’a encore été lu dans ce projet. Une fois ses documents lus par un traitement, leur texte pourra être cherché ici, par les mots ou par le sens.'
	},
	search: 'Chercher un document',
	clearDocumentFilters: 'Effacer les filtres',
	noMatch: 'Aucun document ne correspond.',
	sortBy: 'Trier par',
	sortTitle: 'Titre',
	sortAdded: 'Date d’ajout',
	sortRun: 'Dernière lecture',
	columnTitle: 'Document',
	columnKind: 'Type',
	columnCollections: 'Collections et étiquettes',
	anyTag: 'Toute étiquette',
	tagFilter: 'Étiquette',
	tagCount: (tag: string, n: number) => `${tag} (${n})`,
	addTag: 'Ajouter une étiquette',
	addTagHint: 'Une nouvelle étiquette, ou une déjà utilisée',
	tagButton: 'Étiqueter',
	removeTag: 'Retirer une étiquette…',
	removeTagFrom: (tag: string) => `Retirer l’étiquette ${tag}`,
	renameTag: 'Renommer l’étiquette',
	renameTagTo: (tag: string) => `Nouveau nom pour « ${tag} »`,
	tagRenamed: (n: number) =>
		n <= 1 ? `Renommée sur ${n} document.` : `Renommée sur ${n} documents.`,
	describe: {
		title: 'Description archivistique et de terrain',
		lede: 'Provenance archivistique et contexte d’enquête, rédigés par vous et jamais modifiés par un modèle. Un champ laissé vide reprend celui du projet.',
		projectTitle: 'Commune à ses documents',
		projectLede:
			'Les éléments de description que partagent tous les documents, comme le dépôt, le fonds ou le lieu d’enquête. La valeur propre à un document les remplace.',
		archivalGroup: 'Description archivistique',
		fieldworkGroup: 'Contexte de terrain et d’entretien',
		fields: {
			repository: 'Dépôt',
			fonds: 'Fonds ou collection',
			series: 'Série',
			file: 'Carton ou dossier',
			shelfmark: 'Cote',
			creator: 'Auteur ou producteur',
			date: 'Date',
			url: 'Adresse web',
			citation: 'Référence à citer',
			rights: 'Droits',
			interlocutor: 'Interlocuteur (ou pseudonyme)',
			interlocutor_role: 'Position sociale ou rôle',
			site: 'Lieu d’enquête',
			setting: 'Cadre et conditions',
			interview_languages: 'Langues parlées',
			interpreter: 'Interprète',
			consent: 'Consentement et accès',
			interview_number: 'Numéro d’entretien'
		},
		fromProject: 'Repris du projet',
		save: 'Enregistrer la description',
		saved: 'Description enregistrée.',
		export: 'Exporter les descriptions',
		exported:
			'Les descriptions ont été enregistrées en JSON, avec un tableur Excel et un CSV à côté.'
	},
	profiles: {
		title: 'Exporter les descriptions',
		fileName: (project: string) => `Descriptions ${project}`,
		lede: 'L’export propre à Kalamu donne chaque élément de chaque description en indiquant d’où il vient. Un profil écrit les colonnes que vous choisissez, dans votre ordre et sous vos intitulés, pour un tableur ou l’import d’un autre outil. Il sert à tous les projets et ne garde aucune valeur de celui-ci.',
		columns: 'Colonnes',
		kalamu: 'Tous les éléments, en indiquant d’où ils viennent',
		newProfile: 'Nouveau profil',
		starters: {
			every: 'À partir de toutes les colonnes',
			dublin_core: 'À partir des termes Dublin Core'
		},
		import: 'Importer un profil…',
		imported: (name: string) => `Profil « ${name} » importé.`,
		edit: 'Modifier',
		duplicate: 'Dupliquer',
		copyName: (name: string) => `${name} (copie)`,
		share: 'Partager…',
		shareFixed:
			'Inclure les textes fixes ? Ils peuvent être propres à ce projet. Sans eux, les colonnes restent et leurs textes sont laissés vides.',
		shared: 'Le profil a été enregistré dans un fichier qu’un autre Kalamu peut importer.',
		delete: 'Supprimer',
		deleteConfirm: (name: string) =>
			`Supprimer le profil « ${name} » ? Les fichiers déjà exportés restent tels quels.`,
		name: 'Nom',
		heading: 'Intitulé',
		value: 'Valeur',
		fixedText: 'Texte de chaque ligne',
		groups: {
			document: 'Le document',
			parts: 'Sa description',
			from: 'D’où vient chaque élément',
			result: 'Son résultat pour une tâche',
			other: 'Autre'
		},
		tasks: {
			text_extraction: 'Extraction du texte',
			text_correction: 'Correction du texte',
			translation: 'Traduction',
			audio_transcription: 'Transcription',
			analysis: 'Analyse',
			contents: 'Table des matières',
			quick_decision: 'Décision rapide'
		},
		resultValues: {
			status: (task: string) => `${task} : où en est la relecture`,
			model: (task: string) => `${task} : modèle`,
			text: (task: string) => `${task} : texte, avec les corrections`
		},
		answer: 'Analyse : une réponse',
		labelled: 'Analyse : une réponse, avec les libellés du dictionnaire',
		answerKey: 'Champ',
		resultHint:
			'Une colonne de résultat lit le résultat préféré du document pour la tâche, ou le seul qu’il a. S’il en a plusieurs et qu’aucun n’est préféré, la cellule reste vide : choisissez-en un sur la page du document. Avec les libellés du dictionnaire, chaque nom rassemblé dans une entrée est écrit sous son libellé, et un nom qu’aucune entrée ne rassemble tel que le modèle l’a donné.',
		values: {
			document_id: 'Identifiant du document',
			title: 'Titre',
			file_name: 'Nom du fichier',
			path: 'Chemin',
			project: 'Nom du projet',
			collections: 'Collections',
			tags: 'Étiquettes',
			citation_key: 'Clé de citation',
			fixed: 'Un texte fixe'
		},
		fromPart: (part: string) => `${part} : d’où il vient`,
		moveUp: (n: number) => `Monter la colonne ${n}`,
		moveDown: (n: number) => `Descendre la colonne ${n}`,
		remove: (n: number) => `Retirer la colonne ${n}`,
		addColumn: 'Ajouter une colonne',
		separator: 'Entre les éléments d’une liste',
		separatorHint: 'Dans une cellule CSV ; le JSON garde les listes telles quelles.',
		missing: 'Texte d’une cellule vide',
		missingHint: 'Rien si le champ reste vide ; le JSON écrit null.',
		joinLines: 'Remplacer les retours à la ligne d’une valeur par une espace',
		problems: {
			no_name: 'Donnez un nom au profil.',
			no_columns: 'Ajoutez au moins une colonne.',
			unnamed: (column: number) => `La colonne ${column} a besoin d’un intitulé.`,
			bad_heading: (column: number) =>
				`L’intitulé de la colonne ${column} doit tenir sur une ligne.`,
			duplicate: (column: number, first: number) =>
				`La colonne ${column} a le même intitulé que la colonne ${first} ; les majuscules ne les distinguent pas.`,
			bad_separator: 'Le séparateur de liste ne peut être vide ni contenir de retour à la ligne.',
			bad_value: (column: number) =>
				`La colonne ${column} demande ce que Kalamu ne peut pas donner : le texte d’une tâche qui en écrit un, ou une réponse désignée par son champ.`
		},
		save: 'Enregistrer le profil',
		saved: 'Profil enregistré.',
		cancel: 'Annuler',
		export: 'Exporter…',
		close: 'Fermer'
	},
	columnResults: 'Résultats',
	columnDate: 'Ajouté',
	selectAll: 'Sélectionner tous les documents affichés',
	select: (title: string) => `Sélectionner ${title}`,
	selected: (n: number) => (n <= 1 ? `${n} sélectionné` : `${n} sélectionnés`),
	clearSelection: 'Désélectionner',
	organise: 'Organiser',
	organiseTitle: (n: number) => (n === 1 ? 'Organiser 1 document' : `Organiser ${n} documents`),
	moreActions: 'Plus',
	moreActionsLabel: (n: number) =>
		n === 1
			? 'Plus d’actions pour 1 document sélectionné'
			: `Plus d’actions pour ${n} documents sélectionnés`,
	addTo: 'Ajouter à une collection…',
	removeFromCollection: 'Retirer de cette collection',
	newJobWith: 'Nouveau traitement avec ceux-ci',
	workflowWith: 'Exécuter une chaîne',
	documentMenu: (title: string) => `Actions pour « ${title} »`,
	openDocument: 'Ouvrir le document',
	newJobForDocument: 'Nouveau traitement',
	removeDocuments: 'Retirer du projet',
	removeDocumentConfirm: (title: string) =>
		`Retirer « ${title} » du projet ? Le fichier d’origine, les traitements qui l’ont lu et leurs résultats sont conservés.`,
	removeDocumentsConfirm: (n: number) =>
		`Retirer ${n === 1 ? 'ce document' : `ces ${n} documents`} du projet ? Les fichiers, les traitements qui les ont lus et leurs résultats sont conservés.`,
	missing: 'Fichier introuvable',
	missingHint:
		'Le fichier n’est pas là où il a été ajouté, ou ce projet vient d’un autre ordinateur sans ses fichiers. Ses résultats sont conservés ; remettez le fichier en place, ou retrouvez-le avec Retrouver les fichiers… sur la page du projet, pour le relire.',
	sameContent: (n: number) =>
		n === 1 ? 'Même contenu qu’un autre' : `Même contenu que ${n} autres`,
	noResults: 'Pas encore lu',
	kind: {
		pdf: 'PDF',
		image: 'Image',
		audio: 'Enregistrement',
		video: 'Vidéo',
		text: 'Texte',
		youtube: 'YouTube'
	},
	taskResults: (task: string, n: number, reviewed: number, preferred: boolean) =>
		`${task} : ${n === 1 ? '1 résultat' : `${n} résultats`}${reviewed > 0 ? `, ${reviewed} relu${reviewed > 1 ? 's' : ''}` : ''}${preferred ? (n === 1 ? ', retenu' : ', dont un retenu') : ''}`,
	resultCount: (n: number) => (n === 1 ? '1 résultat' : `${n} résultats`),
	reviewedMark: (n: number) => (n === 1 ? '1 relu' : `${n} relus`),
	preferredMark: 'Retenu : le résultat sur lequel s’appuyer pour ce document',
	fromProject: (name: string) =>
		`Lancé depuis le projet « ${name} » : les fichiers du traitement deviennent ses documents, et ses résultats les leurs.`,
	linkFailed: (name: string) =>
		`Le traitement a démarré, mais n’a pas pu être ajouté au projet « ${name} ». Ajoutez-le depuis le projet avec « Ajouter un traitement existant ».`,
	attach: {
		title: 'Ajouter un traitement existant',
		lede: 'Ses résultats rejoignent les documents dont ils ont été tirés. Rien n’est envoyé de nouveau.',
		job: 'Traitement',
		chooseJob: 'Choisir un traitement',
		file: 'Fichier',
		document: 'Document',
		newDocument: 'Un nouveau document',
		skip: 'Laisser de côté',
		proposed: (title: string) => `${title} (le même fichier)`,
		sameContent: (title: string) => `${title} (même contenu, autre fichier)`,
		already: (title: string) => `${title} (déjà ajouté)`,
		sameContentHint:
			'Des fichiers au contenu identique peuvent être des copies d’une même pièce, ou deux pièces qui se trouvent identiques. Choisissez pour chacun.',
		confirm: 'Ajouter',
		attached: (n: number) =>
			n === 1 ? '1 fichier ajouté au projet' : `${n} fichiers ajoutés au projet`
	},
	document: {
		back: (project: string) => project,
		source: 'Original',
		reveal: 'Afficher dans le dossier',
		collections: 'Collections',
		notInCollection: 'Dans aucune collection.',
		tags: 'Étiquettes',
		noTags:
			'Pas encore d’étiquette. Les étiquettes sont vos propres mots-clés, pour retrouver des documents d’une collection à l’autre.',
		rename: 'Renommer',
		title: 'Titre',
		results: 'Résultats',
		noResults: 'Rien n’a encore été lu dans ce document.',
		job: 'Traitement',
		setup: 'Modèle',
		progress: 'Lu',
		reviewed: 'Relu',
		cost: 'Coût',
		preferred: 'Retenu',
		prefer: 'Retenir',
		preferHint:
			'Le résultat sur lequel vous vous appuyez pour cette tâche. Un traitement plus récent ne le remplace jamais.',
		open: 'Relire',
		openJob: 'Page du traitement',
		readingRegion: 'Relecture',
		openReading: 'Ouvrir la relecture',
		openReadingLabel: (task: string, model: string) => `Ouvrir la relecture : ${task}, ${model}`,
		notReviewed: 'Non relu',
		reviewedSummary: (reviewed: number, total: number, corrected: number) =>
			`${reviewed} sur ${total} relu${reviewed > 1 ? 's' : ''}${corrected > 0 ? `, ${corrected} corrigé${corrected > 1 ? 's' : ''}` : ''}`,
		readSummary: (finished: number, total: number, failed: number) =>
			`${finished} sur ${total} lu${finished > 1 ? 's' : ''}${failed > 0 ? `, ${failed} en échec` : ''}`,
		allResults: (n: number) => `Tous les résultats (${n})`,
		seeResults: (n: number) => (n === 1 ? 'Voir le résultat' : `Voir les résultats (${n})`),
		chooseReading: 'Choisir une lecture',
		chooseReadingLabel: 'Choisir une lecture à relire',
		severalPreferred: (n: number) => `${n} résultats retenus. Choisissez quelle lecture ouvrir.`,
		severalReviewed: (n: number) =>
			`${n} résultats relus, aucun retenu. Choisissez une lecture ou retenez-en un ci-dessous.`,
		severalUnreviewed: (n: number) =>
			`${n} résultats, aucun retenu ni relu. Choisissez une lecture ou comparez-les ci-dessous.`,
		onlyDecisions: (n: number) =>
			n === 1 ? '1 résultat de décision rapide.' : `${n} résultats de décision rapide.`,
		missingOriginalReview:
			'L’original est introuvable : les lectures enregistrées s’ouvrent encore, sans la source.',
		missingOriginalUnread:
			'Pas encore lu. L’original est introuvable : retrouvez-le sur la page du projet pour le lire.',
		detach: 'Détacher',
		detachConfirm:
			'Détacher ce résultat du document ? Le traitement et ses résultats sont conservés.',
		pieces: (finished: number, total: number, failed: number) =>
			`${finished} sur ${total}${failed > 0 ? `, ${failed} en échec` : ''}`,
		reviewedCount: (reviewed: number, total: number, corrected: number) =>
			`${reviewed} sur ${total}${corrected > 0 ? `, ${corrected} corrigé${corrected > 1 ? 's' : ''}` : ''}`,
		sameContentTitle: 'Même contenu',
		sameContentLede:
			'Ces documents ont exactement le même contenu. S’il s’agit d’une même pièce, fusionnez-les : leurs résultats et leurs collections sont réunis, et rien n’est relu.',
		merge: 'Fusionner dans celui-ci',
		mergeConfirm: (other: string) =>
			`Fusionner « ${other} » dans ce document ? Ses résultats, ses collections, ses étiquettes et ses mémos sont transférés ici, sa description complète les parties laissées vides dans celui-ci, et il est retiré.`
	}
};

/** Références tirées d’un fichier exporté de Zotero (#217), qui remplissent les descriptions. */
export const references: Messages['references'] = {
	open: 'Remplir les descriptions depuis Zotero',
	openHint:
		'Lit un fichier de références exporté de Zotero et remplit la description des documents qui y correspondent. Rien n’est envoyé.',
	title: 'Remplir les descriptions depuis Zotero',
	lede: {
		windows:
			'Dans Zotero, faites un clic droit sur la collection, choisissez Exporter la collection…, puis le format BibTeX, RIS ou CSL JSON. Prenez BibTeX si vous pouvez : il donne le nom du PDF de chaque référence, et Kalamu retrouve le document par son nom de fichier. RIS ne le donne que si vous cochez Exporter les fichiers ; avec CSL JSON, il ne se fie qu’au titre.',
		macos:
			'Dans Zotero, faites un Contrôle-clic sur la collection, choisissez Exporter la collection…, puis le format BibTeX, RIS ou CSL JSON. Prenez BibTeX si vous pouvez : il donne le nom du PDF de chaque référence, et Kalamu retrouve le document par son nom de fichier. RIS ne le donne que si vous cochez Exporter les fichiers ; avec CSL JSON, il ne se fie qu’au titre.',
		linux:
			'Dans Zotero, faites un clic droit sur la collection, choisissez Exporter la collection…, puis le format BibTeX, RIS ou CSL JSON. Prenez BibTeX si vous pouvez : il donne le nom du PDF de chaque référence, et Kalamu retrouve le document par son nom de fichier. RIS ne le donne que si vous cochez Exporter les fichiers ; avec CSL JSON, il ne se fie qu’au titre.'
	},
	privacy:
		'Kalamu lit le fichier sur cet ordinateur. Rien n’est envoyé, et rien n’est enregistré avant que vous confirmiez.',
	fileType: 'Références (BibTeX, RIS, CSL JSON)',
	choose: 'Choisir le fichier…',
	chooseAnother: 'Choisir un autre fichier…',
	reading: 'Lecture du fichier…',
	formats: { bibtex: 'BibTeX', csl_json: 'CSL JSON', ris: 'RIS' },
	summary: (matched: number, references: number, format: string) =>
		`Fichier ${format} : ${references === 1 ? '1 référence' : `${references} références`}, dont ${matched === 1 ? '1 correspond à un document' : `${matched} correspondent à un document`}.`,
	none: 'Aucune référence du fichier ne correspond à un document de ce projet. Voyez plus bas ce qui reste.',
	matchesTitle: 'Correspondances',
	matchesLede:
		'Décochez ce que vous ne voulez pas. Ce que vous avez déjà écrit est gardé ; rien d’autre ne change dans le projet.',
	byFileName: 'Même nom de fichier',
	byTitle: 'Même titre',
	untitled: 'Référence sans titre',
	reference: (title: string, creator: string | null, year: string | null) =>
		[title, [creator, year].filter(Boolean).join(', ')].filter(Boolean).join(' — '),
	key: (key: string) => `Clé de citation : ${key}`,
	kept: (value: string) => `Gardé, c’est le vôtre (« ${value} »)`,
	replacesShared: 'Remplace la valeur du projet pour ce document',
	titleLabel: 'Titre',
	wholeLabel: 'Référence',
	whole: 'Gardée en entier, pour vos exports',
	keptKey: (key: string) => `Référence gardée de votre bibliothèque, clé de citation ${key}`,
	keptNoKey: 'Référence gardée de votre bibliothèque, sans clé de citation',
	forget: 'Oublier cette référence',
	nothingNew: 'Rien à remplir : tout est déjà écrit.',
	severalTitle: (n: number) =>
		n === 1
			? '1 document correspond à plusieurs références'
			: `${n} documents correspondent à plusieurs références`,
	severalLede: 'Kalamu ne choisit pas : décrivez-les sur la page de chaque document.',
	documentsAloneTitle: (n: number) =>
		n === 1 ? '1 document sans référence' : `${n} documents sans référence`,
	referencesAloneTitle: (n: number) =>
		n === 1 ? '1 référence sans document' : `${n} références sans document`,
	setAsideTitle: (n: number) =>
		n === 1 ? '1 entrée n’a pas pu être lue' : `${n} entrées n’ont pas pu être lues`,
	entry: (place: number, line: number | null, key: string | null, reason: string) =>
		`Entrée ${place}${line != null ? `, ligne ${line}` : ''}${key ? ` (${key})` : ''} : ${reason}`,
	reasons: {
		not_an_item: 'ce n’est pas une référence',
		empty: 'ni titre ni nom',
		field: (field: string) => `le champ « ${field} » est illisible`,
		unclosed: 'une accolade ou un guillemet n’est jamais fermé',
		unreadable: 'la suite est illisible'
	},
	fill: (n: number) => (n === 1 ? 'Remplir 1 description' : `Remplir ${n} descriptions`),
	filled: (n: number) => (n === 1 ? '1 description remplie.' : `${n} descriptions remplies.`),
	filledNone: 'Il ne restait rien à remplir.',
	undoLede:
		'« Revenir en arrière » retire ce qui vient d’être rempli, sauf ce que vous avez modifié depuis. Une fois cette fenêtre fermée, modifiez une description sur la page de son document.',
	undo: 'Revenir en arrière',
	undone: (n: number) =>
		n === 1 ? '1 description remise comme avant.' : `${n} descriptions remises comme avant.`,
	cancel: 'Annuler',
	close: 'Fermer'
};

/** A project saved as one file, to open on another computer or give to a colleague. */
export const projectFile: Messages['projectFile'] = {
	save: 'Enregistrer dans un fichier…',
	title: 'Enregistrer ce projet dans un fichier',
	lede: 'Un seul fichier avec ce projet, pour l’ouvrir sur un autre ordinateur, le confier à un collègue ou le garder en lieu sûr.',
	reading: 'Kalamu regarde ce que le fichier contiendra…',
	inFile: 'Dans le fichier',
	documents: (documents: number, jobs: number) =>
		`${documents === 1 ? '1 document' : `${documents} documents`} et ce que ${
			jobs === 1 ? '1 traitement' : `${jobs} traitements`
		} en ont lu`,
	yourWork:
		'Vos corrections et ce que vous avez marqué comme vérifié, les collections, les étiquettes et les descriptions, et le dictionnaire',
	never: 'Jamais dans le fichier : vos clés d’API, vos paramètres, ni rien de vos autres projets.',
	originals: 'Inclure les fichiers d’origine (numérisations, enregistrements)',
	originalsHint: (files: number, size: string) =>
		`${files === 1 ? '1 fichier' : `${files} fichiers`}, ${size}. Sans eux, le fichier contient le texte et votre travail, et les pages et les enregistrements restent sur cet ordinateur.`,
	noOriginals: 'Ce projet n’a aucun fichier d’origine sur cet ordinateur.',
	originalsMissing: (n: number) =>
		n === 1
			? '1 fichier d’origine est introuvable sur cet ordinateur et sera laissé de côté.'
			: `${n} fichiers d’origine sont introuvables sur cet ordinateur et seront laissés de côté.`,
	size: (size: string) => `Le fichier fera ${size}.`,
	bytes: (bytes: number) =>
		bytes < 1e6
			? 'moins de 1 Mo'
			: bytes < 1e9
				? `environ ${Math.round(bytes / 1e6)} Mo`
				: `environ ${(bytes / 1e9).toFixed(1).replace('.', ',')} Go`,
	saveButton: 'Enregistrer…',
	cancel: 'Annuler',
	close: 'Fermer',
	saving: 'Enregistrement du projet…',
	leftOut: (n: number) =>
		n === 1
			? '1 fichier d’origine a été laissé de côté : il est introuvable, ou il a changé depuis sa lecture.'
			: `${n} fichiers d’origine ont été laissés de côté : ils sont introuvables, ou ils ont changé depuis leur lecture.`,
	show: {
		windows: 'Afficher dans l’Explorateur de fichiers',
		macos: 'Afficher dans le Finder',
		linux: 'Afficher dans le gestionnaire de fichiers'
	},
	fileType: 'Projet Kalamu',
	open: 'Ouvrir un fichier de projet…',
	opening: 'Ouverture du fichier de projet…',
	opened: (name: string, documents: number, jobs: number) =>
		`« ${name} » est ouvert, avec ${documents === 1 ? '1 document' : `${documents} documents`} et ${
			jobs === 1 ? '1 traitement' : `${jobs} traitements`
		}. C’est un nouveau projet, à côté des vôtres, qui n’ont pas été modifiés.`,
	openedWithout:
		'Les fichiers d’origine n’y ont pas été enregistrés : le texte, vos corrections et les exports sont bien là. Les pages et les enregistrements s’afficheront quand leurs fichiers auront été retrouvés sur cet ordinateur (Retrouver les fichiers… sur la page du projet), ou quand le projet sera de nouveau enregistré avec ses fichiers d’origine.',
	openedPreparations: (n: number, kept: number) =>
		`${
			n === 1
				? 'La façon dont 1 page photographiée avait été tournée ou recadrée est venue avec le projet'
				: `La façon dont ${n} pages photographiées avaient été tournées ou recadrées est venue avec le projet`
		}, pour les prochains traitements.${
			kept === 0
				? ''
				: kept === 1
					? ' Cet ordinateur avait déjà préparé 1 de ces pages à sa façon : elle a été gardée telle quelle.'
					: ` Cet ordinateur avait déjà préparé ${kept} de ces pages à sa façon : elles ont été gardées telles quelles.`
		}`,
	missingTexts: (n: number) =>
		n === 1
			? 'Un texte corrigé lu par un traitement manquait dans le fichier : le traitement et ses résultats sont là, mais pas le texte qu’il a lu.'
			: `${n} textes corrigés lus par des traitements manquaient dans le fichier : les traitements et leurs résultats sont là, mais pas les textes qu’ils ont lus.`,
	missingText: (what: string, jobs: string) => `${what}, lu par ${jobs}`,
	check: 'Vérifier un fichier de projet…',
	checkTitle: 'Vérifier un fichier de projet',
	checkLede:
		'Kalamu lit le fichier et vérifie que tout ce qu’il contient est intact. Il ne l’ouvre pas comme projet et ne modifie rien.',
	checking: 'Vérification du fichier…',
	verdict: {
		whole: 'Ce fichier est complet : tout ce qu’il contient peut être ouvert.',
		incomplete: 'Ce fichier s’ouvre, mais il y manque des textes.',
		damaged:
			'Ce fichier est abîmé : certaines parties ne correspondent plus à ce qui a été enregistré, il ne peut donc pas être ouvert. Demandez-le de nouveau, ou enregistrez-le de nouveau.'
	},
	checkedFile: (name: string, date: string, version: string) =>
		`« ${name} », enregistré le ${date} par Kalamu ${version}.`,
	textsWhole: (n: number) =>
		n === 1
			? 'Le texte corrigé lu par les traitements s’y trouve, intact.'
			: `Les ${n} textes corrigés lus par les traitements s’y trouvent, intacts.`,
	checkMissingTexts: (n: number) =>
		n === 1
			? 'Un texte corrigé lu par un traitement manque dans le fichier : à l’ouverture, le traitement et ses résultats reviennent, mais pas le texte qu’il a lu.'
			: `${n} textes corrigés lus par des traitements manquent dans le fichier : à l’ouverture, les traitements et leurs résultats reviennent, mais pas les textes qu’ils ont lus.`,
	damagedParts: (n: number) =>
		n === 1
			? 'Cette partie ne correspond plus à ce qui a été enregistré :'
			: 'Ces parties ne correspondent plus à ce qui a été enregistré :',
	originalsIn: (n: number) =>
		n === 1
			? '1 fichier d’origine s’y trouve, intact.'
			: `${n} fichiers d’origine s’y trouvent, intacts.`,
	originalsNotChosen:
		'Il a été enregistré sans les fichiers d’origine (numérisations, enregistrements) : le texte et votre travail s’y trouvent.',
	originalsNotCarried: (n: number) =>
		n === 1
			? '1 fichier d’origine n’a pas pu y être mis : il était introuvable, ou il avait changé depuis sa lecture.'
			: `${n} fichiers d’origine n’ont pas pu y être mis : ils étaient introuvables, ou ils avaient changé depuis leur lecture.`,
	toFind: (n: number, missing: string) =>
		n === 1
			? `Sur un autre ordinateur, ce document s’affichera comme « ${missing} » tant que son fichier n’aura pas été retrouvé :`
			: `Sur un autre ordinateur, ces ${n} documents s’afficheront comme « ${missing} » tant que leurs fichiers n’auront pas été retrouvés :`,
	renamed: (n: number) =>
		n === 1
			? 'Ouvert sur cet ordinateur, 1 fichier d’origine prendrait un autre nom, parce que ce système refuse son nom tel quel ou qu’un autre fichier le porte déjà :'
			: `Ouvert sur cet ordinateur, ${n} fichiers d’origine prendraient un autre nom, parce que ce système refuse leur nom tel quel ou qu’un autre fichier le porte déjà :`,
	renamedFile: (documents: string, from: string, to: string) =>
		`${documents ? `${documents} : ` : ''}${from} devient ${to}`,
	savedChecked: (path: string) =>
		`Le projet est enregistré dans ${path} et vérifié : tout ce qu’il contient peut être ouvert.`
};

export const originals: Messages['originals'] = {
	notice: (n: number) =>
		n === 1
			? '1 fichier introuvable. Résultats conservés. Retrouvez le fichier pour afficher ou relire les pages.'
			: `${n} fichiers introuvables. Résultats conservés. Retrouvez les fichiers pour afficher ou relire les pages.`,
	find: 'Retrouver les fichiers…',
	title: 'Retrouver les fichiers introuvables',
	lede: 'Choisissez un dossier : Kalamu y cherche, et dans ses sous-dossiers, les fichiers dont le contenu est exactement celui des fichiers introuvables, quel que soit leur nom. Rien n’est déplacé, copié ni modifié.',
	choose: 'Choisir un dossier…',
	another: 'Choisir un autre dossier…',
	looking: (n: number) =>
		n === 1 ? 'Recherche… 1 fichier examiné' : `Recherche… ${n} fichiers examinés`,
	stop: 'Arrêter',
	looked: (folder: string, n: number) =>
		`Dans ${folder} : ${n === 1 ? '1 fichier examiné' : `${n} fichiers examinés`}.`,
	stopped: 'Vous avez arrêté la recherche : voici ce qu’elle avait trouvé jusque-là.',
	cutShort:
		'Le dossier contient trop de fichiers, ou des dossiers trop profonds, pour être parcouru d’un coup : certains n’ont pas été examinés. Choisissez un dossier plus proche des fichiers.',
	found: (n: number) => (n === 1 ? 'Trouvé : 1 fichier' : `Trouvés : ${n} fichiers`),
	foundAt: (documents: string, path: string) => `${documents} : ${path}`,
	different: 'Même nom, autre contenu : non utilisés',
	differentHint:
		'Ces fichiers portent le nom d’un fichier introuvable, mais leur contenu n’est pas le même : Kalamu ne les utilise pas.',
	missing: (n: number) =>
		n === 1 ? 'Toujours introuvable : 1 fichier' : `Toujours introuvables : ${n} fichiers`,
	none: 'Aucun des fichiers introuvables n’est dans ce dossier.',
	use: (n: number) => (n === 1 ? 'Utiliser ce fichier' : `Utiliser ces ${n} fichiers`),
	used: (n: number) =>
		n === 1
			? '1 document utilise le fichier trouvé : ses pages s’affichent de nouveau.'
			: `${n} documents utilisent les fichiers trouvés : leurs pages s’affichent de nouveau.`,
	close: 'Fermer'
};
