// Settings › General › Storage in the browser preview: a data folder of about 9 GB, and a move
// that copies in a few seconds. `?storage=moved`: moved at this launch; `=failed`: a move that
// could not be finished; `=missing`: the moved folder was not found; `=store`: the Mac App
// Store's build, which cannot move it; `=refused`: every destination is in OneDrive; `=back`:
// moved, and every destination is the folder the data was moved from (#382).

import { emit } from '@tauri-apps/api/event';
import type { MoveCheck } from '#lib/bindings/MoveCheck.js';
import type { StorageReport } from '#lib/bindings/StorageReport.js';

const FOLDER = 'C:\\Users\\you\\AppData\\Local\\Kalamu Data';
let waiting: string | null = null;
let timer: ReturnType<typeof setInterval> | null = null;

function mode(): string | null {
	return new URLSearchParams(location.search).get('storage');
}

function report(): StorageReport {
	const m = mode();
	const moved = m === 'moved' || m === 'back';
	return {
		folder: moved ? 'E:\\Kalamu Data' : FOLDER,
		measured: {
			parts: [
				{ part: 'models', bytes: 6_420_000_000, files: 9 },
				{ part: 'job_database', bytes: 1_310_000_000, files: 2 },
				{ part: 'safety_copies', bytes: 980_000_000, files: 4 },
				{ part: 'originals', bytes: 412_000_000, files: 1_840 },
				{ part: 'vectors', bytes: 96_000_000, files: 1 },
				{ part: 'search_index', bytes: 61_000_000, files: 1 },
				{ part: 'frozen', bytes: 23_000_000, files: 312 },
				{ part: 'logs', bytes: 8_400_000, files: 30 },
				{ part: 'working', bytes: 3_100_000, files: 12 },
				{ part: 'other', bytes: 1_900_000, files: 41 }
			],
			bytes: 9_315_400_000,
			files: 2_252,
			unreadable: 0
		},
		free: 38_200_000_000,
		previous: moved ? FOLDER : null,
		waiting,
		copying: timer !== null,
		failed: m === 'failed' ? 'E:\\Kalamu Data' : null,
		moved_from: m === 'moved' ? FOLDER : null,
		missing: m === 'missing' ? 'E:\\Kalamu Data' : null,
		can_move: m !== 'store'
	};
}

function check(folder: string): MoveCheck {
	if (mode() === 'refused') {
		return { plan: null, refusal: { kind: 'synced', service: 'OneDrive' } };
	}
	if (mode() === 'back') {
		return { plan: null, refusal: { kind: 'moved_from', folder: FOLDER } };
	}
	return {
		plan: {
			from: FOLDER,
			to: `${folder}\\Kalamu Data`,
			bytes: 9_300_000_000,
			files: 2_220,
			free: 412_000_000_000,
			warning: null
		},
		refusal: null
	};
}

/** Copies in about four seconds, as the shell sends its progress. */
function move(folder: string): null {
	const total = 9_300_000_000;
	let bytes = 0;
	timer = setInterval(() => {
		bytes = Math.min(total, bytes + total / 25);
		void emit('storage-move', {
			stage: 'copying',
			bytes,
			total,
			files: Math.round((2_220 * bytes) / total),
			total_files: 2_220
		});
		if (bytes >= total && timer) {
			clearInterval(timer);
			timer = null;
			waiting = `${folder}\\Kalamu Data`;
			void emit('storage-move', { stage: 'done', to: waiting });
		}
	}, 160);
	return null;
}

export function storageCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'storage_report':
			return report();
		case 'show_folder':
			return null;
		case 'clear_listening_copies':
			return 3_100_000;
		case 'check_data_move':
			return check(String(a.folder));
		case 'move_data_folder':
			return move(String(a.folder));
		case 'cancel_data_move':
			if (timer) {
				clearInterval(timer);
				timer = null;
				void emit('storage-move', { stage: 'stopped' });
			}
			waiting = null;
			return null;
		case 'restart_to_move':
			location.reload();
			return null;
		default:
			return undefined;
	}
}
