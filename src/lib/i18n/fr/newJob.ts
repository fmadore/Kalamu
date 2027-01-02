// The French interface: a new job: its files, library, preparation, warnings and tips. Assembled
// with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const newJob: Messages['newJob'] = {
	startOver: 'Recommencer',
	startOverHint: 'Vider le formulaire : fichiers, modèles et réglages',
	then: {
		title: 'Ensuite (facultatif)',
		hint: 'Une fois le texte lu, Kalamu peut l’analyser pour vous : les personnes et les lieux qu’il nomme, un résumé, sa tonalité.',
		analyse: 'Analyser le texte',
		nothing: 'Rien de plus',
		check: 'Me laisser d’abord vérifier le texte',
		checkHint:
			'Recommandé. Corrigez ce que le modèle a mal lu ; l’analyse lit ensuite votre texte corrigé.',
		whatHappens: (analysis: string, model: string) =>
			`Une fois le texte lu, ${model} l’analyse (${analysis}) aussitôt. Son coût dépend du texte : il n’est connu qu’une fois le texte lu.`,
		whatHappensChecked: (analysis: string, model: string) =>
			`Une fois le texte lu, vérifiez-le en relecture, puis cliquez sur Continuer : ${model} l’analyse (${analysis}). Rien n’est envoyé pour l’analyse avant que vous le fassiez. Son coût dépend du texte.`,
		workflowName: (task: string, analysis: string) => `${task}, puis ${analysis}`
	},
	title: 'Nouveau traitement',
	lede: 'Choisissez les fichiers, un modèle et un prompt. Le coût est estimé avant tout envoi.',
	taskLabel: 'Que voulez-vous faire ?',
	taskFits: 'Convient à ces fichiers',
	taskFitsVideos: 'Convient à ces vidéos',
	taskCompatibleNote: (count: number, videos: boolean) =>
		videos
			? count === 1
				? '1 tâche convient à ces vidéos. Toutes les tâches restent accessibles.'
				: `${count} tâches conviennent à ces vidéos. Toutes les tâches restent accessibles.`
			: count === 1
				? '1 tâche convient à ces fichiers. Toutes les tâches restent accessibles.'
				: `${count} tâches conviennent à ces fichiers. Toutes les tâches restent accessibles.`,
	compareDisclosure: 'Comparer des modèles',
	batchDisclosure: 'Rapidité et traitement par lots',
	batchFastShort: 'Plus rapide',
	batchEconomyShort: 'Moins cher (par lots)',
	batchSaveHint: (usd: string) => `Par lots : ${usd}`,
	summary: {
		inputLabel: 'Entrée',
		destinationLabel: 'Destination',
		outputLabel: 'Résultats',
		paceLabel: 'Mode',
		noFilesYet: 'Aucun fichier',
		noVideosYet: 'Aucune vidéo',
		files: (n: number) => (n === 1 ? '1 fichier' : `${n} fichiers`),
		videos: (n: number) => (n === 1 ? '1 vidéo' : `${n} vidéos`),
		documentPages: (pages: number) =>
			pages === 1 ? '1 document (1 page)' : `1 document (${pages} pages)`,
		sampleFirst: (n: number) => (n === 1 ? 'essai : 1re page' : `essai : ${n} premières pages`),
		sampleSpread: (n: number) => (n === 1 ? 'essai : 1 page' : `essai : ${n} pages réparties`),
		staysHere: 'Reste sur cet ordinateur',
		staysHereVia: (servers: string) => `Reste sur cet ordinateur (${servers})`,
		sentTo: (targets: string) => `Envoi à ${targets}`,
		linkSentTo: (targets: string) => `Lien YouTube envoyé à ${targets}`,
		hereAndSentTo: (targets: string) => `Sur cet ordinateur et envoyé à ${targets}`,
		hereViaAndSentTo: (servers: string, targets: string) =>
			`Sur cet ordinateur (${servers}) et envoyé à ${targets}`,
		serverAt: (name: string, where: string) => `${name} (${where})`,
		forMerge: (target: string) => `${target} (regroupement des pages)`,
		forAnalysis: (target: string) => `${target} (analyse suivante)`,
		noModelChosen: 'Aucun modèle choisi',
		keptLocked: 'Sur cet ordinateur seulement',
		keptLockedOf: (name: string) => `Sur cet ordinateur seulement · ${name}`,
		keptBlocked: 'Bloqué : projet gardé sur cet ordinateur',
		noFormat: 'Aucun format choisi',
		folderNotChosen: 'Dossier non choisi',
		addFilesForCost: 'Ajoutez des fichiers pour estimer le coût.',
		freeHere: 'Rien à payer',
		needLinks: 'Ajoutez au moins un lien YouTube pour lancer le traitement.',
		needFormat: 'Choisissez au moins un format de résultat pour lancer le traitement.',
		needModel: 'Choisissez un modèle capable de lire ces fichiers pour lancer le traitement.',
		needText:
			'Le prompt choisi cite le texte, et un scan, un PDF ou un enregistrement n’en a pas encore. Lisez d’abord ces fichiers en texte, puis choisissez Utiliser ce texte dans un nouveau traitement.',
		openKeys: 'Ouvrir Paramètres › Clés d’API',
		openServers: 'Ouvrir Paramètres › Ollama et autres serveurs',
		shortFormat: {
			txt: '.txt',
			markdown: '.md',
			docx: '.docx',
			json: 'JSON',
			srt: '.srt',
			vtt: '.vtt',
			xlsx: '.xlsx',
			csv: '.csv',
			searchable_pdf: 'PDF interrogeable',
			alto: 'ALTO XML',
			page_xml: 'PAGE XML',
			tei: 'TEI XML',
			bibtex: '.bib',
			ris: '.ris',
			csl_json: 'CSL JSON'
		}
	},
	filesTitle: 'Fichiers',
	addFiles: 'Ajouter des fichiers',
	addFolder: 'Ajouter un dossier',
	dropHint: 'Ou déposez des fichiers et des dossiers n’importe où dans cette fenêtre.',
	dropHere: 'Déposez-les ici pour les ajouter au traitement',
	setAside: {
		files: (names: string, task: string, n: number) =>
			n === 1
				? `Non ajouté : ${names}. ${task} ne lit pas ce type de fichier.`
				: `Non ajoutés : ${names}. ${task} ne lit pas ces types de fichiers.`,
		folders: (names: string, task: string) =>
			`Rien n’a été ajouté depuis ${names} : aucun fichier que ${task} sait lire.`,
		kinds:
			'Kalamu lit les PDF, les images (JPEG, PNG, TIFF, WebP, HEIC), les enregistrements, les fichiers vidéo et les textes (TXT, Markdown, Word, LibreOffice, RTF, EPUB, HTML, CSV).',
		youtube:
			'Ici, les vidéos s’ajoutent par leur lien YouTube. Les enregistrements et fichiers vidéo de cet ordinateur se lisent avec « Transcrire un enregistrement ».',
		instead: (task: string) => `Plutôt : ${task}`,
		insteadHint: 'Change de tâche et y ajoute ces fichiers',
		dismiss: 'Fermer ce message'
	},
	noFiles: 'Pas encore de fichiers.',
	remove: 'Retirer',
	pages: (n: number) => (n === 1 ? '1 page' : `${n} pages`),
	pagesChosen: (pages: string, count: number | null): string => {
		const one = /^\d+$/.test(pages);
		if (count === null) return `${one ? 'page ou passage' : 'pages ou passages'} ${pages}`;
		return `${one ? 'page' : 'pages'} ${pages} sur ${count}`;
	},
	pagesReadOf: (read: number, count: number) => `${read} pages sur ${count}`,
	choosePages: {
		open: 'Choisir les pages…',
		openHint: 'Ne lire que certaines pages de ce fichier',
		label: 'Pages à lire',
		hint: (count: number) =>
			`De 1 à ${count}, comptées depuis le début du fichier : le numéro imprimé sur une page peut être différent. Laissez vide pour lire toutes les pages.`,
		hintText:
			'Les pages que le texte indique, ou ses passages, comptés à partir de 1. Laissez vide pour tout lire.',
		keep: 'Garder',
		every: 'Lire toutes les pages',
		find: 'Trouver sa bibliographie',
		finding: 'Recherche dans son texte…',
		none: 'Aucune bibliographie trouvée dans son texte : toutes les pages seront lues. Si vous en connaissez les pages, choisissez-les.',
		noText:
			'Ce fichier n’a pas de texte où chercher : toutes les pages seront lues. Si vous connaissez les pages de sa bibliographie, choisissez-les.'
	},
	bibliographies: {
		title: 'Ne lire que les bibliographies',
		offer: (n: number): string =>
			n === 1
				? 'Kalamu peut chercher dans le texte du fichier, sur cet ordinateur, les pages où se trouve sa bibliographie. Les autres pages ne sont alors ni envoyées ni payées.'
				: `Kalamu peut chercher dans le texte de ${n} fichiers, sur cet ordinateur, les pages où se trouvent leurs bibliographies. Les autres pages ne sont alors ni envoyées ni payées.`,
		find: (n: number) => (n === 1 ? 'Trouver ses pages' : 'Trouver leurs pages'),
		looking: (at: number, total: number) => `Recherche dans le fichier ${at} sur ${total}…`,
		stop: 'Arrêter',
		found: (found: number, files: number): string => {
			const where =
				files === 1
					? ''
					: found === files
						? `Trouvées dans les ${files} fichiers. `
						: `Trouvées dans ${found} fichier${found < 2 ? '' : 's'} sur ${files}. `;
			return `${where}Les pages sont indiquées à côté du nom de chaque fichier : regardez-les, et choisissez-en d’autres là où elles sont fausses.`;
		},
		none: (files: number) =>
			files === 1
				? 'Aucune bibliographie trouvée dans le texte du fichier : toutes les pages seront lues.'
				: `Aucune bibliographie trouvée dans le texte des ${files} fichiers : toutes les pages seront lues.`,
		every: 'Lire toutes les pages'
	},
	hoursMinutes: (h: number, min: string) => `${h} h ${min} min`,
	minutes: (min: number) => `${min} min`,
	seconds: (s: number) => `${s} s`,
	evenOut: 'Égaliser le volume',
	frozenText: 'texte corrigé, dans son état actuel',
	itemPages: 'les pages d’une pièce, dans leur état actuel',
	splitSpreads: 'Scinder les doubles pages',
	languageTitle: 'Langue',
	languageAuto: 'Détecter automatiquement',
	languagePick: 'Choisir les langues',
	analysisLanguageTitle: 'Langue des réponses',
	analysisLanguageAuto: 'Celle du document',
	analysisLanguageHint:
		'Choisissez une langue pour que les résumés, les sujets et les justifications y soient rédigés, quelle que soit la langue du document. Les noms restent écrits comme dans le document.',
	contentsLanguageHint:
		'Choisissez une langue pour que le résumé de chaque entrée y soit rédigé, quelle que soit la langue des pages. Les titres et les noms restent tels qu’imprimés.',
	translationLanguageTitle: 'Traduire en',
	translationLanguageHint:
		'Le texte est traduit dans cette langue, quelle que soit sa langue d’origine. Les noms de personnes, de lieux et d’organisations restent écrits comme dans le texte.',
	languageHint:
		'Préciser la langue aide pour les documents courts ou bruités. Choisissez-en plusieurs pour les documents ou enregistrements qui mêlent les langues.',
	addLanguage: 'Ajouter une langue…',
	findLanguage: 'Tapez pour chercher une langue',
	findModel: 'Tapez pour chercher un modèle',
	findModelPlaceholder: 'Chercher par nom ou fournisseur',
	noModelFound: 'Aucun modèle ne correspond à ce que vous avez tapé.',
	favouriteLanguages: 'Favorites',
	allLanguages: 'Toutes les langues',
	noLanguageFound: 'Aucune langue de ce nom.',
	addFavourite: (language: string) => `Ajouter « ${language} » aux favorites`,
	removeFavourite: (language: string) => `Retirer « ${language} » des favorites`,
	favouritesHint:
		'Marquez d’une étoile les langues que vous utilisez le plus pour les trouver en premier.',
	languagesNarrowed: (models: string) =>
		`Seules les langues que ${models} prend en charge sont proposées.`,
	languageNotOffered: (language: string, models: string, others: string) =>
		`La langue « ${language} » ne fait pas partie de celles de ${models}. Choisissez plutôt ${others || 'un autre modèle'}.`,
	languageUnsupported: (language: string, models: string) =>
		`${models} ne prend pas en charge la langue « ${language} » : retirez-la ou choisissez un autre modèle.`,
	languageOneOnly: (models: string) =>
		`Une seule langue est transmise à ${models} : si vous en choisissez plusieurs, la langue est détectée.`,
	languageNotWithTimes: (models: string) =>
		`La langue n’est transmise à ${models} que s’il n’identifie pas les locuteurs et n’horodate pas les lignes ; dans les deux cas, la langue est détectée.`,
	languageNeedsTwoLetters: (language: string, models: string) =>
		`On ne peut indiquer à ${models} que des langues ayant un code à deux lettres : « ${language} » ne lui est donc pas transmise, et le modèle la détecte.`,
	languageNotDetected: (models: string) =>
		`${models} ne détecte pas la langue : choisissez les langues des documents.`,
	languageDataMissing: (languages: string) =>
		`Données de langue pas encore sur cet ordinateur : ${languages}. Téléchargez-les une fois dans Paramètres, puis lancez le traitement.`,
	languageIgnoredAll: (models: string) =>
		`${models} reconnaît la langue de lui-même : il n’y a rien à choisir.`,
	languageIgnoredSome: (models: string) =>
		`${models} reconnaît la langue de lui-même ; votre choix s’applique aux autres modèles.`,
	setupsTitle: 'Quel modèle doit faire le travail ?',
	setupsHint: 'Ajoutez un second modèle pour comparer leurs résultats côte à côte.',
	provider: 'Fournisseur',
	model: 'Modèle',
	prompt: 'Prompt',
	promptStep: {
		title: {
			prompt: 'Quel prompt le modèle doit-il suivre ?',
			analysis: 'Quelle analyse le modèle doit-il faire ?',
			contents: 'De quel type de document s’agit-il ?'
		},
		none: (models: string, n: number) =>
			n === 1
				? `${models} ne prend pas de prompt : il travaille à sa façon, il n’y a donc rien à choisir ici.`
				: `${models} ne prennent pas de prompt : ils travaillent à leur façon, il n’y a donc rien à choisir ici.`,
		some: (models: string, n: number) =>
			n === 1
				? `${models} ne prend pas de prompt : ce choix vaut pour les autres modèles.`
				: `${models} ne prennent pas de prompt : ce choix vaut pour les autres modèles.`,
		shared: 'Tous les modèles comparés reçoivent les mêmes consignes.',
		separate: 'Choisir pour chaque modèle séparément',
		together: 'Choisir une seule fois pour tous les modèles',
		questionNeeded: 'Écrivez votre question de recherche sous l’analyse choisie.',
		forSetup: (siglum: string, model: string) => `${siglum} · ${model}`,
		open: 'Lire ou modifier ces consignes dans Prompts',
		kept: 'Ce formulaire reste tel que vous l’avez laissé, fichiers compris.'
	},
	tiers: {
		listBy: 'Classer les modèles par',
		by: { provider: 'Fournisseur', tier: 'Puissance' },
		group: { top: 'Les plus puissants', balanced: 'Équilibrés', light: 'Légers' },
		one: { top: 'Le plus puissant', balanced: 'Équilibré', light: 'Léger' },
		local: 'Sur cet ordinateur',
		servers: 'Autres serveurs',
		noKey: (provider: string) => `Pas encore de clé ${provider} : ajoutez-en une dans Paramètres.`
	},
	modelLanguages: (n: number) =>
		n === 1 ? 'La seule langue qu’il prend en charge' : `Les ${n} langues qu’il prend en charge`,
	reasoning: {
		title: 'Réflexion',
		suggested: (level: string) => `${level} (suggéré)`,
		level: (level: string) =>
			({
				none: 'Aucune',
				minimal: 'Minimale',
				low: 'Faible',
				medium: 'Moyenne',
				high: 'Élevée',
				xhigh: 'Très élevée',
				max: 'Maximale'
			})[level] ?? level,
		hint: 'Plus de réflexion coûte plus cher et prend plus de temps.',
		hintFree: 'Plus de réflexion prend plus de temps.'
	},
	label: 'Libellé',
	compareAdd: 'Comparer avec un autre modèle',
	finds: 'Remplit',
	entryHas: 'Chaque entrée comporte',
	mergeTitle: 'Regrouper les pages avec',
	mergeHint:
		'Lire chaque page est le plus difficile. Regrouper les pages en entrées est plus simple : un modèle plus petit et moins cher, de n’importe quel fournisseur, s’en acquitte généralement bien.',
	mergeRow: (model: string) => `${model}, pour regrouper les pages`,
	pipelinesTitle: 'Partir d’une configuration',
	pipelineSave: 'Enregistrer comme configuration',
	pipelineName: 'Nom de la configuration',
	pipelineSaved: (name: string) =>
		`Enregistrée sous « ${name} ». Elle apparaît en haut de Nouveau traitement.`,
	pipelineReplaceConfirm: (name: string) =>
		`Une configuration s’appelle déjà « ${name} ». La remplacer par ces réglages ?`,
	pipelineApplied: (name: string) => `Réglages de « ${name} » appliqués. Ajoutez les fichiers.`,
	setUpAs: (job: string) => `Réglé comme « ${job} ». Vérifiez, puis cliquez sur Lancer.`,
	pipelineDelete: (name: string) => `Supprimer la configuration « ${name} »`,
	pipelineDeleteConfirm: (name: string) =>
		`Supprimer la configuration « ${name} » ? Les traitements déjà effectués avec elle sont conservés.`,
	pipelineExport: (name: string) =>
		`Exporter « ${name} » : modèles, réglages et prompts complets, pour les citer ou les partager`,
	pipelineExported: (file: string, markdown: string) =>
		`${file}.json enregistré, à importer dans Kalamu, et ${markdown}, pour une section méthodologique.`,
	pipelineImport: 'Importer une configuration',
	pipelineImported: (name: string) => `« ${name} » importée avec ses prompts.`,
	linesTitle: 'Retours à la ligne',
	together: {
		title: 'Pages par appel',
		one: 'Une page à la fois',
		one_hint: 'Recommandé. Chaque page est lue séparément.',
		several: 'Plusieurs pages ensemble',
		several_hint:
			'Le modèle voit un article en entier quand il se poursuit sur la page suivante. Moins d’appels.',
		whole: 'Le document entier',
		whole_hint: 'Autant de pages que le modèle peut en écrire en une réponse.',
		pages: 'Pages par appel',
		safety:
			'Kalamu n’envoie jamais ensemble plus de pages que le modèle ne peut en écrire en une réponse, et redécoupe la réponse en pages pour la relecture. Une page que le modèle omet, ou que sa réponse tronque, est relue seule.',
		economy: 'En mode économique, les pages sont envoyées une à une.',
		alone:
			'Les images, et les PDF dont les doubles pages sont scindées, sont lus une page à la fois.',
		noPrompt: (models: string) => `${models} lit les pages une à une.`
	},
	grouping: {
		title: 'Comment lire les images',
		separate: 'Des documents séparés',
		separate_hint: 'Chaque image est un document à part, avec ses propres fichiers de résultat.',
		one: 'Les pages d’un seul document',
		one_hint:
			'Les images sont les pages d’un même document : lues dans l’ordre ci-dessous et enregistrées en un seul résultat.',
		name: 'Nom du document',
		nameHint: 'Les fichiers de résultat portent ce nom, dans le dossier de la première page.',
		order: 'Ordre des pages',
		orderHint:
			'Rangées selon les numéros des noms de fichiers, la page 2 avant la page 10. Déplacez une page avec ses boutons, ou faites-la glisser.',
		orderHintMoved:
			'Dans l’ordre que vous avez choisi. Déplacez une page avec ses boutons, ou faites-la glisser.',
		sorting: 'Mise en ordre des pages…',
		position: (n: number) => `Page ${n}`,
		moveUp: (name: string) => `Monter ${name}`,
		moveDown: (name: string) => `Descendre ${name}`,
		missing: (from: number, to: number) =>
			from === to
				? `Aucun fichier numéroté ${from} avant celui-ci`
				: `Aucun fichier numéroté de ${from} à ${to} avant celui-ci`,
		duplicate: (n: number) => `Un autre fichier porte aussi le numéro ${n}`,
		naturalOrder: 'Revenir à l’ordre des noms',
		label: (n: number, name: string) => `Libellé de la page ${n} (${name})`,
		labelPlaceholder: 'Libellé',
		labelsHint:
			'Un libellé désigne la page dans la relecture et les fichiers de résultat à la place de son numéro : f. 12v, p. iii, pl. 4. Laissez-le vide pour garder le numéro.',
		labelsHintLibrary:
			'Les libellés de la bibliothèque sont affichés en grisé ; ils désignent les pages une fois saisis ou repris.',
		labelsAfter: (name: string) => `Numéroter les pages après ${name} à partir de son libellé`,
		labelsAfterShort: 'Numéroter les pages suivantes',
		labelsCounted: (n: number) => (n === 1 ? '1 page libellée.' : `${n} pages libellées.`),
		labelsNotCounted: (label: string) =>
			`Kalamu ne peut pas poursuivre à partir de « ${label} » : terminez le libellé par un nombre, un folio comme 12v ou un chiffre romain comme iii.`,
		libraryLabels: 'Reprendre les libellés de la bibliothèque',
		clearLabels: 'Effacer les libellés',
		labelsCleared: 'Libellés effacés.',
		formats:
			'Un PDF interrogeable n’est produit qu’à partir d’un PDF. L’ALTO et le PAGE XML, quand le modèle donne les positions, placent chaque page dans sa propre image.',
		refused: 'Une analyse lit chaque image comme un document à part.'
	},
	lines: {
		running_text: 'Texte continu',
		running_text_hint:
			'Lignes réunies en paragraphes et mots coupés en fin de ligne recomposés. Idéal pour lire et pour chercher dans le texte.',
		as_on_page: 'Comme sur la page',
		as_on_page_hint:
			'Chaque ligne conservée là où elle finit sur la page, traits d’union de fin de ligne compris. Plus facile à confronter à la numérisation, mais un mot coupé sur deux lignes se trouve moins bien par la recherche.'
	},
	linesNoPromptAll: (models: string) =>
		`${models} ne prend pas d’instructions et dispose les lignes à sa façon : il n’y a rien à choisir.`,
	linesNoPromptSome: (models: string) =>
		`${models} ne prend pas d’instructions et dispose les lignes à sa façon ; ce choix s’applique aux autres modèles.`,
	removeSetup: 'Retirer',
	noKey: (provider: string) => `Ajoutez une clé ${provider} dans Paramètres pour l’utiliser.`,
	noProvider:
		'Rien ne peut encore fonctionner : ajoutez une clé d’API ou téléchargez un modèle hors ligne dans Paramètres.',
	diarize: 'Identifier les locuteurs',
	noSpeakers: 'Ce modèle ne sait pas identifier les locuteurs',
	noTimestamps: 'Ce modèle ne sait pas donner l’horodatage',
	costly:
		'Très coûteux, et très probablement plus que ce que demande cette tâche : les modèles recommandés lisent l’imprimé, l’écriture manuscrite et la parole presque aussi bien pour une fraction du prix. Faites d’abord un essai sur un échantillon.',
	modelReplaced: (model: string, next: string) =>
		`${next} remplace ${model}. Cette configuration garde ${model} tant que son fournisseur le sert, pour que ses résultats restent comparables aux précédents.`,
	modelRetired: (model: string) =>
		`Son fournisseur ne sert plus ${model} : choisissez un autre modèle pour lancer le traitement.`,
	useModel: (model: string) => `Utiliser ${model}`,
	notDownloaded: 'Ce modèle hors ligne n’a pas encore été téléchargé.',
	cannotRunHere: 'Ce modèle ne peut pas fonctionner sur cet ordinateur.',
	cannotRunHereStart: (model: string) =>
		`${model} ne peut pas fonctionner sur cet ordinateur : choisissez un autre modèle.`,
	diarisationNotDownloaded:
		'L’identification des locuteurs n’a pas encore été téléchargée. Téléchargez-la dans Paramètres, ou décochez Identifier les locuteurs pour transcrire sans locuteurs.',
	openSettings: 'Le télécharger dans Paramètres',
	notDownloadedStart: (model: string) =>
		`${model} n’est pas encore sur cet ordinateur : téléchargez-le dans Paramètres › Modèles hors ligne, ou choisissez un autre modèle.`,
	timestamps: 'Horodatage',
	translate: 'L’écrire en anglais',
	translateHint:
		'Whisper écrit en anglais ce qui est dit, quelle que soit la langue parlée. La transcription est alors une traduction, ce que la provenance consigne.',
	glossary: {
		title: 'Glossaire',
		placeholder: 'medersa | médersa = madrasa\nTidjaniya = Tijāniyya',
		hint: 'Facultatif : des termes et des noms avec la traduction à employer, un par ligne ; une barre sépare les graphies d’un même terme. Chaque page n’est envoyée qu’avec les termes qui s’y trouvent, et un terme modifié ensuite ne fait retraduire que les pages qui le contiennent.',
		terms: (n: number) => (n < 2 ? `${n} terme.` : `${n} termes.`),
		fromProject: (language: string) => `Ajouter les traductions de ce projet (${language})`,
		noTranslations: (language: string) =>
			`Le dictionnaire de ce projet n’a encore aucune traduction dans cette langue (${language}) : ouvrez une entrée de son dictionnaire et donnez-en une.`
	},
	vocabulary: {
		title: 'Noms et mots à orthographier',
		placeholder: 'Samory Touré\nBobo-Dioulasso\nmadrasa',
		hint: 'Personnes, lieux et termes tels que vous les écrivez, un par ligne. Le modèle les reçoit avec chaque partie de l’enregistrement et les écrit ainsi quand il les entend. Whisper, sur cet ordinateur, en prend les soixante premiers environ ; GPT Transcribe les reçoit avec l’enregistrement, sur les serveurs d’OpenAI, et Voxtral sur ceux de Mistral, les 6 000 premiers caractères environ.',
		fromProject: 'Ajouter les noms du dictionnaire de ce projet',
		noProjectNames:
			'Le dictionnaire de ce projet n’a pas encore de noms : ils viennent de ses analyses.'
	},
	sampleTitle: 'Faire d’abord un essai',
	sample: (n: number) =>
		n === 1
			? 'Seulement la première page de chaque document'
			: `Seulement les ${n} premières pages de chaque document`,
	trySample: {
		title: 'Essayer d’abord sur quelques pages',
		offer: (pages: number, n: number) =>
			`${pages} pages, c’est beaucoup à lire d’un coup. Essayez d’abord le modèle sur ${n} pages : vous voyez s’il les lit bien et ce que cela coûte, puis vous lancez le reste depuis la page du traitement, sans payer ces pages une seconde fois.`,
		one: (n: number) => `Essayer sur ${n} pages`,
		two: (n: number) => `Essayer sur ${n} pages avec deux modèles`,
		chosen: (n: number) =>
			`Kalamu lira ${n} pages prises ici et là dans chaque document, et non les premières, qui sont souvent une couverture ou une page de titre. Une fois que vous les aurez regardées, lancez le reste depuis la page du traitement.`,
		chosenTwo: (n: number) =>
			`Kalamu lira ${n} pages prises ici et là dans chaque document avec les deux modèles, et non les premières, qui sont souvent une couverture ou une page de titre. Comparez-les à la relecture, puis lancez le reste avec celui que vous préférez depuis la page du traitement.`,
		every: 'Lire toutes les pages',
		spread: (n: number) =>
			n === 1
				? '1 page prise dans chaque document'
				: `${n} pages prises ici et là dans chaque document`
	},
	outputTitle: 'Résultats',
	formats: 'Formats',
	subtitlesNeedTimes:
		'Les sous-titres (SRT, WebVTT) sont proposés pour la traduction d’une transcription minutée, envoyée ici depuis son traitement avec Utiliser ce texte dans un nouveau traitement.',
	searchablePdfNone:
		'Un PDF interrogeable n’est produit qu’à partir d’un PDF, et aucun des fichiers choisis n’en est un.',
	searchablePdfSome:
		'Seuls les PDF reçoivent un PDF interrogeable ; les autres fichiers sont écrits dans les autres formats.',
	besideSources: 'À côté des fichiers originaux',
	inFolder: 'Dans un dossier',
	chooseFolder: 'Choisir…',
	estimate: 'Coût estimé',
	estimateUnknown: 'pas de prix publié',
	estimateNotPriced: 'sans prix',
	estimateHere: 'rien à payer, sur cet ordinateur',
	estimateNote:
		'Une estimation fondée sur le nombre de pages et les prix publiés ; le coût réel peut varier.',
	estimateLength: 'durée inconnue',
	estimateLengthNote:
		'Kalamu n’a pas pu lire la durée d’un enregistrement : son coût n’est connu qu’au fil du traitement, dans Traitements.',
	paceTitle: 'Rapidité et prix',
	pace: {
		fast: 'Plus rapide',
		fast_hint:
			'Chaque page est envoyée séparément, et les résultats arrivent au fil de la lecture.',
		economy: 'Moins cher',
		economy_hint:
			'Toutes les pages sont envoyées ensemble au service de traitement par lots du fournisseur, pour environ la moitié du prix. Les résultats peuvent prendre jusqu’à une journée ; Kalamu peut être fermé entre-temps et les récupère à sa prochaine ouverture. Avec un plafond inférieur à l’estimation, les pages partent en plusieurs lots, l’un après l’autre : si Kalamu a été fermé entre-temps, reprenez le traitement pour envoyer la suite.'
	},
	paceNotBatched: (names: string) =>
		`${names} n’a pas de service de traitement par lots dans Kalamu et s’exécute toujours page par page, à son prix habituel.`,
	paceNoDiscount: (names: string) =>
		`${names} passe par le service de traitement par lots du fournisseur à son prix habituel : le fournisseur n’annonce pas de remise pour lui. Les résultats peuvent tout de même prendre jusqu’à une journée.`,
	paceQuotes: (names: string) =>
		`Avec ${names}, une analyse qui cite le texte est envoyée tout de suite, au prix habituel, pour que Kalamu puisse retrouver chaque citation dans le texte.`,
	paceTimedLines: (names: string) =>
		`Avec ${names}, une transcription traduite ligne par ligne est envoyée tout de suite, au prix habituel, pour que Kalamu vérifie qu’aucune ligne ne manque.`,
	paceKeepLayout: (names: string) =>
		`Avec ${names}, une correction OCR qui garde la mise en page est envoyée tout de suite, au prix habituel, pour que Kalamu vérifie que chaque ligne revient à sa place.`,
	paceWithPage: (names: string) =>
		`Avec ${names}, une correction envoyée avec l’image de chaque page est envoyée tout de suite, au prix habituel.`,
	paceLink: (names: string) =>
		`Avec ${names}, une vidéo YouTube est lue à partir de son lien tout de suite, au prix habituel.`,
	videoAskTitle: 'Ce que vous demandez à la vidéo',
	videoAsk: {
		transcript: 'Transcription',
		transcriptHint: 'Ce qui est dit, avec horodatage et intervenants',
		visual_notes: 'Transcription avec notes visuelles',
		visual_notesHint:
			'La transcription, avec des notes horodatées de ce qui se voit : texte à l’écran, diapositives',
		description: 'Description visuelle',
		descriptionHint: 'Ce que montre la vidéo, scène par scène, horodaté',
		summary: 'Résumé',
		summaryHint: 'Ce qui est dit et montré, ses grandes parties horodatées',
		quick_decision: 'Questions fermées',
		quick_decisionHint: 'Questions oui/non, à choix ou sur une échelle, répondues en probabilités'
	},
	videoAskOneCall:
		'Google lit lui-même la vidéo à partir de son lien, son et image, en un seul appel, quoi que vous demandiez : rien n’est téléchargé, et la vidéo est facturée selon sa durée. Un résumé fait à partir d’une transcription, dans une chaîne de traitement de deux étapes, coûte moins cher mais ne voit que les paroles. Chaque choix part d’un prompt prêt à l’emploi, que vous pouvez changer plus bas.',
	withPageTitle: 'Images des pages',
	withPageLabel: 'Envoyer l’image de chaque page avec son texte',
	withPageHint:
		'Permet au modèle de vérifier les mots mal lus sur la numérisation. Coûte plus cher que la correction du texte seul, et seuls les modèles qui lisent les images peuvent recevoir les pages.',
	withPageDisclosure: 'L’image de chaque page sera envoyée avec son texte au modèle.',
	start: 'Lancer',
	startShortcut: '↵',
	starting: 'Lancement…',
	name: 'Nom du traitement',
	inspecting: 'Lecture des fichiers…',
	linksTitle: 'Vidéos',
	linkField: 'Liens YouTube',
	linkPlaceholder: 'https://www.youtube.com/watch?v=…',
	addLinks: 'Ajouter',
	linksHint:
		'Collez un ou plusieurs liens, un par ligne. Les liens watch, youtu.be, Shorts et en direct fonctionnent ; pas les playlists ni les chaînes.',
	openVideo: 'Ouvrir sur YouTube',
	openVideoNamed: (title: string) => `Ouvrir ${title} sur YouTube`,
	linksAdded: (added: number, refused: number) =>
		[
			added <= 1 ? `${added} vidéo ajoutée` : `${added} vidéos ajoutées`,
			refused > 0 ? (refused === 1 ? '1 lien non ajouté' : `${refused} liens non ajoutés`) : ''
		]
			.filter(Boolean)
			.join(', '),
	saveIn: 'Enregistrer les résultats dans',
	linkFolder:
		'Une vidéo n’a pas de dossier à elle : ses transcriptions et ses fichiers de provenance en demandent un.',
	needFolder: 'Choisissez un dossier pour les résultats avant de lancer le traitement.',
	keptStart:
		'Ce projet est gardé sur cet ordinateur : choisissez un moteur sur cet ordinateur pour lancer le traitement.',
	keptStartOf: (name: string) =>
		`Ces fichiers sont des documents de « ${name} », un projet gardé sur cet ordinateur : choisissez un moteur sur cet ordinateur pour lancer le traitement.`,
	keptFiles: (name: string) =>
		`Ces fichiers sont des documents de « ${name} », un projet gardé sur cet ordinateur, ou des textes lus à partir d’eux : seuls les moteurs sur cet ordinateur sont proposés.`,
	libraryFolder:
		'Les pages téléchargées d’une bibliothèque sont gardées dans le dossier de données de Kalamu : leurs résultats demandent un dossier de votre choix.',
	/** Said where Start is, which is off, when a text is too long for a model chosen. */
	tooLong: (file: string, model: string, words: string, most: string, others: number) =>
		`${file} est trop long pour ${model} : environ ${words} mots, alors qu’il en lit environ ${most} à la fois${others === 0 ? '' : others === 1 ? ', de même qu’un autre texte' : `, de même que ${others} autres textes`}. Choisissez un autre modèle, ou découpez le texte en documents plus courts.`,
	estimateVideo:
		'La durée d’une vidéo n’est connue qu’une fois que Gemini l’a lue : le coût s’affiche donc dans Traitements en cours d’exécution.'
};

