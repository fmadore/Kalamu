// The French interface: the researcher’s own servers, and Ollama on this computer. Assembled with
// the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const servers: Messages['servers'] = {
	title: 'Ollama et autres serveurs',
	intro:
		'Utilisez les modèles d’un serveur que vous ou votre établissement faites tourner : un service que votre université ou votre centre de calcul offre à ses membres, ou Ollama sur cet ordinateur ou sur un autre de votre bureau. Kalamu essaie chaque modèle avant de le proposer, et vos fichiers ne vont qu’au serveur que vous ajoutez.',
	guide: 'Comment ajouter un serveur',
	empty: 'Aucun serveur ajouté pour l’instant.',
	setAside: (path: string) =>
		`La liste de vos serveurs n’a pas pu être lue : aucun n’est utilisé. L’ancien fichier est conservé sous ${path}. Ajoutez de nouveau vos serveurs dans Paramètres › Ollama et autres serveurs.`,
	add: 'Ajouter un serveur',
	addTitle: 'Ajouter un serveur',
	editTitle: (name: string) => `Modifier « ${name} »`,
	name: 'Nom',
	nameHint: 'Le nom que vous lui donnez, affiché partout où figure le nom d’un fournisseur.',
	address: 'Adresse',
	addressHint:
		'Là où le serveur répond. Ollama sur cet ordinateur répond à http://localhost:11434.',
	anotherComputer: 'Cette adresse mène à un autre ordinateur (par exemple un tunnel SSH)',
	anotherComputerHint:
		'Cochez-la quand cette adresse mène à Ollama sur un autre ordinateur, par exemple par un tunnel SSH. Kalamu traite alors le serveur comme sur le réseau : il vous demande avant d’y envoyer vos fichiers, et un projet gardé sur cet ordinateur n’y est pas envoyé.',
	memory: 'Mémoire du serveur',
	memoryHint:
		'En Go, si vous la connaissez : Kalamu propose des modèles à sa mesure, car Ollama ne la donne pas. Sur un Mac, indiquez toute sa mémoire ; sur un PC avec une carte graphique, la mémoire de la carte.',
	memoryOut: (least: string, most: string) => `De ${least} à ${most} Go.`,
	asksKey: 'Ce serveur demande une clé',
	key: 'Clé',
	keyHint: (keychain: string) => `Conservée dans ${keychain} et envoyée seulement à ce serveur.`,
	keyKept: (keychain: string) =>
		`Une clé est enregistrée dans ${keychain}. Laissez le champ vide pour la garder.`,
	keyRetype:
		'La clé enregistrée valait pour l’ancienne adresse : saisissez-la de nouveau pour celle-ci.',
	connect: 'Se connecter',
	connecting: 'Connexion…',
	stillConnecting:
		'Toujours pas de réponse. Un serveur qui ne démarre qu’à la demande peut mettre quelques minutes.',
	foundOllama: (version: string, where: string) => `Ollama ${version}, ${where}.`,
	foundOpenAi: (where: string) => `Un serveur de type OpenAI, ${where}.`,
	thisComputer: 'sur cet ordinateur',
	anotherComputerWhere: 'sur un autre ordinateur',
	network: (host: string) => `sur le réseau, à l’adresse ${host}`,
	unencrypted:
		'Cette adresse commence par http:// : vos fichiers circulent sur le réseau sans chiffrement. Ne l’utilisez que sur un réseau de confiance, ou demandez une adresse en https:// à la personne qui gère le serveur.',
	unencryptedKey:
		'Cette adresse commence par http:// : vos fichiers et la clé circulent sur le réseau sans chiffrement. Ne l’utilisez que sur un réseau de confiance, ou demandez une adresse en https:// à la personne qui gère le serveur.',
	modelsTitle: 'Modèles de ce serveur',
	modelsHint: 'Cochez les modèles à utiliser. Kalamu essaie chacun avant de le proposer.',
	selectAll: 'Sélectionner tous les modèles',
	noModels:
		'Ce serveur n’a encore aucun modèle. Ajoutez-en un sur le serveur, puis connectez-vous de nouveau.',
	readsImages: 'lit les images, selon le serveur',
	noImages: 'ne lit pas les images, selon le serveur',
	imagesUnknown: 'le serveur ne dit pas s’il lit les images',
	elsewhere: (host: string) =>
		`S’exécute chez ${host}, pas sur ce serveur : il ne peut donc pas être ajouté.`,
	parameters: (size: string) => `${size} paramètres`,
	loaded: 'chargé',
	notLoaded: 'non chargé',
	apartTitle: 'Non proposés pour le travail',
	apartHint:
		'Selon le serveur, ces modèles n’écrivent pas de réponse : ils ne peuvent ni lire une page ni remplir un formulaire.',
	apart: {
		embeddings: 'Un modèle de plongements : il change les textes en nombres pour la recherche.',
		speech: 'Un modèle de parole : il écoute des enregistrements et n’écrit pas de réponse.',
		other: 'Il n’écrit pas de réponse, selon le serveur.'
	},
	added: 'Ajouté',
	more: 'Plus de choix',
	serverMore: 'Plus de choix pour ce serveur',
	context: 'Lit jusqu’à',
	maxOutput: 'Réponse la plus longue',
	tokens: 'jetons',
	contextHint: 'En jetons, réponse comprise. Davantage prend plus de mémoire sur le serveur.',
	maxOutputHint: 'En jetons.',
	contextTrained: (tokens: string) => `Entraîné à lire jusqu’à ${tokens} jetons.`,
	pictureSide: 'Plus grand côté d’une image',
	pictureSideHint: (least: string, most: string) =>
		`En pixels, de ${least} à ${most}. Une page est réduite à cette taille avant d’être envoyée : plus petite, elle prend moins de mémoire sur le serveur, mais une écriture fine peut se perdre.`,
	pictureSideOut: (least: string, most: string) => `De ${least} à ${most} pixels.`,
	limitsNoAnswer: '« Réponse la plus longue » doit dépasser 0 jeton.',
	limitsTooSmall:
		'Ce modèle doit lire plus de jetons que sa réponse la plus longue : augmentez « Lit jusqu’à » ou réduisez « Réponse la plus longue ».',
	changedSince: (day: string | null) =>
		day
			? `Modifié sur le serveur depuis son essai du ${day} : « Essayer et enregistrer » l’essaie donc de nouveau.`
			: 'Modifié sur le serveur depuis son essai : « Essayer et enregistrer » l’essaie donc de nouveau.',
	priceIn: 'Prix par million de jetons lus',
	priceOut: 'Prix par million de jetons écrits',
	priceHint:
		'En dollars américains. Si un seul des deux est rempli, l’autre compte pour 0. Laissés vides, le coût d’un traitement se lit « rien à payer » pour un serveur sur cet ordinateur, et « sans prix » pour un serveur sur le réseau, qui peut coûter quelque chose.',
	atOnce: 'Requêtes simultanées',
	atOnceHint: (most: string) =>
		`De 1 à ${most}. Davantage n’accélère que si le serveur répond à plusieurs à la fois.`,
	tryAndAdd: 'Essayer et ajouter',
	tryAndSave: 'Essayer et enregistrer',
	trying: 'Essai en cours… un modèle peut mettre quelques minutes à se charger la première fois.',
	waiting: 'Attend son tour.',
	stop: 'Arrêter',
	stopped: 'Arrêté : il n’est donc pas ajouté.',
	readsPages: 'Lit les pages',
	fillsForms: 'Remplit le formulaire d’une analyse',
	yes: 'Oui',
	no: 'Non',
	readsPagesYes: 'proposé pour l’extraction de texte',
	readsPagesNo: 'non proposé pour l’extraction de texte',
	placesText: 'Indique l’emplacement du texte',
	placesTextYes:
		'ses pages peuvent aussi être enregistrées en ALTO XML, en PAGE XML et en PDF interrogeable',
	fillsFormsYes: 'proposé pour les analyses, les corrections et les traductions',
	fillsFormsNo: 'non proposé pour les analyses, les corrections et les traductions',
	both: 'Avec les deux, il est aussi proposé pour les tables des matières.',
	neither: 'Non proposé : il n’a fait ni l’un ni l’autre.',
	transcribesAudio: 'Transcrit les enregistrements',
	transcribesAudioYes: 'proposé pour la transcription audio',
	decides: 'Répond aux décisions rapides',
	decidesYes: 'proposé pour les décisions rapides sur des textes',
	decidesPicturesYes:
		'proposé pour les décisions rapides sur des textes, des images et des pages de PDF',
	decidesAbout:
		'Un modèle de décision, selon le serveur : essayé aussi pour les décisions rapides.',
	embeds: 'Pour la recherche par le sens',
	embedsYes: (n: number) =>
		`a transformé le texte de l’essai en ${n} nombres : proposé pour la recherche par le sens, les voisins des documents et leur carte, et pour rien d’autre`,
	embedsAbout: (n: number | null) =>
		n
			? `Un modèle de plongements : il transforme les textes en ${n} nombres, dit le serveur. Essayé pour la recherche par le sens seulement.`
			: 'Un modèle de plongements : il transforme les textes en nombres. Essayé pour la recherche par le sens seulement.',
	embedsContextHint:
		'En jetons : le plus long passage qui lui est envoyé d’un coup. Kalamu découpe le texte en conséquence, en comptant deux jetons par caractère.',
	noAnswer: (reason: string) => `Le modèle n’a pas répondu. ${reason}`,
	said: 'Le serveur a répondu :',
	kept: (day: string) => `Essayé le ${day} à cette adresse : gardé tel quel.`,
	notSaved:
		'Le serveur n’est pas enregistré : aucun de ses modèles n’a lu l’image de l’essai, rempli son formulaire, transcrit son enregistrement, transformé son texte en nombres ni répondu à sa décision rapide. Cochez d’autres modèles, ou vérifiez-les sur le serveur, puis essayez de nouveau.',
	saved: (name: string) =>
		`« ${name} » est enregistré. Ses modèles sont proposés dans Nouveau traitement pour ce qu’ils ont fait lors de leur essai.`,
	done: 'Terminé',
	listTitle: 'Vos serveurs',
	onThisComputer: 'Sur cet ordinateur',
	onNetwork: 'Sur le réseau',
	onAnotherComputer: 'Sur un autre ordinateur',
	keySaved: 'Clé enregistrée',
	offered: {
		pages: 'l’extraction de texte',
		forms: 'les analyses, les corrections et les traductions',
		both: 'l’extraction de texte, les analyses, les tables des matières, les corrections et les traductions',
		audio: 'la transcription audio',
		meaning: 'la recherche par le sens',
		decisions: 'les décisions rapides'
	},
	offeredFor: (what: string) => `Proposé pour ${what}`,
	triedOn: (day: string) => `essayé le ${day}`,
	tryAgain: 'Essayer de nouveau',
	tryAgainLabel: (model: string) => `Essayer ${model} de nouveau`,
	edit: 'Modifier',
	remove: 'Retirer',
	removeAsk: (name: string) =>
		`Retirer le serveur « ${name} » ? Ses traitements et leurs résultats restent. Un traitement en pause ou interrompu sur ce serveur ne pourra pas être terminé, et les configurations et chaînes de traitement enregistrées qui l’utilisent échoueront : un serveur ajouté de nouveau est un nouveau serveur, dont on choisit de nouveau les modèles.`,
	removed: (name: string) => `« ${name} » retiré.`,
	gone: (model: string) => `${model} n’est plus sur ce serveur : il n’a donc pas été essayé.`,
	changedList: (day: string | null) =>
		day
			? `Modifié sur le serveur depuis son essai du ${day} : le modèle sous ce nom n’est plus celui qui a été essayé. Choisissez « Essayer de nouveau » avant de l’utiliser.`
			: 'Modifié sur le serveur depuis son essai : le modèle sous ce nom n’est plus celui qui a été essayé. Choisissez « Essayer de nouveau » avant de l’utiliser.',
	wasChanged:
		'Le modèle sous ce nom avait changé sur le serveur depuis son dernier essai : cet essai porte sur le modèle qui s’y trouve maintenant.',
	reasons: {
		no_pictures: () => 'Son serveur indique que ce modèle ne lit pas d’images.',
		picture_misread: (words: string) =>
			`Il n’a pas lu le nombre de l’image ; il a répondu : « ${words} »`,
		picture_failed: (words: string) => `Il n’a pas pu lire l’image : ${words}`,
		form_wrong: (words: string) =>
			`Il n’a pas rempli le formulaire correctement ; il a répondu : « ${words} »`,
		form_failed: (words: string) => `Il n’a pas pu remplir le formulaire : ${words}`,
		text_failed: (words: string) =>
			`Il n’a pas répondu à la question de texte (${words}), mais il lit les pages.`,
		page_failed: (words: string) =>
			`Il n’a pas pu lire la page de l’essai bloc par bloc, pour indiquer où se trouve son texte : ${words}`,
		decision_failed: (words: string) => `Il n’a pas répondu à la décision rapide : ${words}`,
		decision_wrong: (words: string) =>
			`Il n’a pas répondu aux questions de la décision rapide comme attendu ; il a répondu : « ${words} »`,
		decision_no_pictures: () =>
			'Son serveur ne dit pas qu’il lit les images : il est proposé pour les décisions rapides sur des textes seulement.',
		decision_picture_wrong: (words: string) =>
			`Il n’a pas répondu comme attendu aux questions sur l’image de l’essai ; il a répondu : « ${words} ». Proposé pour les décisions rapides sur des textes seulement.`,
		decision_picture_failed: (words: string) =>
			`Il n’a pas pu répondre aux questions sur l’image de l’essai : ${words}. Proposé pour les décisions rapides sur des textes seulement.`
	},
	removedAfterTrial: (model: string) =>
		`${model} a été retiré de la liste de ce serveur après ce nouvel essai. Ce que l’essai a montré :`,
	changedBeforeJob: (models: string, count: number) =>
		`${models} ${count === 1 ? 'a changé' : 'ont changé'} sur le serveur depuis ${count === 1 ? 'son essai' : 'leurs essais'} : le modèle sous ${count === 1 ? 'ce nom' : 'ces noms'} n’est plus celui qui a été essayé, et ne lira peut-être pas les pages ni ne remplira les formulaires comme l’essai l’a montré. ${count === 1 ? 'Essayez-le' : 'Essayez-les'} de nouveau dans Paramètres › Ollama et autres serveurs d’abord, ou lancez quand même.`,
	startAnyway: 'Lancer quand même',
	tryFirst: 'Essayer de nouveau d’abord',
	changedFailed: (models: string, count: number) =>
		`${models} ${count === 1 ? 'a changé' : 'ont changé'} sur le serveur depuis ${count === 1 ? 'son essai' : 'leurs essais'} : le modèle sous ${count === 1 ? 'ce nom' : 'ces noms'} n’est plus celui qui a été essayé, ce qui explique peut-être l’échec de pages. ${count === 1 ? 'Essayez-le' : 'Essayez-les'} de nouveau dans Paramètres › Ollama et autres serveurs avant de réessayer.`,
	openServers: 'Ouvrir Ollama et autres serveurs',
	modelOn: (model: string, server: string) => `« ${model} » sur « ${server} »`,
	raiseContext: (model: string, server: string) =>
		`Pour que ${model} lise davantage, augmentez son « Lit jusqu’à » dans Paramètres › Ollama et autres serveurs : Modifier « ${server} », Se connecter, puis Plus de choix.`,
	summaryOllama: (where: string) => `Ollama ${where}`,
	summaryOpenAi: (where: string) => `Un serveur de type OpenAI ${where}`,
	noPrice: 'Sans prix : aucun prix n’est indiqué pour ce modèle.'
};

