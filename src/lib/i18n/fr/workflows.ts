// The French interface: workflows, saved pipelines and comparisons’ scores. Assembled with the
// other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const workflows: Messages['workflows'] = {
	title: 'Chaînes de traitement',
	lede: 'Des configurations exécutées l’une après l’autre sur les mêmes fichiers : extraire le texte, le vérifier, puis l’analyser.',
	newWorkflow: 'Nouvelle chaîne',
	import: 'Importer une chaîne',
	imported: (name: string) => `« ${name} » importée avec ses prompts.`,
	saved: 'Chaînes enregistrées',
	empty:
		'Aucune chaîne enregistrée pour l’instant. Partez d’un exemple ci-dessous, ou composez-en une à partir de vos configurations.',
	steps: (n: number) => (n === 1 ? '1 étape' : `${n} étapes`),
	version: (n: number) => `version ${n}`,
	runs: 'Exécutions',
	activeRuns: 'En cours et en attente',
	pastRuns: 'Exécutions passées',
	noRuns: 'Les chaînes que vous exécutez apparaissent ici, avec le traitement de chaque étape.',
	started: (when: string) => `Lancée le ${when}`,
	concepts: {
		toggle: 'Différence entre prompt, configuration enregistrée et chaîne de traitement',
		lead: 'Par exemple, avec un dossier de lettres numérisées :',
		prompt: 'Prompt',
		promptText:
			'Les instructions envoyées à un modèle pour une tâche, comme « Document imprimé ou dactylographié » pour transcrire une page, ou « Personnes, lieux et organisations » pour relever les noms.',
		pipeline: 'Configuration enregistrée',
		pipelineText:
			'Les réglages réutilisables d’un seul traitement (tâche, modèle, prompt, langues et formats), par exemple lire ces lettres en français et enregistrer en .txt et .docx.',
		workflow: 'Chaîne de traitement',
		workflowText:
			'Plusieurs étapes exécutées à la suite sur les mêmes fichiers : lancer cette configuration de lecture, marquer une pause pour vérifier et corriger le texte, puis exécuter « Personnes, lieux et organisations » sur votre texte corrigé.'
	},
	back: 'Toutes les chaînes',
	name: 'Nom de la chaîne',
	stepsTitle: 'Étapes',
	noSteps:
		'Ajoutez une première étape : un prompt, tel que Kalamu le fournit ou tel que vous l’avez écrit, ou l’une de vos configurations enregistrées.',
	addStep: 'Ajouter une étape',
	addStepHint: 'Choisir un prompt ou une configuration',
	fromPipelines: 'Vos configurations',
	fromPrompts: (task: string) => `Prompts · ${task}`,
	prompt: 'Prompt',
	promptMissing: 'Un prompt qui n’est plus proposé',
	language: 'Traduire en',
	languageNone: 'Choisissez une langue',
	saveNeedsStep: 'Ajoutez une étape pour enregistrer la chaîne',
	stepNumber: (n: number) => `Étape ${n}`,
	reads: 'Porte sur',
	readsFiles: 'Les fichiers ou le texte sur lesquels vous l’exécutez',
	readsStep: (n: number, name: string) =>
		`Le texte de l’étape ${n} (${name}), tel que vous l’avez corrigé`,
	review: 'Me laisser vérifier les résultats avant de continuer',
	reviewHint:
		'Kalamu attend que vous les ayez vérifiés et corrigés en relecture, et reprend quand vous cliquez sur Continuer.',
	moveUp: (n: number) => `Monter l’étape ${n}`,
	moveDown: (n: number) => `Descendre l’étape ${n}`,
	remove: (n: number) => `Retirer l’étape ${n}`,
	save: 'Enregistrer',
	savedAs: (name: string, version: number) => `« ${name} » enregistrée, version ${version}.`,
	savedNote:
		'Enregistrer crée une nouvelle version. Les exécutions déjà lancées gardent les étapes et les prompts de leur départ.',
	duplicate: 'Dupliquer',
	copyName: (name: string) => `${name} (copie)`,
	export: 'Exporter',
	exported: (file: string) =>
		`Écrit dans ${file}, avec une notice Markdown à côté. Aucune clé, aucun fichier ni dossier n’y figure.`,
	delete: 'Supprimer',
	deleteConfirm: (name: string) =>
		`Supprimer la chaîne « ${name} » ? Ses exécutions et leurs traitements sont conservés.`,
	run: 'Exécuter sur des fichiers',
	runTitle: 'Exécuter cette chaîne',
	chooseFiles: 'Choisir des fichiers',
	files: (n: number) => (n === 1 ? '1 fichier' : `${n} fichiers`),
	runName: 'Nom de l’exécution',
	unsaved: 'Enregistrez la chaîne avant de l’exécuter.',
	sends: 'Ce que chaque étape envoie',
	sendsFiles: (provider: string) => `les fichiers, à ${provider}`,
	sendsText: (n: number, provider: string) => `le texte de l’étape ${n}, à ${provider}`,
	sendsTextWithPage: (n: number, provider: string) =>
		`le texte de l’étape ${n} et l’image de chaque page, à ${provider}`,
	offline: 'reste sur cet ordinateur',
	costKnown: (usd: string) => `environ ${usd}`,
	costHere: 'rien à payer',
	costLater: (n: number) => `connu une fois les fichiers lus par l’étape ${n}`,
	costUnknown: 'coût inconnu',
	cloudAfterOffline:
		'Une étape lit sur cet ordinateur, et une étape suivante envoie son texte ailleurs, à un fournisseur en ligne ou à un serveur sur le réseau. Retirez cette dernière si les documents doivent rester sur cet ordinateur.',
	start: 'Lancer',
	fromProject: (name: string) => `Ses traitements rejoignent le projet « ${name} ».`,
	onText: (files: string) =>
		`S’exécute sur le texte déjà lu, tel que vous l’avez corrigé : ${files}. Choisissez une chaîne qui commence par une correction ou une analyse.`,
	notOnText: 'part de numérisations ou d’enregistrements',
	runOf: (name: string, version: number) => (version > 0 ? `${name}, version ${version}` : name),
	diagram: {
		title: 'Comment les étapes s’enchaînent',
		replay: 'Rejouer',
		files: 'Vos fichiers',
		check: 'Vous vérifiez',
		checkNote: 'puis cliquez sur Continuer',
		written: 'Résultats enregistrés'
	},
	examplesTitle: 'Partir d’un exemple',
	useExample: 'Utiliser cet exemple',
	examplesHint:
		'Chaque exemple utilise les modèles pour lesquels vous avez une clé. Ouvrez-en un, ajustez-le si vous le souhaitez, enregistrez-le, puis exécutez-le sur vos fichiers.',
	examples: {
		letters: {
			name: 'Lettres : lire, vérifier, puis personnes et lieux',
			about: 'Lettres ou rapports numérisés, dont le texte est vérifié avant le relevé des noms.',
			steps: ['Lire le texte', 'Personnes, lieux et organisations']
		},
		interviews: {
			name: 'Entretiens : transcrire, vérifier, puis résumer',
			about: 'Enregistrements transcrits, transcription corrigée, puis résumée pour la recherche.',
			steps: ['Transcrire l’entretien', 'Résumé et mots-clés']
		},
		library: {
			name: 'Texte de bibliothèque numérique : corriger, puis résumer',
			about:
				'Texte issu de la lecture automatique d’une bibliothèque numérique, corrigé, puis résumé.',
			steps: ['Corriger le texte', 'Résumé et mots-clés']
		},
		translated: {
			name: 'Documents dans une autre langue : lire, vérifier, traduire, puis résumer',
			about:
				'Documents numérisés lus et vérifiés, traduits dans la langue de votre choix, puis résumés à partir de la traduction.',
			steps: ['Lire le texte', 'Traduire le texte', 'Résumé et mots-clés']
		},
		ocr_keep_layout: {
			name: 'Lire et corriger, en gardant les positions',
			about:
				'Tesseract place chaque mot sur cet ordinateur, puis un modèle de vision corrige le texte ligne par ligne face à l’image de chaque page afin que les fichiers ALTO, PAGE XML et le PDF interrogeable gardent leurs boîtes. Pour des numérisations dégradées ou des manuscrits que Tesseract lit mal, utilisez plutôt LightOnOCR-3 ou Mistral OCR directement.',
			steps: ['Lire avec Tesseract', 'Corriger en gardant la mise en page']
		}
	},
	stepState: {
		waiting: 'En attente',
		running: 'En cours',
		paused: 'Non lancée',
		review: 'À vérifier',
		attention: 'Pages non lues',
		done: 'Terminée',
		done_with_errors: 'Terminée avec des erreurs',
		cancelled: 'Annulée',
		blocked: 'Ne peut pas démarrer',
		failed: 'N’a pas pu démarrer'
	},
	runStatus: {
		running: 'En cours',
		needs_you: 'Vous attend',
		finished: 'Terminée',
		stopped: 'Arrêtée'
	},
	runDetail: {
		review: (n: number, of: number, name: string, next: string) =>
			next
				? `Étape ${n} sur ${of} (${name}) terminée · Étape suivante → ${next}`
				: `Étape ${n} sur ${of} (${name}) terminée`,
		attention: (n: number, of: number, name: string, next: string) =>
			next
				? `Étape ${n} sur ${of} (${name}) : pages non lues · Relancez ou continuez avant ${next}`
				: `Étape ${n} sur ${of} (${name}) : pages non lues · Relancez ou continuez`,
		paused: (n: number, of: number, name: string) =>
			`Étape ${n} sur ${of} (${name}) · Ouvrez pour lancer ou reprendre`,
		running: (n: number, of: number, name: string, progress: string | null) =>
			progress
				? `Étape ${n} sur ${of} (${name}) : ${progress}`
				: `Étape ${n} sur ${of} (${name}) en cours`,
		waiting: (n: number, of: number, name: string) =>
			`Étape ${n} sur ${of} (${name}) en attente de démarrage`,
		stepsWaiting: (n: number) => (n === 1 ? '1 étape en attente' : `${n} étapes en attente`),
		finished: (n: number) => (n === 1 ? '1 étape terminée' : `Les ${n} étapes terminées`),
		finishedWithErrors: (n: number) =>
			n === 1
				? '1 étape terminée, avec des pages non lues'
				: `Les ${n} étapes terminées, avec des pages non lues`,
		stoppedCancelled: (done: number, of: number) =>
			done > 0
				? `Arrêtée · ${done} ${done === 1 ? 'étape terminée' : 'étapes terminées'} sur ${of}`
				: 'Arrêtée avant la fin',
		stoppedStep: (n: number, of: number, name: string, state: string) =>
			`Étape ${n} sur ${of} (${name}) : ${state}`
	},
	waitingFor: (n: number) => `Démarre quand l’étape ${n} est terminée.`,
	reviewNotice:
		'Relisez et corrigez ses résultats, puis continuez : les étapes suivantes lisent le texte tel que vous le laissez.',
	attentionNotice:
		'Certains segments n’ont pas pu être lus. Relancez-les depuis la page du traitement, ou continuez avec ce qui a été lu : les segments laissés de côté sont indiqués dans la provenance.',
	pausedNotice: 'Son traitement n’est pas en cours. Ouvrez-le pour le lancer ou le reprendre.',
	blockedNotice: 'L’étape qu’elle lit a été annulée, supprimée ou n’a pas pu démarrer.',
	failedNotice: (reason: string) => `Elle n’a pas pu démarrer : ${reason}`,
	continue: 'Continuer',
	continueAnyway: 'Continuer avec ce qui a été lu',
	openJob: 'Ouvrir le traitement',
	openReview: 'Relire',
	approved: (when: string) => `Poursuivie le ${when}`,
	approvedPartial: (when: string) => `Poursuivie le ${when} avec les segments lus`,
	cancel: 'Arrêter l’exécution',
	cancelConfirm:
		'Arrêter cette exécution ? Les étapes en cours sont annulées et aucune autre ne démarre. Ce qui a été lu est conservé.',
	forget: 'Retirer de cette liste',
	forgetConfirm:
		'Retirer cette exécution de la liste ? Ses traitements et leurs résultats sont conservés.',
	banner: {
		position: (n: number, of: number) => `Étape ${n} sur ${of} · Ensuite`,
		step: (n: number, of: number, run: string) => `Étape ${n} sur ${of} de « ${run} ».`,
		review: (next: string) =>
			`Quand vous aurez vérifié et corrigé le texte, cliquez sur Continuer : ${next} le lira alors tel que vous l’aurez laissé.`,
		attention: (next: string) =>
			`Certaines pages n’ont pas pu être lues. Relancez-les, ou continuez : ${next} lira les pages qui l’ont été.`,
		next: (next: string) => `Ensuite : ${next}, une fois ce traitement terminé.`,
		nextAfterCheck: (next: string) => `Ensuite : ${next}, une fois le texte vérifié.`,
		see: 'Voir la chaîne'
	},
	notify: {
		review: 'prêt à vérifier, puis cliquez sur Continuer',
		attention: 'certaines pages n’ont pas été lues ; relancez-les ou continuez'
	}
};