export const library: Messages['library'] = {
	open: 'Ajouter depuis une bibliothèque numérique (IIIF)',
	openHint:
		'Lire un volume qu’une bibliothèque numérique sert par IIIF, depuis l’adresse de son manifeste, comme un seul document de pages.',
	title: 'Ajouter depuis une bibliothèque numérique (IIIF)',
	lede: 'Collez l’adresse d’un manifeste IIIF : le lien qu’une bibliothèque numérique donne pour un volume, souvent près d’un logo IIIF ou sous « IIIF ». Kalamu en liste les pages, puis télécharge celles que vous choisissez.',
	addressLabel: 'Adresse du manifeste',
	addressPlaceholder: 'https://…/manifest.json',
	read: 'Lire l’adresse',
	reading: 'Lecture du manifeste…',
	privacy:
		'Kalamu demande cette adresse au serveur de la bibliothèque, puis les vignettes et les pages que vous choisissez. La bibliothèque voit l’adresse de votre ordinateur et ce que vous lisez, comme lorsque vous visitez son site. Aucun de vos fichiers n’est envoyé, et rien ne va au développeur de Kalamu.',
	collection: (label: string) => `« ${label} » réunit plusieurs volumes. Choisissez-en un.`,
	collectionWithin: 'Une collection',
	back: 'Retour',
	rightsTitle: 'Droits',
	rightsNone:
		'Le manifeste ne donne aucune mention de droits. Consultez les conditions de la bibliothèque sur son site avant d’utiliser ces images.',
	licence: 'Licence ou mention de droits',
	attribution: 'Attribution',
	responsible:
		'Vous restez responsable de l’usage de ces images dans le respect des conditions de la bibliothèque.',
	descriptionTitle: 'Description tirée du manifeste',
	fromManifest: (from: string) => `Tiré du manifeste (${from})`,
	fromParts: {
		provider: 'son fournisseur',
		rights: 'ses droits',
		address: 'son adresse'
	},
	useDescription: 'Remplir la description du document avec les valeurs cochées',
	pagesTitle: (n: number) => (n === 1 ? '1 page' : `${n} pages`),
	all: 'Toutes les pages',
	range: 'Pages',
	rangeFrom: 'de',
	rangeTo: 'à',
	pieces: (n: number) => `${n} images : celle qui couvre la page est téléchargée`,
	noImage: 'Aucune image à télécharger',
	sizeNote:
		'Chaque page est téléchargée à environ 3 000 pixels sur son grand côté, dans ce que la bibliothèque permet, et gardée dans le dossier de données de Kalamu. Rien n’est téléchargé avant que vous appuyiez sur le bouton.',
	confirmMany: (n: number) =>
		`Oui, télécharger les ${n} pages : cela prend du temps et de la place dans le dossier de données de Kalamu.`,
	fetch: (n: number) => (n === 1 ? 'Télécharger 1 page' : `Télécharger ${n} pages`),
	fetching: (done: number, total: number) => `Téléchargement des pages : ${done} sur ${total}`,
	stop: 'Arrêter',
	stopping: 'Arrêt en cours : les pages déjà demandées se terminent.',
	stopped:
		'Arrêté. Les pages déjà téléchargées sont gardées : téléchargez à nouveau pour reprendre là où cela s’est arrêté.',
	failed: (n: number) =>
		n === 1
			? '1 page n’a pas pu être téléchargée :'
			: `${n} pages n’ont pas pu être téléchargées :`,
	failedPage: (label: string) => `Page « ${label} »`,
	retry: 'Télécharger à nouveau',
	addFetched: (n: number) =>
		n === 1 ? 'Ajouter la page téléchargée' : `Ajouter les ${n} pages téléchargées`,
	cancel: 'Annuler',
	added: (n: number) =>
		n === 1 ? '1 page ajoutée depuis la bibliothèque' : `${n} pages ajoutées depuis la bibliothèque`
};

