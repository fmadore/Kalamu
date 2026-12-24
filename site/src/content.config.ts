import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';

const guide = defineCollection({
	loader: glob({ base: '../docs/guide', pattern: '**/*.md' }),
	schema: z.looseObject({ title: z.string(), description: z.string() })
});

export const collections = { guide };
