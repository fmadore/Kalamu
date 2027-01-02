// The French interface: the window around every screen: the sidebar, navigation, tasks and words
// shared by every screen. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const locale: Messages['locale'] = { name: 'Français', tag: 'fr' };

/** Languages a model lists that the system has no name for. */
export const languageNames: Messages['languageNames'] = {
	kea: 'capverdien',
	rup: 'aroumain',
	kdh: 'kotokoli (tem)',
	kbp: 'kabiyè',
	gej: 'mina (gen)',
	ajg: 'adja',
	bba: 'bariba',
	ddn: 'dendi',
	gux: 'gourmantchéma',
	bci: 'baoulé',
	ses: 'songhaï (koyraboro senni)',
	mnk: 'mandinka',
	dag: 'dagbani',
	lg: 'luganda',
	luo: 'luo',
	rn: 'kirundi',
	'he-x-oldprint': 'hébreu (imprimés anciens)'
} as Record<string, string>;

export const app: Messages['app'] = {
	name: 'Kalamu'
};

export const shell: Messages['shell'] = {
	jobs: 'Traitements',
	running: 'En cours',
	unfinished: 'Inachevés',
	toCheck: 'À vérifier',
	finished: 'Terminés',
	noJobs: 'Les traitements que vous lancez apparaissent ici.',
	newJobShortcut: 'N',
	offlineReady: 'Prêt à travailler hors ligne',
	offlineReadyHint: 'Modèles prêts sur cet ordinateur, sans internet',
	guideLink: 'Lire le guide',
	guidePage: 'fr/',
	collapse: 'Masquer la liste des traitements',
	expand: 'Afficher la liste des traitements',
	skipToContent: 'Aller au contenu principal',
	sidebarShortcut: 'B',
	settingsShortcut: ',',
	jobMenu: (name: string) => `Actions pour « ${name} »`,
	addToProject: 'Ajouter à un projet',
	noProjects: 'Aucun projet actif. Créez ou restaurez un projet dans Projets.',
	projectsUnavailable: 'Impossible de charger les projets. Ouvrez Projets pour réessayer.',
	addedTo: (project: string) => `Ajouté au projet « ${project} ».`,
	pauseFirst: 'Mettez le traitement en pause ou annulez-le avant de le supprimer.',
	showProjects: 'Afficher les projets',
	hideProjects: 'Masquer les projets',
	dropOnProject: 'Déposez-le sur un projet pour l’y ajouter',
	dragHint: 'Faites-le glisser sur un projet de la liste pour l’y ajouter',
	toResume: 'À reprendre',
	resumeJob: (name: string) => `Reprendre « ${name} »`,
	resumeOthers: (n: number) => (n === 1 ? '1 autre' : `${n} autres`),
	resumed: (name: string) => `« ${name} » a repris.`
};

export const nav: Messages['nav'] = {
	newJob: 'Nouveau traitement',
	projects: 'Projets',
	workflows: 'Chaînes de traitement',
	jobs: 'Traitements',
	prompts: 'Prompts',
	settings: 'Paramètres',
	glossary: 'Glossaire',
	/** Back to the screen left, in a masthead. */
	back: 'Retour'
};

export const task: Messages['task'] = {
	text_extraction: 'Extraire le texte',
	text_extractionHint: 'Documents imprimés et manuscrits : PDF, JPEG, PNG, TIFF',
	audio_transcription: 'Transcrire un enregistrement',
	audio_transcriptionHint:
		'Enregistrements et fichiers vidéo sur cet ordinateur : MP3, M4A, WAV, MP4',
	youtube: 'Lire une vidéo YouTube',
	youtubeHint:
		'Vidéos publiques à partir de leur lien, son et image : transcription, description ou résumé. Rien n’est téléchargé',
	analysis: 'Analyser des textes',
	analysisHint:
		'Résumés, personnes et lieux, tonalité : vous choisissez ce qu’il faut relever. Textes, fichiers Word, LibreOffice, RTF, EPUB et HTML, PDF et résultats antérieurs',
	contents: 'Table des matières détaillée',
	contentsHint:
		'Numéros de journaux et de magazines, dossiers d’archives, livres : une entrée par article ou par pièce, avec ses pages',
	references: 'Extraire les références bibliographiques',
	referencesHint:
		'Les travaux cités par des articles, des livres et des thèses, une ligne par référence, vérifiés à côté de leur page et exportés pour Zotero ou LaTeX',
	text_correction: 'Corriger un texte existant',
	text_correctionHint:
		'Texte issu d’une lecture automatique, d’une bibliothèque numérique ou d’un PDF, corrigé page par page : TXT, Word, LibreOffice, RTF, EPUB, HTML, PDF',
	translation: 'Traduire un texte',
	translationHint:
		'Un texte que vous avez déjà, dans un fichier, un PDF ou un résultat antérieur, traduit dans une autre langue page par page : TXT, Word, LibreOffice, RTF, EPUB, HTML, PDF',
	quick_decision: 'Décision rapide',
	quick_decisionHint:
		'Les mêmes questions courtes posées à chaque fichier, avec une réponse oui ou non, un choix ou une note sur une échelle',
	imported: 'Transcription importée',
	imported_ocr: 'Extraction importée'
};