/** New job's *Turn or crop…* (#53): a page of a photograph turned, cut to the part kept, its
 * fold between two pages moved; kept for the photograph, which is never changed. */
export const prepare: Messages['prepare'] = {
	open: 'Tourner ou recadrer…',
	openHint:
		'Tourner une page, couper ses bords ou déplacer la pliure entre deux pages. Votre photo elle-même n’est jamais modifiée.',
	title: (name: string) => `Tourner ou recadrer ${name}`,
	pageOf: (page: number, pages: number) => `Page ${page} sur ${pages}`,
	previous: 'Page précédente',
	next: 'Page suivante',
	turnLeft: 'Tourner à gauche',
	turnRight: 'Tourner à droite',
	crop: 'Couper les bords',
	cropBox: 'Partie gardée',
	cropHint: (shift: string) =>
		`Faites glisser le cadre ou ses coins. Une fois le cadre choisi, les flèches le déplacent, et ${shift} avec les flèches change sa taille.`,
	twoPages: 'Deux pages côte à côte',
	fold: 'Où les deux pages se rejoignent',
	foldValue: (percent: number) => `à ${percent} % du bord gauche`,
	photographed: 'Comme sur la photo',
	photographedHint: 'Remettre cette page comme sur la photo',
	keep: 'Garder',
	what: 'Ce qui sera lu est dessiné sur la photo : la partie gardée et la pliure entre deux pages. Ce qui est coupé reste visible ici, en grisé.',
	kept: 'Gardé pour cette photo : les prochains traitements la liront de la même façon, et seules les pages modifiées seront relues.',
	picture: (name: string) => `${name}, telle que photographiée`,
	prepared: (n: number) =>
		n === 1 ? '1 page tournée ou recadrée' : `${n} pages tournées ou recadrées`,
	saved: (name: string) => `Modifications gardées pour ${name}`,
	same: 'Faire de même pour les pages',
	sameFirst: 'Première page',
	sameLast: 'Dernière page',
	sameTo: 'à',
	sameHint: (page: number, from: number, to: number) =>
		`Les pages ${from} à ${to} seront tournées, recadrées et coupées comme la page ${page}. Les pages modifiées en dehors gardent leurs propres modifications.`,
	sameAsPhotographed: (from: number, to: number) =>
		`Les pages ${from} à ${to} seront lues comme sur la photo.`,
	sameOrder: 'La première page doit venir avant la dernière.',
	sameOthers: (n: number) =>
		n === 1 ? 'Faire de même pour l’autre photo' : `Faire de même pour les ${n} autres photos`,
	sameOthersHint: (n: number) =>
		n === 1
			? 'Elle sera tournée, recadrée et coupée comme la page affichée, et gardée pour sa propre photo.'
			: 'Elles seront tournées, recadrées et coupées comme la page affichée, chacune gardée pour sa propre photo.',
	sameLying: (n: number) =>
		n === 1
			? 'Faire de même pour l’autre photo couchée sur le côté'
			: `Faire de même pour les ${n} autres photos couchées sur le côté`,
	sameLyingHint: (n: number) =>
		n === 1
			? 'Regardez-la une fois tournée : si elle était couchée de l’autre côté, elle est maintenant à l’envers, ce que Kalamu ne voit pas.'
			: 'Regardez-les une fois tournées : une photo couchée de l’autre côté est maintenant à l’envers, ce que Kalamu ne voit pas.',
	sameOthersPhotographed: (n: number) =>
		n === 1 ? 'Elle sera lue comme sur la photo.' : 'Elles seront lues comme sur la photo.',
	savedOthers: (name: string, n: number) =>
		n === 1
			? `Modifications gardées pour ${name} et 1 autre photo`
			: `Modifications gardées pour ${name} et ${n} autres photos`
};

