// Links in the Markdown under docs/, written so GitHub follows them (`review.md#compare-models`,
// `../roadmap.md`), turned into the site's own addresses. A link to a file that is not there
// stops the build; the anchors are checked on the built pages (scripts/check.ts).

import { existsSync } from 'node:fs';
import path from 'node:path';
import { chapter, ENGLISH_ONLY, type Language } from '../paths.ts';
import { REPOSITORY, SITE_URL } from '../site.ts';

/** Where a document of docs/ is published, from its path there; none for a developer's. */
function published(document: string): string | undefined {
	const guide = /^guide\/(fr\/)?([^/]+)\.md$/.exec(document);
	if (guide) return chapter(guide[2]!, (guide[1] ? 'fr' : 'en') satisfies Language);
	const alone = /^([^/]+)\.md$/.exec(document)?.[1];
	return alone && alone in ENGLISH_ONLY
		? ENGLISH_ONLY[alone as keyof typeof ENGLISH_ONLY]
		: undefined;
}

/** The address `href`, met in the file `from` (its path on disk), has on the site. */
export function resolve(href: string, from: string): string {
	if (href.startsWith(`${SITE_URL}/`)) return href.slice(SITE_URL.length);
	if (/^([a-z][a-z+.-]*:|#|\/)/i.test(href)) return href;
	const [file, anchor] = href.split('#') as [string, string?];
	const hash = anchor ? `#${anchor}` : '';
	const docs = from.slice(0, from.lastIndexOf(`${path.sep}docs${path.sep}`) + 5);
	// The release notes name the published pages (`guide/command-line.html`).
	const target = path.resolve(path.dirname(from), file.replace(/\.html$/, '.md'));
	if (!existsSync(target)) throw new Error(`${from} links to ${href}, which is not there`);
	const document = path.relative(docs, target).split(path.sep).join('/');
	const address = published(document);
	if (address) return address + hash;
	const inRepository = path.relative(path.dirname(docs), target).split(path.sep).join('/');
	return `${REPOSITORY}/blob/main/${inRepository}${hash}`;
}
