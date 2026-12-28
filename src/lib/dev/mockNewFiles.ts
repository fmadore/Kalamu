// The pretend back end's look for what is new in the project's folders (#589). By default
// nothing came. `?new-files`: photographs and a scan came into the letters' folder and one
// number into the bulletins', a folder is on a disk unplugged, two files were left out before,
// and Downloads, mostly not the project's, is not looked in. `?new-files=many`: hundreds came.
// `?slow-look`: the look asked goes on, telling how far it is, until Stop is clicked.

import { emit } from '@tauri-apps/api/event';
import type { FolderAsk } from '../bindings/FolderAsk.js';
import type { InputKind } from '../bindings/InputKind.js';
import type { Job } from '../bindings/Job.js';
import type { NewCount } from '../bindings/NewCount.js';
import type { NewFile } from '../bindings/NewFile.js';
import type { NewFiles } from '../bindings/NewFiles.js';
import type { NewInFolder } from '../bindings/NewInFolder.js';
import type { Pipeline } from '../bindings/Pipeline.js';
import type { ReadLike } from '../bindings/ReadLike.js';
import { say } from './mockNames.js';
import { documentsIn } from './mockProjects.js';

declare global {
	interface Window {
		/** What the interface asked: files left out, folders to look in or not. */
		__kalamuLeftOut?: string[];
		__kalamuFolders?: { folder: string; ask: FolderAsk }[];
	}
}

const LETTERS = say('C:\\Archives\\Letters 1956', 'C:\\Archives\\Lettres 1956');
const BULLETINS = 'C:\\Archives\\Bulletin';
const DISK = 'E:\\Interviews 2024';
const DOWNLOADS = 'C:\\Users\\me\\Downloads';

const query = () => new URLSearchParams(location.search);
const nameOf = (path: string) => path.split('\\').pop() ?? path;
const DAY = 86_400_000;

function file(folder: string, name: string, kind: InputKind, within = '', days = 1): NewFile {
	return {
		path: [folder, within, name].filter(Boolean).join('\\'),
		file_name: name,
		within,
		kind,
		size_bytes: 2_400_000 + name.length * 1_000,
		modified_ms: Date.now() - days * DAY
	};
}

/** What each folder holds that the project did not when the page was opened. */
function onDisk(): Record<string, NewFile[]> {
	if (!query().has('new-files')) return { [LETTERS]: [], [BULLETINS]: [] };
	const second = say('Second visit', 'Deuxième visite');
	const many =
		query().get('new-files') === 'many'
			? Array.from({ length: 450 }, (_, i) => file(LETTERS, `IMG_${5000 + i}.jpg`, 'image', second))
			: [];
	return {
		[LETTERS]: [
			file(LETTERS, 'IMG_4012.jpg', 'image', second),
			file(LETTERS, 'IMG_4013.jpg', 'image', second),
			file(LETTERS, say('envelope.jpg', 'enveloppe.jpg'), 'image'),
			file(LETTERS, say('receipt.pdf', 'recu.pdf'), 'pdf'),
			...many
		],
		[BULLETINS]: [file(BULLETINS, 'bulletin-1957-07.pdf', 'pdf', '', 3)]
	};
}

const before = say('blurred.jpg', 'floue.jpg');
let disk: Record<string, NewFile[]> | null = null;
/** Paths left out; two of the letters' folder were before. */
const leftOut = new Set<string>([`${LETTERS}\\${before}`, `${LETTERS}\\thumbnail.png`]);
const stopped = new Set<string>();
const asked = new Set<string>();
let stopLook: (() => void) | null = null;

