// The French interface: Settings: spending, the job database, its second place and storage.
// Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

const speechCpu = (missing: string) =>
	`Il manque à ce processeur ${missing}, dont la transcription hors ligne a besoin. Utilisez plutôt un modèle en ligne.`;

export const settings: Messages['settings'] = {
	title: 'Paramètres',
	lede: 'Clés, modèles hors ligne, Ollama et autres serveurs, traitement, apparence et langue, stockage, dépenses.',
	tabsLabel: 'Sections des paramètres',
	tabs: {
		keys: 'Clés d’API',
		offline: 'Modèles hors ligne',
		servers: 'Ollama et autres serveurs',
		general: 'Général',
		storage: 'Stockage',
		spending: 'Dépenses',
		about: 'À propos'
	},
	searchLabel: 'Chercher un paramètre',
	searchPlaceholder: 'Chercher un paramètre…',
	searchClear: 'Effacer la recherche',
	searchResults: 'Paramètres correspondants',
	searchNoMatch: 'Aucun paramètre correspondant.',
	searchCount: (n: number) =>
		n === 1 ? '1 paramètre correspondant' : `${n} paramètres correspondants`,
	searchKeywords: {
		keys: 'clé api jeton identifiants trousseau fournisseur en ligne nuage',
		rateLimit: 'limite requêtes par minute débit quota ralentir api',
		offline: 'hors ligne local privé confidentiel télécharger modèle sur cet ordinateur',
		graphics: 'gpu carte graphique processeur graphique cuda vulkan metal accélération matérielle',
		ollama: 'ollama serveur local université établissement auto-hébergé openai tunnel ssh adresse',
		addServer: 'ajouter un serveur connecter ollama compatible openai adresse',
		theme: 'apparence mode sombre mode clair thème couleur système',
		language: 'langue interface français anglais traduction',
		interfaceSize:
			'taille interface taille du texte police zoom échelle agrandir réduire accessibilité',
		readingSize:
			'taille lecture taille du texte relu police relecture transcription agrandir réduire',
		concurrency: 'traitement concurrence parallèle simultané pages en même temps vitesse',
		catalog: 'liste des modèles catalogue mise à jour actualiser prix démarrage',
		commandLine: 'cli kalamu-cli ligne de commande terminal path automatisation script',
		storage: 'stockage espace disque dossier des données fichiers taille copies pour l’écoute',
		moveData: 'déplacer dossier des données changer de dossier disque externe chiffré',
		storedAnswers: 'réponses conservées cache supprimer résultats inutilisés nettoyer base espace',
		safetyCopies:
			'sauvegarde sauvegardes copie de sécurité copies de sécurité restaurer récupération base de données backup',
		secondPlace:
			'sauvegarde second endroit synchroniser onedrive google drive icloud dropbox proton drive clé usb importer restaurer backup',
		currency: 'devise monnaie euro eur usd dollar livre gbp cad chf aud taux de change',
		defaultCeiling: 'budget plafond limite arrêter traitement coût maximal dépenses dollars euros',
		monthCeiling:
			'budget budget mensuel plafond plafond mensuel limite mensuelle mois dépenses dollars euros',
		pastEstimate: 'pause estimation dépassement coût budget limite',
		spendingReport:
			'dépenses coût historique relevé rapport exporter tableur excel csv facture budget',
		about: 'à propos version mise à jour citation doi licence confidentialité crédits guide',
		diagnostics: 'diagnostic journaux logs bogue bug signaler plantage problème zip',
		support: 'soutenir développement don café financement'
	},
	welcomeTitle: 'Bienvenue dans Kalamu',
	welcomeLede:
		'Choisissez votre type de document pour voir les modèles compatibles, la destination de vos données et le coût.',
	welcomeOffline: 'Utiliser un modèle sur cet ordinateur',
	welcomeOfflineHint:
		'Gratuit, sans compte. Rien ne quitte votre ordinateur. Le modèle se télécharge une seule fois ; il est plus lent qu’un modèle en ligne.',
	welcomeKey: 'Ajouter la clé d’un service en ligne',
	welcomeKeyHint:
		'Plus rapide et souvent plus juste. Vous ouvrez un compte chez le fournisseur, qui facture ce que vous utilisez, et vos fichiers lui sont envoyés.',
	welcomeGuide: 'Vous découvrez ces outils ? Le guide explique chaque étape.',
	welcome: {
		startWith: 'Avec quoi commencez-vous ?',
		intents: {
			recording: 'Enregistrement',
			scan: 'Scan ou photo',
			text: 'Texte existant',
			youtube: 'Lien YouTube'
		},
		formats: {
			recording: 'Fichiers audio ou vidéo sur cet ordinateur : MP3, M4A, WAV, MP4…',
			scan: 'Pages imprimées ou manuscrites : PDF, JPEG, PNG, TIFF…',
			text: 'Textes à analyser, corriger ou traduire : TXT, Word, LibreOffice, RTF, EPUB, HTML, Markdown, CSV, ou PDF avec couche texte.',
			youtube:
				'Liens YouTube publics (watch, youtu.be, Shorts, direct). Les listes de lecture et les chaînes ne sont pas prises en charge.'
		},
		localTitle: 'Sur cet ordinateur',
		onlineTitle: 'Service en ligne',
		filesLabel: 'Destination',
		costLabel: 'Coût',
		caveatLabel: 'Limites',
		localDestination: 'Vos fichiers restent sur cet ordinateur.',
		localCost: 'Aucun frais. Le modèle fonctionne hors ligne après le téléchargement.',
		localCaveats: {
			recording: 'L’identification des locuteurs nécessite un téléchargement supplémentaire.',
			scan: 'Tesseract convient aux imprimés nets. Essayez un modèle OCR pour les pages abîmées.',
			text: 'La vitesse dépend de la mémoire et du processeur disponibles.'
		},
		localUnavailableYoutube:
			'Aucun modèle hors ligne ne lit les liens YouTube, et Kalamu ne télécharge pas de vidéos YouTube.',
		localYoutubeHint:
			'Si vous avez déjà un fichier audio ou vidéo sur cet ordinateur, transcrivez-le hors ligne dans Enregistrement.',
		switchToRecording: 'Passer à Enregistrement',
		onlineProviders: (names: string, count: number) =>
			count === 1 ? `Fournisseur compatible : ${names}` : `Fournisseurs compatibles : ${names}`,
		onlineDestination: 'Le fournisseur choisi reçoit vos fichiers directement.',
		onlineCost: 'Paiement à l’usage. Vous pouvez fixer un plafond avant l’envoi.',
		onlineCaveats: {
			recording: 'Vérifiez la prise en charge de la langue et des locuteurs.',
			scan: 'Testez quelques pages pour vérifier la lecture de l’écriture manuscrite.',
			text: 'La longueur maximale du texte dépend du modèle.'
		},
		onlineDestinationYoutube:
			'Kalamu demande le titre à YouTube à l’ajout du lien. Au lancement, Google lit la vidéo publique.',
		onlineCostYoutube: 'Google facture la durée. Le coût apparaît pendant le traitement.',
		onlineCaveatYoutube: 'Le modèle lit le son et l’image ensemble.',
		openSettings: 'Aller directement aux paramètres',
		collapsedNote: 'Aucun modèle ni aucune clé d’API n’est encore configuré.',
		showWelcome: 'Afficher les choix de départ'
	},
	aboutGuide: 'Pas à pas, de l’installation de Kalamu à l’export des résultats vérifiés.',
	aboutCite: 'Pour citer Kalamu dans une publication, indiquez la version ci-dessus et son DOI :',
	keysTitle: 'Clés d’API',
	keysHint: (keychain: string) =>
		`Les clés sont conservées dans ${keychain} et envoyées seulement à leur fournisseur. Les fichiers vont directement de cet ordinateur au fournisseur que vous choisissez.`,
	keySaved: 'Enregistrée',
	keyMissing: 'Aucune clé',
	keyPlaceholder: 'Collez la clé',
	addKey: 'Ajouter une clé',
	save: 'Enregistrer',
	test: 'Tester',
	changeKey: 'Modifier',
	remove: 'Retirer',
	removeKeyAsk: (provider: string, keychain: string) =>
		`Retirer la clé ${provider} ? La clé enregistrée dans ${keychain} sera supprimée. Pour utiliser de nouveau ${provider}, il faudra coller une clé.`,
	getKey: 'Obtenir une clé',
	testOk: (n: number) =>
		n <= 1
			? `La clé fonctionne : ${n} modèle disponible`
			: `La clé fonctionne : ${n} modèles disponibles`,
	more: 'Plus de choix',
	perMinute: 'Requêtes par minute, au plus',
	perMinuteNone: 'Sans limite',
	perMinuteHint:
		'Pour un compte dont l’offre permet peu de requêtes par minute. Laissé vide, Kalamu envoie aussi vite que le fournisseur répond, et ralentit de lui-même pour tous les traitements quand le fournisseur le demande.',
	offlineTitle: 'Travailler hors ligne',
	offlineIntro:
		'Chaque modèle ci-dessous tourne sur cet ordinateur : rien n’est envoyé, aucune clé ni aucun compte n’est nécessaire, et une fois téléchargé il fonctionne sans connexion internet.',
	offlineSummary: (models: number, languages: number, size: string) => {
		const kept = [
			models === 0 ? '' : models === 1 ? '1 modèle' : `${models} modèles`,
			languages === 0
				? ''
				: languages === 1
					? '1 langue pour Tesseract'
					: `${languages} langues pour Tesseract`
		].filter(Boolean);
		return `Sur cet ordinateur : ${kept.join(' et ')}, ${size}.`;
	},
	offlineNothing: 'Rien n’est encore téléchargé.',
	hardwareSummary: (ramGb: number, gpu: string) =>
		`Cet ordinateur : ${ramGb} Go de mémoire · ${gpu}`,
	hardwareProcessorOnly: 'Processeur seul',
	hardwareGpuWithVram: (name: string, vramGb: number) => `${name} (${vramGb} Go)`,
	usabilityGood: 'Confortable',
	usabilityTight: 'Lent ou juste',
	usabilityUnlikely: 'Trop lourd',
	usabilityReasons: {
		fits_unified_memory: 'Tient aisément dans la mémoire unifiée (Metal).',
		fits_graphics_memory: 'Tient aisément dans la mémoire graphique.',
		fits_processor: 'Tient aisément en mémoire sur le processeur.',
		partial_graphics_offload:
			'Dépasse la mémoire graphique : tourne en partie sur le processeur, donc plus lent.',
		processor_only: 'Aucun processeur graphique actif : tourne sur le processeur, donc plus lent.',
		tight_memory: 'Tient en mémoire avec peu de marge : fermez les autres applications.',
		not_enough_memory:
			'Dépasse la mémoire de cet ordinateur : risque de manquer de mémoire ou de bloquer.',
		unknown_hardware: 'Mémoire de cet ordinateur non détectée.'
	},
	graphicsTitle: 'Processeur graphique',
	ollamaTitle: 'D’autres modèles avec Ollama',
	ollamaHint:
		'Les modèles ci-dessus ont été choisis et mesurés pour Kalamu. Pour un modèle plus grand ou différent, Ollama en fait tourner bien d’autres sur cet ordinateur, et vos fichiers y restent : ajoutez-le comme serveur. Kalamu essaie chacun de ses modèles par trois petites requêtes avant de le proposer ; c’est donc à vous de juger de ce qu’il vaut.',
	ollamaOpen: 'Ajouter Ollama comme serveur',
	diarisationName: 'Identification des locuteurs',
	engines: {
		whisper: {
			title: 'Transcription avec Whisper',
			hint: 'Plus lent que les modèles en ligne. Large v3 Turbo convient à la plupart des ordinateurs ; téléchargez Identification des locuteurs ci-dessous pour identifier les locuteurs hors ligne.',
			keywords: 'whisper audio parole transcription enregistrement voix entretien local',
			cpu: speechCpu
		},
		cohere: {
			title: 'Transcription avec Cohere Transcribe 2',
			hint: 'Tourne sur le processeur. Dans ses quatorze langues, il est souvent plus rapide et plus précis que Whisper, mais il ne sait pas prendre une liste de vocabulaire ni traduire en anglais. Nano convient à la plupart des ordinateurs.',
			noEngine:
				'Cette copie de Kalamu a été compilée sans le moteur qui fait tourner Cohere Transcribe 2 : les installateurs et la version du Store le contiennent.',
			keywords: 'cohere transcribe audio parole transcription enregistrement entretien',
			cpu: speechCpu
		},
		gigaam: {
			title: 'Transcription avec GigaAM Multilingual',
			hint: 'Tourne sur le processeur. Il transcrit le kazakh, le kirghize, l’ouzbek, le tadjik et le turkmène, les langues du Caucase et le russe, là où Whisper est faible ou échoue. Il ne sait pas prendre une liste de vocabulaire ni traduire en anglais.',
			noEngine:
				'Cette copie de Kalamu a été compilée sans le moteur qui fait tourner GigaAM : les installateurs et la version du Store le contiennent.',
			keywords:
				'gigaam audio parole transcription enregistrement entretien asie centrale caucase kazakh kirghize ouzbek tadjik turkmène azéri russe',
			cpu: speechCpu
		},
		omnilingual: {
			title: 'Transcription avec Omnilingual ASR',
			hint: 'Tourne sur le processeur. Créé par Meta pour plus de 1 600 langues, il transcrit le mooré, le dioula, le fon, le peul, le haoussa, le yoruba, le wolof, le swahili et bien d’autres langues africaines que Whisper transcrit à peine. Il n’écrit ni ponctuation ni majuscules, et ne sait pas prendre une liste de vocabulaire ni traduire en anglais : son texte est un brouillon à corriger.',
			keywords:
				'omnilingual meta audio parole transcription enregistrement entretien langues africaines afrique de l’ouest mooré dioula fon peul haoussa yoruba wolof swahili bambara éwé',
			cpu: speechCpu
		},
		diarisation: {
			title: 'Identification des locuteurs',
			hint: 'Deux petits modèles, pyannote-segmentation-3.0 et WeSpeaker ResNet34-LM, qui indiquent qui parle quand, avec n’importe lequel des modèles de transcription ci-dessus. Ils tournent sur le processeur.',
			keywords: 'locuteurs diarisation identification entretien qui parle pyannote'
		},
		tesseract: {
			title: 'Extraction de texte avec Tesseract',
			keywords: 'tesseract ocr imprimé numérisation scan pdf langue données de langue extraction'
		},
		ocr: {
			title: 'Extraction de texte avec des modèles OCR',
			hint: 'De petits modèles de vision entraînés à lire des pages. Ils lisent bien mieux que Tesseract l’imprimé abîmé, les vieux journaux en colonnes, les tableaux et les mises en page mêlées, mais bien plus lentement : de quelques dizaines de secondes à plus d’une minute par page sur le processeur, plusieurs fois plus vite sur un processeur graphique. Comme tout modèle de langue, ils peuvent écrire du texte qui n’est pas sur la page : comparez les pages douteuses avec Tesseract ou un modèle en ligne.',
			noEngine:
				'Cette copie de Kalamu a été compilée sans le moteur qui fait tourner les modèles OCR : les installateurs et la version du Store le contiennent.',
			cpu: (missing: string) =>
				`Il manque à ce processeur ${missing}, dont les modèles OCR hors ligne ont besoin. Utilisez plutôt Tesseract ou un modèle en ligne.`,
			keywords: 'ocr htr vision numérisation scan manuscrit journal colonnes tableaux extraction'
		},
		language: {
			title: 'Analyses avec des modèles de langue',
			hint: 'Modèles de langue sélectionnés (Gemma 4, Qwen 4 et Sunflower 9B sous Apache 2.0, AfriqueQwen 8B sous CC BY 4.0, plus Mistral 5 Nano sous la Mistral 5 Ecosystem Open-Weight License), pour les analyses, les tables des matières, les corrections et les traductions. Le modèle reste chargé en mémoire pendant un traitement, puis se décharge une fois inactif. Même les plus grands modèles restent en dessous des meilleurs modèles en ligne : vérifiez un échantillon. Ils lisent des textes d’environ 11 000 mots au plus et des pages photographiées (Sunflower 9B et AfriqueQwen 8B ne lisent que des textes) ; pour analyser un PDF, extrayez d’abord son texte.',
			noEngine:
				'Cette copie de Kalamu a été compilée sans le moteur qui fait tourner les modèles de langue hors ligne : les installateurs et la version du Store le contiennent.',
			cpu: (missing: string) =>
				`Il manque à ce processeur ${missing}, dont les modèles de langue hors ligne ont besoin. Utilisez plutôt un modèle en ligne.`,
			keywords:
				'llm modèle de langue analyse table des matières correction traduction langues africaines gemma qwen sunflower sunbird afriqueqwen mistral nemochonk ia locale'
		},
		decision: {
			title: 'Décisions rapides',
			hint: 'Répondent par des probabilités aux questions fermées d’une décision rapide, sur cet ordinateur : rien n’est envoyé nulle part. d1-2B (textes, images et pages de PDF) et d1-Omni-2B (qui ajoute l’audio) de Liquid AI conviennent aux ordinateurs de 8 Go ; Nemotron 3.5 Decision 8B de NVIDIA (texte seul, licence ouverte permissive OpenMDW-1.1) est quatre fois plus grand et convient dès 16 Go. Chacun lit au plus environ 4 000 mots d’un texte à la fois, tourne sur le processeur ou avec Metal sur un Mac, et reste chargé pendant qu’un traitement tourne.',
			noEngine:
				'Cette copie de Kalamu a été compilée sans le moteur qui fait tourner le modèle de décision hors ligne : les installateurs et la version du Store le contiennent.',
			cpu: (missing: string) =>
				`Il manque à ce processeur ${missing}, dont le modèle de décision hors ligne a besoin. Utilisez plutôt Gemini Decision 2.`,
			keywords:
				'décision rapide tri filtrage classification d1-2b liquid nemotron nvidia openmdw licence'
		},
		embedding: {
			title: 'Recherche par le sens',
			hint: 'Permet à la recherche d’un projet de trouver des passages d’après ce qu’ils veulent dire, pas seulement d’après leurs mots, et dessine la carte de ses documents. Il est rapide, même sur le processeur, et demande moins d’un gigaoctet de mémoire libre pendant qu’il travaille.',
			noEngine:
				'Cette copie de Kalamu a été compilée sans le moteur qui fait tourner la recherche par le sens hors ligne : les installateurs et la version du Store le contiennent.',
			cpu: (missing: string) =>
				`Il manque à ce processeur ${missing}, dont la recherche par le sens hors ligne a besoin. Choisissez plutôt un modèle en ligne pour elle.`,
			keywords:
				'recherche par le sens recherche sémantique plongements vecteurs carte embeddinggemma'
		}
	},
	tesseractHint: (version: string) =>
		`Tesseract ${version}, intégré à Kalamu, est fait pour l’imprimé net : l’écriture manuscrite, les pages pâlies ou abîmées et les mises en page complexes se lisent mieux avec un modèle en ligne. Il lui faut d’environ une seconde à plusieurs secondes par page. Il ne détecte pas la langue : téléchargez chaque langue que vous lisez, puis choisissez-la dans Nouveau traitement.`,
	latinScript: (languages: string) =>
		`Langues écrites en lettres latines sans modèle propre : ${languages}`,
	noLanguageData: 'Aucune langue téléchargée pour l’instant.',
	goodFor: 'Convient pour :',
	licence: 'Licence :',
	languageDataNotes: {
		'he-x-oldprint':
			'HeOCR R8b (Apache 2.0). Les livres et journaux anciens en caractères hébraïques carrés se lisent mieux avec ces données qu’avec l’hébreu ; les numérisations et photographies de pages récentes, un peu moins bien. Elles n’écrivent pas les points-voyelles et ne lisent pas les lettres latines.'
	},
	ocrSpeed: (seconds: number, graphics: boolean) =>
		`Sur cet ordinateur${graphics ? ', avec son processeur graphique' : ''} : environ ${seconds} s par page, d’après les dernières pages lues.`,
	ocrGraphics: (name: string) =>
		`Faire tourner Whisper, les modèles OCR et les modèles de langue sur le processeur graphique (${name})`,
	ocrGraphicsHint:
		'En général plusieurs fois plus rapide que le processeur, pour Whisper comme pour les modèles OCR et les modèles de langue. Si une page ou un enregistrement y échoue, Kalamu le refait sur le processeur et s’en tient au processeur jusqu’à son prochain démarrage. Désactivez cette option pour laisser le processeur graphique libre pour d’autres tâches.',
	graphicsDevice: 'Processeur graphique à utiliser',
	graphicsDeviceAuto: (name: string) => `Choisi par Kalamu (${name})`,
	graphicsDeviceHint:
		'Kalamu prend une carte graphique avant une puce graphique intégrée et, parmi les cartes, celle qui a le plus de mémoire ; choisissez-en une autre pour laisser celle-ci libre, ou quand l’autre est plus rapide. Le changement s’applique dès la page, l’enregistrement ou la requête suivants. Si la carte choisie n’est plus trouvée, Kalamu revient à son propre choix.',
	ocrNotTimed: 'Pas encore mesuré sur cet ordinateur : les premières pages lues le diront.',
	/** Beside Mistral 5 Nano in the language models section: its licence is not a free one. */
	llmLicence: (name: string) =>
		`Licence non libre (Mistral 5 Nano) : Mistral le publie sous la ${name}. Tout le monde peut s’en servir pour la recherche, l’enseignement ou tout autre travail, sauf qu’une licence commerciale de Mistral est requise pour une activité de modèle en tant que service (Model as a Service) ou pour une organisation dont le chiffre d’affaires cumulé, filiales comprises, dépasse 1 milliard de dollars américains sur 12 mois consécutifs. Kalamu ne distribue pas le modèle : il est téléchargé depuis Hugging Face (ggml-org), sous cette licence. Gemma 4 et Qwen 4 sont sous Apache 2.0, et AfriqueQwen 8B sous CC BY 4.0.`,
	addLanguageModel: 'Autres modèles de langue (pour les ordinateurs avec plus de mémoire)',
	findLanguageModel: 'Choisir un modèle de langue plus grand',
	noLanguageModelFound: 'Aucun modèle de langue correspondant.',
	memoryTier: (gb: number) => `Recommandé pour ${gb} Go de mémoire ou plus`,
	confirmLargeModel: (name: string, needGb: number, hasGb: number) =>
		`${name} est recommandé pour ${needGb} Go de mémoire ou plus, alors que cet ordinateur en a ${hasGb} Go. Il risque de manquer de mémoire ou de bloquer. Le télécharger quand même ?`,
	downloadAnyway: 'Télécharger quand même',
	cancel: 'Annuler',
	embeddingName: 'EmbeddingGemma 2',
	embeddingDescription:
		'Le modèle de Google qui rapproche les textes de sens voisin, dans plus d’une centaine de langues. Ajoutez le projecteur multimodal ci-dessous pour vectoriser images, audio et vidéo dans le même espace.',
	embeddingMediaName: 'EmbeddingGemma 2 — images, audio et vidéo',
	embeddingMediaDescription:
		'Encodeurs vision et audio facultatifs pour EmbeddingGemma 2 (nécessite EmbeddingGemma 2 ci-dessus). Vectorise images, enregistrements et images vidéo sur cet ordinateur dans le même espace que le texte ; demande environ 1,5 Go de mémoire libre pendant qu’il travaille.',
	/** Beside Liquid AI's decision models: their licence is not a free one. */
	decisionLicence: (name: string) =>
		`Licence non libre (d1-2B et d1-Omni-2B) : Liquid AI les publie sous la ${name}. Tout le monde peut s’en servir pour la recherche, l’enseignement ou tout autre travail non commercial. L’usage commercial n’est permis qu’aux personnes et aux organisations dont le chiffre d’affaires annuel, filiales comprises, est inférieur à 10 millions de dollars américains ; une association à but non lucratif reconnue n’a pas cette limite pour un usage non commercial ou de recherche. Kalamu ne distribue pas ces modèles : ils sont téléchargés depuis les dépôts de Liquid AI, sous cette licence. Nemotron 3.5 Decision 8B est sous la licence ouverte permissive OpenMDW-1.1 de NVIDIA.`,
	decisionLicenceLink: 'Lire la licence',
	addLanguageData: 'Télécharger une langue pour Tesseract',
	askedByNewJob: 'Nouveau traitement a besoin de cette langue. Téléchargez-la ici.',
	findLanguageData: 'Chercher une langue par son nom',
	oneDownload:
		'Un téléchargement à la fois : le suivant pourra commencer une fois celui-ci terminé.',
	modelInstalled: 'Téléchargé',
	modelMissing: 'Non téléchargé',
	modelDownloading: (pct: number) => `Téléchargement… ${pct} %`,
	modelStarting: 'Début du téléchargement…',
	modelStopped: (pct: number) => `Interrompu à ${pct} %`,
	modelKept: (size: string) =>
		`Les ${size} déjà téléchargés sont gardés : le téléchargement reprendra à partir de là.`,
	continueDownload: 'Reprendre le téléchargement',
	discardDownload: 'Abandonner',
	modelInUse: 'Utilisé par un traitement',
	download: 'Télécharger',
	cancelDownload: 'Annuler',
	removeModel: 'Supprimer',
	size: (bytes: number) =>
		bytes >= 1e9
			? `${new Intl.NumberFormat('fr', { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(bytes / 1e9)} Go`
			: bytes > 0 && bytes < 5e5
				? 'moins de 1 Mo'
				: `${Math.round(bytes / 1e6)} Mo`,
	jobsTitle: 'Traitement',
	concurrency: 'Pages envoyées simultanément',
	concurrencyHint:
		'Prend effet à la prochaine ouverture de Kalamu. Quand un fournisseur demande à Kalamu de ralentir, tous les traitements le font d’eux-mêmes ; une limite par minute peut être fixée pour chaque fournisseur sous Clés d’API.',
	catalogTitle: 'Modèles',
	catalogUpdated: (date: string) => `Liste des modèles du ${date}`,
	catalogRefresh: 'Chercher une liste de modèles à jour',
	catalogAuto: 'Vérifier au démarrage',
	catalogRefused:
		'La dernière liste de modèles publiée par Kalamu contient des erreurs : elle n’est pas utilisée. Kalamu garde la liste ci-dessus.',
	catalogNote:
		'Les prix sont en dollars américains, tirés de la liste que publie chaque fournisseur à la date ci-dessus. Ils changent : Kalamu n’affiche donc que des estimations. Un modèle marqué « préversion » peut changer ou être retiré.',
	appearanceTitle: 'Apparence et langue',
	theme: 'Thème',
	themeSystem: 'Celui du système',
	themeLight: 'Clair',
	themeDark: 'Sombre',
	language: 'Langue de l’interface',
	languageSystem: 'Celle du système',
	languageHint:
		'Les prompts, les réponses des modèles et les fichiers écrits par Kalamu gardent leur propre langue : choisissez la langue des réponses dans Nouveau traitement.',
	aboutTitle: 'À propos',
	version: (v: string) => `Version ${v}`,
	dataFolder: 'Dossier des données',
	credits:
		'Kalamu utilise {ffmpeg} sous licence LGPL v2.1 (son {source} est publié avec chaque version), {opus} (BSD), {whisper} (MIT), {transcribe} (MIT), {rten} (MIT), {tesseract} (Apache 2.0), {leptonica} (BSD), {hayro} (MIT) et {llama} (MIT). Les licences complètes se trouvent dans le dossier des licences installé avec l’application. Chaque modèle que vous téléchargez a sa propre licence, indiquée à côté de lui dans Modèles hors ligne.',
	creditNames: {
		ffmpeg: 'FFmpeg',
		source: 'code source',
		opus: 'Opus',
		whisper: 'whisper.cpp',
		transcribe: 'transcribe.cpp',
		rten: 'RTen',
		tesseract: 'Tesseract',
		leptonica: 'Leptonica',
		hayro: 'hayro',
		llama: 'llama.cpp'
	},
	privacy:
		'Rien n’est envoyé au développeur : ni fichiers, ni clés, ni résultats, ni données d’utilisation. Un texte produit par l’IA peut être fluide mais faux ; vérifiez un échantillon sur la source.',
	newerRelease: (version: string) => `Kalamu ${version} est disponible.`,
	releasePage: 'Les nouveautés et le téléchargement',
	hideRelease: 'Masquer jusqu’à la prochaine version',
	storageTitle: 'Réponses conservées',
	storageHint:
		'Kalamu conserve chaque réponse donnée par un modèle : redemander la même chose ne coûte rien. Le nettoyage supprime les réponses qu’aucun traitement ne détient, pour libérer de la place sur le disque : celles des traitements que vous avez supprimés, et celles que vos projets ont demandées hors d’un traitement (une synthèse, la préparation d’un entretien, une réponse à partir des passages trouvés). Redemander l’une d’elles serait de nouveau payant.',
	clearUnused: 'Supprimer les résultats inutilisés',
	clearUnusedBusy: 'Disponible quand aucun traitement n’est en cours.',
	clearUnusedOk: 'Supprimer',
	clearUnusedDone: (count: number, answers: string, size: string) =>
		count === 0
			? 'Aucune réponse inutilisée à supprimer.'
			: `${answers} ${count === 1 ? 'réponse supprimée' : 'réponses supprimées'}, ${size} libérés.`,
	setAside: (path: string) =>
		`Vos paramètres n’ont pas pu être lus : Kalamu a démarré avec ses réglages par défaut. L’ancien fichier est conservé sous ${path}.`,
	clearUnusedNothing: 'Rien à supprimer : chaque réponse conservée est détenue par un traitement.',
	clearUnusedAsk: (count: number, answers: string, bytes: number) =>
		`Supprimer ${answers} ${count === 1 ? 'réponse' : 'réponses'} qu’aucun traitement ne détient, synthèses et réponses de vos projets comprises (${
			bytes < 1e6
				? 'moins de 1 Mo'
				: `environ ${
						bytes >= 1e9
							? `${new Intl.NumberFormat('fr', { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(bytes / 1e9)} Go`
							: `${Math.round(bytes / 1e6)} Mo`
					}`
		}) ? Redemander la même chose serait de nouveau payant.`
};

