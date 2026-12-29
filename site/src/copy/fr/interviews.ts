import { chapter } from '../../paths.ts';
import type { interviews as en } from '../en/interviews.ts';
import { french } from '../french.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'fr', anchor);

export const interviews: typeof en = french({
	heading: 'Des entretiens de recherche, de l’enregistrement aux thèmes',
	lede: 'Kalamu transcrit un enregistrement avec qui parle et quand, vous fait réentendre n’importe quelle ligne pendant que vous corrigez, puis propose des thèmes et ne cite que ce qui a été dit. Quand un entretien est confidentiel, tout cela peut se faire sur votre ordinateur.',

	recording: {
		heading: 'Chaque ligne fait entendre le moment où elle a été dite',
		lede: 'Voici le début de l’entretien d’exemple fourni avec Kalamu, lu par deux voix de synthèse. Choisissez une ligne pour l’entendre.',
		play: 'Écouter l’enregistrement',
		pause: 'Pause',
		from: (time: string) => `Écouter à partir de ${time}`,
		points: [
			[
				'Qui parle',
				'Les voix sont distinguées. Donnez un nom à chacune une seule fois, et toute la transcription suit.'
			],
			[
				'Les noms attendus',
				'Donnez la liste des personnes, des lieux et des termes dont vous savez qu’ils viendront. Ce sont des indices : un modèle n’écrit un nom que s’il l’entend.'
			],
			[
				'Les longs enregistrements',
				'Coupés aux pauses, lus en plusieurs parties, puis réunis en une seule transcription.'
			],
			[
				'Son et vidéo',
				`MP3, M4A, WAV, MP4, MOV et d’autres. Ou le lien d’une <a href="${guide('transcribe')}">vidéo YouTube</a> publique.`
			],
			[
				'Déjà transcrits',
				`Un fichier de sous-titres (SRT ou WebVTT) peut être <a href="${guide('transcribe', 'importer-une-transcription')}">importé</a> avec son horodatage, sans modèle et sans frais.`
			],
			['En anglais', 'La même transcription, traduite en anglais à l’écoute, si vous le demandez.'],
			[
				'Fichiers',
				'Word et texte pour lire, SRT et WebVTT pour sous-titrer, tableaux pour compter.'
			]
		]
	},

	analysis: {
		heading: 'Des thèmes, avec les mots sur lesquels ils reposent',
		lede: 'Dites sur quoi porte votre recherche, et donnez vos propres thèmes ou votre guide d’entretien si vous en avez un. Le modèle propose. Kalamu cherche ensuite chaque citation dans la transcription, et écarte celles dont les mots n’y sont pas.',
		theme: 'Ce que propose le modèle',
		origin: ['D’où vient le thème :', 'votre guide d’entretien'],
		quotations: 'Ce qui a été dit',
		listen: (time: string) => `L’écouter, à partir de ${time}`,
		caption: `Un thème du même entretien, tel que l’a donné l’analyse de Kalamu. Vous pouvez modifier un thème, ajouter une citation ou en retirer une : <a href="${guide('review', 'verifier-une-analyse')}">vérifier une analyse</a>.`,
		approaches: 'Six façons de lire un entretien',
		counter:
			'Avec chacune, vous pouvez demander une contre-lecture : les tensions, les contre-exemples et les silences, face à chaque thème.'
	},

	pseudonyms: {
		heading: 'Des noms remplacés dans la copie que vous partagez',
		lede: 'Un comité d’éthique, un dépôt d’archives ou une revue peut demander des transcriptions sans les noms. Kalamu les remplace selon une règle, sur votre ordinateur, et vous montre chaque endroit où il l’a fait.',
		transcript: 'Votre transcription',
		copy: 'La copie que vous partagez',
		table: 'La table que vous gardez à part',
		replacements: { person: 'Personne 1', organisation: 'Organisation 1', place: 'Lieu 1' },
		caption: `En bleu, les noms que Kalamu a remplacés. En jaune, marqué à la main ici, ce qui peut encore dire à un lecteur qui parle. Une copie pseudonymisée n’est pas anonyme : <b>Vérifier les identifiants indirects…</b> demande à un modèle de chercher ces détails. <a href="${guide('dictionary', 'pseudonymes')}">Comment fonctionnent les pseudonymes</a>.`
	},

	themes: {
		heading: 'D’un entretien à l’autre',
		screenshot:
			'L’écran Thèmes : un tableau avec une ligne par thème et une colonne par entretien, et les thèmes du guide que certains entretiens n’abordent pas',
		points: [
			[
				'Un seul tableau',
				'Chaque thème face à chaque entretien, avec ses citations. Un entretien muet sur l’un de vos thèmes est signalé aussi.'
			],
			[
				'La synthèse d’un thème',
				'Rédigée à partir de ses seules citations, chaque phrase vérifiée face aux passages qu’elle cite.'
			],
			[
				'Le prochain entretien',
				'Ce que vos entretiens couvrent déjà, ce qu’ils laissent de côté, et des questions pour aller plus loin.'
			],
			[
				'Vos mémos',
				'Gardés à côté d’un document, d’un thème ou d’une citation. Ils ne sont envoyés à aucun modèle.'
			],
			[
				'NVivo, MAXQDA, ATLAS.ti',
				`Poursuivez-y le codage, à partir d’un <a href="${guide('export', 'pour-nvivo-maxqda-ou-atlasti')}">projet REFI-QDA</a>. Cet export est récent et n’a pas encore été essayé dans chaque logiciel.`
			]
		]
	},

	models: {
		heading: 'Par quel modèle commencer',
		lede: 'Si votre formulaire de consentement dit que l’enregistrement reste chez vous, choisissez dans la première ligne. Pour l’analyse qui suit, un modèle de langue comme Gemma peut aussi fonctionner sur votre ordinateur ; il est moins bon que les grands modèles en ligne, vérifiez donc d’abord un échantillon.',
		cases: [
			{
				for: 'L’enregistrement ne doit pas quitter votre ordinateur',
				models: [
					[
						'whisper-large-v3-turbo',
						'La plupart des enregistrements, dans la plupart des langues. 574 Mo.'
					],
					[
						'cohere-transcribe-2',
						'Quatorze langues, dont l’arabe, le français et l’allemand : le plus précis hors ligne dans celles-ci. 1,4 Go.'
					],
					[
						'gigaam-multilingual-v2',
						'Les langues d’Asie centrale et du Caucase, et le russe. 828 Mo.'
					],
					[
						'omnilingual-asr-1b',
						'Le mooré, le dioula, le fon, le haoussa, le yoruba, le wolof et bien d’autres langues : un brouillon à corriger, sans ponctuation. 1,0 Go.'
					]
				]
			},
			{
				for: 'Plusieurs voix, de longs enregistrements',
				models: [
					[
						'voxtral-small-transcribe-3-1',
						'Celui que Kalamu recommande en ligne : précis, avec les locuteurs et les temps.'
					],
					[
						'gemini-transcribe-1',
						'Les locuteurs et le temps de chaque mot, dans de nombreuses langues.'
					]
				]
			},
			{
				for: 'Deux langues dans une même conversation',
				models: [
					[
						'gpt-transcribe',
						'Bon quand les langues se mêlent, mais il ne donne ni les locuteurs ni les temps.'
					]
				]
			}
		],
		free: 'gratuit',
		note: (date: string) =>
			`Prix d’une heure d’enregistrement, en dollars américains, estimé comme Kalamu le fait avant un traitement, d’après les prix publiés le ${date}. <a href="${guide('offline')}">Ce qui fonctionne hors ligne</a>, et <a href="${guide('projects', 'garder-un-projet-sur-cet-ordinateur')}">comment garder tout un projet sur votre ordinateur</a>.`
	},

	wrong: {
		heading: 'Où faire attention',
		points: [
			[
				'Les noms',
				'Un modèle écrit la graphie qu’il connaît le mieux. Donnez-lui les vôtres avant, et vérifiez-les après.'
			],
			[
				'Les voix qui se recouvrent',
				'Quand deux personnes parlent en même temps, ou loin du micro, une prise de parole peut aller à la mauvaise personne. Réécoutez ces passages.'
			],
			[
				'D’une partie à l’autre',
				'Dans un long enregistrement lu en plusieurs parties, la même voix peut changer d’étiquette. Vérifiez là où les parties se rejoignent.'
			],
			[
				'Des thèmes qui tombent trop bien',
				'Un modèle trouve ce qu’on lui demande de trouver. Demandez une contre-lecture, et regardez ceux de vos thèmes qu’il dit absents.'
			]
		]
	},

	guide: 'Dans le guide'
});
