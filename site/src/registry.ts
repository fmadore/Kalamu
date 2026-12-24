// Every page of the site, once: what its head says of it, its twin in the other language and the
// day it last changed. The pages, the sitemap, the social cards and llms.txt all read this, and a
// page missing here cannot be built (layouts/Base.astro).

import { getEntry } from 'astro:content';
import { meta } from './copy/meta.ts';
import { guideWords } from './copy/guide.ts';
import { chapters } from './guide/chapters.ts';
import { changed } from './git.ts';
import { chapter, ENGLISH_ONLY, LANGUAGES, page, PAGES } from './paths.ts';
import type { Language, PageName } from './paths.ts';

export type Kind = 'home' | 'page' | 'chapter' | 'document';

export interface SitePage {
	path: string;
	language: Language;
	kind: Kind;
	/** The part of the site it belongs to, marked in the header. */
	section?: PageName;
	/** The whole title, for a tab and a search result. */
	title: string;
	/** Its own name, for a social card and the trail of a search result. */
	name: string;
	description: string;
	/** The same page in the other language. */
	alternate?: string;
	changed: Date;
}

type DocumentName = keyof typeof ENGLISH_ONLY;

const other = (language: Language): Language => (language === 'en' ? 'fr' : 'en');

let known: Promise<SitePage[]> | undefined;

async function gather(): Promise<SitePage[]> {
	const names = Object.keys(PAGES).filter((name) => name !== 'guide') as Exclude<
		PageName,
		'guide'
	>[];
	const written = LANGUAGES.flatMap((language) =>
		names.map((name): SitePage => {
			const folder = name === 'home' ? 'home' : 'pages';
			return {
				path: page(name, language),
				language,
				kind: name === 'home' ? 'home' : 'page',
				section: name,
				...meta[language][name],
				alternate: page(name, other(language)),
				changed: changed(
					`site/src/copy/${language}/${name}.ts`,
					folder === 'home'
						? 'site/src/components/home'
						: `site/src/components/pages/${name[0]!.toUpperCase()}${name.slice(1)}.astro`
				)
			};
		})
	);
	const guide = (
		await Promise.all(
			LANGUAGES.map(async (language) => {
				const { title } = guideWords[language];
				return (await chapters(language)).map((c): SitePage => ({
					path: c.href,
					language,
					kind: 'chapter',
					section: 'guide',
					title: `${c.title} · ${title}`,
					name: c.title,
					description: c.description,
					alternate: chapter(c.slug, other(language)),
					changed: c.changed
				}));
			})
		)
	).flat();
	const beside = await Promise.all(
		(Object.keys(ENGLISH_ONLY) as DocumentName[]).map(async (name): Promise<SitePage> => {
			const document = await getEntry('documents', name);
			if (!document) throw new Error(`docs/${name}.md is missing`);
			const { title, description } = document.data;
			return {
				path: ENGLISH_ONLY[name],
				language: 'en',
				kind: 'document',
				title: `${title} · Kalamu`,
				name: title,
				description,
				changed: changed(`docs/${name}.md`)
			};
		})
	);
	return [...written, ...guide, ...beside];
}

export const sitePages = (): Promise<SitePage[]> => (known ??= gather());

export async function sitePage(path: string): Promise<SitePage> {
	const found = (await sitePages()).find((p) => p.path === path);
	if (!found) throw new Error(`${path} is not in src/registry.ts`);
	return found;
}

/** Where a page's social card is: `/guide/prompts.html` has `/cards/guide/prompts.jpg`. */
export const cardOf = (path: string): string =>
	`/cards${path.replace(/\/$/, '/index').replace(/\.html$/, '')}.jpg`;
