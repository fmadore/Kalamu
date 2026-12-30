import { chapter, page } from '../../paths.ts';
import type { newspapers as en } from '../en/newspapers.ts';
import { french } from '../french.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'fr', anchor);

export const newspapers: typeof en = french({
	heading: 'Les journaux anciens, lus article par article',
	lede: 'Des colonnes étroites, des caractères usés, un mot coupé une ligne sur deux. Kalamu fait lire chaque article dans son ordre par un modèle, en ligne ou sur votre ordinateur, et place le texte à côté de la page pour que vous le vérifiiez.',

	article: {
		heading: 'Le texte livré avec le scan est souvent faux',
		lede: 'Les journaux numérisés sont souvent accompagnés d’un texte déjà lu par une machine. Voici celui d’une page du <i>Daily Nebraskan</i> du 5 avril 1911. Cherchez-y <i>Guilfoil</i>, l’homme dont parle l’article : vous ne trouverez rien.',
		scan: 'Un court article imprimé sur une colonne étroite en 1911, intitulé « Mumps for smallpox »',
		supplied: 'Le texte livré avec le scan',
		printed: 'Ce qu’imprime la page',
		caption: (wrong: number) =>
			`En jaune, les ${wrong} endroits où le texte livré est faux. La page a sa propre coquille, <i>cotnagious</i>, et Kalamu demande au modèle de la garder : transcrire n’est pas corriger.`,
		points: [
			[
				'Article par article',
				'Le titre, la signature, puis le texte le long de ses colonnes ; un article est terminé avant que le suivant commence.'
			],
			[
				'En texte continu',
				'Les lignes sont réunies en paragraphes et les mots coupés en fin de ligne recomposés : <i>choré-</i> et <i>graphiques</i> donnent <i>chorégraphiques</i>. Vous pouvez aussi garder chaque ligne comme sur la page.'
			],
			[
				'Rien n’est rectifié',
				'L’orthographe de l’époque et les fautes de l’imprimeur restent. Ce qui ne peut pas être lu est noté <code>[illegible]</code>, et un mot douteux <code>[Kpémé?]</code>.'
			],
			[
				'Toute la page',
				'Les légendes, les encadrés, les avis et les publicités sont lus aussi, en alphabet latin, arabe ou autre.'
			],
			[
				'Un texte que vous avez déjà',
				`<a href="${guide('correct')}">Corriger un texte existant</a> répare celui qu’a livré une bibliothèque, page par page, avec l’image de chaque page si vous le voulez, et vous montre chaque changement.`
			],
			[
				'Des consignes que vous pouvez lire',
				`Le <a href="${guide('ready-made-prompts', 'text-extraction-newspaper')}">prompt pour les journaux et magazines</a> est fourni avec Kalamu. Modifiez-le, ou écrivez le vôtre.`
			]
		]
	},

	issue: {
		heading: 'Un numéro entier en table des matières',
		lede: 'Un modèle lit chaque page et relève ce qui s’y trouve. Un second, moins cher, réunit les pages en une seule liste : chaque article avec son titre, ses pages, ses auteurs si vous le voulez et un résumé. Un article qui se poursuit dans une autre colonne ou sur une autre page fait une seule entrée.',
		scan: 'La première page du Daily Nebraskan du 24 mai 1911, un article marqué sur deux colonnes',
		page: 'p.',
		entries: (n: number) => `${n} entrées dans le numéro`,
		caption:
			'Les premières entrées d’un numéro du 24 mai 1911, telles que Kalamu les a relevées. Choisissez-en une pour voir son article sur la page ; le jaune a été posé à la main pour ce site. Le premier titre a perdu un mot : la page porte <i>before board</i>. C’est à cela que sert la relecture.',
		after: `Chaque entrée peut ensuite devenir une pièce à part, dont les pages sont lues, analysées ou exportées séparément : <a href="${guide('contents')}">la table des matières détaillée</a>, dans le guide.`
	},

	steps: {
		heading: 'D’un dossier de scans à un texte que vous pouvez citer',
		steps: [
			[
				'Ajoutez les numéros',
				`Des PDF, des photographies des pages, ou un volume pris dans une bibliothèque par son <a href="${guide('prepare-files', 'un-volume-dune-bibliothèque-numérique')}">adresse IIIF</a>. Kalamu les examine d’abord sur votre ordinateur et vous signale deux pages photographiées en une, une page de travers ou une résolution trop faible.`
			],
			[
				'Choisissez ce que vous voulez',
				'Dans <b>Nouveau traitement</b>, <b>Extraire le texte</b> donne tout le texte et <b>Table des matières détaillée</b> la liste des articles. Pour des pages en colonnes, prenez le prompt <b>Journal ou magazine</b>.'
			],
			[
				'Essayez sur quelques pages',
				'<b>Essayer sur 3 pages avec deux modèles</b> les prend à différents endroits du document, et non sur sa couverture. Vous voyez ce que donne chaque modèle et ce qu’il coûte, puis vous lancez le reste sans repayer ces pages.'
			],
			[
				'Vérifiez',
				`Les mots que deux modèles lisent autrement sont en jaune, page après page. Une colonne mal lue peut être <a href="${guide('review', 'vos-propres-zones-sur-un-scan')}">encadrée sur le scan</a> et relue seule. Dès que vous avez corrigé quelques pages, chaque modèle a un taux d’erreur sur votre propre journal.`
			],
			[
				'Emportez le résultat',
				`Word, texte brut ou Excel ; un PDF interrogeable, ALTO ou PAGE XML avec les modèles qui disent où se trouve chaque mot. <a href="${guide('export')}">Tous les formats</a>.`
			]
		]
	},

	models: {
		heading: 'Par quel modèle commencer',
		lede: 'Aucun modèle n’est le meilleur pour tous les journaux. Voici ceux à essayer d’abord ; vos propres pages décident.',
		cases: [
			{
				for: 'Imprimé usé, colonnes serrées',
				models: [
					[
						'gemini-helium',
						'Celui que Kalamu recommande : rapide, bon sur l’imprimé et le manuscrit.'
					],
					[
						'mistral-ocr-4-1',
						'Conçu pour l’OCR. Il dit où se trouve le texte sur la page, pour un PDF interrogeable, et ne prend pas d’instructions.'
					],
					[
						'gemini-4-carbon',
						'Le plus puissant de Google, pour les pages que les autres lisent mal.'
					]
				]
			},
			{
				for: 'Imprimé net, en quantité',
				models: [
					['gemini-3.5-flash-lite', 'Le moins cher des Gemini.'],
					['claude-haiku-5-5', 'Le moins cher des Claude.']
				]
			},
			{
				for: 'Rien ne doit quitter votre ordinateur',
				models: ['lightonocr-3-1b', 'lightonocr-3-4b', 'tesseract-5']
			},
			{
				for: 'Arabe, ourdou, langues africaines',
				models: ['nuqta-ocr-0.8b', 'urdu-nastaliq-2b', 'soma-1x-lite']
			}
		],
		free: 'gratuit',
		note: (date: string) =>
			`Prix de cent pages de journal, en dollars américains, estimé comme Kalamu le fait avant un traitement, d’après les prix publiés le ${date}. Le mode moins cher le divise par deux pour ces modèles, avec une réponse dans la journée. <a href="${guide('models')}">Tous les modèles et leur prix</a>.`
	},

	wrong: {
		heading: 'Ce qui peut mal tourner, et comment vous le voyez',
		points: [
			[
				'Des colonnes lues en travers',
				'Sur une page chargée, un modèle peut passer d’un article à son voisin. Le texte perd alors son sens au milieu d’une phrase. Encadrez l’article sur le scan et faites-le relire seul.'
			],
			[
				'Un mot plausible à la place d’un mot usé',
				'Un modèle écrit de bonnes phrases, même là où l’encre a disparu. Comparez-en deux sur un échantillon : là où ils diffèrent, l’un au moins se trompe.'
			],
			[
				'Un article coupé en deux',
				'Quand un article court sur plusieurs pages, vérifiez que son entrée les a toutes. La relecture montre chaque entrée à côté de sa première page.'
			],
			[
				'Une page en échec',
				'Elle est signalée, avec la raison, et seules les pages en échec sont renvoyées.'
			]
		]
	},

	then: {
		heading: 'Une fois les pages lues',
		points: [
			[
				'Chercher dans toute la collection',
				`Par mots, avec les mots qui les entourent et leur fréquence année par année, ou par le sens. <a href="${page('home', 'fr')}#corpus">Un exemple</a>`
			],
			[
				'Articles repris',
				'L’article ou le communiqué paru dans plusieurs journaux, mis côte à côte avec ce que chacun a changé.'
			],
			[
				'Personnes et lieux',
				'Relevés dans chaque article, leurs graphies réunies en une seule entrée.'
			],
			[
				'Votre question, posée à tout',
				'<i>Lesquels parlent de ma question ?</i> dit pour chaque document s’il en parle, avec des raisons et les passages à l’appui. À vous de le garder ou de l’écarter.'
			],
			[
				'Une autre langue',
				'Traduisez les articles dont vous avez besoin, avec un glossaire pour les termes qui comptent.'
			],
			[
				'Citations',
				`Chaque citation de votre brouillon <a href="${page('literature', 'fr')}#citations">vérifiée face aux pages</a> avant de l’envoyer.`
			]
		]
	},

	guide: 'Dans le guide'
});
