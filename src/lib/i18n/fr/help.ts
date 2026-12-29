// The French interface: the Glossary, reports, diagnostics and support. Assembled with the other
// parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const glossary: Messages['glossary'] = {
	title: 'Glossaire',
	lede: 'Les mots qu’emploie Kalamu, pour les collègues qui découvrent ces outils, et l’usage de chaque format d’export.',
	guideLead: 'Pour apprendre Kalamu pas à pas, du premier traitement à l’export :',
	wordsTitle: 'Mots',
	formatsTitle: 'Formats d’export',
	keysTitle: 'Clavier',
	keysLede:
		'Les raccourcis, selon l’endroit où ils agissent. Ceux de l’écran derrière attendent tant qu’une boîte de dialogue est ouverte.',
	keysOr: 'ou',
	keyPlaces: {
		everywhere: 'Partout',
		newJob: 'Nouveau traitement',
		review: 'En relecture',
		search: 'Dans la recherche d’une relecture',
		scan: 'Sur un scan'
	},
	keys: {
		newJob: 'Ouvrir Nouveau traitement',
		sidebar: 'Replier ou déplier la barre latérale',
		find: 'Aller au champ de filtre ou de recherche dans Tous les traitements, les documents, la recherche ou le dictionnaire d’un projet, ou le Glossaire',
		back: (pageBack: string) =>
			`Revenir à l’écran d’où vous venez, comme le bouton Précédent de la souris. En relecture, ${pageBack} tourne plutôt à la page précédente.`,
		escape: 'Fermer un menu ou une boîte de dialogue, ou ranger un message d’échec qui a le focus',
		undo: 'Annuler ce que dit le message en bas de la fenêtre, tant qu’il propose Annuler (hors d’une zone de texte)',
		interfaceLarger: 'Agrandir toute l’interface (en relecture d’un scan, agrandir le scan)',
		interfaceSmaller: 'Réduire toute l’interface (en relecture d’un scan, réduire le scan)',
		interfaceUsual:
			'Rendre à l’interface sa taille habituelle (en relecture d’un scan, ajuster la page au volet)',
		start: 'Lancer le traitement',
		addLinks: 'Ajouter les liens YouTube collés',
		newLine: 'Commencer une autre ligne de liens',
		reviewed:
			'Marquer la page comme relue, ou non relue ; pendant une correction, l’enregistrer, ce qui marque la page comme relue, comme le fait Enregistrer la correction',
		nextPage: 'Page ou partie suivante ; Pg suiv fait plutôt défiler un volet qui a le focus',
		previousPage: 'Page ou partie précédente ; Pg préc fait plutôt défiler un volet qui a le focus',
		differenceSteps: 'Sur une différence du texte : la précédente ou la suivante',
		differenceEnds: 'Sur une différence du texte : la première ou la dernière',
		openReadings: 'Sur une différence du texte : ouvrir ses versions, le focus dedans',
		nameSteps:
			'Sur un nom d’une analyse : le précédent ou le suivant (Début et Fin : le premier ou le dernier)',
		nameMenu: 'Sur un nom d’une analyse : le menu pour le renommer ou le retirer',
		nextDifference:
			'Passage suivant où les modèles divergent, ses versions ouvertes ; dans une bibliographie, référence suivante à vérifier',
		previousDifference:
			'Passage précédent où les modèles divergent ; dans une bibliographie, référence précédente à vérifier',
		closeReadings: 'Fermer les versions, depuis leur propre champ aussi',
		moveReadings: 'Écarter les versions, depuis la poignée à leur gauche ; avec Maj, plus loin',
		splitter:
			'Déplacer la limite entre deux volets, une fois qu’elle a le focus ; avec Maj, plus loin',
		search: 'Chercher dans le texte, ou revenir au champ de recherche',
		nextMatch: 'Occurrence suivante',
		previousMatch: 'Occurrence précédente',
		closeSearch: 'Fermer la liste des occurrences, puis la recherche',
		zoomIn: 'Agrandir',
		zoomOut: 'Réduire',
		fit: 'Ajuster la page à la largeur du volet',
		pan: 'Sur l’image de la page : déplacer la page ; avec Maj, de presque tout le volet'
	},
	filter: 'Chercher un mot',
	noMatch: 'Aucun mot de ce nom.',
	seeAlso: 'Voir aussi',
	whatIs: (word: string) => `Ce que l’on entend par « ${word} »`,
	openGlossary: 'Ouvrir le glossaire',
	openPrompts: 'Voir et modifier les prompts',
	terms: {
		ocr: {
			word: 'OCR et HTR',
			text: 'La reconnaissance optique de caractères (OCR) transforme le texte imprimé d’une image en un texte que l’on peut chercher et modifier ; la reconnaissance d’écriture manuscrite (HTR) en fait autant pour l’écriture à la main. Kalamu fait l’une et l’autre avec des modèles d’IA qui lisent la page entière d’un coup, plutôt que lettre par lettre comme les anciens moteurs d’OCR. Ils s’en sortent mieux avec les colonnes, l’impression pâlie et les écritures difficiles, mais peuvent aussi se tromper de façons nouvelles (voir Hallucination). Pour l’imprimé net, Kalamu propose aussi Tesseract, un moteur d’OCR de l’ancienne sorte, sur votre propre ordinateur.'
		},
		llm: {
			word: 'LLM (grand modèle de langage)',
			text: 'Un modèle entraîné sur de très grandes quantités de texte pour écrire la suite la plus probable de ce qu’on lui donne. Les modèles Gemini, GPT, Claude et ceux de Mistral sont des LLM qui lisent aussi les images et le son. Ce qu’ils écrivent est fluide et souvent juste, mais jamais garanti : c’est un texte probable, pas une copie.'
		},
		whisper: {
			word: 'Transcription hors ligne (Whisper)',
			text: 'Whisper est un modèle ouvert de reconnaissance de la parole que Kalamu exécute sur votre propre ordinateur, après un téléchargement unique dans Paramètres. Rien n’est envoyé nulle part et rien n’est facturé. Il est plus lent que les modèles en ligne et peut distinguer les locuteurs localement une fois l’étiquetage des locuteurs téléchargé dans Paramètres.'
		},
		tesseract: {
			word: 'Extraction de texte hors ligne (Tesseract)',
			text: 'Tesseract est un moteur d’OCR ouvert que Kalamu exécute sur votre propre ordinateur. Téléchargez une fois dans Paramètres chaque langue que vous lisez ; ensuite, rien n’est envoyé nulle part et rien n’est facturé. Il lit bien l’imprimé net et note l’emplacement de chaque mot sur la page, ce qui donne des fichiers ALTO et PAGE XML et des PDF interrogeables. L’écriture manuscrite, les pages pâlies ou abîmées et les mises en page complexes se lisent mieux avec un modèle d’IA. Il ne détecte pas la langue, vous la choisissez donc, et sa vitesse dépend du processeur de votre ordinateur.'
		},
		apiKey: {
			word: 'Clé d’API',
			text: 'Un code délivré par un fournisseur d’IA (Google, OpenAI, Anthropic, Mistral) qui permet à Kalamu d’envoyer du travail sous votre compte ; le fournisseur facture ce qui est utilisé. Kalamu conserve les clés dans le trousseau du système (le Gestionnaire d’identification sous Windows, le trousseau sur Mac) et envoie chacune seulement au fournisseur qui l’a délivrée.'
		},
		prompt: {
			word: 'Prompt',
			text: 'Les instructions envoyées au modèle avec chaque page, enregistrement ou texte : quoi transcrire, comment le mettre en forme, dans quelle langue, quoi laisser de côté. Kalamu est livré avec des prompts rédigés pour les types de documents courants. Dans Prompts (menu de gauche), ils sont listés par tâche : lisez ce qui est envoyé, adaptez-les à vos documents, ou écrivez le vôtre avec Nouveau prompt. Nouveau traitement propose ceux de la tâche choisie. Les modèles spécialisés d’OCR et de reconnaissance de la parole, comme Mistral OCR, Voxtral et Whisper, ne prennent pas de prompt.'
		},
		setup: {
			word: 'Combinaison et comparaison',
			text: 'Une combinaison, c’est un fournisseur, un modèle et un prompt appliqués aux fichiers d’un traitement. Un traitement qui en compte deux ou plus les compare : en relecture, chacune est désignée par une lettre (son sigle), et les passages où elles lisent différemment sont mis en évidence, comme une édition critique note les variantes de ses témoins.'
		},
		pipeline: {
			word: 'Configuration',
			text: 'Les réglages d’un traitement enregistrés sous un nom : tâche, modèles, prompts, langues, formats et destination, pour que le traitement suivant démarre en un clic. Exportée, une configuration emporte ses prompts complets et une notice Markdown à citer dans une section méthodologique ou à partager avec des collègues. Plusieurs configurations exécutées l’une après l’autre forment une chaîne de traitement.'
		},
		workflow: {
			word: 'Chaîne de traitement',
			text: 'Plusieurs traitements exécutés l’un après l’autre sur les mêmes fichiers, chacun appelé étape : lire le texte des numérisations, le vérifier, puis y relever les personnes et les lieux. Une étape porte sur les fichiers ou sur le texte produit par une étape précédente, tel que vous l’avez corrigé. Là où vous avez demandé à vérifier, Kalamu attend que vous cliquiez sur Continuer, sur la page du traitement ou dans sa relecture, pour que l’étape suivante lise le texte que vous avez validé. Choisissez « Ensuite » en bas de Nouveau traitement pour la plus simple, ou composez-en de plus longues dans Chaînes de traitement.'
		},
		tokens: {
			word: 'Tokens',
			text: 'Les unités dans lesquelles les modèles comptent le texte et les fournisseurs le facturent. Un token est un fragment de mot, environ quatre caractères d’anglais en moyenne ; les autres langues et écritures en demandent souvent davantage. Les images et le son se comptent aussi en tokens. Le coût estimé avant un traitement, comme le coût constaté après, découle du prix par million de tokens lus et écrits du fournisseur.'
		},
		reasoning: {
			word: 'Réflexion (effort de raisonnement)',
			text: 'Le travail que certains modèles consacrent à une question avant d’y répondre. Les étapes intermédiaires sont facturées comme des tokens écrits, mais ne sont pas montrées. Plus d’effort peut aider pour les jugements difficiles, comme une analyse ou une écriture ardue, mais coûte plus cher et prend plus de temps. Chaque modèle propose ses propres niveaux ; Nouveau traitement suggère le plus bas pour la lecture des pages et des enregistrements, et vous pouvez en choisir un autre pour chaque modèle sous Réflexion. Le niveau utilisé est consigné dans la provenance.'
		},
		tier: {
			word: 'Puissance',
			text: 'La place d’un modèle parmi ceux de son fournisseur : le plus puissant (plus lent et plus cher, pour les écritures et les documents les plus difficiles), le milieu de sa gamme, ou le plus léger (rapide et bon marché, pour l’imprimé net). Ce classement compare les modèles d’un même fournisseur entre eux, non avec ceux d’un autre : un modèle équilibré de l’un peut lire mieux que le plus puissant d’un autre. Les modèles sur cet ordinateur sont classés parmi ceux de leur famille. Nouveau traitement range les modèles par puissance, par fournisseur ou tous ensemble ; le prix et un essai sur quelques pages disent le reste.'
		},
		economy: {
			word: 'Mode économique (par lots)',
			text: 'Envoie un traitement au service de traitement par lots du fournisseur, qui répond dans la journée pour environ la moitié du prix. Kalamu récupère les réponses à sa prochaine ouverture ; l’application n’a pas besoin de rester ouverte entre-temps. Une analyse qui cite le texte et une transcription traduite ligne par ligne partent quand même tout de suite, au prix habituel, pour que Kalamu puisse vérifier chaque réponse dans le texte.'
		},
		groundTruth: {
			word: 'Vérité terrain',
			text: 'Un texte tenu pour exact, par rapport auquel on mesure le texte produit par un modèle. Dans Kalamu, chaque page que vous corrigez, ou que vous marquez comme relue sans la modifier, devient la vérité terrain de cette page.'
		},
		errorRates: {
			word: 'Taux d’erreur par caractère et par mot (CER, WER)',
			text: 'La part des caractères, ou des mots, qu’un modèle a mal lus par rapport à la vérité terrain : ajoutés, omis ou remplacés, rapportés à la longueur du texte exact. Un taux d’erreur par caractère de 2 % correspond à environ un caractère erroné sur cinquante. Kalamu ne les calcule que sur les pages que vous avez relues : ils montrent les erreurs que vous avez repérées, pas celles qui vous ont échappé. Dans une transcription, ils portent sur les paroles, pas sur les heures ni les noms des locuteurs. Une comparaison faite à partir d’un traitement terminé est évaluée par rapport aux pages que vous aviez corrigées ou relues dans ce traitement, figées au moment où la comparaison a été faite : une correction ultérieure ne la change pas.'
		},
		agreement: {
			word: 'Accord entre les modèles (kappa)',
			text: 'La fréquence à laquelle deux modèles, sur les mêmes documents, ont donné les mêmes réponses à une analyse. Pour un choix dans une liste, Kalamu montre la part des documents où les deux ont choisi la même valeur, et le kappa de Cohen, qui met de côté l’accord dû au hasard : deux modèles qui répondent presque toujours « Neutre » sont souvent d’accord sans que cela dise grand-chose. Un kappa de 1 est un accord complet, 0 un accord qui ne fait pas mieux que le hasard. Pour une liste de noms ou de thèmes, Kalamu montre combien des noms trouvés par l’un ou l’autre l’ont été par les deux. La page d’un traitement le montre quand il compare des modèles sur une analyse ; ce sont les réponses des modèles eux-mêmes qui sont comparées, avant vos corrections.'
		},
		hallucination: {
			word: 'Hallucination',
			text: 'Un texte qu’écrit un modèle et qui ne figure pas dans la source : un mot plausible là où la page est illisible, une phrase que personne n’a prononcée, un nom qu’une analyse puise ailleurs. La fluidité d’un texte ne prouve pas son exactitude. La vérification d’un échantillon sur la source, que permet la relecture, en est la garantie.'
		},
		provenance: {
			word: 'Provenance',
			text: 'La trace de la façon dont un résultat a été produit. À côté de chaque résultat, Kalamu écrit un fichier provenance.json avec le modèle et sa version exacte, le prompt, les réglages de chaque requête, les dates, les coûts, les pages corrigées ou relues et, pour un document d’un projet, son titre et la description de sa source, pour que la méthode puisse être décrite et reproduite.'
		},
		machineReadable: {
			word: 'Lisible par machine',
			text: 'Sous une forme qu’un logiciel peut traiter sans qu’une personne la lise. Le JSON et le CSV sont lisibles par machine ; un document Word beaucoup moins, et une numérisation pas du tout. Choisissez-les quand les résultats seront comptés, interrogés ou importés dans une base de données.'
		},
		openModels: {
			word: 'Modèles ouverts (poids ouverts)',
			text: 'Des modèles dont les auteurs publient le modèle lui-même, ses poids, pour que chacun le télécharge et l’exécute : Whisper, Gemma de Google, les modèles d’OCR et de recherche par le sens de Paramètres › Modèles hors ligne, et la plupart des modèles que sert Ollama. Exécutés sur votre ordinateur ou sur un serveur à vous, ils n’envoient rien à une entreprise et ne facturent rien, et fonctionnent sans connexion à Internet une fois téléchargés. Ceux qui tiennent sur un ordinateur portable sont plus lents et plus faibles que les grands modèles en ligne, et peuvent omettre ou inventer du texte : vérifiez ce qu’ils écrivent. « Ouvert » varie : les poids sont publiés, rarement les textes sur lesquels ils ont été entraînés, et chaque modèle a sa propre licence.'
		},
		ownServer: {
			word: 'Serveur à vous (Ollama)',
			text: 'Un ordinateur qui exécute des modèles pour vous ou votre établissement plutôt que pour une entreprise : Ollama sur cet ordinateur ou sur un autre de votre bureau, ou un service que votre université ou votre centre de calcul offre à ses membres, à une adresse qui parle comme celle d’OpenAI. Ajoutez-en un dans Paramètres › Ollama et autres serveurs. Kalamu essaie chacun de ses modèles par trois petites requêtes (une réponse, une image lue, un formulaire rempli) et ne le propose que pour ce qu’il a su faire. Vos fichiers ne vont qu’à ce serveur, et aucun fournisseur ne facture le travail ; une clé, quand le serveur en demande une, est gardée dans le trousseau du système. Un serveur ailleurs sur le réseau n’est pas cet ordinateur : un projet gardé sur cet ordinateur n’utilise qu’un serveur à une adresse de cet ordinateur, jamais un serveur dont vous avez dit qu’il mène à un autre ordinateur.'
		},
		iiif: {
			word: 'IIIF (bibliothèques numériques)',
			text: 'IIIF (International Image Interoperability Framework) est une façon commune pour les bibliothèques numériques, les archives et les musées de servir leurs images. Chaque volume est décrit par un manifeste : un petit fichier à une adresse propre, qui liste les pages du volume et leurs images, et ce que la bibliothèque en dit, comme son titre et ses droits. Collez cette adresse dans Ajouter depuis une bibliothèque numérique (IIIF), dans Nouveau traitement ou un projet, et Kalamu en liste les pages, puis télécharge celles que vous choisissez dans son dossier de données, comme un seul document. La bibliothèque voit ce que vous téléchargez, comme lorsque vous visitez son site ; aucun de vos fichiers n’est envoyé. Sa déclaration de droits dit comment les images peuvent être utilisées.'
		},
		meaning: {
			word: 'Recherche par le sens (plongements)',
			text: 'Une recherche qui trouve les passages proches par le sens d’une question, même écrits avec d’autres mots ou dans une autre langue. Un modèle d’une sorte particulière, un modèle de plongements (embeddings), transforme chaque passage du texte corrigé d’un projet en une liste de nombres une fois, quand vous préparez le projet, et chaque question que vous tapez ; les passages dont les nombres sont les plus proches de ceux de la question viennent en premier. Un modèle en ligne reçoit le texte et vos questions, une fois que vous l’acceptez, et les facture en tokens ; le modèle de Paramètres › Modèles hors ligne n’envoie rien. Les nombres sont gardés dans le dossier de données de Kalamu : perdus, ils ne coûtent qu’une nouvelle préparation. Proche ne veut pas dire pertinent, et le modèle peut manquer ce que trouve une recherche par les mots. Dans la Recherche d’un projet, sous Sens.'
		},
		pseudonym: {
			word: 'Copie pseudonymisée',
			text: 'Une copie du texte d’un document où les noms auxquels vous avez donné un remplacement dans le dictionnaire du projet, sous Pseudonymes, sont remplacés partout où le texte les écrit comme le dictionnaire. Le document, son texte et vos corrections restent tels quels. Elle n’est pas anonyme : Kalamu ne trouve ni un nom écrit autrement, ni un nom absent du dictionnaire, ni les détails qui désignent quelqu’un sans le nommer, comme un métier, un village ou une date. Relisez une copie en entier avant de la partager, et gardez à part la table des remplacements, qui relie chaque pseudonyme au vrai nom.'
		},
		keptHere: {
			word: 'Gardé sur cet ordinateur',
			text: 'Un projet verrouillé pour que ses documents ne soient lus que par des moteurs sur cet ordinateur : Tesseract, Whisper, les modèles que Kalamu télécharge, et un serveur à vous à une adresse de cet ordinateur, sauf si vous avez dit que cette adresse mène à un autre ordinateur. Activez-le par Garder sur cet ordinateur, sur la page du projet. Nouveau traitement, les chaînes de traitement, les propositions du dictionnaire, la relecture et la recherche par le sens ne proposent alors rien d’autre, et Kalamu refuse tout autre moteur : un modèle en ligne ne peut pas être choisi par erreur. Levez le verrou pour que les documents puissent de nouveau être envoyés, dès qu’un modèle ailleurs est choisi.'
		}
	},
	formats: {
		txt: 'Texte brut, lisible partout, le plus simple à interroger ou à reprendre dans d’autres outils. Un repère indique le début de chaque page.',
		markdown:
			'Du texte avec un balisage léger pour les titres et les listes, lisible tel quel et bien adapté aux outils de prise de notes comme Obsidian.',
		docx: 'Un document Word avec un titre pour chaque page, à lire, annoter ou partager avec des collègues qui travaillent sous Word.',
		json: 'Chaque page, segment, réponse ou entrée avec ses détails, lisible par machine, pour les scripts et les bases de données.',
		xlsx: 'Un tableau avec une ligne par page, segment, document ou entrée (une analyse a une colonne par champ), qui s’ouvre d’un double clic dans Excel, LibreOffice ou Numbers, quelle que soit leur langue. Chaque cellule est du texte, tel qu’il est écrit. À choisir pour lire, trier ou filtrer les résultats dans un tableur.',
		csv: 'Le même tableau en texte brut, séparé par des virgules, pour R, Python, un logiciel de statistiques ou l’import dans une base de données. Excel réglé en français ou en allemand peut tout afficher dans une seule colonne : ouvrez plutôt le .xlsx.',
		srt: 'Des sous-titres avec leur minutage, pour les lecteurs vidéo et les logiciels de montage.',
		vtt: 'Des sous-titres pour le web (WebVTT), tels que les utilisent les lecteurs vidéo en ligne.',
		searchable_pdf:
			'Le PDF d’origine avec une couche texte invisible, pour pouvoir y chercher et en copier le texte. Seulement avec les modèles qui indiquent l’emplacement du texte sur la page : Tesseract, Mistral OCR, LightOnOCR-3 et Soma-1X Lite.',
		alto: 'Le texte de chaque page avec l’emplacement de chaque bloc, ligne et mot, au format ALTO que lisent les bibliothèques numériques, eScriptorium et Transkribus. Seulement avec les modèles qui indiquent l’emplacement du texte sur la page : Tesseract place chaque mot ; Mistral OCR, LightOnOCR-3 et Soma-1X Lite placent les paragraphes, dont les lignes et les mots sont alors estimés. Les corrections gardent l’emplacement de leurs mots.',
		page_xml:
			'Le texte de chaque page dans un fichier à part (nom.p0001.page.xml), avec l’emplacement de chaque zone, ligne et mot, au format PAGE que lisent Transkribus, eScriptorium et Aletheia. Seulement avec les modèles qui indiquent l’emplacement du texte sur la page : Tesseract place chaque mot ; Mistral OCR, LightOnOCR-3 et Soma-1X Lite placent les blocs, dont les lignes sont alors estimées et signalées comme telles. Les corrections gardent l’emplacement de leurs mots.',
		tei: 'Le texte en TEI P5, le standard des éditions savantes, pour continuer l’encodage dans Oxygen, FairCopy ou TEI Publisher : ses pages, paragraphes et lignes, ou ses tours de parole avec qui parle et quand, et un en-tête avec la source telle que vous la décrivez, le modèle et ce que vous avez relu. Produit par règle, sans appel à un modèle et sans rien deviner.',
		bibtex:
			'Les références lues dans une bibliographie, pour LaTeX, Zotero ou JabRef : une entrée pour chacune, avec une clé de citation qui reste la même d’un export à l’autre. Seulement pour les travaux que cite une publication ; ceux que vous écartez n’y sont pas.',
		ris: 'Les mêmes références pour Zotero, EndNote, Mendeley et la plupart des catalogues de bibliothèques.',
		csl_json:
			'Les mêmes références pour Zotero, Pandoc et les outils qui rédigent les citations dans un style choisi. Des trois, c’est le format qui en garde le plus.',
		provenance:
			'Toujours écrit à côté des résultats : comment ils ont été produits (voir Provenance).'
	}
};

