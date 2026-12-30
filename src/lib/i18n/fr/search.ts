// The French interface: the project search, by words and by meaning. Assembled with the other parts
// in `index.ts`.

import type { Messages } from '../en/index.js';

export const search: Messages['search'] = {
	title: 'Recherche',
	lede: 'Chaque passage des documents du projet qui contient vos mots, dans le texte tel que vous l’avez corrigé, chacun s’ouvrant là où il se trouve. Les majuscules, les accents et les signes vocaliques de l’arabe sont ignorés. Rien n’est envoyé : la recherche se fait sur cet ordinateur.',
	query: 'Mots à chercher',
	placeholder: 'Un nom, une organisation, une expression…',
	go: 'Chercher',
	tooShort: 'Tapez au moins deux lettres.',
	mode: 'Trouver',
	modes: {
		phrase: 'L’expression exacte',
		all_words: 'Tous ces mots',
		near: 'Ces mots proches les uns des autres'
	},
	near: 'Au plus',
	nearWords: 'mots d’écart',
	quotesHint:
		'Chaque mot est cherché dans la même page ou la même réponse. Mettez entre guillemets les mots qui vont ensemble, et OU en majuscules entre deux mots quand l’un ou l’autre suffit : « mission catholique » Koupéla OU Ouagadougou.',
	orHint:
		'Écrivez OU en majuscules entre deux expressions pour trouver l’une ou l’autre : mission catholique OU mission protestante.',
	ignored: (words: string) => `Laissés de côté, trop courts pour être cherchés : ${words}.`,
	preparing: (done: number, total: number) =>
		`Préparation du texte pour la recherche : ${done} sur ${total <= 1 ? `${total} page ou partie` : `${total} pages ou parties`}…`,
	scope: 'Documents',
	wholeProject: 'Tout le projet',
	filters: 'Filtres',
	indexHelp: 'Comment Kalamu prépare le texte pour la recherche',
	activeFilters: 'Filtres actifs',
	activeNear: (n: number) =>
		n <= 1 ? `Proches (au plus ${n} mot d’écart)` : `Proches (au plus ${n} mots d’écart)`,
	activeGenerated: 'Analyses et tables des matières',
	resetFilters: 'Réinitialiser les filtres',
	emptyTitle: 'Chercher dans le texte lu de ce projet',
	emptyNote:
		'Cherche dans votre texte corrigé, sur cet ordinateur : rien n’est envoyé. Les majuscules, les accents et les signes vocaliques de l’arabe sont ignorés.',
	noMatchesFiltered:
		'Des filtres actifs restreignent cette recherche. Réinitialisez les filtres pour garder vos mots et le même périmètre.',
	noMatchesHint:
		'Essayez moins de mots ou d’autres mots, passez « Trouver » à « Tous ces mots » dans Filtres, ou consultez la couverture ci-dessous.',
	searchWholeProject: 'Chercher dans tout le projet',
	tag: 'Étiquette',
	anyTag: 'Toute étiquette',
	task: 'Résultats de',
	anyTask: 'Tous les traitements',
	review: 'Pages',
	reviewFilter: { any: 'Toutes', reviewed: 'Relues', not_reviewed: 'Pas encore relues' },
	results: 'Résultats',
	resultChoice: { preferred: 'Le résultat retenu, s’il y en a un', all: 'Tous les résultats' },
	generated: 'Chercher aussi ce que les modèles en ont écrit : analyses et tables des matières',
	searching:
		'Recherche en cours… La première recherche d’un projet prépare son texte, ce qui peut prendre un moment.',
	matches: (matches: number, documents: number) =>
		`${matches <= 1 ? `${matches} occurrence` : `${matches} occurrences`} dans ${documents <= 1 ? `${documents} document` : `${documents} documents`}`,
	listedOnly: (listed: number, matches: number) =>
		`Seules les ${listed} premières occurrences sur ${matches} sont listées. Restreignez la recherche pour voir les autres.`,
	none: 'Introuvable dans le texte cherché.',
	coverage: (searched: number, documents: number) =>
		`Texte cherché dans ${searched} ${searched <= 1 ? 'document' : 'documents'} sur ${documents}.`,
	unread: (n: number) =>
		n === 1
			? 'Rien n’est encore lu dans 1 document pour les types cherchés : son contenu n’est pas cherché.'
			: `Rien n’est encore lu dans ${n} documents pour les types cherchés : leur contenu n’est pas cherché.`,
	piecesUnread: (n: number) =>
		n === 1
			? '1 page ou partie des résultats cherchés reste à lire, ou n’a pas pu être lue.'
			: `${n} pages ou parties des résultats cherchés restent à lire, ou n’ont pas pu être lues.`,
	withoutPreference: (n: number) =>
		n === 1
			? '1 document a plusieurs résultats sans résultat retenu : tous ont été cherchés.'
			: `${n} documents ont plusieurs résultats sans résultat retenu : tous ont été cherchés.`,
	absence:
		'Ne rien trouver ne signifie pas que les documents n’en parlent jamais : seul le texte lu et conservé est cherché, et un modèle peut avoir mal lu un nom.',
	generatedResult: 'Écrit par un modèle',
	writtenByYou: 'Écrit par vous',
	writtenByYouHint:
		'Vous avez ajouté ce nom aux réponses, ou l’avez écrit sous votre propre forme.',
	stale: 'Périmée',
	staleHint: 'Le texte lu par cette analyse a été corrigé depuis.',
	reason: 'justification',
	open: (place: string) => `Ouvrir ${place} en relecture`,
	rebuild: 'Préparer à nouveau le texte',
	rebuildHint:
		'La recherche conserve une copie du texte de vos résultats, préparée pour la recherche, dans le dossier de données de Kalamu. La préparer à nouveau repart de vos résultats et de vos corrections ; rien n’est perdu.',
	rebuilt: 'Le texte sera préparé à nouveau à la prochaine recherche.',
	moved:
		'Les mots ne sont plus là où la recherche les a trouvés : le texte a été corrigé depuis. La recherche de la relecture montre où ils se trouvent maintenant.'
};