export const spending: Messages['spending'] = {
	title: 'Dépenses',
	lede: 'Ce que votre travail a coûté, mois par mois, d’après le relevé que Kalamu tient sur cet ordinateur de chaque appel payé. Les prix sont fixés par les fournisseurs en dollars américains ; les montants sont calculés par Kalamu à partir d’eux, ce ne sont pas les factures des fournisseurs.',
	currencyTitle: 'Devise',
	currency: 'Devise d’affichage',
	currencyHintUsd:
		'Les fournisseurs publient leurs prix en dollars américains. Choisissez une autre devise pour afficher les estimations, les plafonds et les dépenses avec les taux de change approximatifs de la liste des modèles.',
	currencyHintConverted: (date: string, rate: string) =>
		`Conversion approximative depuis le dollar américain au taux de la liste des modèles du ${date} (1 $US ≈ ${rate}). Les relevés enregistrés et les exports en tableur restent en dollars américains ; la facture du fournisseur fait foi.`,
	limitsTitle: 'Limites',
	defaultCeiling: (code: string) => `Arrêter un traitement à (${code})`,
	defaultCeilingHint:
		'Proposé au lancement dans Nouveau traitement, et appliqué à tout traitement lancé sans plafond propre : les étapes d’une chaîne de traitement, la suite d’un échantillon. Vide : aucun.',
	monthCeiling: (code: string) => `Arrêter tout travail dans un mois à (${code})`,
	monthCeilingHint:
		'Quand ce qu’ont coûté ce mois-ci tous les traitements et la recherche par le sens atteint ce montant, chaque traitement se met en pause avant son prochain appel payant et dit pourquoi. Les appels déjà envoyés sont payés. Les mois suivent le calendrier de cet ordinateur. Vide : aucun.',
	pastEstimate: 'Mettre en pause un traitement dont le coût dépasse nettement l’estimation',
	pastEstimateHint:
		'Un traitement qui a coûté la moitié de plus que son estimation, et au moins dix cents de plus, se met en pause et dit pourquoi. Reprendre le laisse continuer.',
	reportTitle: 'Ce qui a été dépensé',
	year: 'Année',
	allYears: 'Toutes les années',
	month: 'Mois',
	cost: 'Coût',
	notPriced: 'Sans prix',
	here: 'Sur cet ordinateur',
	hereShare: 'Sur cet ordinateur, rien à payer',
	byProvider: 'Par fournisseur',
	byProject: 'Par projet',
	noProject: 'Hors projet',
	calls: (n: number) => (n === 1 ? '1 appel' : `${n} appels`),
	total: (amount: string) => `${amount} au total`,
	unpricedNote:
		'Les appels sur cet ordinateur, à un moteur de Kalamu ou à un serveur personnel installé là sans prix, ne coûtent rien et sont comptés à part. Les appels à un serveur personnel sur le réseau sans prix sont « sans prix » : ils sont comptés à part et jamais additionnés comme s’ils ne coûtaient rien.',
	earlierNote: (day: string) =>
		`Les dépenses antérieures au ${day} ont été comptées d’après les traitements et projets que Kalamu conservait ce jour-là ; les traitements supprimés auparavant ne sont pas comptés.`,
	nothing: 'Aucune dépense pour l’instant.',
	export: 'Exporter en tableur…',
	exportTitle:
		'Chaque appel payé de l’année affichée, en classeur Excel accompagné d’un fichier CSV.',
	exportName: 'Dépenses Kalamu',
	exported: 'Dépenses exportées.',
	ceiling: (code: string) => `Arrêter à (${code})`,
	ceilingHint:
		'Le traitement se met en pause dès que son coût atteint ce montant ; les appels déjà envoyés sont payés, et un lot déjà envoyé l’est à son retour. Vide : aucun plafond.',
	ceilingAnalysis:
		'Chaque traitement de la lecture et de l’analyse qui la suit prend le plafond fixé dans Paramètres › Dépenses.',
	ceilingNotice: (limit: string, spent: string) =>
		`Mis en pause par Kalamu : ce traitement a coûté ${spent}, ce qui atteint son plafond de ${limit}. Plus rien n’a été envoyé ; les segments terminés sont enregistrés, et rien n’est envoyé ni payé deux fois. Pour continuer, fixez un plafond plus élevé ou aucun.`,
	newCeiling: (code: string) => `Nouveau plafond (${code})`,
	resumeWith: 'Reprendre avec ce plafond',
	resumeWithout: 'Reprendre sans plafond',
	ceilingAbove: (spent: string) =>
		`Fixez un plafond supérieur à ${spent}, ce que le traitement a déjà coûté.`,
	pastEstimateNotice: (estimate: string, spent: string) =>
		`Mis en pause par Kalamu : ce traitement a coûté ${spent}, bien au-delà de son estimation de ${estimate}. Vérifiez le coût des segments terminés avant de continuer. Reprendre le laisse continuer, et il n’est plus mis en pause pour cette raison.`,
	monthNotice: (limit: string, spent: string) =>
		`Mis en pause par Kalamu : votre travail a coûté ${spent} ce mois-ci, ce qui atteint le plafond mensuel de ${limit} fixé dans Paramètres › Dépenses. Plus rien n’a été envoyé ; les segments terminés sont enregistrés, et rien n’est envoyé ni payé deux fois. Pour continuer, relevez le plafond mensuel ou supprimez-le ; il vaut pour tous les traitements.`,
	monthWithBatchesNotice: (limit: string, spent: string, batches: string) =>
		`Mis en pause par Kalamu : votre travail a coûté ${spent} ce mois-ci, et les lots d’autres traitements, envoyés et pas encore revenus, sont estimés à ${batches} ; ensemble, ils atteignent le plafond mensuel de ${limit} fixé dans Paramètres › Dépenses. Plus rien n’a été envoyé ; les segments terminés sont enregistrés, et rien n’est envoyé ni payé deux fois. Pour continuer, reprenez une fois ces lots revenus, ou relevez le plafond mensuel ou supprimez-le ; il vaut pour tous les traitements.`,
	newMonthCeiling: (code: string) => `Nouveau plafond mensuel (${code})`,
	resumeWithMonth: 'Reprendre avec ce plafond mensuel',
	resumeWithoutMonth: 'Reprendre sans plafond mensuel',
	monthCeilingAbove: (spent: string) =>
		`Fixez un plafond mensuel supérieur à ${spent}, ce que ce mois a déjà coûté.`,
	monthCeilingAboveBatches: (reached: string) =>
		`Fixez un plafond mensuel supérieur à ${reached}, ce que ce mois a coûté avec ces lots.`
};