export const pipeline: Messages['pipeline'] = {
	title: 'Comment ça marche',
	replay: 'Rejouer',
	moreFiles: (n: number) => (n === 1 ? 'et 1 autre fichier' : `et ${n} autres fichiers`),
	theModel: 'Le modèle',
	extractSource: 'Un PDF ou des images',
	extractSplit: 'Découpé en pages : un segment par page',
	extractSpreads: 'Les doubles pages sont d’abord scindées en deux',
	extractRead: (model: string) => `${model} lit chaque page séparément`,
	extractJoin: 'Réuni en un texte par fichier, numéros de page conservés',
	extractJoinDocument: 'Réuni en un seul texte pour le document, numéros de page conservés',
	extractPlace: 'Et note l’emplacement de son texte sur la page',
	extractPlaces: (models: string) => `${models} note aussi l’emplacement de son texte`,
	extractTextOnly:
		'Le texte seul, sans son emplacement sur la page : ni PDF interrogeable, ni ALTO, ni PAGE XML',
	extractSearchable:
		'Aussi des fichiers ALTO XML et PAGE XML et un PDF interrogeable, chaque mot à sa place',
	extractPdfOnly: 'Le PDF interrogeable pour les fichiers PDF seulement',
	analysisWhole: 'Lu en entier, d’un seul tenant, quel que soit le nombre de pages',
	analysisFill: (model: string) => `${model} remplit vos champs`,
	analysisTable: 'Une ligne de réponses par document, prête pour un tableur',
	recordsSource: 'Un registre, un annuaire ou une liste : un PDF ou des images',
	recordsRead: (model: string) =>
		`${model} relève les entrées de chaque page dans l’ordre de lecture, selon vos colonnes`,
	recordsTable:
		'Une ligne par entrée, avec son fichier, sa page et sa place sur la page, prête pour un tableur',
	referencesSource: 'Une publication : un PDF, une numérisation ou son texte',
	referencesPages: 'Les pages de sa bibliographie, ou toutes les pages',
	referencesChosen: 'Les pages choisies, un segment par page',
	referencesRead: (model: string) =>
		`${model} recopie chaque référence telle qu’imprimée, puis en relève les éléments`,
	referencesContext:
		'Chaque page est lue avec la précédente, pour les références qui courent sur deux pages',
	referencesTable:
		'Une ligne par travail cité, avec sa page, prête pour Zotero, LaTeX ou un tableur',
	recordsPage: 'Page',
	exampleFields: ['Résumé', 'Personnes', 'Lieux', 'Tonalité'],
	document: (n: number) => `Document ${n}`,
	video: (n: number) => `Vidéo ${n}`,
	question: (n: number) => `Question ${n}`,
	decisionSource: 'Des images, des PDF, des textes, des enregistrements ou des vidéos',
	decisionRead: (model: string) =>
		`${model} répond à vos questions fermées, et dit à quel point il est sûr de chaque réponse`,
	decisionPieces:
		'Les questions portent sur chaque page séparément ; sur un texte ou une vidéo, en entier',
	decisionTable: 'Un tableau des réponses : une ligne par fichier, une colonne par question',
	audioSource: 'Un enregistrement',
	audioCut: (pieces: number, minutes: number) =>
		pieces === 1
			? 'Assez court pour être envoyé en entier : un segment'
			: `Coupé aux pauses en ${pieces} segments d’environ ${minutes} min`,
	audioCutExample: 'Coupé aux pauses en segments de 20 min au plus',
	audioRead: (model: string) => `${model} transcrit chaque segment`,
	audioJoin: 'Réuni en une transcription horodatée',
	audioJoinUntimed: 'Réuni en une transcription',
	audioJoinSome: (names: string) => `Réuni en une transcription horodatée, sauf pour ${names}`,
	audioSpeakers: 'L’identification des locuteurs peut varier d’un segment à l’autre',
	youtubeSource: 'Un lien YouTube public',
	youtubeSend: 'Seul le lien quitte cet ordinateur : rien n’est téléchargé',
	youtubeRead: (model: string) => `${model} regarde toute la vidéo, son et image, d’un seul tenant`,
	youtubeAnswer: {
		transcript: 'Une transcription horodatée',
		visual_notes: 'Une transcription horodatée, avec des notes de ce qui se voit',
		description: 'Une description scène par scène, horodatée',
		summary: 'Un résumé, ses grandes parties horodatées',
		quick_decision: 'Un tableau de probabilités pour vos questions fermées'
	},
	thisPc: 'Cet ordinateur',
	google: 'Google',
	contentsSource: 'Un long document : un numéro, un dossier d’archives, un volume',
	contentsRead: (model: string) => `${model} relève les articles ou les pièces de chaque page`,
	contentsContinues: 'Les mentions telles que « suite page 5 » sont conservées',
	contentsMerge: (model: string) =>
		`${model} regroupe les pages : une entrée par article ou par pièce`,
	contentsTable: 'Une table des matières détaillée : chaque entrée avec ses pages et vos champs',
	exampleEntries: ['Éditorial', 'Entretien', 'Courrier des lecteurs'],
	correctionSource: 'Un texte qui existe déjà : la couche texte d’un PDF ou un fichier texte',
	correctionSplit: 'Un segment par page, ou par passage d’un texte long',
	correctionRead: (model: string) => `${model} corrige les erreurs de lecture automatique`,
	correctionCompare:
		'Chaque modification signalée par rapport au texte d’origine, à garder ou à annuler',
	translationSource:
		'Un texte qui existe déjà : un fichier, la couche texte d’un PDF ou un résultat antérieur',
	translationRead: (model: string) => `${model} traduit chaque page, sans rien omettre`,
	translationBeside: 'Chaque page du texte à côté de sa traduction, à vérifier et à corriger'
};

