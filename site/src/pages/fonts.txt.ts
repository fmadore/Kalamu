// The licences of the site's typefaces, which ask to be published with the fonts themselves.

import { readFile } from 'node:fs/promises';
import type { APIRoute } from 'astro';

const FONTS = [
	'@fontsource-variable/instrument-sans',
	'@fontsource-variable/source-serif-4',
	'@fontsource/ibm-plex-mono'
];

export const GET: APIRoute = async () => {
	const licences = await Promise.all(
		FONTS.map((name) => readFile(`node_modules/${name}/LICENSE`, 'utf8'))
	);
	return new Response(licences.map((text) => text.trim()).join(`\n\n\n${'='.repeat(80)}\n\n\n`), {
		headers: { 'Content-Type': 'text/plain; charset=utf-8' }
	});
};
