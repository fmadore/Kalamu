// The copies of the job database in the browser preview: three daily copies and one made
// before an update. `?database=damaged`: the check after launch found damage; `=skipped`: the
// day's copy was not made, the disk too full; `=none`: no copy yet; `=restored`: a copy was
// opened at this launch. `?unreadable`: one job this version cannot read. `?second=…`: a second
// place for the copies (see below).

import type { BringIn } from '#lib/bindings/BringIn.js';
import type { DatabaseCopies } from '#lib/bindings/DatabaseCopies.js';
import type { DatabaseCopy } from '#lib/bindings/DatabaseCopy.js';
import type { SecondPlaceCheck } from '#lib/bindings/SecondPlaceCheck.js';
import type { SecondPlaceView } from '#lib/bindings/SecondPlaceView.js';
import type { UnreadableJob } from '#lib/bindings/UnreadableJob.js';

const FOLDER = 'C:\\Users\\you\\AppData\\Local\\Kalamu Data\\backups';
const DAY = 86_400_000;

function copy(kind: DatabaseCopy['kind'], daysAgo: number, stamp: string): DatabaseCopy {
	const name = `jobs-${kind.replace('_', '-')}-${stamp}.sqlite`;
	return {
		name,
		kind,
		made: Date.now() - daysAgo * DAY,
		bytes: 48_300_000 - daysAgo * 120_000,
		path: `${FOLDER}\\${name}`
	};
}

/** The second place (#304): `?second=on` one chosen with a copy there; `=unreachable` its
 *  folder not plugged in; `=kept` held back by a project kept on this computer. `?kept` alone:
 *  a project kept on this computer refuses one. */
const SECOND = 'C:\\Users\\you\\OneDrive\\Kalamu safety copies';
let second: SecondPlaceView | null = null;
let secondRead = false;
/** A copy brought in, listed after it. */
let brought: DatabaseCopy | null = null;

function secondPlace(): SecondPlaceView | null {
	if (secondRead) return second;
	secondRead = true;
	const mode = new URLSearchParams(location.search).get('second');
	if (!mode) return null;
	const there = {
		name: 'jobs-daily-2026-11-25-091204.sqlite',
		made: Date.now(),
		bytes: 48_300_000
	};
	second = {
		folder: SECOND,
		there,
		status:
			mode === 'unreachable'
				? { kind: 'unreachable', detail: 'D:\\ is not there' }
				: mode === 'kept'
					? { kind: 'kept_here', projects: ['Entretiens'] }
					: { kind: 'already_there' }
	};
	return second;
}

function keptHere(): string[] {
	return new URLSearchParams(location.search).has('kept') ? ['Entretiens'] : [];
}

function check(folder: string): SecondPlaceCheck {
	const inside = folder.includes('Kalamu Data');
	return {
		folder: `${folder}\\Kalamu safety copies`,
		synced: inside
			? null
			: folder.includes('OneDrive')
				? { kind: 'service', name: 'OneDrive' }
				: { kind: 'unknown' },
		refusal: inside ? { kind: 'inside_data' } : null,
		kept_here: keptHere()
	};
}

/** A folder chosen: the copy sent there, or with `?small` (#381) refused, its disk too small to
 *  keep 1 GB free beyond the copy, as a 50 MB disk image is. */
function choose(folder: string | null): DatabaseCopies {
	secondRead = true;
	const small = new URLSearchParams(location.search).has('small');
	second = folder
		? {
				folder: `${folder}\\Kalamu safety copies`,
				there: small
					? null
					: { name: 'jobs-daily-2026-11-25-091204.sqlite', made: Date.now(), bytes: 48_300_000 },
				status: small ? { kind: 'skipped', needed: 360_000, free: 52_000_000 } : { kind: 'sent' }
			}
		: null;
	return copies();
}

function bringIn(path: string): BringIn {
	if (!path.endsWith('.sqlite')) return { kind: 'not_kalamu', detail: 'file is not a database' };
	brought = copy('brought_in', 9, '2026-11-16-174502');
	return { kind: 'ready', copy: brought };
}

function copies(): DatabaseCopies {
	const mode = new URLSearchParams(location.search).get('database');
	const kept =
		mode === 'none'
			? []
			: [
					copy('daily', 0, '2026-11-25-091204'),
					copy('daily', 1, '2026-11-24-083311'),
					copy('daily', 2, '2026-11-23-101540'),
					copy('before_update', 2, '2026-11-23-101538')
				];
	if (brought) kept.push(brought);
	return {
		folder: FOLDER,
		copies: kept,
		damaged: mode === 'damaged' ? 'database disk image is malformed' : null,
		checked: true,
		skipped: mode === 'skipped' ? { needed: 48_300_000, free: 812_000_000 } : null,
		restored: mode === 'restored' ? (kept[1]?.name ?? null) : null,
		restore_failed: null,
		started_empty: false,
		second_place: secondPlace()
	};
}

/** The jobs `app_info` names as unreadable. */
export function unreadableJobs(): UnreadableJob[] {
	return new URLSearchParams(location.search).has('unreadable')
		? [
				{
					id: '00000000-0000-0000-0000-00000000dead',
					name: 'Registres paroissiaux',
					reason: 'unknown variant `divination`'
				}
			]
		: [];
}

export function databaseCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'database_copies':
			return copies();
		case 'open_database_copy':
			// The app restarts with the copy; here the page reloads, as it would.
			console.info('open_database_copy', a.name);
			location.reload();
			return null;
		case 'check_second_place':
			return check(String(a.folder));
		case 'set_second_place':
			return choose(typeof a.folder === 'string' ? a.folder : null);
		case 'bring_in_database_copy':
			return bringIn(String(a.path));
		default:
			return undefined;
	}
}
