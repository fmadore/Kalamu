// The English interface: question sets, the closed questions a quick decision asks of each file,
// kept beside the prompts. Assembled with the other parts in `index.ts`.

import type { KindName } from '../../bindings/KindName.js';
import type { ProblemReason } from '../../bindings/ProblemReason.js';

export const questions = {
	/** The tabs at the top of Prompts: the prompts, and the question sets beside them. */
	tabsLabel: 'Prompts and question sets',
	promptsTab: 'Prompts',
	tab: 'Question sets',
	title: 'Question sets',
	hint: 'A question set is a short list of closed questions asked of every file, such as “Is this page handwritten?”. A quick decision answers each question for each file, and says how sure the model is.',
	empty: 'No question set yet.',
	count: (n: number) => (n === 1 ? '1 question' : `${n} questions`),
	newSet: 'New question set',
	newName: 'My questions',
	name: 'Name',
	description: 'Description',
	descriptionHint: 'Optional. A line to remember what the set is for.',
	questionsTitle: 'Questions',
	/** Under the list of questions: what changes the answers, so a threshold belongs to a set. */
	questionsHint:
		'Write each question so it can be answered from the file alone. Adding or removing a question changes the other answers slightly.',
	question: (n: number) => `Question ${n}`,
	text: 'Question',
	textPlaceholder: 'For example: Is this page handwritten?',
	kind: 'Answer',
	kinds: {
		yes_no: 'Yes or no',
		choice: 'One choice among several',
		scale: 'A scale'
	} satisfies Record<KindName, string>,
	yesMeans: 'What “yes” means (optional)',
	noMeans: 'What “no” means (optional)',
	yesNoHint:
		'Only where the question alone does not say, for example “Most of the text is written by hand”.',
	options: 'Choices',
	optionsHint:
		'From 2 to 255 choices. The model reads each choice’s name and what it means, so name them in plain words.',
	optionName: (n: number) => `Choice ${n}`,
	optionDescription: (n: number) => `What choice ${n} means (optional)`,
	optionMeaning: 'What it means (optional)',
	addOption: 'Add a choice',
	removeOption: (n: number) => `Remove choice ${n}`,
	moveOptionUp: (n: number) => `Move choice ${n} up`,
	moveOptionDown: (n: number) => `Move choice ${n} down`,
	levels: 'Levels, from lowest to highest',
	levelsHint:
		'From 2 to 10 levels, each described in a few words: for example “Illegible”, “Hard to read”, “Easy to read”.',
	level: (n: number) => `Level ${n}`,
	addLevel: 'Add a level',
	removeLevel: (n: number) => `Remove level ${n}`,
	moveLevelUp: (n: number) => `Move level ${n} up`,
	moveLevelDown: (n: number) => `Move level ${n} down`,
	addQuestion: 'Add a question',
	moveUp: (n: number) => `Move question ${n} up`,
	moveDown: (n: number) => `Move question ${n} down`,
	remove: (n: number) => `Remove question ${n}`,
	advanced: 'Advanced',
	key: 'Name in exports',
	keyHint:
		'The column of this question in exported tables. The model never sees it. It stays the same when you reword the question, so earlier exports still match.',
	/** The key a question would be given when saved, shown while its own is left empty. */
	keyGiven: (key: string) => `Given when saved: ${key}`,
	save: 'Save',
	saved: 'Question set saved',
	discard: 'Discard',
	duplicate: 'Duplicate',
	copyName: (name: string) => `${name} (copy)`,
	delete: 'Delete',
	deleteConfirm: (name: string) =>
		`Delete the question set “${name}”? This cannot be undone; jobs already run keep the questions they asked.`,
	export: 'Export…',
	import: 'Import…',
	imported: (n: number) => (n === 1 ? '1 question set imported' : `${n} question sets imported`),
	fileType: 'Question sets',
	unsaved: 'Unsaved changes',
	/** What keeps a set from being saved, shown beside what it concerns. */
	problems: {
		unnamed: 'Give the question set a name.',
		no_question: 'Add at least one question.',
		bad_key:
			'This name in exports cannot be used: write 1 to 64 letters, digits, “-” or “_”, without spaces or accents.',
		duplicate_key: 'Another question has the same name in exports. Give each its own.',
		no_instructions: 'Write the question.',
		option_count: 'Give 2 to 255 choices.',
		bad_option: 'Give this choice a name of at most 128 characters.',
		duplicate_option: 'Two choices have this name. Give each its own.',
		level_count: 'Give 2 to 10 levels.',
		empty_level: 'Describe this level.'
	} satisfies Partial<Record<ProblemReason, string>>
};
