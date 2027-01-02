import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { OcrXmlImport } from './bindings/OcrXmlImport.js';
import type { OcrXmlLook } from './bindings/OcrXmlLook.js';
import type { OcrXmlPreview } from './bindings/OcrXmlPreview.js';
import type { ScanDoubt } from './bindings/ScanDoubt.js';
import type { ScanLook } from './bindings/ScanLook.js';

const app = vi.hoisted(() => ({
	looks: {} as Record<string, OcrXmlLook>,
	measured: [] as [string[], [number, number][]][],
	asked: null as OcrXmlImport | null,
	joined: [] as unknown[]
}));
vi.mock('./tauri.js', () => ({
	api: {
		expandPaths: async (paths: string[]) => ({
			paths: [],
			refused: [],
			ocr_xml: paths.filter((p) => /\.xml$/i.test(p))
		})
	}
}));
vi.mock('./tauriOcrXml.js', () => ({
	ocrXmlApi: {
		look: async (paths: string[]) => paths.map((path) => app.looks[path]),
		lookAtScan: async (paths: string[], xmlPages: [number, number][]) => {
			app.measured.push([paths, xmlPages]);
			return {
				paths,
				file_name: paths[0].split('/').pop() ?? paths[0],
				kind: paths[0].endsWith('.pdf') ? ('pdf' as const) : ('image' as const),
				page_count: paths.length > 1 ? paths.length : xmlPages.length
			};
		},
		import: async (asked: OcrXmlImport) => {
			app.asked = asked;
			return { id: 'ocr-job' };
		}
	}
}));
vi.mock('./newJobStart.svelte.js', () => ({
	join: async (...given: unknown[]) => void app.joined.push(given)
}));
vi.mock('./state.svelte.js', () => ({ refreshJobs: async () => undefined }));

const { OcrXmlFile, OcrXmlImportState, xmlStem } = await import('./importOcrXml.svelte.js');

const preview = (over: Partial<OcrXmlPreview> = {}): OcrXmlPreview => ({
	format: 'page_xml',
	pages: 1,
	regions: 2,
	lines: 4,
	words: 12,
	right_to_left: false,
	reading_order: 'explicit',
	languages: ['fr'],
	page_info: [{ number: 1, width: 1200, height: 1700, regions: 2, lines: 4 }],
	...over
});

const scan = (paths: string[], doubts?: ScanDoubt[]): ScanLook => ({
	paths,
	file_name: paths[0].split('/').pop() ?? paths[0],
	kind: paths[0].endsWith('.pdf') ? 'pdf' : 'image',
	page_count: paths.length,
	...(doubts ? { doubts } : {})
});

const parsed = (
	path: string,
	over: Partial<OcrXmlPreview> = {},
	beside?: ScanLook
): OcrXmlLook => ({
	path,
	file_name: path.split('/').pop() ?? path,
	found: { kind: 'parsed', preview: preview(over) },
	...(beside ? { scan: beside } : {})
});

const refused = (path: string): OcrXmlLook => ({
	path,
	file_name: path.split('/').pop() ?? path,
	found: { kind: 'refused', line: 3, element: 'Page', message: 'missing imageHeight' }
});

beforeEach(() => {
	app.looks = {};
	app.measured = [];
	app.asked = null;
	app.joined = [];
});

describe('xmlStem', () => {
	it('strips .page.xml, .alto.xml and .xml endings', () => {
		expect(xmlStem('folio-01.page.xml')).toBe('folio-01');
		expect(xmlStem('issue.alto.xml')).toBe('issue');
		expect(xmlStem('scan.xml')).toBe('scan');
	});
});

describe('an XML file in the import', () => {
	it('pairs the scan beside it unless its page count or proportions disagree', () => {
		const paired = (doubts?: ScanDoubt[]) =>
			new OcrXmlFile(parsed('/f1.page.xml', {}, scan(['/f1.png'], doubts))).scan?.paths ?? null;
		expect(paired()).toEqual(['/f1.png']);
		expect(paired([{ kind: 'unmeasured' }])).toEqual(['/f1.png']);
		expect(paired([{ kind: 'page_count', xml_pages: 1, scan_pages: 3 }])).toBeNull();
		expect(
			paired([
				{
					kind: 'dimensions',
					page: 1,
					xml_width: 1200,
					xml_height: 1700,
					scan_width: 1700,
					scan_height: 1100
				}
			])
		).toBeNull();
	});

	it('reuses the scan found beside the file without calling lookAtScan again', async () => {
		const beside = scan(['/f1.png'], [{ kind: 'page_count', xml_pages: 1, scan_pages: 2 }]);
		const file = new OcrXmlFile(parsed('/f1.page.xml', {}, beside));
		await file.pair(['/f1.png']);
		expect(file.scan).toEqual(beside);
		expect(app.measured).toEqual([]);
		await file.pair(['/other.pdf']);
		expect(file.scan?.paths).toEqual(['/other.pdf']);
		expect(app.measured).toEqual([[['/other.pdf'], [[1200, 1700]]]]);
	});
});

describe('OcrXmlImportState', () => {
	it('combines single-page XML files into one ordered document by default and supports reordering', async () => {
		app.looks = {
			'/folio-01.page.xml': parsed(
				'/folio-01.page.xml',
				{ languages: ['fr'] },
				scan(['/folio.pdf'])
			),
			'/folio-02.page.xml': parsed(
				'/folio-02.page.xml',
				{ languages: ['ar'] },
				scan(['/folio.pdf'])
			)
		};
		const state = new OcrXmlImportState();
		expect(await state.add(['/folio-01.page.xml', '/folio-02.page.xml', '/ignore.jpg'])).toBe(2);
		expect(state.canCombine).toBe(true);
		expect(state.combining).toBe(true);
		expect(state.documentCount).toBe(1);
		expect(state.languages).toEqual(['fr', 'ar']);
		expect(state.combinedScan?.paths).toEqual(['/folio.pdf']);

		state.move(1, -1);
		expect(state.ready.map((f) => f.look.path)).toEqual([
			'/folio-02.page.xml',
			'/folio-01.page.xml'
		]);

		state.docName = 'Folio 1';
		await state.import(undefined);
		expect(app.asked).toEqual({
			name: 'Folio 1',
			documents: [
				{
					name: 'Folio 1',
					files: ['/folio-02.page.xml', '/folio-01.page.xml'],
					scan_paths: ['/folio.pdf']
				}
			],
			languages: { mode: 'explicit', languages: ['fr', 'ar'] }
		});
	});

	it('imports each file as its own document when combine is turned off and skips refused files', async () => {
		app.looks = {
			'/a.page.xml': parsed('/a.page.xml', { languages: ['fr'] }, scan(['/a.png'])),
			'/bad.xml': refused('/bad.xml'),
			'/b.page.xml': parsed('/b.page.xml', { languages: ['fr'] })
		};
		const state = new OcrXmlImportState();
		await state.add(Object.keys(app.looks));
		state.combine = false;
		expect(state.documentCount).toBe(2);
		state.name = 'Two folios';
		const project = { id: 'p', name: 'Archive' };
		await state.import(project);
		expect(app.asked).toEqual({
			name: 'Two folios',
			documents: [
				{ files: ['/a.page.xml'], scan_paths: ['/a.png'] },
				{ files: ['/b.page.xml'], scan_paths: undefined }
			],
			languages: { mode: 'explicit', languages: ['fr'] }
		});
		expect(app.joined).toEqual([['ocr-job', project]]);
	});
});
