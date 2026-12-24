// What no type check sees, read on the built site: links and anchors that lead somewhere, what
// each page says of itself, both languages alike, words that ran together, nothing asked of
// another host. `npm test`, after `npm run build`.

import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import moved from '../src/guide/moved.json' with { type: 'json' };
import { chapter, LANGUAGES } from '../src/paths.ts';
import { SITE_URL } from '../src/site.ts';

const DIST = path.join(import.meta.dirname, '..', 'dist');

/** Addresses that released versions of Kalamu, the stores and older links open. */
const KEPT = [
	'/privacy.html',
	'/releases.html',
	'/formats.html',
	'/robots.txt',
	'/sitemap.xml',
	'/404.html',
	'/guide/other-servers.html#before-you-start',
	'/guide/fr/other-servers.html#avant-de-commencer',
	...LANGUAGES.flatMap((language) =>
		[
			'index',
			'first-job',
			'tasks',
			'quick-decision',
			'review',
			'export',
			'projects',
			'costs',
			'offline',
			'other-servers',
			'help',
			'command-line'
		].map((slug) => chapter(slug, language))
	)
];

const problems: string[] = [];
const report = (page: string, problem: string) => problems.push(`${page}: ${problem}`);

const files = readdirSync(DIST, { recursive: true, encoding: 'utf8' }).map((file) =>
	file.split(path.sep).join('/')
);

interface Tag {
	name: string;
	attributes: Map<string, string>;
}

interface Page {
	/** As it is linked to: `/guide/`, `/privacy.html`. */
	address: string;
	html: string;
	tags: Tag[];
	ids: Set<string>;
}

const ENTITIES: Record<string, string> = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'" };
const decoded = (text: string) =>
	text.replace(/&(?:#(\d+)|#x([\da-f]+)|(\w+));/gi, (whole, decimal, hex, name) => {
		if (name) return ENTITIES[name] ?? whole;
		return String.fromCodePoint(decimal ? Number(decimal) : Number.parseInt(hex, 16));
	});