export const warning: Messages['warning'] = {
	double_page_spread: (pages: string) =>
		`Deux pages côte à côte (page ${pages}) : les modèles risquent de lire d’une page à l’autre. Scindez-les avant de lancer le traitement.`,
	low_resolution: (dpi: number, pages: string) =>
		`Résolution faible, environ ${dpi} ppp (page ${pages}) : les petits caractères et l’écriture manuscrite risquent d’être mal lus. Numérisez de nouveau à 300 ppp ou plus si possible.`,
	low_resolution_prepared: (dpi: number, pages: string) =>
		`Résolution faible une fois recadrée, environ ${dpi} dpi (page ${pages}) : les petits caractères et l’écriture manuscrite risquent d’être mal lus. Recadrez moins dans Tourner ou recadrer…, ou photographiez la page de plus près.`,
	double_page_spread_prepared: (pages: string) =>
		`Deux pages côte à côte une fois tournée ou recadrée (page ${pages}) : les modèles risquent de lire d’une page à l’autre. Dans Tourner ou recadrer…, cochez Deux pages côte à côte.`,
	has_text_layer: (n: number) =>
		`Ce PDF contient déjà du texte sur ${n} des premières pages. L’extraction n’est peut-être pas nécessaire, ou le texte existant peut servir de point de comparaison.`,
	unreadable_text_layer: (pages: string) =>
		`Couche de texte illisible (page ${pages}) : mauvais encodage, mots collés, OCR défectueux ou lettres tracées comme des formes. Corriger ou traduire ce texte coûterait pour un résultat inutilisable — utilisez plutôt Extraire le texte.`,
	useExtractText: 'Extraire le texte',
	not_utf8:
		'Ce texte n’est pas enregistré en UTF-8. Kalamu le lit en Windows-1252, comme d’anciens programmes Windows enregistrent les langues d’Europe occidentale. Pour une autre langue, enregistrez-le en UTF-8 et ajoutez-le de nouveau.',
	only_words: (pictures: number, comments: number) => {
		const held = [
			pictures > 0 && (pictures === 1 ? '1 image' : `${pictures} images`),
			comments > 0 && (comments === 1 ? '1 commentaire' : `${comments} commentaires`)
		];
		const unread = pictures + comments > 1 ? 'non lus' : 'non lu';
		return `${held.filter(Boolean).join(' et ')} ${comments > 0 ? unread : unread.replace('lu', 'lue')}`;
	},
	unsupported_image: (detail: string) => detail,
	large_file: 'Ce fichier est volumineux ; il sera découpé avant l’envoi.',
	tool_missing:
		'La lecture de ce fichier nécessite FFmpeg, introuvable à côté de l’application. Réinstallez Kalamu, ou convertissez le fichier en MP3.',
	no_sound_track: 'Ce fichier n’a pas de piste audio : il n’y a rien à transcrire.',
	long_recording: (length: string, pieces: number) =>
		`Enregistrement long (${length}) : il sera envoyé en ${pieces} segments, coupés aux pauses. L’identification des locuteurs peut varier d’un segment à l’autre.`,
	quiet_recording: (db: number) =>
		`Enregistrement très faible (environ ${db} dB) : les paroles prononcées à voix basse risquent d’être manquées. Égaliser le volume aide généralement.`,
	same_page: (first: string, second: string) =>
		`${first} et ${second} semblent montrer la même page`,
	blurred: (name: string) => `${name} semble floue`,
	sideways: (pages: string, lookedAt: number | null) =>
		`Semble couchée sur le côté (page ${pages}) : ses lignes vont de haut en bas. Les modèles lisent mal une telle page, avec des mots qui paraissent justes.${
			lookedAt === null
				? ''
				: ` ${lookedAt} pages du fichier ont été regardées : d’autres peuvent l’être aussi.`
		}`,
	sidewaysTurn: 'Redressez-la dans Tourner ou recadrer…, sauf si elle est écrite ainsi.',
	sidewaysPdf:
		'Kalamu ne peut pas tourner les pages d’un PDF : redressez-les dans un éditeur de PDF, puis ajoutez de nouveau le fichier, sauf si elles sont écrites ainsi.',
	sidewaysChecking: 'Recherche des pages couchées sur le côté…',
	/** The check of photographs against each other: retakes of one page, blurred photos. */
	photos: {
		checking: 'Recherche des photos prises deux fois, floues ou couchées sur le côté…',
		sharper: (name: string) =>
			`${name} est plus nette. Envoyer les deux ferait payer la page deux fois.`,
		asSharp: 'Les deux semblent aussi nettes. Envoyer les deux ferait payer la page deux fois.',
		blurredWhy: 'Les lettres floues sont souvent mal lues. Reprenez la photo si vous le pouvez.',
		stays:
			'Retirer une photo change seulement la liste de ce traitement : le fichier reste sur votre ordinateur.',
		keepSharper: 'Garder la plus nette',
		keepOnly: (name: string) => `Garder seulement ${name}`,
		keepBoth: 'Garder les deux',
		keepIt: 'La garder',
		leaveOut: 'La retirer',
		sharperMark: 'Plus nette',
		closeUp: (name: string) => `${name}, vue de près`,
		whole: (name: string) => `${name}, photo entière`,
		leftOut: (name: string) => `${name} retirée de ce traitement`
	}
};