export const database: Messages['database'] = {
	title: 'Copies de sécurité',
	hint: 'Kalamu garde des copies de sa base de données, qui contient vos traitements, vos corrections, vos projets et les réponses que vous avez payées : une chaque jour où vous ouvrez Kalamu, les trois dernières étant gardées, et une avant qu’une mise à jour ne la modifie. Elles restent sur cet ordinateur, dans ce dossier :',
	show: {
		windows: 'Afficher dans l’Explorateur de fichiers',
		macos: 'Afficher dans le Finder',
		linux: 'Afficher dans le gestionnaire de fichiers'
	},
	none: 'Aucune copie pour l’instant : la première est faite peu après l’ouverture de Kalamu.',
	listLabel: 'Copies gardées',
	kinds: {
		daily: 'Copie du jour',
		before_update: 'Avant une mise à jour',
		set_aside: 'Mise de côté',
		brought_in: 'Venue d’un autre dossier'
	},
	line: (date: string, kind: string, size: string) => `${date} · ${kind} · ${size}`,
	setAsideHint:
		'Un fichier mis de côté est votre base de données telle qu’elle était quand une copie a pris sa place, ou quand elle ne pouvait pas être lue. Kalamu ne l’efface jamais : vous pouvez l’effacer vous-même quand vous n’en avez plus besoin.',
	open: 'Ouvrir cette copie…',
	openBusy: 'Disponible quand aucun traitement n’est en cours.',
	openAsk: (date: string) =>
		`Ouvrir la copie du ${date} à la place de votre base de données ? Kalamu va redémarrer. Votre base telle qu’elle est maintenant est gardée dans le dossier des copies, rien n’est donc effacé, mais ce que vous avez fait après le ${date} n’apparaîtra pas.`,
	openOk: 'Ouvrir et redémarrer',
	skipped: (free: string) =>
		`Aucune copie n’a été faite cette fois : il serait resté trop peu de place libre sur le disque (${free} libres). Libérez de la place pour que Kalamu puisse de nouveau faire des copies.`,
	damaged:
		'Kalamu a trouvé un problème dans sa base de données peu après son ouverture. Ouvrez la copie la plus récente ci-dessous pour revenir à elle.',
	damagedAsk: (date: string) =>
		`Kalamu a trouvé un problème dans sa base de données. Ouvrir à sa place la copie du ${date} ? Kalamu va redémarrer. Le fichier abîmé est gardé dans le dossier des copies, rien n’est donc effacé, mais ce que vous avez fait après le ${date} n’apparaîtra pas.`,
	damagedNoCopy:
		'Kalamu a trouvé un problème dans sa base de données, et il n’en existe encore aucune copie. Exportez dès maintenant ce qui compte pour vous ; les journaux de Kalamu en disent plus.',
	later: 'Pas maintenant',
	restored: (date: string) =>
		`La copie du ${date} est ouverte à la place de votre base de données. La base qu’elle remplace est gardée dans le dossier des copies.`,
	restoreFailed:
		'La copie choisie n’a pas pu être ouverte : Kalamu a donc ouvert votre base de données telle qu’elle était. Les journaux de Kalamu disent pourquoi.',
	startedEmpty:
		'Votre base de données n’a pas pu être lue : Kalamu a donc démarré avec une liste vide. Le fichier abîmé est gardé dans le dossier des copies.',
	unreadable: (names: string, count: number) =>
		count === 1
			? `Un traitement n’a pas pu être lu par cette version de Kalamu ; il n’apparaît donc pas dans la liste : ${names}. Il est gardé tel quel ; une version plus récente de Kalamu pourra peut-être le lire.`
			: `${count} traitements n’ont pas pu être lus par cette version de Kalamu ; ils n’apparaissent donc pas dans la liste : ${names}. Ils sont gardés tels quels ; une version plus récente de Kalamu pourra peut-être les lire.`
};

