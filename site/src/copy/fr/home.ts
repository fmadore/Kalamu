import { chapter, page } from '../../paths.ts';
import { french } from '../french.ts';
import type { home as en } from '../en/home.ts';

export const home: typeof en = french({
	title: 'Kalamu : lire des archives et transcrire des entretiens',
	description:
		'Application gratuite pour Windows, Mac et Linux. Elle lit manuscrits et imprimés, transcrit les enregistrements et place chaque ligne face à sa source pour que vous la vérifiiez.',

	heading:
		'Lisez des archives, transcrivez des entretiens et vérifiez chaque ligne face à sa source.',
	lede: 'Kalamu est une application de bureau gratuite pour la recherche. Elle lit les manuscrits et les imprimés, transcrit les enregistrements, puis corrige, traduit et analyse les textes, avec le fournisseur d’IA de votre choix ou entièrement sur votre ordinateur.',
	download: 'Télécharger Kalamu',
	systems: 'Pour Windows, macOS et Linux',

	letter: {
		scan: 'Une page manuscrite en français de 1755, dont sept mots sont surlignés',
		firstReading: 'Première lecture',
		secondReading: 'Seconde lecture',
		differ: 'Les deux lectures diffèrent ici',
		look: 'Aucune des deux n’est ce que porte la page. Tapez ce que vous y lisez.',
		onThePage: 'C’est bien ce que porte la page.',
		caption: `Un rapport sur le naufrage du <i>Dodington</i> en 1755, lu par un même modèle à deux dates. Là où ses deux lectures diffèrent, l’une au moins est fausse, et vous savez où regarder. <a href="${page('handwriting', 'fr')}">Comment Kalamu lit les manuscrits</a>`
	},

	sources: {
		heading: 'Journaux, enregistrements, registres',
		lede: 'Les manuscrits sont le cas le plus difficile. Kalamu lit aussi l’imprimé en colonnes, transcrit les enregistrements et met les listes en tableau. Vous choisissez le modèle et ce que vous lui demandez, et vous voyez ce qui sera envoyé et ce que cela devrait coûter avant tout départ.',
		newspapers: {
			heading: 'Un numéro de journal, une entrée par article',
			text: 'Les colonnes, l’imprimé usé et les tableaux deviennent un texte que vous pouvez interroger et citer. Un numéro, un dossier ou un livre entier peut aussi devenir une table des matières : chaque article avec ses pages et un résumé, prêt à être lu à part.',
			link: 'Lire l’imprimé et la presse',
			scan: 'La première page du Daily Nebraskan du 24 mai 1911, sur quatre colonnes',
			entries: (n: number) => `${n} entrées dans ce numéro`,
			page: 'p.'
		},
		interviews: {
			heading: 'Un entretien, avec qui parle et quand',
			text: 'Chaque prise de parole porte son locuteur et son horodatage, et l’enregistrement suit le texte pendant que vous le vérifiez. Une analyse en tire ensuite des thèmes et des citations, et écarte toute citation qu’elle ne retrouve pas mot pour mot dans la transcription.',
			link: 'Transcrire et analyser des entretiens',
			play: 'Écouter l’enregistrement',
			pause: 'Pause',
			from: (time: string) => `Écouter à partir de ${time}`,
			note: 'L’entretien d’exemple de Kalamu, lu par deux voix de synthèse. Choisissez une ligne pour l’entendre.'
		},
		lists: {
			heading: 'Une liste, une ligne par entrée',
			text: 'Annuaires, registres et distributions deviennent un tableur, dans les colonnes que vous définissez. Chaque ligne se vérifie à côté de sa page, et une entrée coupée par une fin de page peut être réunie.',
			link: 'Faire un tableau d’un registre',
			href: chapter('analyse', 'fr', 'un-registre-ou-un-annuaire-en-tableau'),
			scan: 'Une distribution imprimée dans le Daily Nebraskan du 5 avril 1911',
			columns: ['Rôle', 'Joué par']
		},
		more: `Kalamu prend aussi les <a href="${page('literature', 'fr')}">articles et les livres</a> d’une revue de littérature, les photographies et les affiches à décrire, les <a href="${chapter('transcribe', 'fr')}">vidéos YouTube</a>, et les <a href="${chapter('correct', 'fr')}">textes que vous avez déjà</a>, à corriger ou à traduire. Pour trier une boîte de numérisations avant d’en rien lire, posez les mêmes <a href="${chapter('quick-decision', 'fr')}">questions fermées</a> à chaque page.`
	},

	check: {
		heading: 'Vous avez le dernier mot',
		lede: 'Un modèle peut mal lire une date et sembler sûr de lui. La relecture place la source à côté du texte, montre où deux modèles divergent, et garde vos corrections à part de ce que le modèle a écrit.',
		screenshot:
			'La relecture dans Kalamu : une page de journal à gauche, le texte qui en a été lu à droite, avec quatre mots surlignés où deux modèles divergent',
		caption: 'La relecture, dans le projet d’exemple de Kalamu.',
		points: [
			[
				'Deux modèles sur les mêmes pages',
				'Passez d’une différence à l’autre au clavier. Retenez l’une des lectures, ou tapez la vôtre.'
			],
			[
				'Des corrections gardées à part',
				'Le texte du modèle n’est jamais écrasé. Les fichiers exportés reprennent vos corrections et disent qu’elles sont de vous.'
			],
			[
				'Un taux d’erreur sur vos propres documents',
				'Dès que vous avez corrigé quelques pages, chaque modèle est mesuré sur elles, en caractères et en mots.'
			],
			[
				'Trois pages d’abord',
				'Essayez un échantillon, voyez ce qu’il donne et ce qu’il a coûté, puis envoyez le reste ou changez de modèle.'
			],
			[
				'Un seul passage mal lu',
				'Sélectionnez une ligne, ou tracez un cadre sur la numérisation, et ne faites relire que cela.'
			],
			[
				'Ce qui reste à vérifier',
				'Une seule liste réunit les pages en échec, divergentes ou en attente. Pour une grande collection, tirez au sort un échantillon qu’un collègue pourra tirer de nouveau.'
			]
		],
		link: 'Relire les résultats, dans le guide'
	},

	corpus: {
		heading: 'Cherchez dans tout ce que vous avez lu',
		lede: 'Un projet garde ensemble les documents, leurs lectures, vos corrections et vos notes, avec leurs dates, leurs cotes et leurs clés de citation Zotero. La recherche par mots se fait sur votre ordinateur et n’envoie rien.',
		concordance: 'Mots en contexte',
		order: 'Ordre',
		caption:
			'Douze lignes pour « student* », tirées de la première page du <i>Daily Nebraskan</i> du 5 avril 1911. Dans l’ordre du mot qui précède, les étudiants en droit, en foresterie et les étudiantes se détachent.',
		points: [
			[
				'Sens',
				'Les passages qui parlent de votre sujet en d’autres mots, dans les textes, les images et les enregistrements.'
			],
			[
				'Citations',
				'Chaque citation d’un brouillon Word vérifiée dans sa source, jusqu’au numéro de page.'
			],
			[
				'Des réponses avec leurs passages',
				'Une question à laquelle répondent les passages trouvés, chaque phrase suivie des mots sur lesquels elle s’appuie.'
			],
			[
				'Chronologie et carte',
				'Les années où vos documents sont nombreux ou rares, et ceux qui se ressemblent.'
			],
			[
				'Dictionnaire',
				'Les graphies d’un nom réunies en une entrée, traduites partout de la même façon, ou remplacées par un pseudonyme dans la copie que vous partagez.'
			],
			[
				'Thèmes',
				'Chaque thème à travers tous vos entretiens, avec ses citations, ses contre-exemples et les entretiens qui n’en disent rien.'
			]
		],
		link: 'Les projets, dans le guide'
	},

	where: {
		heading: 'Où se fait le travail, et ce qu’il coûte',
		lede: 'Kalamu est gratuit, toutes fonctions comprises. Il n’a ni serveur ni compte : son auteur ne voit jamais vos fichiers, vos clés ni vos résultats.',
		columns: ['Sur cet ordinateur', 'Chez un fournisseur', 'Sur un serveur à vous'],
		rows: [
			[
				'Modèles',
				'Whisper, Cohere Transcribe, Tesseract, LightOnOCR, Soma-1X Lite, Gemma et d’autres, téléchargés une fois',
				'Google Gemini, OpenAI, Claude ou Mistral, avec votre propre clé d’API',
				'Ollama, LM Studio, vLLM, ou les modèles qu’héberge votre université'
			],
			[
				'Ce qui quitte votre ordinateur',
				'Rien',
				'Les fichiers du traitement, envoyés directement au fournisseur choisi',
				'Les fichiers du traitement, envoyés à l’adresse que vous avez donnée'
			],
			[
				'Prix',
				'Gratuit',
				'Le prix du fournisseur, estimé avant le départ',
				'Gratuit, sauf si son propriétaire le facture'
			],
			[
				'Convient',
				'Aux entretiens sensibles, à l’imprimé net, au travail sans internet',
				'Aux écritures difficiles, aux longs enregistrements, aux grandes collections',
				'Aux institutions qui ont leurs propres règles, aux machines partagées'
			]
		],
		kept: 'Cochez <b>Garder sur cet ordinateur</b> pour un projet, et Kalamu refuse tout traitement qui l’enverrait ailleurs.',
		prices: 'Par exemple',
		examples: {
			pages: (model: string) => `100 pages avec ${model}`,
			batch: 'Les mêmes en mode moins cher, rendues dans la journée',
			hour: (model: string) => `Une heure d’entretien avec ${model}`,
			here: 'Tout ce qui se fait sur cet ordinateur'
		},
		checked: (date: string) =>
			`Prix en dollars américains, tels que publiés par les fournisseurs le ${date}.`,
		twice:
			'Une réponse déjà reçue n’est jamais payée deux fois, un traitement s’arrête au plafond que vous fixez, et celui qui est interrompu reprend où il en était.',
		link: 'Coûts et confidentialité, dans le guide',
		models: 'Tous les modèles et leur prix'
	},

	exports: {
		heading: 'Des fichiers qui s’ouvrent sans Kalamu',
		formats: [
			['Pour lire et partager', 'Word, Markdown, texte brut'],
			['Pour compter et trier', 'Excel, CSV, JSON'],
			['Pour sous-titrer un enregistrement', 'SRT, WebVTT'],
			['Pour garder les mots à leur place sur la page', 'PDF interrogeable, ALTO XML, PAGE XML'],
			['Pour préparer une édition', 'TEI XML'],
			['Pour poursuivre le codage dans NVivo, MAXQDA ou ATLAS.ti', 'projet REFI-QDA']
		],
		method: 'Pour votre section de méthode',
		sentence:
			'Les pages ont été transcrites avec <i>modèle</i> (<i>fournisseur</i>, <i>mois et année</i>) dans Kalamu <i>version</i>, avec le prompt donné en annexe. <i>N</i> pages sur <i>M</i> ont été vérifiées face aux scans et corrigées par l’auteur ; le texte non corrigé et le texte corrigé sont tous deux conservés.',
		provenance:
			'Tout ce que demande cette phrase est dans le fichier <code>provenance.json</code> écrit à côté de chaque résultat : le modèle exact, le prompt entier, les réglages, la date, et les pages que vous avez corrigées et relues.',
		link: 'Exporter et citer, dans le guide'
	},

	get: {
		heading: 'Obtenir Kalamu',
		lede: 'Gratuit et libre, en français et en anglais. Pas de compte et rien à configurer : avec un modèle téléchargé, vous commencez sans clé.',
		more: 'Tous les téléchargements et la configuration requise',
		first: 'Votre premier traitement, pas à pas',
		repeat: `Vous travaillez sur des milliers de fichiers ? Enregistrez la suite des étapes en <a href="${chapter('workflows', 'fr')}">chaîne de traitement</a>, ou lancez-la depuis un terminal avec <a href="${chapter('command-line', 'fr')}"><code>kalamu-cli</code></a>.`
	},

	about: {
		name: '<i>Kalamu</i> veut dire « plume » en swahili, de l’arabe <i>qalam</i>.',
		text: `C’est un projet indépendant de <a href="https://www.frederickmadore.com/">Frédérick Madore</a>, Université de Bayreuth, publié sous licence MIT.`,
		cite: 'Qui le développe, et comment le citer'
	}
});
