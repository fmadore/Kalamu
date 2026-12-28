// The French interface: Prompts and the fields of an analysis. Assembled with the other parts in
// `index.ts`.

import type { Messages } from '../en/index.js';

export const prompts: Messages['prompts'] = {
	title: 'Prompts',
	backToNewJob: 'Retour au nouveau traitement',
	hint: 'Chaque tâche est livrée avec des prompts éprouvés. Modifiez-en un pour l’adapter ; votre version le remplace jusqu’à ce que vous le réinitialisiez. Variables : {languages}, {speakers}.',
	builtin: 'Par défaut',
	modified: 'Modifié',
	own: 'Le vôtre',
	name: 'Nom',
	description: 'Description',
	instructions: 'Instructions (prompt système)',
	userPrompt: 'Requête envoyée avec chaque page',
	userPromptDocument: 'Requête envoyée avec chaque document',
	question: 'Sur quoi porte votre recherche ?',
	questionHint:
		'Facultatif. Envoyé avec chaque document : vous l’écrivez une fois pour tous vos entretiens. Un texte écrit dans Analyser cet entretien le remplace.',
	themes: 'Vos propres thèmes ou votre guide d’entretien',
	themesHint:
		'Facultatif. Un thème par ligne, envoyé avec chaque document. Des thèmes écrits dans Analyser cet entretien les remplacent.',
	mergeInstructions: 'Instructions pour regrouper les pages',
	dense: 'Pages chargées de texte',
	denseHint:
		'Pour les journaux et autres pages aux colonnes serrées. Quand un traitement lit plusieurs pages par appel, il en regroupe moins, pour que la réponse ait la place de tout leur texte.',
	save: 'Enregistrer',
	duplicate: 'Dupliquer',
	copyName: (name: string) => `${name} (copie)`,
	newPrompt: 'Nouveau prompt',
	newName: 'Mon prompt',
	task: 'Utilisé pour',
	taskHint:
		'Un prompt appartient à une tâche : Nouveau traitement le propose quand cette tâche est choisie.',
	newHint:
		'Écrivez vos instructions. La requête et, pour une analyse ou une table des matières, ses champs partent du prompt par défaut de cette tâche ; modifiez-les au besoin.',
	instructionsPlaceholder:
		'Par exemple : Vous lisez des pages de journaux imprimés d’Afrique occidentale française, de 1940 à 1960. Transcrivez le texte tel qu’il est imprimé, colonne par colonne, en gardant l’orthographe d’origine.',
	discard: 'Abandonner',
	reset: 'Rétablir la version par défaut',
	/** The questions before a prompt's own version is removed (#388). */
	resetConfirm: (name: string) =>
		`Rétablir la version par défaut de « ${name} » ? Votre version est supprimée ; les traitements déjà faits gardent le prompt qu’ils ont utilisé.`,
	delete: 'Supprimer',
	deleteConfirm: (name: string) =>
		`Supprimer le prompt « ${name} » ? Cette action est définitive ; les traitements déjà faits gardent le prompt qu’ils ont utilisé.`,
	export: 'Exporter…',
	import: 'Importer…',
	imported: (n: number) => (n <= 1 ? `${n} importé` : `${n} importés`),
	saved: 'Enregistré',
	unsaved: 'Modifications non enregistrées',
	analysisHint:
		'Une analyse est un ensemble de champs à remplir pour chaque document. Créez un nouveau prompt, ou dupliquez l’une de celles-ci pour partir d’elle.',
	contentsHint:
		'Une table des matières se fait en deux étapes : des instructions pour lire chaque page, et des instructions pour regrouper les pages. Chaque entrée a un titre et des pages ; les champs ci-dessous ajoutent ce que vous voulez pour chacune.',
	dictionary: 'Dictionnaire',
	dictionaryHint:
		'Envoyé quand vous demandez à un modèle de proposer des regroupements dans le dictionnaire d’un projet. Modifiez les instructions pour changer ce qu’il regroupe ; la réinitialisation rétablit la version par défaut.',
	dictionaryFields:
		'Les champs de la réponse sont fixes (les lignes de chaque groupe, un libellé, une justification et un degré de certitude), car le dictionnaire les lit. Les instructions disent quoi regrouper.',
	translated:
		'Traduction pour la lecture. Le modèle reçoit ce prompt en anglais, tel qu’il est enregistré.',
	translatedMarks:
		'Les marques et les valeurs que le modèle doit écrire, comme [illegible] ou les choix d’un champ, sont laissées en anglais.',
	showOriginal: 'Afficher l’original',
	showTranslation: 'Afficher la traduction',
	duplicateTranslated: 'Dupliquer en français',
	duplicateTranslatedHint:
		'Crée un prompt à vous avec ce texte et les noms des champs en français, envoyé au modèle tel qu’il est écrit.'
};