export const tips: Messages['tips'] = {
	title: 'Conseils pour de meilleurs résultats',
	scanning:
		'Une page par image ou par page de PDF, pas une double page ouverte ; droite, à plat et entièrement dans le cadre ; un éclairage uniforme, sans ombre ni reflet de flash ; 300 à 400 ppp ; couleur ou niveaux de gris plutôt que noir et blanc pour les documents pâlis ou manuscrits.',
	recording:
		'Le micro près des locuteurs, une pièce calme, un enregistrement par entretien, et une brève présentation orale avec les noms et la date.',
	youtubePublic:
		'Seules les vidéos publiques peuvent être lues : les vidéos privées et non répertoriées sont refusées. Kalamu demande à YouTube le titre de chaque vidéo quand vous l’ajoutez ; Google lit ensuite la vidéo elle-même, et rien n’est téléchargé sur cet ordinateur.',
	youtubePreview:
		'La lecture de liens YouTube est une fonction en préversion de Gemini, et Google peut en modifier les limites. Une clé gratuite permet de lire jusqu’à 8 heures de vidéo par jour. Chaque vidéo est lue d’un seul tenant, quoi que vous demandiez, ce qui convient aux vidéos de deux heures environ au plus.',
	results:
		'Faites un essai sur un échantillon avant tout un dossier, comparez deux modèles sur les documents difficiles, vérifiez noms, chiffres et dates sur la source, et conservez les originaux.',
	analysisUnit:
		'Un fichier par document : un PDF de plusieurs pages est lu en entier et reçoit un seul jeu de réponses. Placez chaque article, lettre ou rapport dans un fichier distinct. Plusieurs documents dans un même fichier reçoivent des réponses mêlées, et un document réparti sur plusieurs fichiers en reçoit plusieurs, partielles.',
	analysisInput:
		'Les numérisations comme le texte conviennent : le modèle lit lui-même les pages d’un PDF. Pour un imprimé pâli ou une écriture manuscrite, extraire et corriger d’abord le texte garantit que chaque réponse repose sur une lecture que vous avez vérifiée.',
	analysisFields:
		'Décrivez chaque champ comme vous le feriez pour un assistant de recherche, proposez des choix qui ne se recoupent pas, et demandez une justification. Faites d’abord un essai sur quelques documents, et comparez deux modèles lorsque la réponse relève du jugement, comme la tonalité.',
	referencesUnit:
		'Un fichier par publication : un article, un livre, une thèse. Chaque travail est relevé avec la page où il est imprimé ; un travail cité par deux publications est donc relevé deux fois, une pour chacune.',
	referencesPages:
		'Ne faites lire que les pages de la bibliographie quand c’est possible : cela coûte moins, et un travail nommé dans le texte ou dans une note n’est pas pris pour un élément de la liste.',
	referencesCheck:
		'Dans la relecture, commencez par les références à vérifier : celles dont le modèle n’était pas sûr, celles où il manque un élément, et celles que la fin d’une page a coupées.',
	contentsUnit:
		'Un fichier par numéro, dossier d’archives ou volume : il est lu page par page, puis les pages sont regroupées. Réunissez d’abord en un seul PDF les photographies d’un même dossier d’archives.',
	contentsCheck:
		'Faites un essai sur les premières pages, puis vérifiez les étendues de pages et les articles qui courent sur plusieurs pages : la relecture montre chaque entrée à côté de sa première page.',
	correctionInput:
		'Kalamu corrige le texte déjà présent dans le fichier : la couche texte d’un PDF, ou un fichier texte provenant d’une bibliothèque numérique (Gallica, Europeana, Internet Archive…). Une numérisation sans couche texte relève plutôt d’Extraire le texte.',
	correctionCheck:
		'La relecture met en évidence chaque modification par rapport au texte d’origine. Vérifiez les noms, les chiffres et les dates, que la lecture automatique se trompe le plus souvent à lire.',
	translationInput:
		'Kalamu traduit un texte qui existe déjà : un fichier texte, Word, LibreOffice, RTF, EPUB ou HTML, la couche texte d’un PDF, ou le texte d’une extraction, d’une transcription ou d’une correction, avec Utiliser ce texte dans un nouveau traitement. Corrigez d’abord un texte issu d’une lecture automatique : la traduction ne vaut que ce que vaut le texte qu’elle lit.',
	translationCheck:
		'La relecture montre chaque page du texte à côté de sa traduction. Vérifiez les noms, les chiffres et les dates, ainsi que les mots que le modèle a marqués comme incertains, par exemple [mot?].'
};