export const useText: Messages['useText'] = {
	button: 'Utiliser ce texte dans un nouveau traitement',
	short: 'Utiliser ce texte',
	hint: 'Transmet le texte, tel que vous l’avez corrigé, à un nouveau traitement, sans relire les fichiers. Les corrections faites ensuite ne parviennent pas au nouveau traitement.',
	analyse: 'L’analyser',
	analyseHint: 'Personnes et lieux, un résumé, sa tonalité, ou vos propres champs.',
	references: 'En extraire les références',
	referencesHint:
		'Les travaux qu’il cite, chacun avec ses auteurs, sa date et son titre, pour Zotero ou un tableur.',
	correct: 'Le corriger',
	correctHint:
		'Un modèle corrige les erreurs de lecture en conservant l’orthographe et la formulation ; chaque modification est signalée.',
	translate: 'Le traduire',
	translateHint:
		'Dans la langue de votre choix, sans rien omettre ; la relecture montre la traduction à côté du texte.',
	workflow: 'Lui appliquer une chaîne de traitement',
	workflowHint: 'Plusieurs étapes successives, parmi vos chaînes ou à partir d’un exemple.',
	interview: 'Analyser cet entretien',
	interviewHint:
		'Ses thèmes, des mots-clés et les passages à citer, avec qui parle et à quel moment.'
};

export const status: Messages['status'] = {
	pending: 'En attente',
	running: 'En cours',
	paused: 'En pause',
	interrupted: 'Interrompu',
	completed: 'Terminé',
	completed_with_errors: 'Terminé avec des erreurs',
	cancelled: 'Annulé',
	done: 'Terminé',
	cached: 'En cache',
	submitted: 'Chez le fournisseur',
	failed: 'En échec'
};

export const common: Messages['common'] = {
	cancel: 'Annuler',
	yes: 'Oui',
	no: 'Non',
	undo: 'Annuler',
	save: 'Enregistrer',
	close: 'Fermer',
	dismissMessage: 'Fermer ce message',
	loading: 'Chargement…',
	colon: ' :',
	semicolon: ' ; ',
	quoted: (text: string) => `« ${text} »`,
	sources: 'Sources',
	allSources: 'Tous les fichiers pris en charge',
	unknown: 'Inconnu',
	none: 'Aucun',
	preview: 'préversion',
	retiring: 'bientôt retiré',
	replaced: 'remplacé',
	retired: 'plus servi',
	notDownloaded: 'pas téléchargé',
	opensInBrowser: ' (s’ouvre dans votre navigateur)',
	/** An exported record's Markdown, written under another name than the JSON's. */
	markdownBeside: (name: string) =>
		`Le Markdown a été enregistré sous « ${name} », un de vos fichiers portant déjà son nom.`,
	tableBeside: (names: string, count: number) =>
		count === 1
			? `Le tableau a été enregistré sous ${names}, car vous aviez déjà un fichier de ce nom.`
			: `Le tableau a été enregistré sous ${names}, car vous aviez déjà des fichiers de ces noms.`,
	linkFailed: (url: string) => `Cette page n’a pas pu être ouverte dans votre navigateur : ${url}`,
	unsaved: 'Vos modifications ne sont pas enregistrées. Quitter et les abandonner ?',
	discardChanges: 'Abandonner les modifications',
	keepEditing: 'Continuer à modifier',
	shownRows: (shown: number, total: number) => `${shown} affichés sur ${total}`,
	showMore: (n: number) => `Afficher ${n} de plus`,
	writtenBy: (model: string, date: string) => `Texte écrit par ${model}, le ${date}.`,
	atStep: (n: number, sentence: string) => `Étape ${n} : ${sentence}`
};

