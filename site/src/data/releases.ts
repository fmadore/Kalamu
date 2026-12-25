// The versions listed in docs/releases.md: number, day and first paragraph. One still being tested
// says “Not published yet” in place of its day: its page shows it, and nothing else names it.

import text from '../../../docs/releases.md?raw';
import { RELEASES, VERSION } from '../site.ts';

export interface Release {
	version: string;
	date: Date;
	/** What the version brings, as plain text. */
	summary: string;
	notes: string;
}

const ONE =
	/^## (\d+\.\d+\.\d+)\n\n(?:(\d{1,2} \w+ \d{4}) ·|Not published yet)[^\n]*\n\n(.+?)\n\n/gms;

const plain = (markdown: string) =>
	markdown
		.replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
		.replace(/[*`]/g, '')
		.replace(/\s+/g, ' ')
		.trim();

const listed = [...text.matchAll(ONE)];

/** Those published, newest first. */
export const releases: Release[] = listed
	.filter(([, , day]) => day)
	.map(([, version, day, summary]) => ({
		version: version!,
		date: new Date(`${day} 12:00 UTC`),
		summary: plain(summary!),
		notes: `${RELEASES}/tag/v${version}`
	}));

const headings = text.match(/^## \d+\.\d+\.\d+$/gm)?.length ?? 0;
if (listed.length !== headings) {
	throw new Error(
		`docs/releases.md: ${headings} versions, of which ${listed.length} could be read`
	);
}
// A version gets its day when it can be downloaded: with `latest_version`, not before nor after.
const newest = releases[0];
if (newest?.version !== VERSION) {
	throw new Error(
		`docs/releases.md: the newest version with a day is ${newest?.version}, the one to download is ${VERSION}`
	);
}

/** When the version to download was published. */
export const published = newest.date;
