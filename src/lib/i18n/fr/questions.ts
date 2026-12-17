// The French interface: question sets, the closed questions a quick decision asks of each file,
// kept beside the prompts. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const questions: Messages['questions'] = {
	tabsLabel: 'Prompts et jeux de questions',
	promptsTab: 'Prompts',
	tab: 'Jeux de questions',
	title: 'Jeux de questions',
	hint: 'Un jeu de questions est une courte liste de questions fermées posées à chaque fichier, par exemple « Cette page est-elle manuscrite ? ». Une décision rapide répond à chaque question pour chaque fichier, et dit à quel point le modèle en est sûr.',
	empty: 'Aucun jeu de questions pour l’instant.',
	count: (n: number) => (n === 1 ? '1 question' : `${n} questions`),
	newSet: 'Nouveau jeu de questions',
	newName: 'Mes questions',
	name: 'Nom',
	description: 'Description',
	descriptionHint: 'Facultatif. Une ligne pour vous rappeler à quoi sert ce jeu.',
	questionsTitle: 'Questions',
	questionsHint:
		'Écrivez chaque question de sorte qu’on puisse y répondre à partir du seul fichier. Ajouter ou retirer une question modifie un peu les autres réponses.',
	question: (n: number) => `Question ${n}`,
	text: 'Question',
	textPlaceholder: 'Par exemple : Cette page est-elle manuscrite ?',
	kind: 'Réponse',
	kinds: {
		yes_no: 'Oui ou non',
		choice: 'Un choix parmi plusieurs',
		scale: 'Une échelle'
	},
	yesMeans: 'Ce que veut dire « oui » (facultatif)',
	noMeans: 'Ce que veut dire « non » (facultatif)',
	yesNoHint:
		'Seulement si la question ne le dit pas d’elle-même, par exemple « La plus grande partie du texte est écrite à la main ».',
	options: 'Choix',
	optionsHint:
		'De 2 à 255 choix. Le modèle lit le nom de chaque choix et ce qu’il veut dire : nommez-les avec des mots simples.',
	optionName: (n: number) => `Choix ${n}`,
	optionDescription: (n: number) => `Ce que veut dire le choix ${n} (facultatif)`,
	optionMeaning: 'Ce qu’il veut dire (facultatif)',
	addOption: 'Ajouter un choix',
	removeOption: (n: number) => `Retirer le choix ${n}`,
	moveOptionUp: (n: number) => `Monter le choix ${n}`,
	moveOptionDown: (n: number) => `Descendre le choix ${n}`,
	levels: 'Niveaux, du plus bas au plus haut',
	levelsHint:
		'De 2 à 10 niveaux, chacun décrit en quelques mots : par exemple « Illisible », « Difficile à lire », « Facile à lire ».',
	level: (n: number) => `Niveau ${n}`,
	addLevel: 'Ajouter un niveau',
	removeLevel: (n: number) => `Retirer le niveau ${n}`,
	moveLevelUp: (n: number) => `Monter le niveau ${n}`,
	moveLevelDown: (n: number) => `Descendre le niveau ${n}`,
	addQuestion: 'Ajouter une question',
	moveUp: (n: number) => `Monter la question ${n}`,
	moveDown: (n: number) => `Descendre la question ${n}`,
	remove: (n: number) => `Retirer la question ${n}`,
	advanced: 'Options avancées',
	key: 'Nom dans les exports',
	keyHint:
		'La colonne de cette question dans les tableaux exportés. Le modèle ne la voit jamais. Elle reste la même si vous reformulez la question : les exports précédents correspondent toujours.',
	keyGiven: (key: string) => `Donné à l’enregistrement : ${key}`,
	save: 'Enregistrer',
	saved: 'Jeu de questions enregistré',
	discard: 'Abandonner',
	duplicate: 'Dupliquer',
	copyName: (name: string) => `${name} (copie)`,
	delete: 'Supprimer',
	deleteConfirm: (name: string) =>
		`Supprimer le jeu de questions « ${name} » ? C’est définitif ; les traitements déjà faits gardent les questions qu’ils ont posées.`,
	export: 'Exporter…',
	import: 'Importer…',
	imported: (n: number) =>
		n === 1 ? '1 jeu de questions importé' : `${n} jeux de questions importés`,
	fileType: 'Jeux de questions',
	unsaved: 'Modifications non enregistrées',
	problems: {
		unnamed: 'Donnez un nom au jeu de questions.',
		no_question: 'Ajoutez au moins une question.',
		bad_key:
			'Ce nom dans les exports ne convient pas : écrivez de 1 à 64 lettres, chiffres, « - » ou « _ », sans espace ni accent.',
		duplicate_key: 'Une autre question a le même nom dans les exports. Donnez à chacune le sien.',
		no_instructions: 'Écrivez la question.',
		option_count: 'Donnez de 2 à 255 choix.',
		bad_option: 'Donnez à ce choix un nom de 128 caractères au plus.',
		duplicate_option: 'Deux choix portent ce nom. Donnez à chacun le sien.',
		level_count: 'Donnez de 2 à 10 niveaux.',
		empty_level: 'Décrivez ce niveau.'
	}
};