export const consent: Messages['consent'] = {
	title: 'Envoyer vos fichiers à un fournisseur d’IA ?',
	ask: (providers: string, policy: string) =>
		`Kalamu va envoyer le contenu de vos fichiers à ${providers} : les pages, les enregistrements ou le texte, avec les noms et toute autre donnée personnelle qu’ils contiennent. Chaque fournisseur les lit avec ses modèles d’IA, sous votre propre compte et votre clé d’API, et les conserve selon ses propres conditions. Le développeur de Kalamu ne reçoit rien.\n\nCette question n’est posée qu’une fois par fournisseur. Politique de confidentialité de Kalamu : ${policy}`,
	serverNamed: (name: string, host: string) => `au serveur « ${name} » à l’adresse ${host}`,
	titleServer: 'Envoyer vos fichiers à un autre serveur ?',
	titleBoth: 'Envoyer vos fichiers à un fournisseur d’IA et à un serveur ?',
	askServers: (servers: string, policy: string) =>
		`Kalamu va envoyer le contenu de vos fichiers ${servers} : les pages, les enregistrements ou le texte, avec les noms et toute autre donnée personnelle qu’ils contiennent. Ils ne vont pas à une entreprise sous votre propre compte et votre clé : la personne qui fait tourner ce serveur les lit avec ses modèles selon ses propres règles, et décide de ce qui est conservé. Le développeur de Kalamu ne reçoit rien.\n\nCette question n’est posée qu’une fois par serveur, et de nouveau si son adresse change. Politique de confidentialité de Kalamu : ${policy}`,
	askBoth: (providers: string, servers: string, policy: string) =>
		`Kalamu va envoyer le contenu de vos fichiers à ${providers}, et ${servers} : les pages, les enregistrements ou le texte, avec les noms et toute autre donnée personnelle qu’ils contiennent. Chaque fournisseur les lit avec ses modèles d’IA, sous votre propre compte et votre clé d’API, et les conserve selon ses propres conditions. Un serveur n’est pas une entreprise sous votre compte : la personne qui le fait tourner les lit selon ses propres règles, et décide de ce qui est conservé. Le développeur de Kalamu ne reçoit rien.\n\nCette question n’est posée qu’une fois par fournisseur et par serveur. Politique de confidentialité de Kalamu : ${policy}`,
	send: 'Envoyer'
};

export const access: Messages['access'] = {
	ask: (folder: string) =>
		`Pour enregistrer les résultats à côté de vos fichiers, Kalamu a besoin de votre autorisation pour le dossier « ${folder} ». Choisissez ce dossier dans la fenêtre suivante.`,
	choose: 'Choisir le dossier…',
	missing: (folder: string) =>
		`Kalamu ne peut pas enregistrer dans « ${folder} ». Choisissez ce dossier quand il vous est demandé, ou choisissez un seul dossier pour tous les résultats sous Résultats.`
};

export const format: Messages['format'] = {
	txt: 'Texte (.txt)',
	markdown: 'Markdown (.md)',
	docx: 'Word (.docx)',
	json: 'JSON',
	srt: 'Sous-titres (.srt)',
	vtt: 'Sous-titres (.vtt)',
	xlsx: 'Tableur pour Excel (.xlsx)',
	csv: 'Tableau pour d’autres outils : R, Python… (.csv)',
	searchable_pdf: 'PDF interrogeable',
	alto: 'ALTO XML (position des mots)',
	page_xml: 'PAGE XML (un fichier par page)',
	tei: 'TEI XML',
	bibtex: 'BibTeX (.bib)',
	ris: 'RIS (.ris)',
	csl_json: 'CSL JSON (.csl.json)'
};