export const fields: Messages['fields'] = {
	title: 'Champs',
	hint: 'Ce qu’il faut relever dans chaque document. Chaque champ devient une colonne dans l’export en tableur.',
	name: 'Nom',
	kind: 'Réponse',
	kinds: {
		text: 'Texte',
		list: 'Liste de noms ou de termes',
		choice: 'Un choix',
		choices: 'Plusieurs choix',
		supported: 'Réponse avec passages à l’appui',
		cited: 'Passages cités du texte'
	},
	supportedNote:
		'Kalamu cherche chaque passage dans le texte, mot pour mot, et met à part une réponse pour laquelle il n’en trouve aucun. Qu’un passage appuie bien sa réponse, c’est à vous de le dire, à la relecture.',
	citedNote:
		'Kalamu vérifie chaque citation mot pour mot dans le texte. Le contenu de chaque entrée vient avec le prompt et ne se modifie pas ici.',
	entryHolds: (fields: string) => `Chaque entrée comprend : ${fields}.`,
	readsText:
		'Seuls un texte ou une transcription peuvent être cités : lisez d’abord en texte un scan, un PDF ou un enregistrement, puis choisissez Utiliser ce texte dans un nouveau traitement.',
	howMany: 'Combien',
	oneAnswer: 'Une seule réponse',
	severalAnswers: 'Plusieurs réponses',
	answerLabel: 'Réponse',
	answerInstructions: 'Ce que montrent les passages, en une ou deux phrases.',
	max: 'Au plus',
	values: 'Choix, séparés par des virgules',
	valuesPlaceholder: 'Positive, Neutre, Négative',
	instructions: 'Ce qui relève de ce champ',
	instructionsPlaceholder:
		'Par exemple : villes, villages et régions ; les mosquées comptent comme des lieux.',
	whatCounts: 'Ce qui compte comme une réponse',
	whatCountsPlaceholder:
		'Par exemple : les archives dont les auteurs se sont servis, et non celles qu’ils ne font que mentionner.',
	reason: 'Demander une justification',
	remove: (label: string) => `Retirer ${label || 'ce champ'}`,
	up: 'Monter',
	down: 'Descendre',
	add: 'Ajouter un champ',
	rowsToggle: 'Une ligne par entrée',
	rowsHint:
		'Pour un registre, un annuaire ou une liste de noms : chaque page est lue séparément, et chaque entrée de la page devient une ligne dont les colonnes sont les champs ci-dessous. Désactivé, l’analyse répond une fois par document.',
	rowsNotQuoting:
		'Pas avec des passages cités du texte : cette analyse répond une fois par document.',
	rowsLabel: 'Entrées',
	rowsInstructions: 'Chaque entrée de cette page, une ligne par entrée, dans l’ordre de lecture.',
	rowsWhich: 'Les entrées à relever',
	columns: 'Colonnes',
	columnsHint:
		'Ce qu’il faut relever dans chaque entrée. Chaque colonne devient une colonne du tableur exporté, avec la page et la place de l’entrée sur la page.',
	firstColumn: 'Nom',
	addColumn: 'Ajouter une colonne',
	removeColumn: (label: string) => `Retirer ${label || 'cette colonne'}`,
	templates: {
		summary: {
			label: 'Résumé',
			instructions: 'Ce que dit ce document en particulier : qui, quoi, où, quand.'
		},
		people: { label: 'Personnes', instructions: 'Les personnes nommées dans le document.' },
		places: { label: 'Lieux', instructions: 'Les lieux nommés dans le document.' },
		organisations: {
			label: 'Organisations',
			instructions: 'Associations, partis, administrations, entreprises, institutions religieuses.'
		},
		keywords: {
			label: 'Mots-clés',
			instructions: 'Les termes que l’on chercherait, précis plutôt que généraux.'
		},
		tone: {
			label: 'Tonalité',
			instructions: 'La manière dont le document présente son sujet principal.'
		},
		supported: { label: 'Réponse avec passages à l’appui', instructions: '' },
		custom: { label: 'Autre', instructions: '' }
	},
	toneValues: ['Positive', 'Neutre', 'Négative', 'Mitigée']
};
