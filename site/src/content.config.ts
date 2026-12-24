import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';

/** The guide's Markdown, which GitHub shows too: docs/guide/ in English, docs/guide/fr/ in French. */
const guide = defineCollection({
	loader: glob({ base: '../docs/guide', pattern: '**/*.md' }),
	schema: z.strictObject({
		title: z.string(),
		/** Its name in the list of chapters, when shorter than its title. */
		nav: z.string().optional(),
		lede: z.string(),
		/** What a search engine shows under the title. */
		description: z.string().min(80).max(170)
	})
});

/** The documents published beside the guide, in English only. */
const documents = defineCollection({
	loader: glob({ base: '../docs', pattern: ['privacy.md', 'releases.md', 'formats.md'] }),
	schema: z.strictObject({
		title: z.string(),
		lede: z.string(),
		description: z.string().min(80).max(170)
	})
});

export const collections = { guide, documents };
