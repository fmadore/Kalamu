// The guide's order: every chapter stands here once, in its group. The Markdown lives in
// docs/guide/ (and docs/guide/fr/ under the same names); the reference pages are made from the
// app's own data (reference.ts). A chapter missing here, or in one language, stops the build.

import { getCollection, type CollectionEntry } from 'astro:content';
import { changed } from '../git.ts';
import { chapter, type Language } from '../paths.ts';
import { reference, type ReferenceSlug } from './reference.ts';

interface Group {
	title: Record<Language, string>;
	chapters: string[];
}

export const GROUPS: Group[] = [
	{
		title: { en: 'Start here', fr: 'Pour commencer' },
		chapters: ['index', 'install', 'first-job', 'around']
	},
	{
		title: { en: 'Tasks', fr: 'Les tâches' },
		chapters: [
			'tasks',
			'prepare-files',
			'extract-text',
			'transcribe',
			'analyse',
			'contents',
			'references',
			'correct',
			'quick-decision',
			'prompts',
			'workflows'
		]
	},
	{ title: { en: 'Results', fr: 'Les résultats' }, chapters: ['review', 'export'] },
	{
		title: { en: 'Projects', fr: 'Les projets' },
		chapters: ['projects', 'describe-sources', 'search', 'dictionary', 'themes', 'project-files']
	},
	{
		title: { en: 'Models and costs', fr: 'Modèles et coûts' },
		chapters: ['models', 'costs', 'offline', 'other-servers']
	},
	{
		title: { en: 'Help and reference', fr: 'Aide et référence' },
		chapters: ['help', 'data', 'glossary', 'shortcuts', 'ready-made-prompts']
	},
	{
		title: { en: 'Command line', fr: 'Ligne de commande' },
		chapters: [
			'command-line',
			'command-line-jobs',
			'command-line-pipelines',
			'command-line-projects',
			'command-line-settings',
			'command-line-scripts'
		]
	}
];

export interface Chapter {
	slug: string;
	/** The page's heading, and its short name in the list of chapters. */
	title: string;
	nav: string;
	lede: string;
	description: string;
	href: string;
	group: string;
	/** The day its text last changed, as the repository records it. */
	changed: Date;
	/** The Markdown it is written in; none for a page made from the app's data. */
	entry?: CollectionEntry<'guide'>;
}

/** The collection names a folder's index after the folder (`fr`), and every other file by its path. */
function entrySlug(id: string): { slug: string; language: Language } {
	if (id === 'fr') return { slug: 'index', language: 'fr' };
	return id.startsWith('fr/')
		? { slug: id.slice(3), language: 'fr' }
		: { slug: id, language: 'en' };
}

const known = new Map<Language, Chapter[]>();

/** The guide's chapters in reading order. */
export async function chapters(language: Language): Promise<Chapter[]> {
	const made = known.get(language);
	if (made) return made;
	const written = new Map(
		(await getCollection('guide'))
			.map((entry) => ({ entry, ...entrySlug(entry.id) }))
			.filter((e) => e.language === language)
			.map((e) => [e.slug, e.entry])
	);
	const list = GROUPS.flatMap((group) =>
		group.chapters.map((slug): Chapter => {
			const common = { slug, href: chapter(slug, language), group: group.title[language] };
			const entry = written.get(slug);
			if (entry) {
				written.delete(slug);
				const { title, nav, lede, description } = entry.data;
				const folder = language === 'fr' ? 'docs/guide/fr' : 'docs/guide';
				return {
					...common,
					title,
					nav: nav ?? title,
					lede,
					description,
					entry,
					changed: changed(`${folder}/${slug}.md`)
				};
			}
			const page = reference(language)[slug as ReferenceSlug];
			if (!page) throw new Error(`The guide has no chapter “${slug}” in ${language}`);
			return { ...common, ...page, nav: page.nav ?? page.title, changed: changed(...page.sources) };
		})
	);
	if (written.size > 0) {
		throw new Error(
			`Chapters missing from src/guide/chapters.ts (${language}): ${[...written.keys()].join(', ')}`
		);
	}
	known.set(language, list);
	return list;
}

export async function oneChapter(slug: string, language: Language): Promise<Chapter> {
	const found = (await chapters(language)).find((c) => c.slug === slug);
	if (!found) throw new Error(`No chapter “${slug}” in ${language}`);
	return found;
}

/** The paths of every chapter but the first, whose address is its folder's. */
export async function paths(language: Language) {
	return (await chapters(language))
		.filter((c) => c.slug !== 'index')
		.map((c) => ({ params: { chapter: c.slug } }));
}