function tagsOf(html: string): Tag[] {
	return [
		...html.matchAll(/<([a-z][\w-]*)((?:\s+[^\s=>"'/]+(?:="[^"]*"|='[^']*'|=[^\s>]+)?)*)/gi)
	].map(([, name, written]) => ({
		name: name!.toLowerCase(),
		attributes: new Map(
			[...written!.matchAll(/([^\s=>"'/]+)(?:="([^"]*)"|='([^']*)'|=([^\s>]+))?/g)].map(
				([, key, double, single, bare]) => [key!, decoded(double ?? single ?? bare ?? '')]
			)
		)
	}));
}

const SCRIPTS = /<(script|style)\b[^>]*>[\s\S]*?<\/\1>/gi;

const pages = new Map(
	files
		.filter((file) => file.endsWith('.html'))
		.map((file): [string, Page] => {
			const html = readFileSync(path.join(DIST, file), 'utf8');
			// A script's tag is read, not what it holds.
			const tags = tagsOf(html.replace(SCRIPTS, (whole) => whole.slice(0, whole.indexOf('>') + 1)));
			const ids = tags.flatMap(({ attributes }) => attributes.get('id') ?? []);
			const address = `/${file.replace(/(^|\/)index\.html$/, '$1')}`;
			const twice = ids.find((id, i) => ids.indexOf(id) !== i);
			if (twice) report(address, `two elements are called “${twice}”`);
			return [address, { address, html, tags, ids: new Set(ids) }];
		})
);

/** Says what is wrong with a link, if anything; one that leaves the site is not followed. */
function broken(href: string, from: string): string | undefined {
	const url = new URL(href, SITE_URL + from);
	if (url.origin !== SITE_URL) return undefined;
	const address = decodeURIComponent(url.pathname);
	const page = pages.get(address);
	if (!page && !files.includes(address.slice(1))) return 'nothing is there';
	const anchor = decodeURIComponent(url.hash.slice(1));
	return page && anchor && !page.ids.has(anchor) ? 'no such anchor' : undefined;
}

const listed = new Set(
	[...readFileSync(path.join(DIST, 'sitemap.xml'), 'utf8').matchAll(/<loc>(.*?)<\/loc>/g)].map(
		([, address]) => decoded(address!).slice(SITE_URL.length)
	)
);
for (const address of listed) if (!pages.has(address)) report(address, 'in the sitemap, not built');

const said = new Map<string, string>();
/** Two pages with one title or one description are one page to a search engine. */
function once(page: string, what: string, text: string) {
	const first = said.get(`${what} ${text}`);
	if (first) report(page, `the same ${what} as ${first}`);
	said.set(`${what} ${text}`, page);
}

const language = (address: string) => (/^\/(guide\/)?fr\//.test(address) ? 'fr' : 'en');

for (const { address, html, tags } of pages.values()) {
	const all = (name: string) => tags.filter((tag) => tag.name === name);
	const meta = (name: string) =>
		all('meta')
			.find(({ attributes: a }) => a.get('name') === name || a.get('property') === name)
			?.attributes.get('content');
	const links = (rel: string) =>
		all('link').filter(({ attributes }) => attributes.get('rel') === rel);

	for (const { name, attributes } of tags) {
		const href = attributes.get('href');
		if (href !== undefined) {
			const wrong = broken(href, address);
			if (wrong) report(address, `<${name}> to ${href}: ${wrong}`);
		}
		const loaded = [
			attributes.get('src'),
			attributes.get('poster'),
			...(attributes.get('srcset') ?? '').split(',').map((one) => one.trim().split(/\s/)[0]),
			...(name === 'link' && !/canonical|alternate/.test(attributes.get('rel') ?? '') ? [href] : [])
		];
		for (const url of loaded) {
			if (!url || url.startsWith('data:')) continue;
			if (new URL(url, SITE_URL + address).origin !== SITE_URL) {
				report(address, `asks another host for ${url}`);
			} else {
				const wrong = broken(url, address);
				if (wrong) report(address, `${url}: ${wrong}`);
			}
		}
	}

	for (const { attributes } of all('img')) {
		const missing = ['alt', 'width', 'height'].filter((key) => !attributes.has(key));
		if (missing.length > 0)
			report(address, `${attributes.get('src')} has no ${missing.join(', ')}`);
	}

	const levels = tags.flatMap(({ name }) => (/^h[1-6]$/.test(name) ? Number(name[1]) : []));
	if (levels.filter((level) => level === 1).length !== 1) report(address, 'not one <h1>');
	const jump = levels.findIndex((level, i) => i > 0 && level > levels[i - 1]! + 1);
	if (jump > 0) report(address, `<h${levels[jump]}> follows <h${levels[jump - 1]}>`);

	const lang = all('html')[0]?.attributes.get('lang');
	if (lang !== language(address)) report(address, `says it is written in “${lang}”`);

	const text = html.replace(SCRIPTS, '').replace(/<(pre|svg)\b[\s\S]*?<\/\1>/gi, '');
	const inline = 'a|b|i|em|strong|code|kbd|abbr|cite|q|mark|time';
	for (const [glued] of [
		...text.matchAll(
			new RegExp(`[\\p{L}\\p{N}.,;:!?)»”]<(?:${inline})\\b[^>]*>[\\p{L}\\p{N}][^<]{0,24}`, 'gu')
		),
		...text.matchAll(new RegExp(`[^<>]{1,24}</(?:${inline})>[\\p{L}\\p{N}(«“][^<]{0,24}`, 'gu'))
	]) {
		report(address, `words ran together: ${glued.replace(/\s+/g, ' ')}`);
	}

	if (meta('robots') === 'noindex') continue;
	if (!listed.has(address)) report(address, 'built, not in the sitemap');
	const title = decoded(/<title>(.*?)<\/title>/s.exec(html)?.[1] ?? '');
	const description = meta('description') ?? '';
	if (title.length < 15 || title.length > 70)
		report(address, `a title of ${title.length}: ${title}`);
	if (description.length < 80 || description.length > 170) {
		report(address, `a description of ${description.length} characters`);
	}
	once(address, 'title', title);
	once(address, 'description', description);
	const canonical = links('canonical')[0]?.attributes.get('href');
	if (canonical !== SITE_URL + address) report(address, `its canonical address is ${canonical}`);
	const card = meta('og:image');
	if (!card || broken(card, address)) report(address, `its social card is missing: ${card}`);

	for (const { attributes } of links('alternate')) {
		const to = attributes.get('hreflang') && attributes.get('href')!.slice(SITE_URL.length);
		const twin = to && to !== address && pages.get(to);
		if (twin && !twin.html.includes(`href="${SITE_URL}${address}"`)) {
			report(address, `${to} does not name it as its other language`);
		}
	}

	const data = /<script type="application\/ld\+json">(.*?)<\/script>/s.exec(html)?.[1];
	if (!data) report(address, 'no structured data');
	else {
		for (const [, url] of data.matchAll(/"(https:[^"]+)"/g)) {
			const wrong = broken(url!.replace(/#(kalamu|website|author)$/, ''), address);
			if (wrong) report(address, `its structured data names ${url}: ${wrong}`);
		}
		JSON.parse(data);
	}
}

// The search has style sheets of its own; a page's styles are in the page.
const styles = [
	...files
		.filter((file) => file.endsWith('.css'))
		.map((file) => [file, readFileSync(path.join(DIST, file), 'utf8')]),
	...[...pages.values()].flatMap(({ address, html }) =>
		[...html.matchAll(/<style\b[^>]*>(.*?)<\/style>/gs)].map(([, css]) => [address, css!])
	)
] as [string, string][];
for (const [where, css] of styles) {
	for (const [, url] of css.matchAll(/url\(["']?(.*?)["']?\)/g)) {
		if (/^(https?:)?\/\//.test(url!)) report(where, `asks another host for ${url}`);
	}
}

for (const href of KEPT) {
	const wrong = broken(href, '/');
	if (wrong) report(href, `opened by the app or an older link: ${wrong}`);
}

for (const code of LANGUAGES) {
	for (const [old, to] of Object.entries(moved[code])) {
		const [slug, anchor] = old.split('#') as [string, string];
		if (!pages.has(chapter(to, code))) report(`moved.json (${code})`, `no chapter “${to}”`);
		if (pages.get(chapter(slug, code))?.ids.has(anchor)) {
			report(`moved.json (${code})`, `${old} is still there`);
		}
	}
}

/** A chapter's shape, which both languages share: its headings, figures, tables, commands. */
const shape = (page: Page) => {
	const start = page.html.indexOf('class="prose"');
	const prose = page.html.slice(start, page.html.indexOf('</article>', start));
	return tagsOf(prose.replace(SCRIPTS, ''))
		.map(({ name }) => name)
		.filter((name) => /^(h[2-6]|figure|table|tr|pre|li)$/.test(name))
		.join(' ');
};
for (const english of pages.values()) {
	if (language(english.address) === 'fr' || !english.address.startsWith('/guide/')) continue;
	// Its French shows each prompt twice, as sent and translated.
	if (english.address === chapter('ready-made-prompts', 'en')) continue;
	const french = pages.get(english.address.replace('/guide/', '/guide/fr/'));
	if (!french) {
		report(english.address, 'has no French');
		continue;
	}
	const [a, b] = [shape(english), shape(french)].map((s) => s.split(' '));
	const at = a!.findIndex((name, i) => name !== b![i]);
	if (at >= 0 || a!.length !== b!.length) {
		const where = at >= 0 ? at : a!.length;
		report(
			english.address,
			`differs from its French at element ${where + 1}: <${a![where]}>, <${b![where]}>`
		);
	}
}

if (!existsSync(path.join(DIST, 'pagefind', 'pagefind.js')))
	report('/pagefind/', 'no search index');

for (const problem of problems) console.error(problem);
console.log(`${pages.size} pages checked, ${problems.length} problems`);
process.exitCode = problems.length > 0 ? 1 : 0;
