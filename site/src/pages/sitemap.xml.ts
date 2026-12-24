import type { APIRoute } from 'astro';
import { sitePages } from '../registry.ts';
import { SITE_URL } from '../site.ts';

const at = (path: string) => new URL(path, SITE_URL).href;

export const GET: APIRoute = async () => {
	const pages = await sitePages();
	const entries = pages.map(({ path, language, alternate, changed }) => {
		const other = language === 'en' ? 'fr' : 'en';
		const twins = alternate
			? [
					[language, path],
					[other, alternate],
					['x-default', language === 'en' ? path : alternate]
				].map(
					([lang, to]) => `\t\t<xhtml:link rel="alternate" hreflang="${lang}" href="${at(to!)}"/>\n`
				)
			: [];
		const day = changed.toISOString().slice(0, 10);
		return `\t<url>\n\t\t<loc>${at(path)}</loc>\n\t\t<lastmod>${day}</lastmod>\n${twins.join('')}\t</url>\n`;
	});
	return new Response(
		`<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${entries.join('')}</urlset>\n`,
		{ headers: { 'Content-Type': 'application/xml' } }
	);
};
