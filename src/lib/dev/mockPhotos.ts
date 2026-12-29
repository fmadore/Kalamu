// The sample data's photographs from a reading room (#216): with `?photos`, Add folder picks a
// folder where IMG_0142 and IMG_0143 are the same page taken twice (the second sharper) and
// IMG_0150 is blurred, and `check_photos` answers as the engine would. With `?sideways`, it picks
// a folder where IMG_0202 and IMG_0203 lie on their side until they are turned (#607), and the
// second page of the PDF that Add files picks does too.

import type { InputWarning } from '../bindings/InputWarning.js';
import type { PhotoChecks } from '../bindings/PhotoChecks.js';
import type { PageChange } from '../bindings/PageChange.js';
import type { PhotoToPrepare } from '../bindings/PhotoToPrepare.js';
import type { Preparation } from '../bindings/Preparation.js';
import type { PreparationsSaved } from '../bindings/PreparationsSaved.js';
import type { PreparedPage } from '../bindings/PreparedPage.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import SAMPLE_SCAN from './sample-scan.jpg?inline';

export const READING_ROOM = 'C:\\Archives\\Salle de lecture';
export const READING_ROOM_PHOTOS = [
	'IMG_0142.jpg',
	'IMG_0143.jpg',
	'IMG_0144.jpg',
	'IMG_0150.jpg'
].map((name) => `${READING_ROOM}\\${name}`);

export const BOX = 'C:\\Archives\\Boîte 12';
export const BOX_PHOTOS = ['IMG_0201.jpg', 'IMG_0202.jpg', 'IMG_0203.jpg', 'IMG_0204.jpg'].map(
	(name) => `${BOX}\\${name}`
);

const scan = SAMPLE_SCAN.replace(/^data:[^,]*,/, '');

/** The pages of `source` that lie on their side, a page turned by a quarter being upright. */
function sideways(source: SourceFile): InputWarning[] {
	const lying = /^IMG_020[23]\./.test(source.file_name);
	const turns = keptFor(source)[0]?.preparation.turns ?? 0;
	return lying && turns % 2 === 0 ? [{ source_id: source.id, kind: 'sideways', pages: [1] }] : [];
}

/** What the engine would find among these photographs. */
function findings(sources: SourceFile[]): PhotoChecks {
	const named = (name: string) => sources.find((s) => s.file_name === name);
	const warnings: InputWarning[] = [];
	const [first, second, blurred] = [
		named('IMG_0142.jpg'),
		named('IMG_0143.jpg'),
		named('IMG_0150.jpg')
	];
	if (first && second) {
		warnings.push({
			source_id: second.id,
			kind: 'same_page',
			other: first.id,
			keep: second.id,
			clearly_sharper: true
		});
	}
	if (blurred) warnings.push({ source_id: blurred.id, kind: 'blurred' });
	warnings.push(...sources.flatMap(sideways));
	const shown = [first, second, blurred].filter((s): s is SourceFile => !!s);
	return {
		warnings,
		views: shown.map((s) => ({ source_id: s.id, page: scan, detail: scan }))
	};
}

/** The preparations kept (#53), by page: the file's SHA-256 and frame, as the job database
 * keeps them. */
const kept = new Map<string, PreparedPage>();

/** The file and frame page `page` of `source` is read under. */
function identity(source: SourceFile, page: number): { sha256: string; frame: number } {
	let first = 1;
	for (const file of source.pages ?? []) {
		const frames = Math.max(file.frames, 1);
		if (page < first + frames) return { sha256: file.sha256, frame: page - first + 1 };
		first += frames;
	}
	return { sha256: source.sha256, frame: page };
}

/** The preparations kept for the pages of `source`, as the engine attaches them. */
export function keptFor(source: SourceFile): PreparedPage[] {
	const pages = Math.max(source.page_count ?? 1, 1);
	const out: PreparedPage[] = [];
	for (let page = 1; page <= pages; page++) {
		const { sha256, frame } = identity(source, page);
		const found = kept.get(`${sha256}:${frame}`);
		if (found && !out.includes(found)) out.push(found);
	}
	return out;
}

const asPhotographed = (p: Preparation) => p.turns % 4 === 0 && !p.crop && p.fold === null;

export function photoCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'page_to_prepare': {
			const source = a.source as SourceFile;
			const page = a.page as number;
			const { sha256, frame } = identity(source, page);
			const file = source.pages?.find((p) => p.sha256 === sha256);
			const answer: PhotoToPrepare = {
				page: {
					page,
					pages: Math.max(source.page_count ?? 1, 1),
					width: 1200,
					height: 1600,
					preparation: kept.get(`${sha256}:${frame}`)?.preparation ?? null,
					split_as_photographed: false,
					file_name: file?.file_name ?? source.file_name
				},
				preview: { mime: 'image/jpeg', data: scan }
			};
			return answer;
		}
		case 'save_preparations': {
			const source = a.source as SourceFile;
			const changes = a.changes as PageChange[];
			const before: PageChange[] = changes.map(({ page }) => {
				const { sha256, frame } = identity(source, page);
				const had = kept.get(`${sha256}:${frame}`)?.preparation;
				return { page, preparation: had ?? { turns: 0, crop: null, fold: null } };
			});
			for (const { page, preparation } of changes) {
				const { sha256, frame } = identity(source, page);
				if (asPhotographed(preparation)) kept.delete(`${sha256}:${frame}`);
				else kept.set(`${sha256}:${frame}`, { sha256, frame, preparation });
			}
			const saved: PreparationsSaved = { prepared: keptFor(source), before };
			return saved;
		}
		case 'check_photos':
			// A moment, as the engine takes to read the photographs.
			return new Promise((resolve) =>
				setTimeout(() => resolve(findings(a.sources as SourceFile[])), 300)
			);
		case 'check_sides': {
			const [first] = a.sources as SourceFile[];
			const lies = new URLSearchParams(location.search).has('sideways') && first?.kind === 'pdf';
			const found: InputWarning[] = lies
				? [{ source_id: first.id, kind: 'sideways', pages: [2] }]
				: [];
			return new Promise((resolve) => setTimeout(() => resolve(found), 300));
		}
		case 'stop_photo_checks':
			return null;
		// The sample photographs are tall pages of plenty of pixels: nothing to warn of, turned,
		// cropped or split as they may be, but for those lying on their side.
		case 'source_warnings':
			return sideways(a.source as SourceFile);
		// The engine's counting on, for numbers and folios: enough for the sample data.
		case 'labels_after': {
			const start = String(a.start).trim();
			const out: string[] = [];
			let last = start;
			for (let i = 0; i < Number(a.count); i++) {
				const folio = /^(.*?)(\d+)(\s?)([rv])$/.exec(last);
				const number = /^(.*?)(\d+)$/.exec(last);
				if (folio) {
					const [, before, n, space, side] = folio;
					last = side === 'r' ? `${before}${n}${space}v` : `${before}${Number(n) + 1}${space}r`;
				} else if (number) last = `${number[1]}${Number(number[2]) + 1}`;
				else return null;
				out.push(last);
			}
			return out;
		}
		default:
			return undefined;
	}
}
