// When a file last changed, from the repository's history: the date a page and the sitemap give.

import { execFileSync } from 'node:child_process';

const known = new Map<string, Date>();

/** The latest change to any of these files (paths from the repository's root); today for one
 * not committed yet. */
export function changed(...files: string[]): Date {
	const key = files.join('\n');
	let date = known.get(key);
	if (!date) {
		// `:/` starts a path at the repository's root, wherever the site is built from.
		const paths = files.map((file) => `:/${file}`);
		const said = execFileSync('git', ['log', '-1', '--format=%cI', '--', ...paths], {
			encoding: 'utf8'
		}).trim();
		date = said ? new Date(said) : new Date();
		known.set(key, date);
	}
	return date;
}
