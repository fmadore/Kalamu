// The sample data's texts written in a word processor: with `?texts`, Add files picks an interview
// saved by LibreOffice, with a map, a photograph and comments in its margins, and field notes saved
// by Word that hold words alone (#590).

import type { InspectedFile } from '../bindings/InspectedFile.js';
import { source } from './mockJobs.js';

const FOLDER = 'C:\\Archives\\Entretiens';
export const TEXTS = [`${FOLDER}\\entretien-kankan.odt`, `${FOLDER}\\notes-terrain.docx`];

/** A text as it is added: how it is read, and what it holds beside its words. */
export function inspectedText(path: string, id: string): InspectedFile {
	const libreOffice = path.endsWith('.odt');
	return {
		path,
		source: {
			...source,
			id,
			path,
			file_name: path.split('\\').pop() ?? path,
			sha256: (libreOffice ? '0d' : 'd0').repeat(32),
			size_bytes: 48_000,
			kind: 'text',
			page_count: null,
			read_as: libreOffice ? 'open_document' : 'word_in_full'
		},
		warnings: libreOffice ? [{ source_id: id, kind: 'only_words', pictures: 2, comments: 3 }] : [],
		error: null,
		pieces: null
	};
}
