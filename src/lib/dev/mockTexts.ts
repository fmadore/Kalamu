// The sample data's texts written in a word processor: with `?texts`, Add files picks an interview
// saved by LibreOffice, with a map, a photograph and comments in its margins, and field notes saved
// by Word that hold words alone (#590).

import type { InspectedFile } from '../bindings/InspectedFile.js';
import { source } from './mockJobs.js';

const FOLDER = 'C:\\Archives\\Entretiens';
export const TEXTS = [
	`${FOLDER}\\entretien-kankan.odt`,
	`${FOLDER}\\notes-terrain.docx`,
	`${FOLDER}\\memoire.rtf`,
	`${FOLDER}\\ouvrage.epub`,
	`${FOLDER}\\article.html`
];

/** A text as it is added: how it is read, and what it holds beside its words. */
export function inspectedText(path: string, id: string): InspectedFile {
	const ext = path.slice(path.lastIndexOf('.') + 1);
	const readAs =
		ext === 'odt'
			? 'open_document'
			: ext === 'rtf'
				? 'rtf'
				: ext === 'epub'
					? 'epub'
					: ext === 'html'
						? 'html'
						: 'word_in_full';
	const sha =
		ext === 'odt'
			? '0d'
			: ext === 'rtf'
				? 'f7'
				: ext === 'epub'
					? 'eb'
					: ext === 'html'
						? 'a7'
						: 'd0';
	const warnings: InspectedFile['warnings'] =
		ext === 'odt'
			? [{ source_id: id, kind: 'only_words', pictures: 2, comments: 3 }]
			: ext === 'epub'
				? [{ source_id: id, kind: 'only_words', pictures: 4, comments: 0 }]
				: [];
	return {
		path,
		source: {
			...source,
			id,
			path,
			file_name: path.split('\\').pop() ?? path,
			sha256: sha.repeat(32),
			size_bytes: 48_000,
			kind: 'text',
			page_count: null,
			read_as: readAs
		},
		warnings,
		error: null,
		pieces: null
	};
}
