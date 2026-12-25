// The sample data's library (#286): an address with `collection` in it reads as a work in two
// volumes, any other https address as a register of six pages, each thumbnail the sample scan.
// Fetching answers after a moment with the pages chosen, made one document as the engine would;
// Stop meanwhile answers at once with the first page only, stopped. An address with `refused`
// in it is refused as a library refuses, one on `localhost` as Kalamu refuses this computer.
// No request leaves the browser.

import type { ImageDocument } from '../bindings/ImageDocument.js';
import type { InspectedFile } from '../bindings/InspectedFile.js';
import type { LibraryFetched } from '../bindings/LibraryFetched.js';
import type { LibraryRead } from '../bindings/LibraryRead.js';
import type { PageFile } from '../bindings/PageFile.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import type { Volume } from '../bindings/Volume.js';
import { say } from './mockNames.js';
import SAMPLE_SCAN from './sample-scan.jpg?inline';

const FOLDER = 'C:\\Users\\you\\AppData\\Local\\Kalamu Data\\libraries\\3f2a9c0d41b7e865';
const LABELS = [
	say('Front cover', 'Plat supérieur'),
	'f. 1r',
	'f. 1v',
	'f. 2r',
	'f. 2v',
	say('Back cover', 'Plat inférieur')
];
const LIBRARY = say('Example College Library', 'Bibliothèque de l’Exemple');
const HOLDER = say('Holding Institution', 'Établissement de conservation');
const SHELFMARK = say('Shelfmark', 'Cote');
const CALL_NUMBER = say('MS. Example. c. 1', 'Ms. Exemple 1');
const DATE = say('Date Statement', 'Date');
const TERMS = say(
	'Photo: © Example College Library. Licensed under CC BY-NC 4.0.',
	'Photo : © Bibliothèque de l’Exemple. Licence CC BY-NC 4.0.'
);

function volume(address: string): Volume {
	return {
		address,
		version: 3,
		label: say('Register of a district office, 1904', 'Registre d’un bureau de cercle, 1904'),
		rights: {
			licence: 'http://creativecommons.org/licenses/by-nc/4.0/',
			statement: {
				label: say('Terms of Use', 'Conditions d’utilisation'),
				value: TERMS
			}
		},
		metadata: [
			{ label: SHELFMARK, value: CALL_NUMBER },
			{ label: HOLDER, value: LIBRARY },
			{ label: DATE, value: '1904' }
		],
		offered: [
			{ field: 'repository', value: LIBRARY, from: HOLDER },
			{ field: 'shelfmark', value: CALL_NUMBER, from: SHELFMARK },
			{ field: 'date', value: '1904', from: DATE },
			{
				field: 'url',
				value: address,
				from: 'address'
			},
			{
				field: 'rights',
				value: `${TERMS} http://creativecommons.org/licenses/by-nc/4.0/`,
				from: 'rights'
			}
		],
		pages: LABELS.map((label, i) => ({
			index: i + 1,
			id: `${address}/canvas/${i + 1}`,
			label,
			width: 5000,
			height: 7000,
			thumbnail: `https://iiif.example.org/thumb/${i + 1}.jpg`,
			image: {
				width: 5000,
				height: 7000,
				service: { id: `https://iiif.example.org/iiif/p${i + 1}`, version: 2, level: 1 }
			},
			images: i === 2 ? 2 : 1
		}))
	};
}

function read(address: string): LibraryRead {
	if (!address.trim().startsWith('https://') && !address.trim().startsWith('http://')) {
		throw { id: 'library.address_scheme' };
	}
	// As Rust gives them: the sentence's id, and at most a short technical detail.
	if (address.includes('localhost')) throw { id: 'library.address_local' };
	if (address.includes('refused')) throw { id: 'library.refused', detail: 'HTTP 403' };
	if (address.includes('collection')) {
		return {
			kind: 'collection',
			address,
			version: 3,
			label: 'Annual reports of a mission station',
			rights: {},
			parts: [
				{
					label: '1910',
					address: 'https://iiif.example.org/1910/manifest.json',
					collection: false
				},
				{ label: '1911', address: 'https://iiif.example.org/1911/manifest.json', collection: false }
			]
		};
	}
	return { kind: 'volume', ...volume(address.trim()) };
}

function fetched(address: string, pages: number[], name: string): LibraryFetched {
	const v = volume(address);
	const chosen = v.pages.filter((p) => pages.length === 0 || pages.includes(p.index));
	const sources: SourceFile[] = chosen.map((p) => ({
		id: `00000000-0000-0000-0000-0000000007${String(p.index).padStart(2, '0')}`,
		path: `${FOLDER}\\p${String(p.index).padStart(4, '0')}.jpg`,
		file_name: `p${String(p.index).padStart(4, '0')}.jpg`,
		sha256: String(p.index).repeat(64).slice(0, 64),
		size_bytes: 480_000,
		kind: 'image',
		page_count: 1,
		duration_ms: null,
		split_spreads: false,
		even_out_volume: false
	}));
	const files: InspectedFile[] = sources.map((source) => ({
		path: source.path,
		source,
		warnings: [],
		error: null,
		pieces: null
	}));
	const pageFiles: PageFile[] = sources.map((s, i) => ({
		id: `page-${s.sha256.slice(0, 12)}`,
		path: s.path,
		file_name: s.file_name,
		sha256: s.sha256,
		size_bytes: s.size_bytes,
		frames: 1,
		// The canvas's label stays with where the page came from, as the engine keeps it (#52).
		origin: {
			manifest: address,
			canvas: chosen[i].id,
			index: chosen[i].index,
			image: `https://iiif.example.org/iiif/p${chosen[i].index}/full/2142,/0/default.jpg`,
			fetched_at: Date.now(),
			label: chosen[i].label
		}
	}));
	const docName = name.trim() || v.label;
	const document: ImageDocument = {
		source: {
			...sources[0],
			id: '00000000-0000-0000-0000-0000000007d0',
			path: `${FOLDER}\\${docName}`,
			file_name: docName,
			sha256: pageFiles.map((p) => p.sha256.slice(0, 4)).join(''),
			size_bytes: pageFiles.reduce((sum, p) => sum + p.size_bytes, 0),
			page_count: pageFiles.length,
			pages: pageFiles
		},
		notes: [],
		warnings: []
	};
	return { document, files, failed: [], stopped: false };
}

/** Stops the fetch under way, answering it with what was fetched so far. */
let stopping: (() => void) | null = null;

export function libraryCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'read_library_address':
			return new Promise((resolve, reject) =>
				setTimeout(() => {
					try {
						resolve(read(String(a.address ?? '')));
					} catch (e) {
						reject(e);
					}
				}, 300)
			);
		case 'library_thumbnail':
			return SAMPLE_SCAN;
		case 'fetch_library_pages': {
			const all = fetched(
				String(a.address ?? ''),
				(a.pages as number[]) ?? [],
				String(a.name ?? '')
			);
			return new Promise((resolve) => {
				const done = setTimeout(() => {
					stopping = null;
					resolve(all);
				}, 1500);
				stopping = () => {
					clearTimeout(done);
					stopping = null;
					const document = all.document && {
						...all.document,
						source: {
							...all.document.source,
							page_count: 1,
							pages: all.document.source.pages?.slice(0, 1)
						}
					};
					resolve({ ...all, document, files: all.files.slice(0, 1), stopped: true });
				};
			});
		}
		case 'stop_library_fetch':
			stopping?.();
			return null;
		default:
			return undefined;
	}
}
