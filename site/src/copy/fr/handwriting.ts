import { chapter } from '../../paths.ts';
import type { handwriting as en } from '../en/handwriting.ts';
import { french } from '../french.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'fr', anchor);

export const handwriting: typeof en = french({
	heading: 'Des documents manuscrits, transcrits et vérifiés',
	lede: 'Lettres, registres, journaux intimes, pétitions, manuscrits en écriture arabe. Aucun modèle n’est à entraîner d’abord sur la main : vous commencez avec vos propres pages, en ligne ou sur votre ordinateur, et Kalamu vous montre où douter de ce qu’il lit.',

	collation: {
		heading: 'Deux lectures, sept différences',
		lede: 'Un même modèle a lu cette page de 1755 deux fois, à deux dates différentes. Ses lectures s’accordent sauf en sept endroits. Quatre tiennent à une lettre ou à un signe, deux à un mot. Une autre change le lieu du naufrage.',
		place: 'Sur la page',
		first: 'Première lecture',
		second: 'Seconde lecture',
		what: 'Ce qui diffère',
		scan: (n: number) => `Endroit ${n} de la page, ses mots surlignés`,
		differences: [
			'Le mot.',
			'Le mot.',
			'Une lettre.',
			'La latitude. Aucune des deux n’est juste.',
			'Un tréma sur le <i>u</i>.',
			'Une apostrophe.',
			'Une majuscule.'
		],
		page: 'La page porte',
		caption:
			'Un rapport sur le naufrage du <i>Dodington</i>, 1755 (Bibliothèque nationale de France). Aucune des deux lectures ne signalait le moindre doute. Kalamu trouve les endroits où deux modèles diffèrent et vous mène de l’un à l’autre ; c’est vous qui tranchez, et votre correction est gardée à part de ce que chaque modèle a écrit.'
	},

	marks: {
		heading: 'Ce qui est écrit, et rien d’autre',
		lede: `Kalamu demande au modèle de garder l’orthographe, les abréviations et les fautes de la main, et de signaler ce qu’il ne peut pas lire au lieu de le deviner. Voici les signes qu’il emploie. <a href="${guide('ready-made-prompts', 'text-extraction-handwritten')}">Lisez le prompt entier</a>, ou modifiez-le.`,
		marks: [
			['[Kankan?]', 'Un mot lu avec un doute'],
			['[illegible]', 'Un mot ou un passage qui ne peut pas être lu'],
			['[struck through: …]', 'Des mots biffés encore lisibles'],
			['[margin: …]', 'Une note à côté du texte'],
			['[stamp: …]  [seal: …]', 'Un tampon ou un sceau de l’époque du document'],
			['[BLANK PAGE]', 'Une page sans écriture']
		],
		points: [
			[
				'Chaque passage dans son écriture',
				'Une phrase en arabe dans une lettre en français reste en arabe. L’ajami garde ses lettres supplémentaires, et les voyelles ne sont notées que là où la main les a mises.'
			],
			[
				'Les ajouts à leur place',
				'Un mot ajouté au-dessus de la ligne ou dans la marge va là où le renvoie le signe de la main.'
			],
			[
				'Lignes ou paragraphes',
				'Comme sur la page, pour vérifier face au scan et citer une ligne. Réunies, pour lire et pour chercher.'
			]
		]
	},

	steps: {
		heading: 'Des photographies à une transcription',
		steps: [
			[
				'Apportez vos photographies',
				`Un dossier de photographies peut être lu comme les pages d’un seul document. <a href="${guide('prepare-files')}">Tournez-les, recadrez-les ou séparez les doubles pages</a> dans Kalamu ; les originaux ne sont jamais modifiés. Quand deux photographies semblent montrer la même page, ou que l’une est floue, il vous les présente côte à côte.`
			],
			[
				'Nommez les folios',
				'Écrivez <i>f. 12v</i> à côté de la première page, et Kalamu numérote les suivantes, recto et verso. Ces noms suivent le texte dans tous les fichiers.'
			],
			[
				'Choisissez le prompt',
				'<b>Document manuscrit</b> convient à la plupart des mains. Dupliquez-le pour y ajouter ce que vous savez : la langue, les années, les noms qui reviennent.'
			],
			[
				'Essayez trois pages, avec deux modèles',
				'Trois pages, réparties dans le document, vous montrent quel modèle lit le mieux cette main, et ce que coûtera le reste.'
			],
			[
				'Vérifiez face à l’encre',
				`Commencez par les endroits où les modèles diffèrent, puis lisez le reste. Corrigez dans le texte, ou <a href="${guide('review', 'vos-propres-zones-sur-un-scan')}">encadrez un passage sur le scan</a> et faites-le relire seul.`
			]
		]
	},

	models: {
		heading: 'Par quel modèle commencer',
		lede: 'C’est sur les manuscrits que les modèles diffèrent le plus, et que les plus puissants valent leur prix. Essayez-en deux sur vos propres pages avant de choisir.',
		cases: [
			{
				for: 'Une main difficile à lire',
				models: [
					[
						'gemini-4-carbon',
						'Le plus puissant de Google, sur les mains difficiles et les pages abîmées.'
					],
					[
						'claude-fable-5-2',
						'Le plus puissant d’Anthropic. Une bonne seconde lecture à côté de celle d’une autre entreprise.'
					]
				]
			},
			{
				for: 'Une main claire, beaucoup de pages',
				models: [
					['gemini-helium', 'Celui que Kalamu recommande pour commencer.'],
					['claude-opus-5-6', 'Bon quand un document mêle plusieurs langues.']
				]
			},
			{
				for: 'Rien ne doit quitter votre ordinateur',
				models: [
					[
						'lightonocr-3-4b',
						'Les écritures anciennes en langues européennes. 4,8 Go, avec 16 Go de mémoire.'
					],
					[
						'soma-1x-lite',
						'Haoussa, yoruba, wolof, swahili, lingala et d’autres langues africaines. 2,7 Go.'
					],
					[
						'german-handwriting-1b',
						'Lettres, procès-verbaux et registres en allemand, surtout du XIXᵉ siècle. 1,5 Go.'
					]
				]
			}
		],
		free: 'gratuit',
		note: (date: string) =>
			`Prix de cent pages, en dollars américains, estimé comme Kalamu le fait avant un traitement, d’après les prix publiés le ${date}. Le mode moins cher le divise par deux, avec une réponse dans la journée. Sur votre ordinateur, attendez-vous à plus d’erreurs : sur deux pages de procès-verbaux suisses, le modèle allemand s’est trompé sur 16 % et 31 % des caractères. Pour les manuscrits en écriture arabe, préférez un modèle en ligne. <a href="${guide('offline', 'des-modeles-pour-une-seule-ecriture')}">Ce qu’ont montré les essais de Kalamu</a>.`
	},

	wrong: {
		heading: 'Où faire attention',
		points: [
			[
				'Les chiffres, les dates et les noms',
				'Le reste de la phrase aide un modèle à lire un verbe, pas un nombre ni un nom de famille. Vérifiez chacun de ceux que vous comptez citer.'
			],
			[
				'Une erreur bien écrite',
				'Un mot faux fait souvent une bonne phrase. Lire le texte seul ne la montre pas ; le lire à côté de la page, si.'
			],
			[
				'Une ligne sautée',
				'Choisissez <b>Comme sur la page</b> sous <b>Retours à la ligne</b>. Chaque ligne d’encre a alors sa ligne de texte, et celle qui manque se voit.'
			],
			[
				'Une orthographe rectifiée',
				'Un modèle peut moderniser malgré ses consignes. Regardez quelques mots dont vous savez que la main les écrit à sa façon.'
			]
		]
	},

	then: {
		heading: 'Ce que vous pouvez faire du texte',
		points: [
			[
				'Une édition',
				'Du TEI XML avec ses pages, ses paragraphes et ses lignes. Les signes ci-dessus deviennent des lacunes et des lectures incertaines ; les noms et les dates vous restent à encoder.'
			],
			[
				'Un tableau',
				`Un registre ou une liste, <a href="${guide('analyse', 'un-registre-ou-un-annuaire-en-tableau')}">une ligne par entrée</a>, dans les colonnes que vous choisissez.`
			],
			['Une traduction', 'Page par page à côté de l’original, avec votre propre glossaire.'],
			[
				'Un projet',
				'Avec son dépôt, sa cote et sa date, où chercher dans tout ce que vous avez lu.'
			],
			[
				'Une méthode que vous pouvez énoncer',
				'Le modèle, le prompt, la date et ce que vous avez corrigé, dans un fichier à côté de chaque résultat.'
			],
			['Un fichier Word', 'Pour lire, partager, ou continuer à écrire.']
		]
	},

	guide: 'Dans le guide'
});
