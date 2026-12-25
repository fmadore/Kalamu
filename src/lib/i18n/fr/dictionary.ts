// The French interface: a project’s dictionary and its pseudonyms. Assembled with the other parts
// in `index.ts`.

import type { Messages } from '../en/index.js';

export const dictionary: Messages['dictionary'] = {
	title: 'Dictionnaire',
	lede: 'Les noms et les termes relevés par vos analyses, champ par champ. Rassemblez les graphies d’une même personne, d’un même lieu ou d’un même terme en une entrée, sous le libellé que vous retenez. Les réponses des analyses restent telles que les modèles les ont données.',
	coverage: (read: number, total: number) =>
		`Relevés dans les analyses de ${read} ${read <= 1 ? 'document' : 'documents'} sur ${total}.`,
	empty:
		'Aucune analyse de ces documents ne relève encore de noms. Lancez sur les documents du projet une analyse comportant un champ de type liste, comme « Personnes, lieux et organisations ».',
	field: 'Champ',
	fieldCount: (label: string, rows: number, toReview: number) =>
		`${label} (${rows}${toReview > 0 ? `, ${toReview} à vérifier` : ''})`,
	scope: 'Documents',
	wholeProject: 'Tout le projet',
	search: 'Chercher un nom',
	show: 'Afficher',
	filter: {
		all: 'Tout',
		to_review: 'À vérifier',
		similar: 'Variantes possibles',
		reviewed: 'Vérifiés',
		unseen: 'Plus relevés'
	},
	noMatch: 'Aucun résultat.',
	columnLabel: 'Entrée',
	columnDocuments: 'Documents',
	columnAgreement: 'Relevé par',
	columnStatus: 'Statut',
	agreement: (listed: number, read: number) =>
		`${listed} ${listed <= 1 ? 'résultat' : 'résultats'} sur ${read}`,
	agreementHint:
		'Combien des résultats qui ont lu ces documents l’ont relevé. Deux modèles qui relèvent un nom, c’est un accord, pas une seconde mention.',
	reviewed: 'Vérifiée',
	toReview: 'À vérifier',
	unseen: 'Plus relevée',
	unseenHint:
		'Aucune de ses formes n’est plus relevée par les analyses : un traitement a été supprimé, ou ses réponses corrigées. L’entrée est conservée.',
	similar: 'Peut-être identique à',
	similarHint:
		'Graphies semblables une fois écartés les majuscules, les accents, la ponctuation et l’ordre des mots. Vous seul décidez s’il s’agit d’une même entrée.',
	selectSimilar: 'Les sélectionner ensemble',
	apart: 'Distincte de',
	withdraw: (label: string) => `Ne plus garder distincte de ${label}`,
	selected: (n: number) => (n <= 1 ? `${n} sélectionnée` : `${n} sélectionnées`),
	clearSelection: 'Désélectionner',
	selectAll: 'Sélectionner tout ce qui est affiché',
	select: (label: string) => `Sélectionner ${label}`,
	merge: 'Fusionner en une entrée',
	mergeLabel: 'Libellé de l’entrée',
	mergeConfirm: 'Fusionner',
	markReviewed: 'Marquer comme vérifiée',
	markToReview: 'Marquer à vérifier',
	keepApart: 'Garder distinctes',
	keepApartHint: 'Deux personnes, lieux ou termes différents, si semblables qu’ils paraissent.',
	details: (label: string) => `Détails de ${label}`,
	forms: 'Formes relevées',
	formDocuments: (n: number) => (n === 1 ? '1 document' : `${n} documents`),
	takeOut: (form: string) => `Retirer « ${form} » de cette entrée`,
	rename: 'Renommer',
	label: 'Libellé',
	save: 'Enregistrer',
	cancel: 'Annuler',
	/** The translation wanted for an entry, for a translation's glossary (#167). */
	translations: {
		title: 'Traductions',
		language: 'Langue',
		field: 'Traduction',
		save: 'Enregistrer la traduction',
		hint: 'Pour le glossaire d’une traduction lancée depuis ce projet.',
		remove: (language: string) => `Retirer la traduction (${language})`
	},
	evidence: 'Où elle a été relevée',
	/** A spelling the researcher wrote in a corrected answer, not the model. */
	byHand: 'ajoutée ou renommée par vous',
	noEvidence: 'Aucun résultat ne la relève plus.',
	openReview: 'Ouvrir la relecture',
	export: 'Exporter',
	exported:
		'Le dictionnaire a été enregistré en JSON, avec à côté toutes les formes relevées, en tableur Excel et en CSV.',
	fileName: (project: string) => `Dictionnaire ${project}`,
	proposals: {
		title: 'Regroupements proposés',
		ask: 'Demander à un modèle de proposer des regroupements',
		plan: (field: string, rows: number, groups: number) =>
			groups === 1
				? `Les ${rows} lignes de ${field} sont envoyées en une seule requête, avec leurs graphies, les titres de trois documents au plus qui nomment chacune, et les paires que vous avez gardées distinctes.`
				: `Les ${rows} lignes de ${field} sont trop nombreuses pour une seule requête : elles sont envoyées en ${groups} requêtes. D’abord par ordre alphabétique sans tenir compte des accents, environ 100 000 tokens à la fois, chaque requête partageant un dixième de ses lignes avec la suivante. Ensuite, pour que les noms éloignés dans l’alphabet soient aussi comparés, les lignes qui partagent un mot ou des initiales, ou qui se prononcent de la même façon, comme « Ouédraogo, Moussa » et « Moussa Ouédraogo ». Chaque ligne part avec ses graphies, les titres de trois documents au plus qui la nomment, et les paires que vous avez gardées distinctes.`,
		prompt: 'Voir ou modifier le prompt',
		sends: (provider: string) =>
			`Envoyé à ${provider} avec votre clé, sous la forme d’un traitement d’analyse à part : son coût et ses réponses figurent dans Traitements. Rien n’est fusionné avant que vous l’acceptiez.`,
		sendsHere: (provider: string) =>
			`Lu sur cet ordinateur par ${provider}, sous la forme d’un traitement d’analyse à part : ses réponses figurent dans Traitements. Rien n’est envoyé, et rien n’est fusionné avant que vous l’acceptiez.`,
		noKey: (provider: string) => `Ajoutez d’abord une clé pour ${provider} dans Paramètres.`,
		economy: 'Mode économique : moitié prix, réponse dans la journée',
		cost: (usd: string) => `Environ ${usd}.`,
		costHere: 'Rien à payer, sur cet ordinateur.',
		costUnknown: 'Le coût n’a pas pu être estimé.',
		start: 'Envoyer',
		jobName: (field: string) => `Dictionnaire : regroupements dans ${field}`,
		request: (status: string, answered: number, groups: number, open: number, date: string) =>
			`Demandé le ${date} : ${status.toLowerCase()}, ${answered} ${answered <= 1 ? 'groupe traité' : 'groupes traités'} sur ${groups}, ${open <= 1 ? `${open} proposition en attente` : `${open} propositions en attente`}.`,
		unknown: (n: number) =>
			n === 1
				? '1 renvoi à une ligne inconnue, écarté'
				: `${n} renvois à des lignes inconnues, écartés`,
		openJob: 'Ouvrir le traitement',
		forget: 'Oublier',
		forgetHint: 'Oublier cette demande et ses propositions. Le traitement reste dans Traitements.',
		none: 'Plus aucune proposition : chacune a été fusionnée, écartée ou gardée distincte, ou le modèle n’en a trouvé aucune.',
		certainty: {
			certain: 'Certain',
			likely: 'Probable',
			possible: 'Possible'
		},
		certaintyHint:
			'Le degré de certitude que le modèle déclare, avec ses propres mots. Ce n’est pas une probabilité.',
		dismiss: 'Écarter',
		dismissedCount: (n: number) => (n <= 1 ? `${n} écartée` : `${n} écartées`),
		takeBack: 'Rétablir'
	}
};