export const secondPlace: Messages['secondPlace'] = {
	title: 'Une copie à un second endroit',
	hint: 'Ces copies sont sur cet ordinateur : s’il est perdu, volé ou en panne, elles disparaissent avec lui. Kalamu peut aussi mettre la copie la plus récente dans un dossier de votre choix : un dossier que OneDrive, Google Drive, iCloud Drive, Dropbox ou Proton Drive synchronise, ou une clé USB.',
	choose: 'Garder aussi une copie dans un autre dossier…',
	refused: {
		not_absolute: 'Choisissez un dossier.',
		missing: 'Ce dossier est introuvable. Choisissez-en un autre.',
		inside_data:
			'Ce dossier se trouve dans le dossier de données de Kalamu : il serait perdu lui aussi avec cet ordinateur. Choisissez-en un autre.',
		redirected:
			'Ce dossier fait partie de l’espace que cet ordinateur réserve à Kalamu, qu’aucun service ne synchronise. Choisissez-en un autre.'
	},
	keptHere: (names: string, count: number) =>
		count === 1
			? `Le projet ${names} est gardé sur cet ordinateur : aucune copie de votre base de données ne doit donc en sortir, car une copie contient tous les projets.`
			: `Les projets ${names} sont gardés sur cet ordinateur : aucune copie de votre base de données ne doit donc en sortir, car une copie contient tous les projets.`,
	askWhere: (folder: string) =>
		`Chaque jour où vous ouvrez Kalamu, il mettra la copie la plus récente de votre base de données dans ce dossier, et supprimera celle qu’il y avait mise avant :\n\n${folder}`,
	askService: (service: string) =>
		`${service} synchronise ce dossier : la copie sera donc aussi conservée sur les serveurs de ${service}.`,
	askUnnamed:
		'Un service en ligne synchronise ce dossier : la copie sera donc aussi conservée sur ses serveurs.',
	askMaybe: (service: string) =>
		`${service} synchronise peut-être ce dossier, si vous l’avez activé. La copie sera alors aussi conservée sur ses serveurs.`,
	askUnknown:
		'Kalamu ne peut pas savoir si un service synchronise ce dossier. S’il se trouve sur le disque de cet ordinateur et que rien ne le synchronise, la copie sera perdue avec l’ordinateur.',
	askWhat:
		'La copie contient tout : le texte de vos sources, vos transcriptions et vos corrections, vos projets et votre dictionnaire.',
	ok: 'Garder une copie là',
	sending: 'Kalamu y met la copie la plus récente…',
	done: 'Une copie est désormais gardée là aussi.',
	chosenNoCopy: (why: string) => `Kalamu mettra désormais ses copies dans ce dossier. ${why}`,
	on: 'La copie la plus récente est aussi gardée dans ce dossier :',
	there: (date: string, size: string) => `Copie présente : ${date} · ${size}`,
	noneYet: 'Pas encore de copie : la prochaine y sera mise peu après l’ouverture de Kalamu.',
	unreachable:
		'Ce dossier est inaccessible pour le moment (un disque débranché, ou un service déconnecté) : aucune copie n’y a été mise. Kalamu réessaiera à sa prochaine ouverture.',
	skipped: (needed: string, free: string) =>
		`Aucune copie n’y a été mise : son disque doit garder 1 Go libre en plus de la copie (${needed}), et n’a que ${free} libres.`,
	failed:
		'Aucune copie n’a pu y être mise. Le journal de Kalamu en donne la raison ; il réessaiera à sa prochaine ouverture.',
	earlierLeft:
		'Une copie plus ancienne que Kalamu y avait mise n’a pas encore pu être supprimée (son service de synchronisation l’utilise peut-être encore). Kalamu réessaiera à sa prochaine ouverture.',
	heldBack: (names: string, count: number) =>
		count === 1
			? `Aucune copie n’y est mise tant que le projet ${names} est gardé sur cet ordinateur. La copie déjà présente reste : supprimez-la vous-même si elle ne doit pas être gardée là.`
			: `Aucune copie n’y est mise tant que les projets ${names} sont gardés sur cet ordinateur. La copie déjà présente reste : supprimez-la vous-même si elle ne doit pas être gardée là.`,
	stop: 'Ne plus garder de copie là',
	stopAsk: (folder: string) =>
		`Ne plus mettre de copies dans ${folder} ? La copie déjà présente reste : supprimez-la vous-même si vous ne voulez plus qu’elle y soit.`,
	stopOk: 'Arrêter',
	bringIn: 'Ouvrir une copie venue d’un autre dossier…',
	bringInHint:
		'Sur un nouvel ordinateur, ou après une perte : ouvrez la copie que vous avez gardée dans un autre dossier. Kalamu la vérifie avant de proposer de l’ouvrir.',
	bringing: 'Vérification de la copie…',
	bringRefused: {
		not_kalamu: 'Ce fichier n’est pas une copie de la base de données de Kalamu.',
		newer:
			'Cette copie a été faite par une version plus récente de Kalamu. Mettez Kalamu à jour, puis ouvrez-la de nouveau.',
		damaged:
			'Cette copie ne peut pas être lue en entier : elle n’est peut-être pas encore complètement téléchargée, ou elle est abîmée. Réessayez quand votre service aura fini de la synchroniser, ou choisissez une autre copie.',
		too_little_room: (needed: string, free: string) =>
			`Il n’y a pas assez de place libre pour faire venir cette copie : elle occupe ${needed}, et 1 Go doit rester libre en plus (${free} libres).`
	}
};

