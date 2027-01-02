import { chapter, page } from '../../paths.ts';
import type { literature as en } from '../en/literature.ts';
import { french } from '../french.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'fr', anchor);

export const literature: typeof en = french({
	heading: 'Des articles, des livres et des thèses, pour un état de l’art',
	lede: 'Posez à chaque publication les mêmes questions, et comparez les réponses dans un seul tableau qui garde vos clés de citation Zotero. Kalamu vous aide à décider quoi lire de près. Il vérifie ensuite que vous le citez juste.',

	questions: {
		heading: (n: string) => `${n} questions, les mêmes pour chaque texte`,
		number: 'Quatorze',
		lede: 'Cette analyse est fournie avec Kalamu, pour l’histoire et les sciences sociales. Chaque question est une colonne de votre tableau. Modifiez-en une, retirez-en une, ou écrivez les vôtres.',
		caption: `Quand un texte ne répond pas à une question, le modèle a pour consigne de la laisser vide et de ne pas deviner. <a href="${guide('ready-made-prompts', 'analysis-summary-publication')}">Lisez le prompt entier</a>.`
	},

	passages: {
		heading: 'Des réponses avec les mots sur lesquels elles reposent',
		lede: 'Un résumé peut prêter à un article des sondages qu’il ne fait que discuter, ou à un auteur le résultat d’un autre. Une seconde analyse, <b>État de l’art : réponses avec leurs passages</b>, place chaque réponse à côté des passages sur lesquels elle repose. Kalamu vérifie que ces mots sont dans le texte. À vous de juger s’ils appuient la réponse.',
		answer: 'Ce que répond le modèle',
		passage: 'Ce que dit le texte',
		page: (n: number) => `Page ${n}`,
		caption: `Un article inventé pour cette page, avec les deux erreurs qu’un résumé cache le mieux, corrigées ici en bleu. Une réponse qu’aucun mot du texte ne montre est mise à part. Vous pouvez poser ainsi <a href="${guide('analyse', 'reponses-avec-passages')}">vos propres questions</a>.`
	},

	first: {
		heading: 'Par quoi commencer à lire',
		steps: [
			[
				'Réunissez les publications dans un projet',
				'Des PDF, des fichiers Word, LibreOffice, RTF, EPUB ou HTML, ou des scans dont Kalamu lit d’abord le texte.'
			],
			[
				'Posez-leur votre question',
				'<b>Lesquels parlent de ma question ?</b> Chaque texte revient pertinent, en partie pertinent, non pertinent ou incertain, avec la raison et les passages à l’appui, mot pour mot et avec leurs pages.'
			],
			[
				'Décidez vous-même',
				'<b>Garder</b> ou <b>Écarter</b>. Votre décision est enregistrée à part de la réponse du modèle, et le tableau entier peut être exporté pour montrer comment les textes ont été choisis.'
			],
			[
				'Revenez quand il y en a d’autres',
				'Seules les publications ajoutées depuis sont lues face à votre question.'
			]
		]
	},

	compare: {
		heading: 'Celles que vous gardez, côte à côte',
		lede: 'Les publications gardées partent ensemble vers votre analyse. Un tableau place ensuite leurs réponses les unes à côté des autres. L’ouvrir n’envoie rien.',
		alt: 'Le tableau comparatif : une ligne par publication, et une réponse ouverte. Les auteurs ont lu les registres de deux mosquées, et ne font que mentionner les archives d’un ministère. Chaque source a son passage et sa page.',
		points: [
			[
				'Employées, ou seulement mentionnées',
				'Demandez les travaux dont les auteurs sont allés aux archives. Ceux qui ne font que les citer restent de côté.'
			],
			[
				'D’une réponse à ses mots',
				'Ouvrez une réponse pour lire ses passages. Un clic de plus les montre dans le texte, où vous corrigez ce qui est faux.'
			],
			[
				'Un vide n’est pas un résultat',
				'Une page absente du scan, un texte pas encore lu, une question restée sans réponse : chacun est signalé pour ce qu’il est.'
			],
			[
				'Vos propres tableaux',
				`La comparaison et ses passages vont dans Excel, avec vos clés de citation. <a href="${guide('projects', 'comparer-les-documents-cote-a-cote')}">Comparer les documents</a>, dans le guide.`
			]
		]
	},

	zotero: {
		heading: 'Avec votre bibliothèque Zotero',
		points: [
			[
				'Depuis Zotero',
				`Exportez une collection en BibTeX, RIS ou CSL JSON. Kalamu associe chaque référence à son PDF et <a href="${guide('describe-sources', 'remplir-les-descriptions-depuis-zotero')}">remplit</a> les auteurs, la date, le DOI et la citation. Ce que vous avez écrit vous-même est gardé.`
			],
			[
				'Vers Zotero',
				'Le tableau des réponses a une colonne avec chaque clé de citation : chaque ligne ramène à sa référence.'
			],
			[
				'Les ouvrages qu’elles citent',
				`Un modèle lit la <a href="${guide('references')}">bibliographie</a> d’une publication, et vous vérifiez chaque référence à côté de sa page. La liste s’ouvre ensuite dans Zotero.`
			],
			[
				'Rien à connecter',
				'Kalamu et Zotero échangent des fichiers sur votre ordinateur. Aucun compte Zotero n’est demandé.'
			]
		]
	},

	quotations: {
		heading: 'Vos citations sont-elles justes ?',
		lede: 'Donnez à Kalamu votre brouillon en fichier Word, LibreOffice ou RTF. Il cherche chaque citation de cinq mots ou plus dans les textes de votre projet, notes comprises, et vous dit ce qui diffère. Tout se passe sur votre ordinateur, sans aucun modèle.',
		cited: (n: number) => `p. ${n}`,
		otherPage: (cited: number, found: number) =>
			`Le brouillon donne la page ${cited}. Les mots sont à la page ${found}.`,
		caption: `Quatre citations d’<a href="${page('newspapers', 'fr')}">un article de 1911</a>, avec les écarts qui se glissent dans un brouillon, écrites pour cette page et vérifiées par Kalamu. <a href="${guide('search', 'vérifier-vos-citations')}">Vérifier vos citations</a>, dans le guide.`
	},

	models: {
		heading: 'Par quel modèle commencer',
		lede: 'Un article est long à lire et bref à résumer : même cent d’entre eux coûtent peu. Pour les quatorze questions, un texte plus long, comme une thèse, demande un modèle qui puisse le lire en entier. Une analyse avec passages le lit en plusieurs parties.',
		cases: [
			{
				for: 'Pour commencer',
				models: [
					['gemini-helium', 'Celui que Kalamu recommande pour les analyses.'],
					[
						'mistral-large-4-0',
						'Le grand modèle de Mistral, une entreprise européenne. Lit de très longs textes.'
					]
				]
			},
			{
				for: 'Argumentation dense, livres entiers',
				models: [
					['claude-opus-5-6', 'Bon sur les textes difficiles et sur plusieurs langues.'],
					['gemini-4-neon', 'Une analyse plus poussée, et de très longs documents.']
				]
			},
			{
				for: 'Rien ne doit quitter votre ordinateur',
				models: [
					[
						'gemma-4-e4b',
						'Sur un ordinateur portable ordinaire. Lit environ 11 000 mots à la fois. 6,1 Go.'
					],
					['gemma-4-12b', 'Plus puissant, dans plusieurs langues. 7,2 Go, avec 16 Go de mémoire.']
				]
			}
		],
		free: 'gratuit',
		note: (date: string) =>
			`Prix de cent articles de 25 pages, avec une réponse à toutes les questions ci-dessus, en dollars américains, estimé comme Kalamu le fait avant un traitement, d’après les prix publiés le ${date}. Le mode moins cher le divise par deux, avec une réponse dans la journée. <a href="${guide('models')}">Tous les modèles et leur prix</a>.`
	},

	wrong: {
		heading: 'Où faire attention',
		points: [
			[
				'Un résumé aplatit',
				'Servez-vous du tableau pour choisir et pour comparer. Avant d’écrire sur un texte, ouvrez-le : la relecture place les réponses à côté de ses pages.'
			],
			[
				'Ce qu’un texte ne dit pas',
				'Un modèle peut combler un vide avec ce que disent d’ordinaire de telles études. Méfiez-vous d’un tableau sans aucune case vide.'
			],
			[
				'Livres et thèses',
				'Interrogé sur un livre entier, un modèle garde les grandes lignes, et ce qui n’est dit qu’une fois peut manquer. Découpez-le par chapitres, ou demandez des passages.'
			],
			[
				'Les licences de votre bibliothèque',
				'Certaines n’autorisent pas l’envoi du PDF d’un éditeur à un modèle en ligne. Lisez les vôtres, ou travaillez avec un modèle sur votre ordinateur.'
			]
		]
	},

	guide: 'Dans le guide'
});
