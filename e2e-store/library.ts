// The demo data folder the screenshots are taken from (docs/store-listing.md, *The demo data
// folder*): made once, with its runs paid for once, and never opened itself. Each launch opens a
// copy, so a newer Kalamu's migration, or anything a scene does, leaves the folder as it was.

import { spawnSync } from 'node:child_process';
import {
	closeSync,
	cpSync,
	existsSync,
	ftruncateSync,
	mkdtempSync,
	openSync,
	readFileSync,
	rmSync,
	writeFileSync,
	writeSync
} from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import type { Folders } from '../e2e-app/app';
import type { Language } from './messages';

/** The locks the app and `kalamu-cli` hold in the folder they use (`kalamu_storage::LOCK`). */
const LOCKS = ['kalamu.lock', 'kalamu-cli.lock'];
/** Left out of the copy: the locks, the running app's channel, the
 *  second place its safety copies are sent to (the researcher's own), answers queued, the logs, and the webview's own
 *  profile, which remembers how the interface was last left (a folded sidebar, a column's width). */
const LEFT_OUT = new Set([
	...LOCKS,
	'kalamu-ipc.json',
	'second-place.json',
	'dialog-answers.json',
	'logs',
	'EBWebView'
]);

/** Whether a Kalamu holds this lock: Windows refuses a write to a file another process locked,
 *  and the byte written when nobody does is taken back, the file being empty by design. On a Mac
 *  a lock refuses nothing but another lock, so one is asked for, and let go at once. */
function held(lock: string): boolean {
	if (!existsSync(lock)) return false;
	if (process.platform === 'darwin') {
		const { status } = spawnSync('/usr/bin/lockf', ['-k', '-n', '-s', '-t', '0', lock, 'true']);
		// EX_TEMPFAIL: another process holds it.
		if (status !== 0 && status !== 75) throw new Error(`${lock} could not be checked (${status})`);
		return status === 75;
	}
	const file = openSync(lock, 'r+');
	try {
		writeSync(file, ' ');
		ftruncateSync(file, 0);
		return false;
	} catch {
		return true;
	} finally {
		closeSync(file);
	}
}

export class Library {
	constructor(private folder: string) {
		if (!existsSync(join(folder, 'jobs.sqlite'))) {
			throw new Error(
				`${folder} is not a Kalamu data folder (no jobs.sqlite). How to make the demo data folder is in docs/store-listing.md; --library names another.`
			);
		}
	}

	/** A copy to open in `language`, in the light theme, and what removes it. */
	copy(language: Language): { dirs: Folders; remove: () => void } {
		if (LOCKS.some((lock) => held(join(this.folder, lock)))) {
			throw new Error(`${this.folder} is open in Kalamu: quit it first`);
		}
		const root = mkdtempSync(join(tmpdir(), 'kalamu-store-'));
		const data = join(root, 'data');
		cpSync(this.folder, data, {
			recursive: true,
			filter: (from) => from === this.folder || !LEFT_OUT.has(basename(from))
		});
		const file = join(data, 'settings.json');
		const settings: Record<string, unknown> = existsSync(file)
			? JSON.parse(readFileSync(file, 'utf8'))
			: {};
		writeFileSync(
			file,
			JSON.stringify({
				...settings,
				language,
				theme: 'light',
				currency: 'USD',
				refresh_catalog: false
			})
		);
		return {
			dirs: { data, work: root },
			remove: () => rmSync(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 500 })
		};
	}
}
