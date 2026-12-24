// The site in one plain list, for a reader that is a program (https://llmstxt.org).

import type { APIRoute } from 'astro';
import { meta } from '../copy/meta.ts';
import { DOI } from '../data/doi.ts';
import { sitePages, type SitePage } from '../registry.ts';
import { AUTHOR, REPOSITORY, SITE_URL } from '../site.ts';

const line = ({ name, path, description }: SitePage) =>
	`- [${name}](${new URL(path, SITE_URL).href}): ${description}`;

export const GET: APIRoute = async () => {
	const pages = await sitePages();
	const english = pages.filter((p) => p.language === 'en');
	const list = (kind: SitePage['kind']) => english.filter((p) => p.kind === kind).map(line);
	return new Response(
		`# Kalamu

> ${meta.en.home.description}

Kalamu is free and open source (MIT), made by ${AUTHOR.name} for historians and social scientists.
It runs on Windows 11, macOS 14 and Linux, with the researcher's own key to Google Gemini, OpenAI,
Anthropic Claude or Mistral, with models on the computer itself, or with a server of their own.
Source code: ${REPOSITORY}. To cite it: https://doi.org/${DOI}. Every page below also exists in
French, except the release notes, the privacy policy and the output formats.

## The site

${list('page').join('\n')}

## The guide

${list('chapter').join('\n')}

## Reference documents

${list('document').join('\n')}
`,
		{ headers: { 'Content-Type': 'text/plain; charset=utf-8' } }
	);
};