/** Registres lus avec la page précédente (#54) : le choix dans Nouveau traitement, et ce que
 * la vérification en montre. */
export const pageBefore: Messages['pageBefore'] = {
	title: 'Entrées sur deux pages',
	label: 'Lire chaque page avec la page précédente',
	hint: 'Pour un registre ou une liste dont les entrées passent d’une page à la suivante. Chaque page est envoyée avec la dernière entrée lue sur la page précédente : une entrée coupée par le changement de page est signalée comme une suite, et une date comme « le 14 dudit mois » est complétée à côté de ce qui est écrit, avec les mots d’où elle vient. Les pages d’un document sont alors lues l’une après l’autre, ce qui prend plus de temps.',
	bibliography:
		'Chaque page est toujours envoyée avec la dernière référence lue sur la page précédente, afin qu’une référence coupée par le changement de page puisse être reconstituée. Les pages d’un document sont lues l’une après l’autre.',
	cost: (tokens: string, price: string | null) =>
		price
			? `Chaque page envoie et écrit environ ${tokens} jetons de plus : environ ${price} de plus pour ce traitement.`
			: `Chaque page envoie et écrit environ ${tokens} jetons de plus.`,
	pace: (names: string) =>
		`Avec ${names}, les pages lues avec la page précédente sont envoyées tout de suite, au prix habituel, car chaque page attend la réponse de celle d’avant.`,
	readWith: {
		first: 'Première page du document : il n’y a pas de page précédente.',
		read: 'Lue avec la dernière entrée de la page précédente.',
		no_entries: 'La page précédente n’a aucune entrée : cette page a été lue seule.',
		not_in_job:
			'La page précédente ne fait pas partie de ce traitement : cette page a été lue seule.',
		not_read: 'La page précédente n’a pas pu être lue : cette page a été lue seule.',
		cut_off: 'La lecture de la page précédente a été coupée : cette page a été lue seule.',
		alone: 'Cette page a été lue seule.'
	},
	leftOut: (n: number) =>
		n === 1
			? '1 valeur déduite a été écartée : ses mots sont introuvables.'
			: `${n} valeurs déduites ont été écartées : leurs mots sont introuvables.`,
	continues: (page: string) => `Suite de la dernière entrée de la page ${page}`,
	notContinued: 'Pas une suite',
	markContinued: 'Marquer comme la suite de la page précédente',
	inferred: 'Déduit',
	fromBefore: (page: string, words: string) => `d’après la page ${page} : « ${words} »`,
	fromHere: (words: string) => `d’après cette page : « ${words} »`,
	dropInferred: (column: string, row: number) =>
		`Retirer la valeur déduite pour ${column}, ligne ${row}`
};