export const storage: Messages['storage'] = {
	title: 'Stockage',
	hint: 'Tout ce que Kalamu garde est dans son dossier des données, sur cet ordinateur :',
	show: {
		windows: 'Afficher dans l’Explorateur de fichiers',
		macos: 'Afficher dans le Finder',
		linux: 'Afficher dans le gestionnaire de fichiers'
	},
	measuring: 'Mesure de ce que prend chaque partie…',
	total: (size: string, files: string) => `${size} en ${files} fichiers.`,
	free: (size: string) => `${size} libres sur ce disque.`,
	unreadable: (count: number) =>
		count === 1
			? 'Un dossier ou fichier n’a pas pu être lu et n’est pas compté.'
			: `${count} dossiers ou fichiers n’ont pas pu être lus et ne sont pas comptés.`,
	listLabel: 'Ce que prend chaque partie',
	parts: {
		models: 'Modèles hors ligne',
		originals: 'Fichiers originaux des fichiers de projet',
		job_database: 'Traitements, réponses et corrections',
		frozen: 'Textes figés et pages des éléments',
		libraries: 'Pages téléchargées d’une bibliothèque',
		search_index: 'Index de la recherche par mots',
		vectors: 'Recherche par le sens',
		safety_copies: 'Copies de sécurité',
		logs: 'Journaux',
		working: 'Copies de travail',
		other: 'Paramètres, prompts et le reste'
	},
	costs: {
		models:
			'Supprimez un modèle dans Paramètres › Modèles hors ligne ; le télécharger de nouveau ne coûte que le temps.',
		originals:
			'Supprimés avec le projet qui les a apportés. Ses traitements indiquent alors ces fichiers comme manquants.',
		job_database:
			'Votre travail : jamais vidé ici. Supprimer les résultats inutilisés, plus bas, le réduit ; supprimer un traitement efface ses corrections.',
		frozen:
			'Gardés : les traitements qui les lisent ne trouveraient plus leur texte. Supprimés à la désinstallation de Kalamu.',
		libraries: 'Gardées : les traitements qui les lisent ne trouveraient plus leurs pages.',
		search_index:
			'Refait à partir de vos résultats, sur cet ordinateur et sans frais : Préparer à nouveau le texte, dans la recherche d’un projet.',
		vectors:
			'Refaite seulement en envoyant de nouveau le texte à vectoriser, ce qui est de nouveau payant : gardée sauf si vous supprimez la préparation d’un projet.',
		safety_copies:
			'Les trois dernières copies du jour et une d’avant une mise à jour sont gardées et remplacées d’elles-mêmes. Un fichier mis de côté peut être supprimé quand vous n’en avez plus besoin.',
		logs: 'Supprimés d’eux-mêmes après trente jours.',
		working:
			'Les copies d’enregistrements converties pour l’écoute sont refaites à la lecture ; le reste est supprimé une fois le travail fini.',
		other:
			'Peu de place : vos paramètres, prompts, configurations, chaînes de traitement et les données propres à la fenêtre.'
	},
	clearListening: 'Vider les copies pour l’écoute',
	clearListeningDone: (size: string) => `${size} libérés.`,
	moveTitle: 'Déplacer le dossier des données',
	moveHint:
		'Vers un disque plus grand, ou chiffré. Kalamu copie tout et vérifie chaque fichier, puis utilise le nouveau dossier dès sa prochaine ouverture. L’ancien dossier reste tel quel jusqu’à ce que vous le supprimiez.',
	move: 'Déplacer…',
	moveBusy: 'Disponible quand aucun traitement n’est en cours.',
	moveStoreBuild:
		'Le Kalamu du Mac App Store garde ses données dans le dossier que macOS lui donne, qu’il ne peut pas déplacer. La copie installée depuis l’image disque de Kalamu le peut.',
	moveAsk: (to: string, size: string, free: string) =>
		`Copier ${size} dans ${to} ? Ce disque a ${free} libres. Kalamu vérifie chaque fichier, puis utilise le nouveau dossier dès sa prochaine ouverture ; d’ici là rien ne change, et vous pouvez annuler.`,
	moveWarning: (service: string) =>
		`${service} synchronise peut-être ce dossier. Un dossier synchronisé peut endommager la base de données pendant que Kalamu y écrit : choisissez un dossier hors de lui, sauf si vous savez qu’il n’est pas synchronisé.`,
	moveOk: 'Copier',
	refused: {
		not_absolute: 'Choisissez un dossier.',
		same: 'C’est déjà le dossier des données.',
		inside_current: 'Ce dossier est dans le dossier des données : choisissez-en un ailleurs.',
		holds_current: 'Ce dossier contient le dossier des données : choisissez-en un ailleurs.',
		synced: (service: string | null) =>
			`${service ?? 'Un service en ligne'} synchronise ce dossier. Un dossier synchronisé peut endommager la base de données pendant que Kalamu y écrit : choisissez un dossier hors de lui.`,
		redirected:
			'Windows réserve ce dossier aux applications du Microsoft Store et le supprime avec elles : choisissez un dossier hors d’AppData.',
		moved_from: (folder: string) =>
			`${folder} est l’endroit où se trouvaient les données de Kalamu avant leur déplacement, laissé tel quel. Pour revenir à cet endroit, renommez ce dossier ou déplacez-le ailleurs (gardez-le tant que vous n’êtes pas sûr de ne plus en avoir besoin : ce qui y a été fait pendant que le dossier déplacé était introuvable n’est que là), puis choisissez de nouveau cet endroit. Kalamu y copie le dossier des données en usage et l’utilise dès sa prochaine ouverture.`,
		not_empty: (folder: string) =>
			`${folder} contient déjà des fichiers : choisissez un dossier vide, ou un autre endroit.`,
		too_little_room: (needed: string, free: string) =>
			`Ce disque a ${free} libres ; la copie demande ${needed}, un gigaoctet de marge compris.`,
		unreachable: (detail: string) => `Ce dossier est inaccessible (${detail}).`,
		unreadable: (path: string, detail: string) =>
			`${path} ne peut pas être lu (${detail}) : un déplacement le laisserait derrière. Rien n’a été déplacé : rendez-le lisible, ou supprimez-le si vous n’en avez plus besoin, puis réessayez.`
	},
	copying: (done: string, total: string, files: string, totalFiles: string) =>
		`Copie et vérification : ${done} sur ${total}, ${files} fichiers sur ${totalFiles}…`,
	stop: 'Arrêter',
	copied: (to: string) => `Copié et vérifié. Kalamu utilise ${to} dès sa prochaine ouverture.`,
	restart: 'Redémarrer maintenant',
	cancelMove: 'Annuler le déplacement',
	stopped: 'La copie a été arrêtée et supprimée. Rien n’a changé.',
	copyFailed: (reason: string) =>
		`La copie a échoué et a été supprimée ; rien n’a changé. (${reason})`,
	copyFull: 'Ce disque s’est rempli pendant la copie, qui a été supprimée. Rien n’a changé.',
	movedFrom: (from: string) =>
		`Le dossier des données a été déplacé à l’ouverture de Kalamu. L’ancien dossier, ${from}, est resté tel quel : supprimez-le une fois vérifié que votre travail est bien ici.`,
	previous: (from: string) =>
		`L’ancien dossier des données, ${from}, n’est plus utilisé. Vous pouvez le supprimer.`,
	failed: (to: string) =>
		`Le déplacement vers ${to} n’a pas pu être terminé à l’ouverture de Kalamu : l’ancien dossier reste utilisé et la copie a été supprimée. Les journaux de Kalamu disent pourquoi.`,
	missing: (folder: string) =>
		`Le dossier des données déplacé, ${folder}, était introuvable à l’ouverture de Kalamu, qui s’est donc ouvert avec le dossier de cet ordinateur. Branchez son disque et redémarrez Kalamu pour l’utiliser de nouveau.`
};

