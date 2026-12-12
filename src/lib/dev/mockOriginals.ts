// The pretend back end's search for a project's missing originals (#213): the sample letter of
// 1912, whose file is missing, is found by its content in the folder chosen, renamed, and the
// document uses it once confirmed. `?different-file`: the folder holds a file of its name but
// other content, which is shown and never used. `?slow-search`: the search goes on, telling how
// far it is, until Stop is clicked.

import { emit } from '@tauri-apps/api/event';
import type { FoundOriginal } from '../bindings/FoundOriginal.js';
import type { MissingOriginal } from '../bindings/MissingOriginal.js';
import type { OriginalsSearch } from '../bindings/OriginalsSearch.js';
import { documentsIn, relinkedPaths } from './mockProjects.js';

declare global {
	interface Window {
		__kalamuRelinked?: FoundOriginal[];
	}
}

let stopSearch: (() => void) | null = null;

/** The sample project's originals missing: its letters of 1912 not found again yet. */
function missing(): MissingOriginal[] {
	return documentsIn({})
		.filter(
			(d) => d.source.file_name.startsWith('lettre-1912') && !relinkedPaths.has(d.source.path)
		)
		.map((d) => ({
			path: d.source.path,
			file_name: d.source.file_name,
			sha256: d.source.sha256,
			size_bytes: d.source.size_bytes,
			documents: [d.title]
		}));
}

function searched(folder: string, stopped: boolean): OriginalsSearch {
	const query = new URLSearchParams(location.search);
	const wanted = missing();
	const at = (name: string) => `${folder}\\1912\\${name}`;
	if (stopped || query.has('different-file'))
		return {
			folder,
			found: [],
			different: stopped
				? []
				: wanted.map((m) => ({
						found: at(m.file_name),
						file_name: m.file_name,
						documents: m.documents
					})),
			missing: wanted,
			looked_at: stopped ? 1_204 : 2_318,
			stopped,
			cut_short: false
		};
	return {
		folder,
		found: wanted.map((m) => ({
			path: m.path,
			found: at('scan 0042.pdf'),
			sha256: m.sha256,
			documents: m.documents
		})),
		different: [],
		missing: [],
		looked_at: 2_318,
		stopped: false,
		cut_short: false
	};
}

/** Answers a command of the originals' search, or `undefined` for any other. */
export function originalsCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'find_originals': {
			const folder = String(a.folder);
			if (!new URLSearchParams(location.search).has('slow-search')) return searched(folder, false);
			void emit('originals-progress', { looked_at: 1_204, hashed: 3 });
			return new Promise<OriginalsSearch>((resolve) => {
				stopSearch = () => resolve(searched(folder, true));
			});
		}
		case 'stop_finding_originals':
			stopSearch?.();
			stopSearch = null;
			return null;
		case 'relink_originals': {
			const found = a.found as FoundOriginal[];
			window.__kalamuRelinked = found;
			for (const f of found) relinkedPaths.add(f.path);
			return documentsIn({}).filter((d) => found.some((f) => f.path === d.source.path)).length;
		}
		default:
			return undefined;
	}
}
