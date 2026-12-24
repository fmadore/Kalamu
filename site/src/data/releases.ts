// The versions listed in docs/releases.md: number, day and first paragraph.

import text from '../../../docs/releases.md?raw';
import { RELEASES } from '../site.ts';

export interface Release {
	version: string;
	date: Date;
	/** What the version brings, as plain text. */
	summary: string;
	notes: string;
}

const ONE = /^## (\d+\.\d+\.\d+)\n\n(\d{1,2} \w+ \d{4}) ·[^\n]*\n\n(.+?)\n\n/gms;

const plain = (markdown: string) =>
	markdown
		.replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
		.replace(/[*`]/g, '')
		.replace(/\s+/g, ' ')
		.trim();

export const releases: Release[] = [...text.matchAll(ONE)].map(([, version, day, summary]) => ({
	version: version!,
	date: new Date(`${day} 12:00 UTC`),
	summary: plain(summary!),
	notes: `${RELEASES}/tag/v${version}`
}));

/** When a version was published. */
export function published(version: string): Date {
	const found = releases.find((release) => release.version === version);
	if (!found) throw new Error(`docs/releases.md says nothing of ${version}`);
	return found.date;
}

const headings = text.match(/^## \d+\.\d+\.\d+$/gm)?.length ?? 0;
if (releases.length === 0 || releases.length !== headings) {
	throw new Error(
		`docs/releases.md: ${headings} versions, of which ${releases.length} could be read`
	);
}