export const close: Messages['close'] = {
	title: 'Des traitements sont en cours',
	body: (tray: string) =>
		`Ils peuvent continuer en arrière-plan, avec Kalamu dans ${tray}. Ou quittez maintenant : les traitements sont mis en pause, les pages terminées sont conservées, et vous les reprendrez la prochaine fois depuis Traitements.`,
	preparing: {
		title: 'La préparation d’un projet pour la recherche par le sens est en cours',
		body: (tray: string) =>
			`Elle peut continuer en arrière-plan, avec Kalamu dans ${tray}. Ou quittez maintenant : elle est mise en pause, ce qui est préparé est conservé, et vous la reprendrez la prochaine fois depuis la recherche du projet, sous Sens.`
	},
	both: {
		title: 'Des traitements et une préparation sont en cours',
		body: (tray: string) =>
			`Ils peuvent continuer en arrière-plan, avec Kalamu dans ${tray}. Ou quittez maintenant : ils sont mis en pause, ce qui est terminé est conservé, et la prochaine fois vous reprendrez les traitements depuis Traitements et la préparation depuis la recherche du projet, sous Sens.`
	},
	answers: {
		title: 'Une réponse que vous avez demandée n’est pas encore arrivée',
		body: (tray: string) =>
			`Kalamu peut l’attendre en arrière-plan, dans ${tray}. Ou quittez maintenant : une réponse demandée à un service en ligne est payée, Kalamu l’attend donc et la garde avant de se fermer ; une réponse écrite sur cet ordinateur ou par un serveur à vous est arrêtée.`,
		quit: 'Quitter'
	},
	background: 'Continuer en arrière-plan',
	quit: 'Mettre en pause et quitter',
	stay: 'Annuler',
	waiting: (n: number) =>
		n === 1
			? 'En attente d’1 réponse déjà demandée. Elle est payée : Kalamu l’enregistre avant de se fermer, ce qui prend quelques minutes au plus.'
			: `En attente de ${n} réponses déjà demandées. Elles sont payées : Kalamu les enregistre avant de se fermer, ce qui prend quelques minutes au plus.`,
	quitNow: 'Quitter maintenant',
	hidden: (reopen: string) =>
		`Kalamu travaille toujours. Cliquez sur son icône dans ${reopen} pour le rouvrir.`
};

export const textSize: Messages['textSize'] = {
	interface: 'Taille de l’interface',
	interfaceHint: (larger: string, smaller: string, usual: string) =>
		`Tout ce que montre la fenêtre, gardé sur cet ordinateur. ${larger} et ${smaller} la changent depuis n’importe quel écran, et ${usual} revient à 100 %. En relecture d’un scan, ces touches agrandissent ou réduisent plutôt le scan.`,
	reading: 'Taille du texte relu',
	readingHint:
		'Le texte que vous vérifiez et corrigez en relecture, en plus de la taille de l’interface. Gardée sur cet ordinateur.',
	usual: (size: string) => `${size} (habituelle)`,
	sample: 'Le Gouverneur général a reçu ce matin les délégués de la Mission catholique.',
	changed: (size: string) => `Taille de l’interface : ${size}`,
	largest: (size: string) => `Taille de l’interface : ${size}, la plus grande`,
	smallest: (size: string) => `Taille de l’interface : ${size}, la plus petite`
};

export const os: Messages['os'] = {
	windows: {
		keychain: 'le Gestionnaire d’identification Windows',
		tray: 'la zone de notification, à côté de l’horloge',
		reopen: 'la zone de notification',
		about: 'voyez les Paramètres de Windows › Système › Informations système'
	},
	macos: {
		keychain: 'le trousseau de macOS',
		tray: 'la barre des menus',
		reopen: 'la barre des menus ou le Dock',
		about: 'voyez menu Pomme › À propos de ce Mac'
	},
	linux: {
		keychain: 'le trousseau de votre bureau (Secret Service)',
		tray: 'la zone de notification, si votre bureau en affiche une',
		reopen: 'la zone de notification (ou rouvrez Kalamu depuis vos applications)',
		about: 'voyez les paramètres du système, rubrique À propos'
	}
};

export const keys: Messages['keys'] = {
	ctrl: 'Ctrl',
	shift: 'Maj',
	alt: 'Alt',
	escape: 'Échap',
	pageUp: 'Pg préc',
	pageDown: 'Pg suiv',
	home: 'Début',
	end: 'Fin',
	space: 'Espace',
	menu: 'Touche de menu'
};

export const tray: Messages['tray'] = {
	open: 'Ouvrir Kalamu',
	pause: 'Mettre en pause tous les traitements',
	quit: 'Quitter',
	quitPausing: 'Mettre en pause et quitter',
	idle: 'Aucun traitement en cours',
	runningOne: (percent: string) => `1 traitement en cours · ${percent} %`,
	runningMany: (jobs: string, percent: string) => `${jobs} traitements en cours · ${percent} %`
};