/** An answer written from the passages a search by meaning found (#323): one named control
 * under the results, the model and what is sent, then the answer with its passages. */
export const meaningAnswer: Messages['meaningAnswer'] = {
	open: 'Écrire une réponse à partir de ces passages',
	openHint:
		'Un modèle écrit quelques phrases à partir des passages trouvés, chacune reliée aux passages sur lesquels elle s’appuie. Rien n’est envoyé avant que vous appuyiez sur « Écrire la réponse ».',
	title: 'Une réponse à partir des passages trouvés',
	sentCloud: (provider: string, passages: number, documents: number, chars: string) =>
		`Envoyé à ${provider} : votre question et ${passages === 1 ? 'le passage le plus proche' : `les ${passages} passages les plus proches`}, pris dans ${documents === 1 ? '1 document' : `${documents} documents`}, numérotés (${chars} caractères). Aucun titre ni nom de fichier n’est envoyé.`,
	sentServer: (server: string, host: string, passages: number, chars: string) =>
		`Envoyé au serveur « ${server} » à l’adresse ${host} : votre question et ${passages === 1 ? 'le passage le plus proche' : `les ${passages} passages les plus proches`}, numérotés (${chars} caractères). Aucun titre ni nom de fichier n’est envoyé.`,
	sentOffline: (model: string) => `Écrite sur cet ordinateur par ${model} ; rien n’est envoyé.`,
	costAbout: (usd: string) => `Environ ${usd}`,
	costStored: 'Déjà demandé : la réponse gardée est montrée de nouveau, sans frais.',
	costOffline: 'Sur cet ordinateur, sans frais.',
	costUnknown: 'Ce modèle n’a pas de prix publié.',
	noKey: (provider: string) => `Ajoutez d’abord une clé pour ${provider} dans Paramètres.`,
	notInstalled: (model: string) => `Téléchargez d’abord ${model} dans Paramètres.`,
	write: 'Écrire la réponse',
	waiting: (model: string) => `En attente de ${model}…`,
	stop: 'Ne plus attendre',
	stopped:
		'Vous n’attendez plus. Si la réponse arrive quand même, elle est gardée, et redemander ne coûtera rien.',
	ready: 'La réponse est prête.',
	close: 'Fermer',
	heading: 'Réponse',
	note: (passages: number) =>
		`Écrite seulement à partir ${passages === 1 ? 'du passage' : `des ${passages} passages`} ci-dessous, pas de tous les documents du projet, ni de ce que le modèle sait par ailleurs. Kalamu a vérifié que chaque citation se trouve mot pour mot dans son passage.`,
	notAnswered: (model: string) =>
		`Selon ${model}, les passages trouvés ne répondent pas à cette question.`,
	notAnsweredHint:
		'Cela ne veut pas dire que les documents n’en parlent jamais : essayez d’autres mots, une recherche par mots, ou « Lesquels parlent de ma question ? » dans les documents du projet pour faire lire chaque document.',
	noneChecked: (model: string) =>
		`${model} a écrit une réponse, mais aucune de ses citations ne se trouve mot pour mot dans les passages : rien n’en est donc montré.`,
	noneCheckedHint:
		'Kalamu ne montre que ce qu’il a pu vérifier. Un autre modèle, ou la question posée autrement, peut donner une réponse vérifiable.',
	unchecked: 'Phrases qui n’ont pas pu être vérifiées',
	uncheckedNote:
		'Le modèle les a écrites sans mots que l’on retrouve dans les passages. Elles ne font pas partie de la réponse : ne vous y fiez pas.',
	leftOut: (n: number) =>
		n === 1
			? '1 citation est introuvable dans les passages et a été écartée.'
			: `${n} citations sont introuvables dans les passages et ont été écartées.`,
	passages: 'Passages envoyés',
	passage: (n: number) => `Passage ${n}`,
	openPassage: (n: number, place: string) => `Ouvrir le passage ${n}, ${place}, en relecture`,
	openQuote: (n: number) => `Ouvrir ces mots du passage ${n} en relecture`,
	cost: (usd: string) => `Coût : ${usd}`,
	cached: 'Déjà demandé : montré de nouveau sans frais.',
	copy: 'Copier la réponse',
	copied: 'La réponse et ses passages sont copiés.',
	copyQuestion: (question: string) => `Question : ${question}`,
	copyPassages: 'Passages',
	copyNote:
		'Écrite par un modèle à partir de ces seuls passages ; Kalamu a vérifié que chaque citation se trouve dans son passage.'
};