export const report: Messages['report'] = {
	link: 'Signaler un problème',
	review: 'Signaler un problème',
	note: 'Un bogue, une idée, ou un texte choquant écrit par un modèle : dites-le-nous sur GitHub. La page s’ouvre dans votre navigateur ; Kalamu n’envoie rien, ne partagez donc que ce qui peut être rendu public.'
};

export const diagnostics: Messages['diagnostics'] = {
	button: 'Enregistrer un fichier de diagnostic…',
	title: 'Enregistrer un fichier de diagnostic',
	lede: 'Un seul fichier zip à joindre à un signalement de bogue, pour qu’on trouve ce qui n’a pas marché. Kalamu ne l’envoie pas : vous choisissez où il est enregistré, et vous pouvez l’ouvrir pour voir ce qu’il contient.',
	reading: 'Kalamu rassemble ce que le fichier contiendra…',
	inFile: 'Dans le fichier',
	parts: {
		readme: 'Ce qu’est chaque fichier, en anglais',
		about:
			'Les versions de Kalamu, du système, de la vue web, de FFmpeg, de llama.cpp et de Tesseract, les modèles hors ligne installés, les processeurs graphiques trouvés et celui choisi',
		settings: 'Vos réglages, sans les dossiers que vous avez choisis',
		log: (day: string) => `Le journal du ${day}`,
		panic: 'Ce que Kalamu a écrit quand il a planté'
	},
	never:
		'Jamais dans le fichier : ni vos documents ni aucun texte lu dans ceux-ci, ni vos consignes et les réponses, ni vos clés d’API, ni votre nom d’utilisateur, ni les noms et adresses de vos propres serveurs. Chaque chemin ne garde que ses deux dernières parties.',
	size: (size: string) => `Le fichier pèsera ${size}.`,
	bytes: (bytes: number) =>
		bytes < 1e6
			? `${Math.max(1, Math.round(bytes / 1e3))} Ko`
			: `${(bytes / 1e6).toFixed(1).replace('.', ',')} Mo`,
	saveButton: 'Enregistrer…',
	cancel: 'Annuler',
	close: 'Fermer',
	saving: 'Enregistrement du fichier…',
	saved: (path: string) => `Enregistré dans ${path}. Joignez-le à votre signalement sur GitHub.`,
	show: {
		windows: 'Afficher dans l’Explorateur de fichiers',
		macos: 'Afficher dans le Finder',
		linux: 'Afficher dans le gestionnaire de fichiers'
	},
	fileType: 'Archive zip'
};

export const unexpected: Messages['unexpected'] = {
	screenTitle: 'Cet écran ne fonctionne plus',
	screenBody:
		'Un problème est survenu dans Kalamu pendant son affichage. Tout ce que vous avez enregistré est conservé, et les traitements en cours continuent. Revenez en arrière, ou choisissez un autre écran dans la barre latérale.',
	back: 'Revenir en arrière',
	reload: 'Recharger la fenêtre',
	message:
		'Un problème est survenu dans Kalamu. Tout ce que vous avez enregistré est conservé. Si l’écran ne s’affiche pas bien, rouvrez-le depuis la barre latérale.',
	retry: 'Réessayer'
};

export const support: Messages['support'] = {
	title: 'Soutenir le développement',
	note: 'Kalamu est un projet de {author} (Université de Bayreuth). S’il vous est utile, vous pouvez contribuer à financer son développement. Ce soutien est entièrement facultatif et ne débloque aucune fonction supplémentaire.',
	link: 'Offrir un café'
};
