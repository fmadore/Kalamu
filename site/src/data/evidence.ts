// Three answers of the ready-made analysis *Evidence for a literature review*, each with the passage
// it rests on. The article is invented, in the language of the visitor, and holds the two mistakes a
// summary hides best: a source the authors only discuss taken for theirs, and someone else's
// finding taken for their own. The questions and their choices are the app's own.

import type { Language } from '../paths.ts';

type Said = Record<Language, string>;

export interface Supported {
	/** The question answered, and the choice a reader checks against the passage. */
	field: 'sources_and_data' | 'findings';
	choice: 'role' | 'whose';
	answer: Said;
	/** The choice the model made, and the reader's, where the passage says otherwise. */
	given: string;
	corrected?: string;
	passage: Said;
	page: number;
}

export const SUPPORTED: Supported[] = [
	{
		field: 'sources_and_data',
		choice: 'role',
		answer: {
			en: 'Forty interviews with members of mosque committees',
			fr: 'Quarante entretiens avec des membres de comités de mosquée'
		},
		given: 'Used by the authors',
		passage: {
			en: 'We held forty interviews with members of mosque committees, from January to June 2018.',
			fr: 'Nous avons mené quarante entretiens avec des membres de comités de mosquée, de janvier à juin 2018.'
		},
		page: 2
	},
	{
		field: 'sources_and_data',
		choice: 'role',
		answer: { en: 'Opinion surveys', fr: 'Des sondages d’opinion' },
		given: 'Used by the authors',
		corrected: 'Only discussed',
		passage: {
			en: 'Studies of religious participation rest mostly on opinion surveys.',
			fr: 'Les études de la participation religieuse reposent surtout sur des sondages d’opinion.'
		},
		page: 1
	},
	{
		field: 'findings',
		choice: 'whose',
		answer: {
			en: 'The number of mosques doubled in ten years',
			fr: 'Le nombre de mosquées a doublé en dix ans'
		},
		given: "The authors' own",
		corrected: 'Reported from others',
		passage: {
			en: 'Sylla (2015) shows that the number of mosques in the same suburb doubled in ten years.',
			fr: 'Sylla (2015) montre que le nombre de mosquées a doublé en dix ans dans la même banlieue.'
		},
		page: 3
	}
];
