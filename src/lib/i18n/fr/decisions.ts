// The French interface: a quick decision in New job (its question set and level of detail)
// and its answers on the job's page. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const decisions: Messages['decisions'] = {
	setTitle: 'Jeu de questions',
	setHint:
		'Les questions posées à chaque fichier. Le modèle répond à chacune et dit à quel point il en est sûr.',
	setOption: (name: string, count: string) => `${name} (${count})`,
	noSet:
		'Un jeu de questions est une courte liste de questions fermées, par exemple « Cette page est-elle manuscrite ? », enregistrée sous un nom. Créez-en un dans Prompts › Jeux de questions, puis revenez ici.',
	makeSet: 'Créer un jeu de questions',
	changeSets: 'Créer ou modifier des jeux de questions',
	modelOne: (name: string) => `Réponses données par ${name}.`,
	moreOptions: 'Plus d’options',
	detailTitle: 'Niveau de détail',
	detailHint: {
		pages:
			'La finesse avec laquelle chaque image ou page de PDF est lue. Un niveau plus élevé lit les petits détails et coûte plus cher.',
		videos:
			'La finesse avec laquelle l’image de la vidéo est lue, une fois par seconde. Bas et moyen reviennent au même pour une vidéo. Élevé distingue les petits caractères à l’écran et coûte environ trois fois plus.',
		both: 'La finesse avec laquelle chaque image, page de PDF et seconde de vidéo est lue. Un niveau plus élevé lit les petits détails et coûte plus cher ; pour une vidéo, bas et moyen reviennent au même.'
	},
	details: {
		low: 'Bas',
		medium: 'Moyen (habituel)',
		high: 'Élevé'
	},
	chooseSet: 'Choisissez un jeu de questions avant de lancer.',

	title: 'Réponses',
	about:
		'Chaque réponse indique à quel point le modèle en est sûr, de 0 à 1. C’est l’avis du modèle, pas une certitude. Pour un fichier de plusieurs pages, un oui ou non montre la page qui a le plus de chances de dire oui : ce n’est pas une probabilité pour le fichier entier.',
	file: 'Fichier',
	sortBy: (column: string) => `Trier par ${column}`,
	yes: 'Oui',
	no: 'Non',
	meanLevel: (mean: string) => `niveau moyen ${mean}`,
	notAnswered: 'Pas encore de réponse',
	page: (n: number) => `page ${n}`,
	pageHalf: (n: number, half: string) => `page ${n} (${half})`,
	halves: { left: 'gauche', right: 'droite' },
	passage: (n: number) => `passage ${n}`,
	chapter: (n: number, title: string | null) =>
		title ? `chapitre ${n} (${title})` : `chapitre ${n}`,
	whole: 'fichier entier',
	standing: {
		read: 'Répondu',
		waiting: 'Pas encore lu',
		failed: 'Échec',
		blocked: 'Refusé par le fournisseur'
	},
	blockedCount: (n: number) =>
		n === 1 ? '1 page refusée par le fournisseur' : `${n} pages refusées par le fournisseur`,
	failedCount: (n: number) => (n === 1 ? '1 page en échec' : `${n} pages en échec`),
	show: (file: string) => `Afficher chaque page de ${file}`,
	hide: (file: string) => `Masquer les pages de ${file}`,
	pieces: (file: string) => `Chaque page de ${file}`,
	piece: 'Page',
	setupOf: (label: string) => `Réponses de ${label}`,
	none: 'Pas encore de réponse.',
	exportTitle: 'Exporter les réponses',

	lookTitle: 'Afficher les réponses',
	looks: {
		table: { label: 'Tableau', hint: 'Une ligne par fichier, chaque réponse dans sa colonne.' },
		sort: {
			label: 'Trier et décider',
			hint: 'Triez les fichiers selon une ou plusieurs questions, puis gardez ou écartez-en beaucoup d’un coup.'
		}
	},
	sortTitle: 'Trier et décider',
	sortSetup: 'Réponses de',
	sortQuestion: 'Trier selon',
	sortOption: 'Option',
	sortAnswer: 'Réponse',
	sortHelp:
		'Les fichiers au seuil du haut ou au-dessus sont gardés, ceux sous le seuil du bas sont écartés, et ceux entre les deux restent à vérifier par vous. Déplacer un seuil ne change que ces nombres, tant que vous n’appliquez pas. Chaque probabilité est l’avis du modèle, pas une certitude.',
	sortHelpScale:
		'Pour une échelle, les seuils sont des niveaux moyens, à partir de 1 (le premier niveau). Les fichiers au seuil du haut ou au-dessus sont gardés, ceux sous le seuil du bas sont écartés, et ceux entre les deux restent à vérifier par vous. Chaque probabilité est l’avis du modèle, pas une certitude.',
	sortHelpSeveral:
		'Chaque question a ses propres seuils. Elle garde les fichiers au seuil du haut ou au-dessus, écarte ceux sous le seuil du bas, et laisse ceux entre les deux à vérifier par vous. Déplacer un seuil ne change que ces nombres, tant que vous n’appliquez pas. Chaque probabilité est l’avis du modèle, pas une certitude.',
	scaleNote:
		'Pour une échelle, les seuils sont des niveaux moyens, à partir de 1 (le premier niveau).',
	anotherQuestion: 'Trier aussi selon une autre question',
	questionNumber: (n: number) => `Question ${n}`,
	remove: 'Retirer',
	removeQuestion: (n: number) => `Retirer la question ${n}`,
	alone: 'Cette question seule',
	togetherTitle: 'Garder un fichier quand',
	together: {
		every: 'toutes les questions le gardent',
		any: 'au moins une question le garde'
	},
	togetherHelp: {
		every: 'Un fichier est écarté dès qu’une question l’écarte. Le reste est à vérifier par vous.',
		any: 'Un fichier n’est écarté que si toutes les questions l’écartent. Le reste est à vérifier par vous.'
	},
	keepAt: 'Garder à partir de',
	setAsideBelow: 'Écarter en dessous de',
	thresholds: 'Seuils',
	counts: (kept: string, check: string, aside: string) =>
		`Gardés : ${kept} · À vérifier : ${check} · Écartés : ${aside}`,
	groups: { kept: 'Gardé', check: 'À vérifier', set_aside: 'Écarté' },
	why: {
		uncertain: 'Entre les deux seuils',
		no_answer: 'Pas de réponse',
		unread: 'Des pages non lues'
	},
	filterTitle: 'Afficher',
	filters: {
		all: 'Tous les fichiers',
		check: 'Seulement à vérifier',
		kept: 'Seulement gardés',
		set_aside: 'Seulement écartés'
	},
	files: 'Fichiers, du plus probable au moins probable',
	none_in_group: 'Aucun fichier ici avec ces seuils.',
	valueYes: (p: string) => `Oui : ${p}`,
	valueNo: (p: string) => `Non : ${p}`,
	valueOption: (option: string, p: string) => `${option} : ${p}`,
	valueLevel: (mean: string) => `Niveau moyen ${mean}`,
	valueNone: 'Pas de réponse',
	valueNumbered: (n: number, value: string) => `${n}. ${value}`,
	decisionNow: {
		keep: 'Gardé',
		set_aside: 'Écarté',
		both: 'Gardé et écarté : choisissez'
	},
	byHand: 'à la main',
	keep: 'Garder',
	setAside: 'Écarter',
	keepThis: (file: string) => `Garder ${file}`,
	setAsideThis: (file: string) => `Écarter ${file}`,
	showPages: (file: string) => `Pages et probabilités de ${file}`,
	pagesButton: 'Pages',
	textFile: 'Fichier texte',
	noProject:
		'Pour garder et écarter, les fichiers doivent être dans un projet. Ajoutez ce traitement à un projet depuis la page du projet (Ajouter un traitement existant) ; les nombres affichés ici restent à vous en attendant.',
	inProjects: (names: string) => `Les décisions vont aux documents de ${names}.`,
	continueIn: (name: string) => `Continuer avec les documents gardés dans « ${name} »`,
	modelsMixed: (models: string) =>
		`Ces réponses viennent de plus d’un modèle exact (${models}). Un seuil choisi pour l’un ne vaut pas pour l’autre.`,
	check: {
		open: 'Vérifier les seuils sur un échantillon…',
		close: 'Revenir à tous les fichiers',
		title: 'Vérifier les seuils sur un échantillon',
		help: 'Décidez vous-même de quelques fichiers, et voyez combien les seuils en classent bien. Les fichiers sont pris à intervalles réguliers, de la réponse la plus basse à la plus haute, et montrés sans la réponse du modèle pour qu’elle ne vous influence pas. Rien n’est envoyé.',
		together: {
			every: 'Ne gardez un fichier que si toutes les questions devraient le garder.',
			any: 'Gardez un fichier si au moins une question devrait le garder.'
		},
		size: 'Fichiers à décider',
		files: (n: number) => (n <= 1 ? `${n} fichier` : `${n} fichiers`),
		mostWrong: 'Part d’erreurs acceptée, au plus',
		decided: (decided: string, sampled: string, from: string) =>
			`${decided} sur ${sampled} décidés, pris parmi ${from}.`,
		keptAt: (at: string) => `Gardés, à partir de ${at}`,
		setAsideAt: (at: string) => `Écartés, en dessous de ${at}`,
		between: 'À vérifier',
		side: (of: string, wrong: number, most: string) =>
			`${wrong === 0 ? 'Aucune erreur' : wrong === 1 ? '1 erreur' : `${wrong} erreurs`} sur ${of} ; parmi tous vos fichiers, sans doute pas plus de ${most} (confiance de 95 %)`,
		sideNone: 'Aucun fichier de l’échantillon',
		suggested: (keepAt: string, below: string, wrong: number, check: number) =>
			`Gardez à partir de ${keepAt} et écartez en dessous de ${below} : sur cet échantillon, ${wrong <= 1 ? `${wrong} erreur` : `${wrong} erreurs`} et ${check} à vérifier, le moins possible pour la part que vous acceptez.`,
		suggestedSeveral: (thresholds: string, wrong: number, check: number) =>
			`Proposés ensemble (${thresholds}) : sur cet échantillon, ${wrong <= 1 ? `${wrong} erreur` : `${wrong} erreurs`} et ${check} à vérifier, le moins possible pour la part que vous acceptez.`,
		suggestedOne: (n: number, label: string, keepAt: string, below: string) =>
			`${n}. ${label} : garder à partir de ${keepAt}, écarter en dessous de ${below}`,
		use: 'Utiliser ces seuils',
		noneSuggested:
			'Pas encore de seuils à proposer : décidez de fichiers des deux sortes, ou acceptez une part d’erreurs plus grande.',
		table: 'Tous les seuils',
		threshold: 'Seuil',
		aboveRight: 'Au seuil ou au-dessus, justes',
		aboveWrong: 'Au seuil ou au-dessus, faux',
		belowRight: 'En dessous, justes',
		belowWrong: 'En dessous, faux',
		list: 'Fichiers de l’échantillon',
		colleague: {
			title: 'Comparer avec un collègue',
			help: 'Exportez l’échantillon en CSV vierge pour qu’une seconde personne décide sans voir les réponses du modèle ni les vôtres, ou exportez vos propres décisions. Chargez son fichier ici pour mesurer l’accord (κ de Cohen) et voir les désaccords. Rien n’est envoyé.',
			exportBlank: 'Exporter l’échantillon vierge…',
			exportMine: 'Exporter mes décisions…',
			compare: 'Comparer avec le fichier d’un collègue…',
			clear: 'Effacer',
			exportedBlank: (n: number, file: string) =>
				`${n <= 1 ? `${n} fichier` : `${n} fichiers`} de l’échantillon (vierge) écrit${n <= 1 ? '' : 's'} dans ${file}.`,
			exportedMine: (n: number, file: string) =>
				`${n <= 1 ? `${n} fichier` : `${n} fichiers`} de l’échantillon avec vos décisions écrit${n <= 1 ? '' : 's'} dans ${file}.`,
			loaded: (file: string) => `Comparé avec ${file}`,
			noneBoth: (onlyFirst: number, onlySecond: number) =>
				`Aucun fichier de l’échantillon n’a été décidé par les deux personnes (${onlyFirst} seulement par vous, ${onlySecond} seulement dans le fichier).`,
			summary: (both: string, sampled: string, pct: string, same: string, kappa: string | null) =>
				kappa
					? `${both} sur ${sampled} décidés par les deux : ${pct} d’accord (${same} sur ${both}), κ de Cohen = ${kappa}.`
					: `${both} sur ${sampled} décidés par les deux : ${pct} d’accord (${same} sur ${both}).`,
			breakdown: (kept: string, aside: string, disagreed: string) =>
				`Gardés par les deux : ${kept} · Écartés par les deux : ${aside} · Désaccords : ${disagreed}`,
			oneOnly: (onlyFirst: number, onlySecond: number) =>
				`Décidés par une seule personne : ${onlyFirst} par vous, ${onlySecond} dans le fichier du collègue.`,
			unmatched: (n: number) =>
				n === 1
					? '1 ligne du fichier ne correspond à aucun fichier de cet échantillon.'
					: `${n} lignes du fichier ne correspondent à aucun fichier de cet échantillon.`,
			disagreementsTitle: 'Désaccords',
			disagreement: (you: string, colleague: string) => `Vous : ${you} · Collègue : ${colleague}`,
			onlyDisagreements: 'Afficher seulement les désaccords'
		}
	},
	apply: 'Appliquer…',
	applyTitle: 'Garder et écarter ces documents ?',
	applyBody: (kept: number, aside: number, names: string, count: (n: number) => string) =>
		`Dans ${names}, ${kept === 1 ? '1 document recevra' : `${count(kept)} documents recevront`} l’étiquette Gardé et ${aside === 1 ? '1 l’étiquette' : `${count(aside)} l’étiquette`} Écarté. Les fichiers à vérifier gardent la décision qu’ils ont.`,
	applyAfter:
		'Vous pourrez changer chacune de ces étiquettes ensuite, sur la page du projet. Rien n’est envoyé : les réponses sont déjà sur cet ordinateur. Ce que vous avez décidé est gardé comme mémo sur ce traitement dans le projet.',
	overwriteByHand: 'Remplacer aussi les décisions que j’ai prises à la main',
	clearCheck: 'Retirer Gardé ou Écarté des fichiers à vérifier',
	applyConfirm: 'Appliquer',
	cancel: 'Annuler',
	applied: (kept: number, aside: number, left: number) =>
		`${kept} gardés et ${aside} écartés.` +
		(left === 1
			? ' Une décision prise à la main est restée telle quelle.'
			: left > 1
				? ` ${left} décisions prises à la main sont restées telles quelles.`
				: ''),

	review: {
		paneLabel: 'Réponses de la décision rapide',
		pieceAnswers: (piece: string) => `Réponses (${piece})`,
		wholeDocument: 'Document entier',
		goToPiece: (piece: string) => `Aller à ${piece}`,
		comparing: (n: number) => `${n} modèles comparés`,
		openTable: 'Tableau des réponses',
		inProject: (names: string) => `Décision dans ${names}`,
		detail: (level: string) => `Détail : ${level}`,
		estimateNote: 'Les probabilités sont l’avis du modèle, pas une certitude.',
		noAnswers: 'Pas encore de réponse de décision rapide pour ce document.'
	}
};