export const pseudonyms: Messages['pseudonyms'] = {
	toggle: 'Pseudonymes',
	toggleHint: 'Donner un remplacement à des noms, pour une copie d’un texte qui ne les montre pas',
	notice:
		'Kalamu remplace seulement les noms auxquels vous donnez ici un remplacement, partout où un texte les écrit comme le dictionnaire (majuscules et accents mis à part). Il ne trouve ni un nom écrit autrement, ni un nom absent du dictionnaire, ni les détails qui désignent quelqu’un sans le nommer : un métier, un village, un parent, une date. Une copie pseudonymisée n’est pas anonyme : relisez-la en entier avant de la partager.',
	column: 'Remplacé par',
	none: 'Non remplacé',
	label: 'Remplacement',
	suggest: 'Proposer',
	suggestHint: 'Le type de nom et le prochain numéro libre. Rien n’est envoyé.',
	save: 'Enregistrer',
	remove: 'Retirer le remplacement',
	kind: {
		people: 'Personne',
		places: 'Lieu',
		organisations: 'Organisation'
	} as Record<string, string>,
	exportTable: 'Enregistrer la table des remplacements…',
	tableFileName: (project: string) => `${project} table des remplacements`,
	tableSaved:
		'Table des remplacements enregistrée. Elle relie chaque pseudonyme au vrai nom : gardez-la à part des copies que vous partagez.',
	copyTitle: 'Copie pseudonymisée',
	copyLede:
		'Une copie du texte de ce document où les noms auxquels vous avez donné un remplacement dans le dictionnaire sont remplacés. Le document, son texte et vos corrections restent tels quels.',
	show: 'Afficher la copie pseudonymisée',
	hide: 'Masquer la copie',
	undecided:
		'Ce document a été lu plusieurs fois. Choisissez d’abord la lecture sur laquelle vous vous appuyez (Retenir).',
	noText: 'Rien n’a encore été lu dans ce document.',
	foundTitle: 'Ce qui a été remplacé',
	nothingFound: 'Aucun des noms auxquels vous avez donné un remplacement n’apparaît dans ce texte.',
	quoted: (written: string) => `« ${written} »`,
	times: (n: number) => (n === 1 ? 'une fois' : `${n} fois`),
	left: (n: number) => (n === 1 ? '1 laissé tel quel' : `${n} laissés tels quels`),
	remainsTitle: 'Parties d’un nom remplacé encore dans la copie',
	remainsHint:
		'Un nom de famille ou un prénom seul, ou un nom collé à un autre mot. Kalamu les laisse, car quelqu’un d’autre peut porter le même nom, et les souligne dans la copie. Remplacez ceux qui désignent la même personne ou le même lieu : chacun devient une graphie de ce nom dans le dictionnaire, pour tous les documents du projet.',
	partOf: (name: string) => `partie de « ${name} »`,
	replaceToo: (replacement: string) => `Remplacer par ${replacement}`,
	replaceTooLabel: (written: string, replacement: string) =>
		`Remplacer par ${replacement} : « ${written} »`,
	textTitle: 'La copie',
	textHint:
		'Cliquez sur un nom remplacé pour le laisser tel quel à cet endroit ; cliquez de nouveau pour le remplacer. Kalamu garde vos choix pour ce texte, dans la base de données des traitements de cet ordinateur seulement.',
	setAside: (n: number) =>
		n === 1
			? 'Un nom que vous aviez laissé tel quel est de nouveau remplacé : le texte ou le dictionnaire a changé depuis votre choix. Relisez la copie.'
			: `${n} noms que vous aviez laissés tels quels sont de nouveau remplacés : le texte ou le dictionnaire a changé depuis votre choix. Relisez la copie.`,
	leaveAsWritten: (written: string, replacement: string) =>
		`${replacement}, à la place de « ${written} » : le laisser tel quel`,
	replaceAgain: (written: string, replacement: string) =>
		`« ${written} », laissé tel quel : le remplacer par ${replacement}`,
	voice:
		'Un enregistrement garde les voix : partagé avec cette copie, il permet de reconnaître qui parle.',
	export: 'Exporter la copie pseudonymisée…',
	fileName: (title: string) => `${title} (pseudonymisé)`,
	textFile: 'Texte',
	exported: 'Copie pseudonymisée enregistrée.',
	analyseCopy: 'Analyser cette copie pseudonymisée…',
	checkIdentifiers: 'Vérifier les identifiants indirects…'
};
