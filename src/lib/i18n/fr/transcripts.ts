// The French interface: transcripts imported from subtitle files (SRT, WebVTT), and the
// recordings they were made of, the same keys as `../en/transcripts.ts`. Assembled with the other
// parts in `index.ts`.

import type { Messages } from '../en/index.js';

const subtitles = (n: number) => (n === 1 ? '1 sous-titre' : `${n} sous-titres`);
/** What is true of one subtitle, or of several. */
const of = (one: string, many: string) => (n: number) => `${subtitles(n)} ${n === 1 ? one : many}`;

export const transcripts: Messages['transcripts'] = {
	open: 'Importer une transcription…',
	openHint:
		'Un fichier de sous-titres (SRT, WebVTT) qui contient une transcription avec ses minutages. Aucun modèle ne le lit et rien n’est envoyé.',
	title: 'Importer des transcriptions',
	lede: 'Un fichier de sous-titres (SRT ou WebVTT) devient un traitement terminé, à corriger, traduire, analyser et exporter comme les autres. Aucun modèle ne le lit, rien n’est envoyé, et votre fichier n’est pas modifié.',
	choose: 'Choisir des fichiers de sous-titres…',
	more: 'Ajouter des fichiers…',
	drop: 'Ou déposez-les sur cette fenêtre.',
	dropHere: 'Déposez-les ici pour les importer',
	noneFound: 'Aucun de ces fichiers n’est un fichier de sous-titres (SRT ou WebVTT).',
	looking: 'Lecture des fichiers…',
	takeOut: (file: string) => `Retirer ${file}`,
	formats: { srt: 'SRT', vtt: 'WebVTT' },
	holds: (cues: number, from: string, to: string) => `${subtitles(cues)}, de ${from} à ${to}`,
	first: 'Les premiers sous-titres',
	last: 'Les derniers',

	speakers: 'Locuteurs',
	voices: (names: string) => `Nommés par le fichier : ${names}.`,
	name: (name: string, n: number) => `${name} (${n})`,
	namesHint:
		'Noms écrits avant les paroles. Décochez celui qui n’est pas un locuteur : il reste parmi les paroles.',

	recording: 'Enregistrement',
	noRecording:
		'Aucun. Avec un enregistrement, chaque ligne s’écoute pendant la vérification. Il reste où il est, n’est pas envoyé, et peut être associé plus tard.',
	beside: 'Trouvé à côté du fichier.',
	liesBeside: (recording: string) => `${recording} se trouve à côté du fichier.`,
	pair: 'Associer un enregistrement…',
	pairThis: 'L’associer quand même',
	pairOther: 'En choisir un autre…',
	unpair: 'Retirer',
	pairFor: (file: string) => `Associer un enregistrement à ${file}…`,
	pairOtherFor: (file: string) => `Choisir un autre enregistrement pour ${file}…`,
	unpairFor: (recording: string, file: string) => `Retirer ${recording} de ${file}`,
	paired: (recording: string) => `${recording} est associé.`,
	unpaired: 'L’enregistrement n’est plus associé. Son fichier n’a pas été touché.',
	doubts: {
		ends_before: (recording: string, subtitles: string) =>
			`Il finit à ${recording}, avant le dernier sous-titre (${subtitles}) : c’est peut-être l’enregistrement d’une autre transcription.`,
		goes_on: (recording: string, subtitles: string) =>
			`Il continue jusqu’à ${recording}, longtemps après le dernier sous-titre (${subtitles}) : c’est peut-être l’enregistrement d’une autre transcription.`,
		unmeasured:
			'Kalamu n’a pas pu en mesurer la durée : il n’a donc pas été comparé aux sous-titres.'
	},

	notes: {
		overlap: of(
			'commence avant la fin d’un autre. Il garde ses minutages.',
			'commencent avant la fin d’un autre. Chacun garde ses minutages.'
		),
		out_of_order: of(
			'commence avant celui qui le précède. L’ordre du fichier est gardé.',
			'commencent avant celui qui les précède. L’ordre du fichier est gardé.'
		),
		no_length: of('finit au moment où il commence.', 'finissent au moment où ils commencent.'),
		no_words: of(
			'ne contient aucune parole et est laissé de côté.',
			'ne contiennent aucune parole et sont laissés de côté.'
		),
		empty_line: of(
			'a des paroles après une ligne vide. Elles sont gardées avec lui.',
			'ont des paroles après une ligne vide. Elles sont gardées avec eux.'
		),
		several_voices: of(
			'fait parler plusieurs personnes. Leurs noms restent parmi les paroles.',
			'font parler plusieurs personnes. Leurs noms restent parmi les paroles.'
		),
		formatting: of(
			'a des italiques, des couleurs ou un minutage par mot, qui ne sont pas gardés.',
			'ont des italiques, des couleurs ou un minutage par mot, qui ne sont pas gardés.'
		),
		position: of(
			'indique sa place à l’écran, qui n’est pas gardée.',
			'indiquent leur place à l’écran, qui n’est pas gardée.'
		),
		comments: (n: number) =>
			n === 1
				? '1 commentaire ou ligne hors sous-titre n’est pas gardé.'
				: `${n} commentaires ou lignes hors sous-titre ne sont pas gardés.`,
		styles: (n: number) =>
			n === 1 ? '1 style ou zone n’est pas gardé.' : `${n} styles ou zones ne sont pas gardés.`,
		short_fraction: of(
			'a un minutage avec un ou deux chiffres après la virgule, lus comme des dixièmes ou des centièmes de seconde.',
			'ont un minutage avec un ou deux chiffres après la virgule, lus comme des dixièmes ou des centièmes de seconde.'
		),
		rolling: of(
			'commence par les mots qui finissent le précédent. Ces mots y sont deux fois.',
			'commencent par les mots qui finissent le précédent, comme dans les sous-titres faits pendant l’écoute. Ces mots y sont plusieurs fois.'
		)
	},
	place: (number: number, at: string) => `n° ${number} (${at})`,
	places: (named: string[], more: number) =>
		more > 0
			? `Voir ${named.join(', ')} et ${more} ${more === 1 ? 'autre' : 'autres'}.`
			: `Voir ${named.join(', ')}.`,

	cannot: 'Ce fichier ne peut pas être importé',
	faults: {
		no_cues:
			'Aucune de ses lignes ne donne le minutage d’un sous-titre, écrit comme 00:00:01,000 --> 00:00:04,000. C’est peut-être un fichier d’une autre sorte.',
		times: 'son minutage est illisible',
		ends_before: 'il finit avant de commencer',
		no_times: 'il n’y a pas de minutage sous son numéro'
	},
	faultAt: (number: number, line: number) => `Sous-titre ${number}, ligne ${line} du fichier`,
	moreFaults: (n: number) => (n === 1 ? 'Et 1 autre.' : `Et ${n} autres.`),
	mend: 'Corrigez le fichier dans un éditeur de texte, puis ajoutez-le de nouveau.',

	languages: 'Langues parlées (facultatif)',
	languagesHint:
		'Notées avec la transcription, et dites au modèle à qui vous demanderiez de corriger un passage.',
	jobName: 'Nom du traitement',
	import: (n: number) => (n > 1 ? `Importer ${n} transcriptions` : 'Importer la transcription'),
	importing: 'Importation…',
	leftOut: (n: number) =>
		n === 1
			? 'Le fichier illisible est laissé de côté.'
			: `Les ${n} fichiers illisibles sont laissés de côté.`,
	imported: (n: number) => (n === 1 ? 'Transcription importée.' : `${n} transcriptions importées.`),

	setAside: (n: number) =>
		n === 1
			? '1 fichier de sous-titres n’a pas été ajouté : il contient déjà une transcription.'
			: `${n} fichiers de sous-titres n’ont pas été ajoutés : ils contiennent déjà une transcription.`,
	setAsideHint:
		'Importez-le d’abord. Son texte peut ensuite être corrigé, traduit ou analysé, depuis sa page, avec Utiliser ce texte dans un nouveau traitement.',
	importThem: (n: number) =>
		n === 1 ? 'Importer la transcription…' : 'Importer les transcriptions…',
	see: 'L’ouvrir',

	format: 'Format d’origine',
	noModel: 'aucun modèle',
	byNoModel: 'Importée d’un fichier de sous-titres ; aucun modèle ne l’a lue.',
	export: 'Exporter la transcription',
	useItsText:
		'Un fichier de sous-titres contient déjà son texte. Ouvrez le document, puis choisissez Utiliser ce texte dans un nouveau traitement.',

	noneHere: 'Aucun enregistrement ne lui est associé.',
	linesHint: 'Choisissez une ligne pour retrouver ses paroles dans le texte.',
	asImported: 'Telle qu’importée',
	backToImported: 'Revenir au texte importé',
	editHint:
		'Chaque paragraphe est un sous-titre et garde son minutage. Laissez une ligne vide entre eux, et aucune à l’intérieur.',
	speakersHint:
		'Donnez aux locuteurs les noms que vous voulez. Ils remplacent ceux du fichier ici et dans chaque fichier écrit ; votre fichier de sous-titres n’est pas modifié.',
	saved: 'Enregistré.',
	namesSaved: 'Noms enregistrés.',
	editLinesHint:
		'Chaque paragraphe est une ligne de la transcription et garde son minutage. Laissez une ligne vide entre eux, et aucune à l’intérieur.',
	timesJustLost:
		'Enregistré, mais le minutage de ses lignes est perdu. La note au-dessus du texte dit pourquoi.',
	timesLost: (paragraphs: number, subtitles: number) =>
		`Cette partie a ${paragraphs === 1 ? '1 paragraphe' : `${paragraphs} paragraphes`} pour ${subtitles === 1 ? '1 sous-titre' : `${subtitles} sous-titres`} : le minutage de ses paroles est perdu, et elle ne peut pas être écrite en sous-titres. Laissez une ligne vide entre les sous-titres, et aucune à l’intérieur d’un sous-titre.`,
	linesLost: (paragraphs: number, lines: number) =>
		`Cette partie a ${paragraphs === 1 ? '1 paragraphe' : `${paragraphs} paragraphes`} pour ${lines === 1 ? '1 ligne' : `${lines} lignes`} de la transcription : le minutage de ses paroles est perdu, et elle ne peut pas être écrite en sous-titres. Laissez une ligne vide entre les lignes, et aucune à l’intérieur d’une ligne.`,
	writtenAnew:
		'Il reste trop peu de mots du modèle dans cette partie pour savoir quand les autres sont dits : son minutage est perdu, et elle ne peut pas être écrite en sous-titres. Commencez chaque paragraphe par son heure, comptée depuis le début de la partie, comme dans [00:01:30].'
};
