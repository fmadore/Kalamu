import type { APIRoute } from 'astro';
import { published, releases } from '../data/releases.ts';
import { AUTHOR, SITE_URL } from '../site.ts';

const escape = (text: string) =>
	text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

export const GET: APIRoute = () => {
	const page = `${SITE_URL}/releases.html`;
	const entries = releases.map(
		({ version, date, summary, notes }) => `	<entry>
		<title>Kalamu ${version}</title>
		<id>${notes}</id>
		<link href="${notes}"/>
		<updated>${date.toISOString()}</updated>
		<summary>${escape(summary)}</summary>
	</entry>
`
	);
	return new Response(
		`<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xml:lang="en">
	<title>Kalamu releases</title>
	<id>${page}</id>
	<link href="${page}"/>
	<link rel="self" href="${SITE_URL}/releases.atom"/>
	<updated>${published.toISOString()}</updated>
	<author><name>${AUTHOR.name}</name></author>
${entries.join('')}</feed>
`,
		{ headers: { 'Content-Type': 'application/atom+xml' } }
	);
};