export const scores: Messages['scores'] = {
	title: 'Erreurs relevées en relecture',
	rates: (characters: string, words: string) =>
		`${characters} des caractères et ${words} des mots erronés`,
	summary: (rates: string, plain: string, on: string) => `${rates} (${plain}), ${on}`,
	noErrors: (on: string) => `Aucune erreur, ${on}`,
	oneIn: (n: string) => `environ 1 caractère sur ${n}`,
	many: 'la moitié des caractères ou plus',
	over: 'plus de 100 %',
	pages: (n: number) => (n === 1 ? 'sur 1 page relue' : `sur ${n} pages relues`),
	parts: (n: number) => (n === 1 ? 'sur 1 partie relue' : `sur ${n} parties relues`),
	note: 'Calculé sur les pages que vous avez corrigées ou marquées comme relues : les erreurs qui vous ont échappé ne sont pas comptées.',
	against: (date: string, amount: string, documents: string, corrected: number) =>
		`Évalué par rapport au texte que vous avez corrigé ou marqué comme relu dans « {job} », tel qu’il était le ${date} : ${amount} de ${documents}, dont ${corrected} ${corrected <= 1 ? 'corrigée' : 'corrigées'}.`,
	againstDeleted: (date: string, amount: string, documents: string, corrected: number) =>
		`Évalué par rapport au texte que vous avez corrigé ou marqué comme relu dans un traitement supprimé depuis, tel qu’il était le ${date} : ${amount} de ${documents}, dont ${corrected} ${corrected <= 1 ? 'corrigée' : 'corrigées'}.`,
	againstSeveral: (jobs: number, amount: string, documents: string, corrected: number) =>
		`Évalué par rapport au texte que vous avez corrigé ou marqué comme relu dans ${jobs} traitements : ${amount} de ${documents}, dont ${corrected} ${corrected <= 1 ? 'corrigée' : 'corrigées'}.`,
	againstFrom: (date: string, amount: string, documents: string, corrected: number) =>
		`« {job} », tel qu’il était le ${date} : ${amount} de ${documents}, dont ${corrected} ${corrected <= 1 ? 'corrigée' : 'corrigées'}.`,
	againstFromDeleted: (date: string, amount: string, documents: string, corrected: number) =>
		`Un traitement supprimé depuis, tel qu’il était le ${date} : ${amount} de ${documents}, dont ${corrected} ${corrected <= 1 ? 'corrigée' : 'corrigées'}.`,
	againstShort: 'par rapport à vos corrections précédentes',
	unscored: (n: number, amount: string) =>
		n === 1
			? `${amount} du texte que vous avez corrigé ou marqué comme relu n’a pas pu être évaluée : non lue, ou découpée autrement dans un document relu en partie seulement.`
			: `${amount} du texte que vous avez corrigé ou marqué comme relu n’ont pas pu être évaluées : non lues, ou découpées autrement dans un document relu en partie seulement.`,
	whole: (n: number) =>
		n === 1
			? 'Ce modèle a découpé 1 document autrement : il a été évalué sur le document entier.'
			: `Ce modèle a découpé ${n} documents autrement : ils ont été évalués chacun sur le document entier.`
};