/** Paramètres › Général › Ligne de commande : où est `kalamu-cli` et comment un terminal le trouve
 * (docs/decisions/2026-12-15-the-command-line-in-the-app.md). */
export const commandLine = {
	title: 'Ligne de commande',
	intro:
		'kalamu-cli lance des configurations enregistrées sur des fichiers, suit les traitements et exporte les résultats depuis un terminal, sans la fenêtre. Il utilise ce dossier des données et fonctionne aussi pendant que Kalamu est ouvert.',
	guide: 'La ligne de commande, dans le guide',
	program: 'Programme',
	copyPath: 'Copier son chemin',
	copied: 'Le chemin de kalamu-cli est copié.',
	absent: {
		store: {
			windows:
				'Cette copie de Kalamu issue du Microsoft Store ne comprend pas la ligne de commande. Mettez Kalamu à jour dans le Microsoft Store, ou installez-le depuis le site de Kalamu.',
			macos:
				'Le bac à sable du Mac App Store ne permet pas d’inclure un outil en ligne de commande à côté de l’application. Installez Kalamu depuis l’image disque du site de Kalamu ou par Homebrew pour disposer de kalamu-cli.',
			linux: 'Cette copie de Kalamu ne comprend pas la ligne de commande.'
		},
		app_image:
			'L’AppImage ne comprend pas la ligne de commande : un programme qu’elle contient ne peut pas être appelé depuis un terminal. Installez plutôt le paquet .deb, ou compilez kalamu-cli depuis le code source.',
		development:
			'Cette copie de Kalamu n’a pas de ligne de commande à côté d’elle, comme lorsqu’elle est compilée depuis le code source. Compilez-la avec cargo build -p kalamu-cli.'
	},
	onPath: 'Le paquet l’a mis dans le PATH : tapez kalamu-cli dans un terminal.',
	added: {
		windows: (at: string) =>
			`Son dossier, ${at}, est dans votre PATH : les terminaux ouverts désormais trouvent kalamu-cli par son nom. Un terminal déjà ouvert, non.`,
		macos: (at: string) =>
			`Un lien, ${at}, permet à tout terminal de trouver kalamu-cli par son nom.`,
		linux: (at: string) => `Un terminal le trouve par ${at}.`
	},
	addable: {
		windows: (at: string) =>
			`Ajoutez son dossier, ${at}, à votre PATH pour qu’un terminal trouve kalamu-cli par son nom. Seul le PATH de votre compte change, et vous pouvez l’en retirer ici.`,
		macos: (at: string) =>
			`Créez un lien, ${at}, pour que tout terminal trouve kalamu-cli par son nom. Vous pouvez le retirer ici.`,
		linux: (at: string) => `Il peut être trouvé par ${at}.`
	},
	elsewhere: (at: string) =>
		`Le lien ${at} mène à une autre copie de Kalamu, ou à une copie déplacée ou supprimée.`,
	taken: (at: string) =>
		`${at} appartient à un autre programme : Kalamu n’y touche pas. Appelez kalamu-cli par le chemin ci-dessus.`,
	manual:
		'Il n’est pas dans le PATH : appelez-le par le chemin ci-dessus, ou ajoutez vous-même son dossier à votre PATH.',
	password: 'macOS demande d’abord le nom et le mot de passe d’un administrateur.',
	put: { windows: 'Ajouter au PATH', macos: 'Créer le lien', linux: 'Ajouter au PATH' },
	putAgain: 'Le faire mener ici',
	take: { windows: 'Retirer du PATH', macos: 'Retirer le lien', linux: 'Retirer du PATH' },
	promptPut: 'Kalamu veut lier kalamu-cli dans /usr/local/bin, pour qu’un terminal le trouve.',
	promptTake: 'Kalamu veut retirer son lien kalamu-cli de /usr/local/bin.',
	putDone: {
		windows: 'Ajouté. Ouvrez un nouveau terminal et tapez kalamu-cli --help.',
		macos: 'Lien créé. Tapez kalamu-cli --help dans un terminal.',
		linux: 'Ajouté.'
	},
	takeDone: {
		windows: 'Retiré de votre PATH.',
		macos: 'Le lien est retiré.',
		linux: 'Retiré.'
	}
};
