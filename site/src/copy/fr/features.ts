import { chapter, page } from '../../paths.ts';
import type { FeaturePart, features as en } from '../en/features.ts';
import { french } from '../french.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'fr', anchor);

const parts: FeaturePart[] = [
	{
		id: 'sources',
		short: 'Sources',
		heading: 'Apporter vos sources',
		lede: 'Vos fichiers restent où ils sont et ne sont jamais modifiés.',
		features: [
			[
				'Scans et photographies',
				'PDF, JPEG, PNG, TIFF, WebP et HEIC, un par un ou par dossier entier.',
				guide('prepare-files')
			],
			[
				'Volumes d’une bibliothèque numérique',
				'Collez l’adresse d’un manifeste IIIF de Gallica, de l’Internet Archive ou d’une autre bibliothèque. Kalamu télécharge les pages, avec les droits et la description qu’elle donne.',
				guide('prepare-files', 'un-volume-dune-bibliothèque-numérique')
			],
			[
				'Enregistrements et vidéos',
				'MP3, M4A, WAV, MP4, MOV et autres formats courants, et les vidéos YouTube publiques par leur lien.',
				guide('transcribe')
			],
			[
				'Textes que vous avez déjà',
				'Fichiers Word, LibreOffice, RTF, EPUB, pages web enregistrées, texte brut, Markdown et CSV, ou le texte contenu dans un PDF.',
				guide('tasks')
			],
			[
				'Transcriptions que vous avez déjà',
				'Des fichiers de sous-titres (SRT ou WebVTT), repris avec leur horodatage et leurs locuteurs. L’enregistrement peut leur être associé pour réécouter chaque ligne, et aucun modèle n’est nécessaire.',
				guide('transcribe', 'importer-une-transcription')
			],
			[
				'Extractions PAGE XML et ALTO XML',
				'De l’OCR ou du HTR existant issu d’eScriptorium, de Transkribus ou de bibliothèques numériques, importé hors ligne avec ses zones et son ordre de lecture. Associez des scans ou un PDF tout de suite ou plus tard.',
				guide('extract-text', 'importer-page-alto-xml')
			],
			[
				'Photos à redresser',
				'Tournez une page, recadrez ce qui l’entoure ou coupez en deux un livre ouvert, pour une photo ou pour tout le dossier.',
				guide('prepare-files', 'tourner-ou-recadrer-une-photo')
			],
			[
				'Les problèmes vus avant la dépense',
				'Deux pages sur un même scan, une faible résolution, une page de travers ou couchée sur le côté, la même page photographiée deux fois, un enregistrement trop faible.',
				guide('prepare-files', 'ce-que-kalamu-vérifie-pour-vous')
			],
			[
				'Des feuillets, pas des noms de fichier',
				'Un dossier de photos devient un seul document, dont les pages s’appellent <i>f. 12v</i> ou <i>p. iii</i>, de la relecture aux fichiers exportés.',
				guide('prepare-files', 'nommer-les-pages-dun-document-de-photos')
			]
		]
	},
	{
		id: 'lecture',
		short: 'Lecture',
		heading: 'Lire et transcrire',
		lede: 'Avec un modèle de Google, d’OpenAI, d’Anthropic ou de Mistral, un modèle sur votre ordinateur, ou celui qu’héberge votre institution.',
		features: [
			[
				'Imprimés, tapuscrits, journaux',
				'Colonnes, tableaux et caractères usés. Les lignes restent comme sur la page, ou se rejoignent en paragraphes.',
				page('newspapers', 'fr')
			],
			[
				'Manuscrits',
				'Lettres, journaux intimes et registres. Confiez une main difficile à deux modèles et voyez où ils divergent.',
				page('handwriting', 'fr')
			],
			[
				'Des modèles pour une seule écriture',
				'Arabe et ourdou imprimés, hébreu imprimé ancien, allemand manuscrit : un modèle fait pour chacun, sur votre ordinateur.',
				guide('offline', 'des-modeles-pour-une-seule-ecriture')
			],
			[
				'Langues d’Afrique',
				'Les enregistrements en mooré, dioula, fon, haoussa, yoruba, wolof et bien d’autres, transcrits par Omnilingual ASR comme brouillon à corriger ; les pages lues par Soma-1X Lite, entraîné pour dix de ces langues ; et les textes traduits par Sunflower 9B, entraîné pour 67 : le tout sur votre ordinateur.',
				guide('offline', 'les-enregistrements-en-langues-africaines')
			],
			[
				'Langues d’Asie centrale',
				'Les enregistrements en kazakh, kirghize, ouzbek, tadjik et turkmène, et les imprimés dans ces langues, en ouïghour, en mongol et en pachto, sur votre ordinateur.',
				guide('offline', 'les-langues-des-modèles-de-transcription')
			],
			[
				'Entretiens et enregistrements',
				'Qui parle et quand, sans les silences, avec les noms et les mots orthographiés comme vous le voulez.',
				page('interviews', 'fr')
			],
			[
				'Vidéos YouTube',
				'Ce qui se dit, ce que montre l’image, ou un résumé avec ses minutages.',
				guide('transcribe', 'vidéos-youtube')
			],
			[
				'Articles à cheval sur deux pages',
				'Plusieurs pages peuvent être lues ensemble, puis rendues une à une à la relecture.',
				guide('extract-text', 'une-page-à-la-fois-ou-plusieurs')
			],
			[
				'Trois pages d’abord',
				'Essayez un échantillon d’un long document, avec un modèle ou deux, puis lancez le reste.',
				guide('first-job', 'et-ensuite')
			]
		]
	},
	{
		id: 'verification',
		short: 'Vérification',
		heading: 'Vérifier et corriger',
		lede: 'Ce qu’a écrit le modèle n’est jamais effacé. Vos corrections sont gardées à côté, et les fichiers exportés les reprennent.',
		features: [
			[
				'La source face au texte',
				'Le scan à côté du texte, ou le lecteur à côté de la transcription : choisissez une ligne pour l’entendre.',
				guide('review')
			],
			[
				'Là où les modèles divergent',
				'Chaque différence est marquée, à parcourir au clavier. Gardez une lecture, prenez l’autre ou tapez la vôtre.',
				guide('review', 'comparer-des-modeles')
			],
			[
				'Un taux d’erreur sur vos propres pages',
				'Une fois quelques pages corrigées, chaque modèle est noté, en caractères et en mots. Un projet dit lequel le lit le mieux, et ce qu’a coûté une page. Les analyses ont un taux d’accord, avec le kappa de Cohen.',
				guide('review', 'quel-modèle-lit-le-mieux-vos-documents')
			],
			[
				'Les mots retrouvés sur la page',
				'Choisissez un bloc du scan pour marquer ses mots dans le texte, quand le modèle a noté où ils se trouvent.',
				guide('review', 'voir-doù-viennent-les-mots')
			],
			[
				'Des lettres venues d’ailleurs',
				'Une lettre cyrillique dans un mot yoruba paraît juste, et aucune recherche ne trouve ce mot. Kalamu nomme ces mots au-dessus du texte.',
				guide('review', 'ce-qui-peut-mal-tourner-et-comment-kalamu-vous-le-dit')
			],
			[
				'Un seul passage à relire',
				'Sélectionnez une ligne ou tracez un cadre sur le scan, et faites relire cela seulement.',
				guide('review', 'faire-corriger-un-passage-par-un-modèle')
			],
			[
				'Ce qui vous attend encore',
				'Une seule liste pour tout le projet : les pages en échec, tronquées, divergentes, ou que personne n’a regardées.',
				guide('projects', 'ce-quil-faut-verifier')
			],
			[
				'Un échantillon qui répond du reste',
				'Des pages tirées au hasard, avec un numéro grâce auquel un collègue peut tirer les mêmes.',
				guide('projects', 'relire-un-échantillon')
			]
		]
	},
	{
		id: 'texte',
		short: 'Texte',
		heading: 'Travailler le texte',
		lede: 'Chaque tâche peut partir du texte que vous avez corrigé.',
		features: [
			[
				'Vos questions, à chaque document',
				'Les mêmes questions posées à tous, et les réponses dans un seul tableau. Partez d’une analyse toute prête ou écrivez vos propres champs.',
				guide('analyse')
			],
			[
				'Les thèmes d’un entretien',
				'Six façons de le lire, avec votre guide d’entretien si vous en avez un. Une citation qui n’est pas mot pour mot dans la transcription est écartée.',
				guide('analyse', 'un-entretien')
			],
			[
				'Articles et livres',
				'L’argument, les sources et les résultats de chaque publication, pour un état de l’art. Demandez les passages, et chaque réponse est placée à côté des mots sur lesquels elle repose, avec leur page.',
				page('literature', 'fr')
			],
			[
				'Registres et annuaires',
				'Une ligne par entrée, dans vos colonnes, même quand une entrée passe d’une page à l’autre. Des contrôles locaux facultatifs signalent cellules manquantes, doublons, sauts de numérotation et sous-totaux avant l’export sans réécrire les irrégularités historiques.',
				guide('analyse', 'un-registre-ou-un-annuaire-en-tableau')
			],
			[
				'Photographies, affiches, cartes',
				'Ce que montre l’image, le texte qu’elle porte, et des mots-clés.',
				guide('ready-made-prompts', 'analysis-image-description')
			],
			[
				'Table des matières',
				'Un numéro, un dossier d’archives ou un livre divisé en ses pièces, avec pages et résumés. Chacune peut ensuite être lue, analysée ou extraite seule.',
				guide('contents')
			],
			[
				'Des références pour Zotero',
				'La bibliographie d’un article, d’un livre ou d’une thèse devient une liste de références, vérifiées à côté de leur page. Pour EndNote et LaTeX aussi.',
				guide('references')
			],
			[
				'Correction',
				'Un mauvais OCR réparé, chaque changement marqué, et les mots gardés à leur place sur la page.',
				guide('correct')
			],
			[
				'Traduction',
				'Page par page, à côté du texte, avec votre propre glossaire. Un paragraphe oublié ou un nombre changé est signalé, et une transcription garde ses locuteurs et ses minutages.',
				guide('correct', 'traduire-un-texte')
			],
			[
				'Décision rapide',
				'Des questions fermées, comme <i>Cette page est-elle manuscrite ?</i>, posées à des milliers de fichiers. Chaque réponse vient avec la certitude du modèle, de quoi garder ou écarter beaucoup de fichiers d’un coup, selon une ou plusieurs questions, avec seuils calibrés sur un échantillon à l’aveugle et accord inter-codeurs (kappa de Cohen) avec un collègue.',
				guide('quick-decision')
			]
		]
	},
	{
		id: 'fonds',
		short: 'Fonds',
		heading: 'Étudier tout un fonds',
		lede: 'Un projet réunit vos sources, tout ce qui en a été tiré, vos corrections et vos notes.',
		features: [
			[
				'Collections, étiquettes, lecture retenue',
				'Rangez un document à plusieurs endroits à la fois, et dites à laquelle de ses lectures vous vous fiez.',
				guide('projects', 'documents-et-collections')
			],
			[
				'Ce qui est nouveau dans ses dossiers',
				'À l’ouverture d’un projet, Kalamu dit quels fichiers sont arrivés dans ses dossiers. Vous les ajoutez, et les faites lire comme les autres.',
				guide('projects', 'ajouter-ce-qui-est-nouveau')
			],
			[
				'Descriptions et Zotero',
				'Dépôt, cote, date, interlocuteur, consentement. Des références exportées de Zotero les remplissent, clés de citation comprises.',
				guide('describe-sources')
			],
			[
				'Lesquels parlent de ma question ?',
				'Des centaines de rapports confrontés à votre question de recherche, chacun avec une raison et les passages. Vous le gardez ou vous l’écartez.',
				guide('projects', 'lesquels-parlent-de-ma-question')
			],
			[
				'Continuer avec ce que vous avez gardé',
				'Les documents gardés, confiés à une analyse enregistrée. Kalamu montre d’abord ce qu’elle lira, et note sur quelle décision chacun a continué.',
				guide('projects', 'continuer-avec-ce-que-vous-avez-garde')
			],
			[
				'Côte à côte',
				'Ce que vos analyses ont répondu de chaque document, dans un seul tableau. Chaque réponse s’ouvre sur les passages dont elle vient, et le tableau va dans Excel.',
				guide('projects', 'comparer-les-documents-cote-a-cote')
			],
			[
				'Recherche par mot',
				'Sur votre ordinateur, quels que soient les majuscules, les accents ou les voyelles brèves de l’arabe.',
				guide('search', 'trouver-un-passage')
			],
			[
				'Mots en contexte',
				'Un concordancier, avec la fréquence d’un mot dans le temps et par document, et les mots souvent à côté de lui.',
				guide('search', 'un-mot-en-contexte')
			],
			[
				'Recherche par le sens',
				'Les passages qui parlent de votre sujet avec d’autres mots, dans les textes, les images et les enregistrements, et une carte des documents qui se ressemblent.',
				guide('search', 'la-recherche-par-le-sens-et-la-carte')
			],
			[
				'Des réponses qui citent',
				'Une réponse à votre question, tirée des passages trouvés. Chaque phrase porte des mots dont Kalamu a vérifié qu’ils sont dans la source.',
				guide('search', 'une-réponse-à-partir-des-passages-trouvés')
			],
			[
				'Citations vérifiées',
				'Votre brouillon, Word, LibreOffice ou RTF, comparé à vos sources, notes comprises, jusqu’au numéro de page.',
				guide('search', 'vérifier-vos-citations')
			],
			[
				'Passages repris',
				'Une reprise, un abrégé ou un communiqué paru dans plusieurs journaux, mis côte à côte avec ce que chacun a changé.',
				guide('search', 'passages-repris')
			],
			[
				'Chronologie',
				'Les années où vos documents sont nombreux et celles où ils sont rares, pour tout le projet ou pour un mot.',
				guide('projects', 'la-chronologie')
			],
			[
				'Dictionnaire',
				'Les graphies d’une personne ou d’un lieu réunies sous un seul nom, avec sa traduction.',
				guide('dictionary')
			],
			[
				'Pseudonymes',
				'Une copie de chaque transcription, noms remplacés, et une recherche de ce qui pourrait encore identifier quelqu’un.',
				guide('dictionary', 'pseudonymes')
			],
			[
				'Les thèmes d’un entretien à l’autre',
				'Un tableau des entretiens et des thèmes, la synthèse d’un thème, et une note pour préparer l’entretien suivant.',
				guide('themes')
			],
			[
				'Mémos',
				'Vos propres notes sur un document, un thème ou une citation. Aucun modèle ne les lit.',
				guide('themes', 'vos-propres-mémos')
			]
		]
	},
	{
		id: 'reprise',
		short: 'Reprise',
		heading: 'Recommencer avec la boîte suivante',
		lede: 'Ce que vous avez réglé une fois se garde, se partage et se cite.',
		features: [
			[
				'Configurations',
				'Le modèle, le prompt et les réglages d’un traitement sous un seul nom, à reprendre tels quels ou à imprimer en annexe.',
				guide('workflows', 'les-configurations-des-réglages-à-reprendre')
			],
			[
				'Chaînes de traitement',
				'Plusieurs étapes à la suite, avec un arrêt là où vous voulez vérifier. Relancer une chaîne ne fait payer que ce qui a changé.',
				guide(
					'workflows',
					'les-chaînes-de-traitement-plusieurs-étapes-et-votre-vérification-entre-elles'
				)
			],
			[
				'Prompts',
				'Tous se lisent en entier, se modifient et se partagent dans un fichier.',
				guide('prompts')
			],
			[
				'Ligne de commande',
				'<code>kalamu-cli</code> fait le même travail depuis un terminal, la nuit ou dans un script. Il peut aussi surveiller un dossier et lire chaque numérisation dès son arrivée.',
				guide('command-line')
			]
		]
	},
	{
		id: 'maitrise',
		short: 'Fichiers et coûts',
		heading: 'Garder la main sur vos fichiers et votre budget',
		lede: 'Kalamu n’a ni serveur ni compte. Son auteur ne voit jamais vos fichiers, vos clés ni vos résultats.',
		features: [
			[
				'Le prix d’abord',
				'Une estimation avant chaque traitement, un plafond par traitement ou par mois, et un relevé de ce qui a été dépensé.',
				guide('costs', 'tenir-un-budget')
			],
			[
				'Moitié prix, sous un jour',
				'Pour ce qui peut attendre, le mode moins cher passe par le service de traitement par lots du fournisseur.',
				guide('costs', 'trois-facons-de-payer-moins')
			],
			[
				'Rien de payé deux fois',
				'Chaque réponse est gardée dès qu’elle arrive. Un traitement continue en arrière-plan, et reprend où il s’était arrêté.',
				guide('around', 'suivre-vos-traitements')
			],
			[
				'Des modèles sur votre ordinateur',
				'Pour l’imprimé, le manuscrit, la parole, l’analyse et la recherche, sans rien envoyer et sans rien payer.',
				guide('offline')
			],
			[
				'Un serveur à vous',
				'Ollama, LM Studio, vLLM ou un service qu’héberge votre université. Kalamu essaie chaque modèle avant de le proposer.',
				guide('other-servers')
			],
			[
				'Des projets qui ne sortent pas',
				'Réglez un projet sur <b>Garder sur cet ordinateur</b>, et Kalamu refuse tout travail qui l’enverrait ailleurs.',
				guide('projects', 'garder-un-projet-sur-cet-ordinateur')
			],
			[
				'Vos clés dans le trousseau du système',
				'Le Gestionnaire d’identification de Windows, le Trousseau du Mac ou celui de votre bureau Linux. Jamais dans un fichier.',
				guide('install', 'où-la-clé-est-gardée')
			],
			[
				'Copies de sécurité',
				'De votre travail, sur ce disque et à un second endroit que vous choisissez.',
				guide('data')
			]
		]
	},
	{
		id: 'fichiers',
		short: 'Résultats',
		heading: 'Emporter vos résultats',
		lede: 'Chaque fichier contient le texte tel que vous l’avez corrigé.',
		features: [
			[
				'Pour lire',
				'Word, où le tableau d’une page reste un tableau. Markdown, texte brut.',
				guide('export', 'formats')
			],
			['Pour compter et trier', 'Excel, CSV, JSON.', guide('export', 'les-tableaux')],
			[
				'Pour sous-titrer',
				'SRT et WebVTT, dans la langue parlée ou en traduction.',
				guide('transcribe', 'dans-une-autre-langue')
			],
			[
				'Pour garder les mots à leur place',
				'PDF interrogeable, ALTO XML et PAGE XML, pour les bibliothèques numériques, Transkribus ou eScriptorium.',
				guide('correct', 'garder-les-mots-à-leur-place')
			],
			[
				'Pour préparer une édition',
				'TEI XML, prêt pour la suite de l’encodage.',
				guide('export', 'le-tei-pour-une-édition')
			],
			[
				'Pour continuer à coder',
				'Un projet REFI-QDA pour NVivo, MAXQDA ou ATLAS.ti.',
				guide('export', 'pour-nvivo-maxqda-ou-atlasti')
			],
			[
				'Pour citer',
				'BibTeX, RIS ou CSL JSON, pour Zotero, EndNote ou LaTeX.',
				guide('references', 'ouvrir-dans-zotero')
			],
			[
				'Pour cataloguer',
				'Les descriptions en Dublin Core, ou dans vos propres colonnes.',
				guide('describe-sources', 'exporter-les-descriptions')
			],
			[
				'Pour rendre compte de la méthode',
				'Un <code>provenance.json</code> à côté de chaque résultat : le modèle, le prompt entier, les réglages, la date et ce que vous avez corrigé.',
				guide('export', 'provenance')
			],
			[
				'Pour transmettre',
				'Un projet entier dans un seul fichier, pour un autre ordinateur ou un collègue.',
				guide('project-files')
			]
		]
	}
];

export const features: typeof en = french({
	heading: 'Ce que fait Kalamu, du scan à la note de bas de page',
	lede: 'Toutes les fonctions, dans l’ordre du travail. Elles sont toutes gratuites, et chaque nom mène à la page qui l’explique.',
	jump: 'Les parties de cette page',
	parts,

	newJob: {
		alt: 'Nouveau traitement dans Kalamu : deux fichiers, deux avertissements sur des doubles pages et une faible résolution, le fournisseur à qui ils seront envoyés et un coût estimé de 5 cents',
		caption:
			'Un nouveau traitement, avant tout envoi : où iront les fichiers, et ce que cela devrait coûter.'
	},

	workflows: {
		number: 5,
		caption: `Les cinq chaînes de traitement livrées avec Kalamu. Chacune vous attend après sa première étape, pour que la suivante travaille sur un texte que vous avez vérifié. <a href="${guide('workflows', 'composer-la-vôtre')}">Composer la vôtre</a>`
	},

	get: {
		heading: 'Obtenir Kalamu',
		lede: 'Gratuit, en français, en anglais et en allemand, en thème clair ou sombre, avec un texte aussi grand qu’il vous le faut et un glossaire pour les mots de l’IA.'
	}
});