function folders(): NewInFolder[] {
	disk ??= onDisk();
	const held = new Set(documentsIn({}).map((d) => d.source.path));
	const all = [
		...Object.entries(disk),
		...(query().has('new-files') ? [[DISK, []] as [string, NewFile[]]] : []),
		...(asked.has(DOWNLOADS) ? [[DOWNLOADS, []] as [string, NewFile[]]] : [])
	];
	return all
		.filter(([folder]) => !stopped.has(folder))
		.map(([folder, files]) => {
			const old =
				folder === LETTERS && query().has('new-files')
					? [
							file(LETTERS, before, 'image', '', 40),
							file(LETTERS, 'thumbnail.png', 'image', '', 40)
						]
					: [];
			const there = [...files, ...old].filter((f) => !held.has(f.path));
			return {
				folder,
				name: nameOf(folder),
				deep: folder === LETTERS || !(folder === BULLETINS || folder === DOWNLOADS),
				new: there.filter((f) => !leftOut.has(f.path)),
				left_out: there.filter((f) => leftOut.has(f.path)),
				away: folder === DISK,
				cut_short: false
			};
		});
}

function look(job: Job, withLeftOut: boolean, wasStopped = false): NewFiles {
	const found = folders().map((f) => (withLeftOut ? f : { ...f, left_out: [] }));
	const like = (kind: InputKind): ReadLike => ({
		kind,
		job_id: job.id,
		name: job.name,
		task: job.task
	});
	return {
		folders: wasStopped ? found.slice(0, 1) : found,
		not_looked_in: [
			...(query().has('new-files') && !asked.has(DOWNLOADS)
				? [{ folder: DOWNLOADS, name: nameOf(DOWNLOADS), stopped: false }]
				: []),
			...[...stopped].map((folder) => ({ folder, name: nameOf(folder), stopped: true }))
		],
		like: [like('image'), like('pdf')],
		stopped: wasStopped
	};
}

/** A job's set-up as a pipeline that is not saved, as `Engine::pipeline_of` gives it. */
function pipelineOf(job: Job): Pipeline {
	return {
		id: '',
		name: job.name,
		task: job.task,
		setups: job.setups.map((s) => ({
			provider: s.provider,
			model: s.model,
			preset_id: s.prompt.preset_id,
			label: s.label,
			options: s.options
		})),
		settings: job.settings,
		formats: job.output.formats,
		destination: job.output.destination,
		updated_at: 0
	};
}

/** Answers a command of the look for new files, or `undefined` for any other. `job` is the
 * sample job that read the project's documents. */
export function newFilesCommand(cmd: string, a: Record<string, unknown>, job: Job): unknown {
	switch (cmd) {
		case 'count_new_files':
			return folders()
				.filter((f) => f.new.length > 0)
				.map((f): NewCount => ({ folder: f.folder, name: f.name, files: f.new.length }));
		case 'find_new_files': {
			const withLeftOut = Boolean(a.leftOut);
			if (!query().has('slow-look')) return look(job, withLeftOut);
			void emit('new-files-progress', { looked_at: 1_204, hashed: 3 });
			return new Promise<NewFiles>((resolve) => {
				stopLook = () => resolve(look(job, withLeftOut, true));
			});
		}
		case 'stop_looking_for_new_files':
			stopLook?.();
			stopLook = null;
			return null;
		case 'leave_new_files_out': {
			const paths = (a.files as NewFile[]).map((f) => f.path);
			for (const path of paths) leftOut.add(path);
			window.__kalamuLeftOut = paths;
			return null;
		}
		case 'ask_of_project_folder': {
			const folder = String(a.folder);
			const ask = a.ask as FolderAsk;
			window.__kalamuFolders = [...(window.__kalamuFolders ?? []), { folder, ask }];
			if (ask === 'stop') stopped.add(folder);
			else {
				stopped.delete(folder);
				asked.add(folder);
				if (ask === 'through')
					disk = { ...(disk ?? onDisk()), [folder]: [file(folder, 'IMG_0001.jpg', 'image')] };
			}
			return null;
		}
		case 'job_pipeline':
			return a.id === job.id ? pipelineOf(job) : undefined;
		default:
			return undefined;
	}
}