export const agreement: Messages['agreement'] = {
	title: 'Accord entre les modèles',
	intro:
		'La fréquence à laquelle les modèles ont donné les mêmes réponses, champ par champ, sur tous les documents que les deux ont traités. Ce sont leurs propres réponses qui sont comparées, avant vos corrections. Les champs de texte libre ne sont pas comptés.',
	field: 'Champ',
	pair: 'Modèles',
	measure: 'Mesure',
	measures: { choice: 'Même choix', overlap: 'Éléments en commun' },
	agreement: 'Accord',
	kappa: 'Kappa',
	compared: 'Réponses comparées',
	pairOf: (a: string, b: string) => `${a} et ${b}`,
	none: 'Pas encore',
	notApplicable: 'Sans objet',
	noKappa: 'Ne peut pas être calculé',
	kappaNote:
		'Le kappa met de côté l’accord que deux modèles atteindraient par hasard, vu la fréquence à laquelle chacun donne chaque réponse : 1 veut dire qu’ils sont toujours d’accord, 0 pas plus souvent que le hasard, moins de 0 moins souvent. Quand les deux ont donné la même réponse à tous les documents, le hasard suffit à expliquer leur accord et le kappa ne peut pas être calculé.',
	overlapNote:
		'Pour les listes : les éléments donnés par les deux, sur tous les éléments donnés par l’un ou l’autre, sans tenir compte des majuscules ni des accents, en moyenne sur les documents ; deux listes vides comptent comme un accord.'
};