export const ollamaHere: Messages['ollamaHere'] = {
	running: 'Ollama fonctionne sur cet ordinateur.',
	add: 'L’ajouter',
	name: 'Ollama sur cet ordinateur',
	install: 'Ollama sur cet ordinateur : comment l’installer',
	installSection: 'avant-de-commencer',
	downloadTitle: 'Télécharger un modèle',
	downloadIntro:
		'Des modèles que Kalamu propose, selon la mémoire de l’ordinateur. Ollama télécharge le modèle depuis ollama.com, pas Kalamu, et le garde sur cet ordinateur ; Kalamu l’essaie ensuite, comme tout modèle.',
	memory: (about: string) =>
		`Kalamu ne sait pas combien de mémoire a cet ordinateur : ${about}. Choisissez un modèle qui laisse de la marge.`,
	allThere: 'Tous les modèles que Kalamu propose sont déjà sur cet ordinateur.',
	downloadIntroServer:
		'Des modèles que Kalamu propose. L’Ollama du serveur télécharge le modèle depuis ollama.com, pas Kalamu, et le garde sur le disque du serveur ; Kalamu ne voit pas la place qui y reste. Kalamu l’essaie ensuite, comme tout modèle.',
	serverMemory: (gb: number) =>
		`Choisis pour les ${gb} Go de mémoire du serveur, comme vous les avez indiqués plus haut. Choisissez un modèle qui laisse de la marge.`,
	serverMemoryUnknown:
		'Ollama ne dit pas combien de mémoire a le serveur : Kalamu n’en recommande donc aucun. Indiquez la mémoire du serveur plus haut, ou choisissez un modèle qui laisse de la marge.',
	fits: 'tient dans la mémoire du serveur',
	tooBig: 'demande plus de mémoire que le serveur n’en a',
	allThereServer: 'Tous les modèles que Kalamu propose sont déjà sur le serveur.',
	pulledServer: (model: string) => `${model} est sur le serveur. Kalamu l’essaie maintenant.`,
	pulledTriedServer: (model: string) =>
		`${model} est sur le serveur et a été essayé : la liste ci-dessus dit ce qu’il fait.`,
	forTasks: (list: string) => `Proposé pour ${list}`,
	tasks: {
		read_pages: 'la lecture des pages',
		analyse: 'les analyses, corrections et traductions',
		search_by_meaning: 'la recherche par le sens',
		quick_decision: 'les décisions rapides'
	},
	downloadSize: (size: string) => `${size} à télécharger`,
	forMemory: (gb: number) => `pour un ordinateur de ${gb} Go de mémoire ou plus`,
	thinks: 'réfléchit avant de répondre, donc plus lent',
	download: 'Télécharger',
	downloadLabel: (model: string) => `Télécharger ${model}`,
	stop: 'Arrêter',
	stage: {
		starting: 'Demande du modèle à ollama.com…',
		downloading: (done: string, total: string) => `Téléchargement… ${done} sur ${total}`,
		checking: 'Ollama vérifie ce qu’il a téléchargé…',
		finishing: 'Ollama termine…',
		done: 'Téléchargé.'
	},
	stopped:
		'Arrêté. Ollama garde ce qu’il a téléchargé : Télécharger reprend là où il s’est arrêté.',
	pulled: (model: string) => `${model} est sur cet ordinateur. Kalamu l’essaie maintenant.`,
	pulledTried: (model: string) =>
		`${model} est sur cet ordinateur et a été essayé : la liste ci-dessus dit ce qu’il fait.`
};