export const meaning: Messages['meaning'] = {
	/** The choice above the project's search between its kinds. */
	kind: 'Chercher par',
	kinds: {
		words: 'Mots',
		context: 'Mots en contexte',
		quotations: 'Citations',
		reuse: 'Passages repris',
		meaning: 'Sens'
	},
	lede: 'Les passages proches par le sens d’une question ou d’une description, même écrits avec d’autres mots ou dans une autre langue, dans le texte lu dans les documents tel que vous l’avez corrigé. Un modèle transforme chaque passage en nombres une fois, quand vous préparez le projet, et chaque question que vous tapez avec lui. Vous obtenez des passages à lire ; une réponse n’en est écrite que si vous la demandez.',
	query: 'Question ou description',
	placeholder: 'Querelles sur qui dirige la prière du vendredi…',
	go: 'Chercher',
	searching: 'Recherche en cours…',
	similarity: 'Proximité',
	similarityHint:
		'À quel point un passage est proche de votre question pour ce modèle, de −1 à 1. Ce n’est ni une probabilité ni une note de pertinence : comparez les passages entre eux, pas à un seuil.',
	found: (listed: number, compared: number) =>
		`${listed === 1 ? 'Le document le plus proche' : `Les ${listed} documents les plus proches`} sur ${compared === 1 ? '1 comparé' : `${compared} comparés`}, du plus proche au moins proche`,
	none: 'Aucun passage n’a été comparé : préparez d’abord le texte du projet.',
	open: (place: string) => `Ouvrir ${place} dans la relecture`,
	likeThis: 'Documents semblables à celui-ci',
	includeMedia: 'Inclure les images, l’audio et la vidéo',
	mediaKind: {
		image: 'Image',
		audio: 'Audio',
		video: 'Vidéo'
	},
	mediaPage: (n: number) => `Page ${n}`,
	mediaPart: (n: number) => `Partie ${n}`,
	coverage: {
		compared: (compared: number, documents: number) =>
			`Texte de ${compared} ${compared <= 1 ? 'document comparé' : 'documents comparés'} sur ${documents}.`,
		mediaCompared: (n: number) =>
			n === 1
				? '1 image, extrait audio ou segment vidéo comparé en plus.'
				: `${n} images, extraits audio ou segments vidéo comparés en plus.`,
		notPrepared: (n: number) =>
			n === 1
				? '1 document a du texte pas encore préparé pour ce modèle : il n’a pas été comparé.'
				: `${n} documents ont du texte pas encore préparé pour ce modèle : ils n’ont pas été comparés.`,
		missing: (n: number) =>
			n === 1
				? '1 page ou partie n’est pas encore préparée pour ce modèle.'
				: `${n} pages ou parties ne sont pas encore préparées pour ce modèle.`,
		changed: (n: number) =>
			n === 1
				? '1 page ou partie a été corrigée depuis sa préparation : elle est laissée de côté jusqu’à la mise à jour.'
				: `${n} pages ou parties ont été corrigées depuis leur préparation : elles sont laissées de côté jusqu’à la mise à jour.`,
		absence:
			'Un passage absent de la liste ne prouve pas que les documents n’en parlent jamais : seul le texte préparé est comparé, et le modèle peut manquer ce qu’une recherche par mots trouve.'
	},
	setup: {
		title: 'Réglages',
		show: 'Afficher les réglages',
		hide: 'Masquer les réglages',
		noModels:
			'Aucun modèle pour la recherche par le sens n’est encore disponible dans cette copie de Kalamu. La recherche par mots fonctionne comme avant.',
		model: 'Modèle',
		chooseModel: 'Choisir un modèle…',
		local: 'Sur cet ordinateur : rien n’est envoyé',
		cloud: (provider: string) => `Envoyé à ${provider}`,
		onServer: (model: string, server: string) => `${model} (${server})`,
		serverHere: (server: string) => `Sur cet ordinateur, par ${server} : rien n’en sort`,
		serverElsewhere: (server: string) => `Envoyé à ${server}, un serveur sur un autre ordinateur`,
		serverAway: (server: string, host: string) =>
			`Envoyé à ${server}, un serveur à l’adresse ${host}`,
		price: (usd: string) => `${usd} par million de jetons`,
		languages: { many: 'nombreuses langues', english: 'surtout l’anglais' },
		gone: 'Le modèle choisi pour ce projet n’est plus proposé. Choisissez-en un autre : ce que l’ancien a préparé est gardé jusqu’à ce que vous le supprimiez plus bas.',
		notInstalled:
			'Ce modèle n’est pas encore téléchargé. Téléchargez-le dans Réglages › Modèles hors ligne, puis revenez.',
		missingKey:
			'Aucune clé d’API n’est enregistrée pour ce fournisseur. Enregistrez-en une dans Réglages › Clés d’API.',
		openOffline: 'Ouvrir Modèles hors ligne',
		openKeys: 'Ouvrir Clés d’API',
		consentTitle: (provider: string) => `Envoyer le texte de ce projet à ${provider} ?`,
		consentBody: (provider: string) =>
			`Pour préparer la recherche par le sens, Kalamu envoie le texte corrigé des documents de ce projet à ${provider}, qui le transforme en nombres. Ensuite, chaque question que vous tapez dans la recherche par le sens est aussi envoyée à ${provider}. Ce que ${provider} conserve dépend de ses propres conditions. Rien n’est envoyé avant que vous lanciez la préparation.`,
		consentServerTitle: (server: string, host: string) =>
			`Envoyer le texte de ce projet à ${server} (${host}) ?`,
		consentServerBody: (server: string, host: string) =>
			`Pour préparer la recherche par le sens, Kalamu envoie le texte corrigé des documents de ce projet à ${server}, un serveur à l’adresse ${host}, qui le transforme en nombres. Ensuite, chaque question que vous tapez dans la recherche par le sens y est aussi envoyée. Le serveur est géré par qui l’a installé, selon ses propres règles, et non par une entreprise sous votre compte. Si son adresse change, la question vous est posée de nouveau. Rien n’est envoyé avant que vous lanciez la préparation.`,
		consentedServer: (server: string, host: string, when: string) =>
			`Le ${when}, vous avez accepté d’envoyer le texte et les questions de ce projet à ${server} (${host}).`,
		consent: 'J’accepte de l’envoyer',
		consented: (provider: string, when: string) =>
			`Le ${when}, vous avez accepté d’envoyer le texte et les questions de ce projet à ${provider}.`,
		estimate: 'Ce que la préparation va faire',
		pieces: (n: number) => (n === 1 ? '1 page ou partie lue' : `${n} pages ou parties lues`),
		prepared: (n: number) => (n <= 1 ? `${n} déjà préparée` : `${n} déjà préparées`),
		missing: (n: number) => (n <= 1 ? `${n} pas encore préparée` : `${n} pas encore préparées`),
		changed: (n: number) =>
			n <= 1 ? `${n} corrigée depuis sa préparation` : `${n} corrigées depuis leur préparation`,
		chunks: (n: number) => (n === 1 ? '1 passage à envoyer' : `${n} passages à envoyer`),
		chunksLocal: (n: number) => (n === 1 ? '1 passage à préparer' : `${n} passages à préparer`),
		chars: (n: string) => `${n} caractères`,
		tokens: (n: string) => `environ ${n} jetons`,
		cost: (usd: string) => `environ ${usd}`,
		under: (usd: string) => `moins de ${usd}`,
		noPrice: 'Le prix de ce modèle n’est pas connu.',
		estimateNote:
			'Une estimation : le fournisseur compte les jetons à sa façon. Ce qu’il facture est noté au fil de la préparation.',
		localNote:
			'Sur cet ordinateur : rien n’est envoyé et rien n’est facturé. Cela peut prendre un moment.',
		skipped: (n: number) =>
			n === 1
				? '1 passage presque sans lettres (un numéro de page, un tampon) est laissé de côté.'
				: `${n} passages presque sans lettres (un numéro de page, un tampon) sont laissés de côté.`,
		nothingRead: 'Rien n’a encore été lu dans ce projet à préparer.',
		prepare: 'Préparer le texte',
		media: {
			title: 'Images, audio et vidéo',
			notDownloaded:
				'Pour chercher les images, enregistrements et vidéos avec le texte sur cet ordinateur, téléchargez EmbeddingGemma 2 — images, audio et vidéo (555 Mo) dans Réglages › Modèles hors ligne.',
			counts: (prepared: number, total: number, missing: number) =>
				missing === 0
					? total === 0
						? 'Aucune image, aucun enregistrement ni vidéo dans ce projet.'
						: `Les ${total} ${total === 1 ? 'élément est préparé' : 'éléments sont préparés'} sur cet ordinateur.`
					: `${prepared} sur ${total} ${total === 1 ? 'élément préparé' : 'éléments préparés'} (${missing} à préparer, sur cet ordinateur).`,
			missingFiles: (n: number) =>
				n === 1
					? '1 fichier d’origine est introuvable sur le disque et a été ignoré.'
					: `${n} fichiers d’origine sont introuvables sur le disque et ont été ignorés.`,
			prepare: 'Préparer images, audio et vidéo'
		},
		update: 'Mettre à jour',
		resume: 'Reprendre',
		ready: (when: string) =>
			`Tout ce qui est lu est préparé. Dernière préparation terminée le ${when}.`,
		readyNever: 'Tout ce qui est lu est préparé.',
		running: (done: number, total: number) =>
			`Préparation : ${done} ${done <= 1 ? 'passage' : 'passages'} sur ${total}…`,
		pause: 'Pause',
		cancel: 'Annuler',
		runs: 'Préparations',
		state: {
			running: 'En cours',
			paused: 'En pause',
			cancelled: 'Annulée',
			interrupted: 'Interrompue',
			failed: 'Échouée',
			done: 'Terminée'
		},
		run: (chunks: number, tokens: string) =>
			`${chunks === 1 ? '1 passage' : `${chunks} passages`}, ${tokens} jetons facturés`,
		spent: (usd: string) => `Noté pour ce projet jusqu’ici, questions comprises : ${usd}.`,
		queries: (n: number) => (n === 1 ? '1 question posée' : `${n} questions posées`),
		kept: 'Gardé sur cet ordinateur',
		keptLine: (chunks: number, size: string) =>
			`${chunks === 1 ? '1 passage' : `${chunks} passages`}, ${size}`,
		inUse: 'Utilisé',
		remove: 'Supprimer',
		removed: 'Supprimé. Préparer à nouveau le texte avec ce modèle l’enverrait à nouveau.',
		lostNote:
			'Ces nombres sont gardés dans le dossier de données de Kalamu. Supprimés ou perdus, ils ne coûtent que ce que coûte une nouvelle préparation du texte : vos résultats et vos corrections ne sont pas touchés.',
		size: (bytes: number) =>
			bytes >= 1e9
				? `${(bytes / 1e9).toFixed(1).replace('.', ',')} Go`
				: bytes >= 1e6
					? `${(bytes / 1e6).toFixed(1).replace('.', ',')} Mo`
					: `${Math.max(1, Math.round(bytes / 1e3))} ko`
	},
	map: {
		title: 'Carte',
		lede: 'Chaque document en un point, placé selon son texte tel que le modèle le voit : des documents proches ont un vocabulaire et un sujet semblables. Les positions sont approximatives et les axes ne veulent rien dire. Le point d’un long document est la moyenne de tout ce qu’il contient.',
		made: (model: string, when: string) =>
			`Faite avec ${model}, à partir du texte préparé le ${when}.`,
		madeNever: (model: string) => `Faite avec ${model}.`,
		shown: (share: string) =>
			`Ses deux directions montrent environ ${share} des différences entre les documents ; la liste des documents proches, à côté, les prend toutes en compte.`,
		placed: (placed: number, documents: number) =>
			`${placed} ${documents === 1 ? 'document sur 1 placé' : `documents sur ${documents} placés`}.`,
		unread: (n: number) => `${n} sans rien de lu pour l’instant.`,
		notPrepared: (n: number) =>
			n <= 1
				? `${n} pas encore préparé pour ce modèle.`
				: `${n} pas encore préparés pour ce modèle.`,
		changed: (n: number) =>
			n <= 1 ? `${n} corrigé depuis sa préparation.` : `${n} corrigés depuis leur préparation.`,
		withoutPreference: (n: number) =>
			`${n} avec plusieurs lectures et aucune retenue : la première lecture est placée.`,
		tooFew: (placed: number) =>
			`Une carte demande au moins cinq documents placés, et ${placed === 0 ? 'aucun ne l’est' : placed === 1 ? 'un seul l’est' : `seulement ${placed} le sont`}. Préparez davantage le texte du projet, ou ajoutez des documents.`,
		noModel:
			'La carte se fait à partir du texte préparé pour la recherche par le sens. Choisissez un modèle et préparez le texte dans Recherche, sous Sens.',
		openSetup: 'Ouvrir la recherche par le sens',
		groupBy: 'Regrouper par',
		groups: { collection: 'Collection', tag: 'Étiquette' },
		inNone: 'Dans aucune',
		others: 'Autres',
		legend: 'Légende',
		zoomIn: 'Agrandir',
		zoomOut: 'Réduire',
		whole: 'Voir toute la carte',
		canvas:
			'Carte des documents. Les flèches passent d’un point à l’autre, Entrée ouvre le document, plus et moins agrandissent et réduisent.',
		point: (title: string, group: string) => (group ? `${title}, ${group}` : title),
		documents: 'Documents placés',
		selected: 'Sélectionné',
		nearest: 'Documents les plus proches',
		noneSelected:
			'Choisissez un point, ou un document dans la liste, pour voir les documents les plus proches.',
		noNeighbours: 'Aucun autre document n’est placé.',
		openDocument: 'Ouvrir le document',
		chunks: (n: number) => (n === 1 ? '1 passage moyenné' : `${n} passages moyennés`)
	}
};
