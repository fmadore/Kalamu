// Placed extractions imported from PAGE XML and ALTO XML (#699), for the pretend back end:
// two single-page PAGE XML folios (French + Arabic RTL), a multi-page ALTO XML newspaper issue,
// and a malformed XML refused with element and line. `?ocrxml=all` picks folios + broken;
// `?ocrxml=alto` picks the multi-page ALTO; `?view=review-ocr` and `?view=jobs-ocr` open on an
// imported extraction (`&paired` with a paired PDF, `&mismatch-scan` pairs a mismatched PDF).
// Development builds only.

import type { Correction } from '../bindings/Correction.js';
import type { Job } from '../bindings/Job.js';
import type { JobSummary } from '../bindings/JobSummary.js';
import type { OcrXmlImport } from '../bindings/OcrXmlImport.js';
import type { OcrXmlLook } from '../bindings/OcrXmlLook.js';
import type { OcrXmlPreview } from '../bindings/OcrXmlPreview.js';
import type { PageRegions } from '../bindings/PageRegions.js';
import type { PieceView } from '../bindings/PieceView.js';
import type { ScanLook } from '../bindings/ScanLook.js';
import type { SourceFile } from '../bindings/SourceFile.js';
import { messages } from '../i18n/index.js';
import { job as sampleJob, source as sampleSource } from './mockJobs.js';
import { progressOf } from './mockLarge.js';
import { say } from './mockNames.js';

declare global {
	interface Window {
		/** What the PAGE/ALTO XML import was asked for, last. */
		__kalamuOcrXmlImported?: OcrXmlImport;
	}
}

const FOLDER = 'C:\\Archives\\Manuscrits\\';
export const FOLIO_1 = `${FOLDER}folio-01.page.xml`;
export const FOLIO_2 = `${FOLDER}folio-02.page.xml`;
export const GALLICA_ALTO = 'C:\\Archives\\Journaux\\bulletin-1957.alto.xml';
export const BROKEN_XML = `${FOLDER}broken.page.xml`;

export const FOLIO_PDF = `${FOLDER}folio.pdf`;
export const MISMATCH_PDF = `${FOLDER}short.pdf`;

const nameOf = (path: string) => path.split(/[\\/]/).pop() ?? path;

interface MockPage {
	width: number;
	height: number;
	label?: string;
	image_filename?: string;
	blocks: { x: number; y: number; width: number; height: number; text: string }[];
}

const PAGES_BY_FILE: Record<string, MockPage[]> = {
	[FOLIO_1]: [
		{
			width: 1200,
			height: 1700,
			label: 'f. 1r',
			image_filename: 'folio.pdf#page=1',
			blocks: [
				{
					x: 0.08,
					y: 0.1,
					width: 0.4,
					height: 0.18,
					text: 'Première colonne\nCahier des missions'
				},
				{
					x: 0.54,
					y: 0.1,
					width: 0.38,
					height: 0.18,
					text: 'Deuxième colonne\nBobo-Dioulasso, 1934'
				}
			]
		}
	],
	[FOLIO_2]: [
		{
			width: 1200,
			height: 1700,
			label: 'f. 1v',
			image_filename: 'folio.pdf#page=2',
			blocks: [
				{
					x: 0.12,
					y: 0.12,
					width: 0.76,
					height: 0.14,
					text: 'السلام عليكم ورحمة الله'
				}
			]
		}
	],
	[GALLICA_ALTO]: [
		{
			width: 1200,
			height: 1700,
			label: 'p. 1',
			image_filename: 'bulletin-1957.pdf',
			blocks: [
				{
					x: 0.1,
					y: 0.1,
					width: 0.8,
					height: 0.12,
					text: 'Bulletin mensuel d’information'
				}
			]
		},
		{
			width: 1200,
			height: 1700,
			label: 'p. 2',
			image_filename: 'bulletin-1957.pdf',
			blocks: [
				{
					x: 0.1,
					y: 0.1,
					width: 0.8,
					height: 0.12,
					text: 'Chronique des cercles'
				}
			]
		}
	]
};

function previewOf(path: string): OcrXmlPreview {
	const pages = PAGES_BY_FILE[path] ?? PAGES_BY_FILE[FOLIO_1];
	const alto = path === GALLICA_ALTO;
	const rtl = path === FOLIO_2;
	const allLines = pages.flatMap((p) =>
		p.blocks.flatMap((b) => b.text.split('\n').filter((l) => l.trim().length > 0))
	);
	const regions = pages.reduce((sum, p) => sum + p.blocks.length, 0);
	return {
		format: alto ? 'alto_xml' : 'page_xml',
		schema_version: alto ? 'v4' : '2019-07-15',
		creator: alto ? 'Gallica OCR 4.0' : 'eScriptorium / Kraken 5.2',
		created: '2026-10-12T09:30:00Z',
		pages: pages.length,
		regions,
		lines: allLines.length,
		words: allLines.join(' ').split(/\s+/).filter(Boolean).length,
		first_line: allLines[0],
		last_line: allLines[allLines.length - 1],
		right_to_left: rtl,
		script: rtl ? 'arabic' : 'latin',
		reading_order: alto ? 'document' : 'explicit',
		languages: rtl ? ['ar'] : ['fr'],
		image_filenames: pages.flatMap((p) => (p.image_filename ? [p.image_filename] : [])),
		page_info: pages.map((p, i) => ({
			number: i + 1,
			width: p.width,
			height: p.height,
			label: p.label,
			image_filename: p.image_filename,
			regions: p.blocks.length,
			lines: p.blocks.reduce((sum, b) => sum + b.text.split('\n').length, 0)
		})),
		notes: alto
			? []
			: [
					{ about: 'polygons_simplified', count: 2, pages: [1] },
					{ about: 'baselines_omitted', count: 2, pages: [1] }
				]
	};
}

function scanLookFor(paths: string[], xmlPages: [number, number][]): ScanLook {
	const first = paths[0] ?? FOLIO_PDF;
	const mismatch = first === MISMATCH_PDF;
	const pageCount = paths.length > 1 ? paths.length : mismatch ? 1 : Math.max(1, xmlPages.length);
	const doubts: NonNullable<ScanLook['doubts']> = [];
	if (xmlPages.length > 0 && pageCount !== xmlPages.length) {
		doubts.push({ kind: 'page_count', xml_pages: xmlPages.length, scan_pages: pageCount });
	}
	if (mismatch && xmlPages[0]) {
		doubts.push({
			kind: 'dimensions',
			page: 1,
			xml_width: xmlPages[0][0],
			xml_height: xmlPages[0][1],
			scan_width: 1700,
			scan_height: 1100
		});
	}
	return {
		paths,
		file_name: paths.length > 1 ? `${nameOf(first)} (+${paths.length - 1})` : nameOf(first),
		kind: first.toLowerCase().endsWith('.pdf') ? 'pdf' : 'image',
		page_count: pageCount,
		...(doubts.length > 0 ? { doubts } : {})
	};
}

function look(path: string): OcrXmlLook {
	const told = { path, file_name: nameOf(path) };
	if (path === BROKEN_XML) {
		return {
			...told,
			found: {
				kind: 'refused',
				line: 4,
				element: 'Page',
				message: 'missing required attribute imageHeight'
			}
		};
	}
	const preview = previewOf(path);
	const dims: [number, number][] = preview.page_info.map((p) => [p.width, p.height]);
	return {
		...told,
		found: { kind: 'parsed', preview },
		...(path === FOLIO_1 ? { scan: scanLookFor([FOLIO_PDF], dims) } : {})
	};
}

interface ImportedOcrState {
	job: Job;
	pieces: PieceView[];
	pagesBySource: Map<string, MockPage[]>;
}
let made: ImportedOcrState | null = null;

export const IMPORTED_OCR_JOB = '00000000-0000-0000-0000-0000000000jo';
const SETUP = '00000000-0000-0000-0000-0000000000o0';

function make(asked: OcrXmlImport): ImportedOcrState {
	const pagesBySource = new Map<string, MockPage[]>();
	const sources: SourceFile[] = asked.documents.map((doc, docIndex) => {
		const id = `00000000-0000-0000-0000-0000000000o${docIndex + 1}`;
		const allPages: MockPage[] = doc.files.flatMap(
			(f) => PAGES_BY_FILE[f] ?? PAGES_BY_FILE[FOLIO_1]
		);
		pagesBySource.set(id, allPages);
		const firstPreview = previewOf(doc.files[0]);
		const fileName = doc.name?.trim() || nameOf(doc.files[0]);
		const dims: [number, number][] = allPages.map((p) => [p.width, p.height]);
		const scanLook = doc.scan_paths?.length ? scanLookFor(doc.scan_paths, dims) : null;
		return {
			...sampleSource,
			id,
			path: doc.files[0],
			file_name: fileName,
			sha256: `o${docIndex}`.repeat(32),
			size_bytes: 3_200,
			kind: 'ocr_xml',
			page_count: allPages.length,
			imported_ocr: {
				format: firstPreview.format,
				schema_version: firstPreview.schema_version,
				imported_at: Date.parse('2026-12-28T10:15:00Z'),
				creator: firstPreview.creator,
				created: firstPreview.created,
				pages: allPages.map((p, i) => ({
					number: i + 1,
					width: p.width,
					height: p.height,
					label: p.label,
					image_filename: p.image_filename,
					source_file: nameOf(doc.files[Math.min(i, doc.files.length - 1)]),
					regions: p.blocks.length,
					lines: p.blocks.reduce((sum, b) => sum + b.text.split('\n').length, 0),
					words: p.blocks.reduce((sum, b) => sum + b.text.split(/\s+/).filter(Boolean).length, 0)
				})),
				...(scanLook
					? {
							scan: {
								...sampleSource,
								path: scanLook.paths[0],
								file_name: scanLook.file_name,
								kind: scanLook.kind,
								page_count: scanLook.page_count ?? null
							}
						}
					: {})
			}
		};
	});

	const languages = asked.languages ?? { mode: 'auto' as const };
	const job: Job = {
		...sampleJob,
		id: IMPORTED_OCR_JOB,
		name: asked.name.trim() || sources[0].file_name.replace(/\.(?:(?:alto|page)\.)?xml$/i, ''),
		task: 'text_extraction',
		sources,
		setups: [
			{
				...sampleJob.setups[0],
				id: SETUP,
				label: 'imported',
				provider: '',
				model: '',
				prompt: {
					preset_id: '',
					preset_name: '',
					template: '',
					text: '',
					user_prompt: ''
				},
				options: { temperature: null, diarize: false, timestamps: false, speakers: null }
			}
		],
		settings: { ...sampleJob.settings, languages },
		status: 'completed'
	};

	const pieces: PieceView[] = sources.flatMap((source) => {
		const pages = pagesBySource.get(source.id) ?? [];
		return pages.map((page, index): PieceView => ({
			setup_id: SETUP,
			source_id: source.id,
			index,
			piece: { kind: 'page', number: index + 1 },
			page_label: page.label,
			status: 'done',
			error: null,
			ai_text: page.blocks.map((b) => b.text).join('\n\n'),
			corrected_text: null,
			reviewed: false,
			model_version: null,
			cost_usd: null,
			segments: [],
			ai_fields: [],
			corrected_fields: null,
			speakers: [],
			speaker_names: {},
			source_text: null,
			truncated: false
		}));
	});

	return { job, pieces, pagesBySource };
}

const viewed = () =>
	typeof location !== 'undefined' &&
	/(?:review|jobs)-ocr/.test(new URLSearchParams(location.search).get('view') ?? '');

function current(): ImportedOcrState | null {
	if (!made && viewed()) {
		const paired = new URLSearchParams(location.search).has('paired');
		made = make({
			name: say('Bobo-Dioulasso Folios', 'Folios de Bobo-Dioulasso'),
			documents: [
				{
					name: 'folio',
					files: [FOLIO_1, FOLIO_2],
					...(paired ? { scan_paths: [FOLIO_PDF] } : {})
				}
			],
			languages: { mode: 'explicit', languages: ['fr', 'ar'] }
		});
	}
	return made;
}

export const IMPORTED_OCR_SOURCE = '00000000-0000-0000-0000-0000000000o1';

export function importedOcrListed(like: JobSummary | undefined): JobSummary[] {
	const held = current();
	if (!like || !held) return [];
	return [
		{
			...like,
			id: IMPORTED_OCR_JOB,
			name: held.job.name,
			task: 'text_extraction',
			status: 'completed',
			imported: true,
			source_count: held.job.sources.length,
			setup_count: 1,
			pieces_total: held.pieces.length,
			pieces_finished: held.pieces.length,
			pieces_failed: 0,
			pieces_truncated: 0,
			models: [],
			cost_usd: null,
			workflow: null
		}
	];
}

function regionsFor(held: ImportedOcrState, sourceId: string, index: number): PageRegions {
	const pages = held.pagesBySource.get(sourceId) ?? [];
	const page = pages[index];
	const piece = held.pieces.find((p) => p.source_id === sourceId && p.index === index);
	const full = piece?.corrected_text ?? piece?.ai_text ?? '';
	if (!page) {
		return {
			blocks: [],
			lines: [],
			words: [],
			mapping: 'exact',
			corrected: piece?.corrected_text != null,
			result: null,
			drawn: []
		};
	}
	const spanOf = (needle: string) => {
		const at = full.indexOf(needle);
		return at >= 0 ? { start: at, end: at + needle.length } : null;
	};
	const blocks = page.blocks.map((b, i) => ({
		id: `b${i}`,
		x: b.x,
		y: b.y,
		width: b.width,
		height: b.height,
		text: b.text,
		granularity: 'block' as const,
		origin: 'imported' as const,
		span: spanOf(b.text)
	}));
	const lines = page.blocks.flatMap((b, bi) => {
		const parts = b.text.split('\n');
		const lh = b.height / Math.max(1, parts.length);
		return parts.map((line, li) => ({
			id: `b${bi}l${li}`,
			x: b.x,
			y: b.y + li * lh,
			width: b.width,
			height: lh,
			text: line,
			granularity: 'line' as const,
			origin: 'imported' as const,
			span: spanOf(line)
		}));
	});
	return {
		blocks,
		lines,
		words: [],
		mapping: 'exact',
		corrected: piece?.corrected_text != null,
		result: `imported-ocr-${sourceId}-${index}`,
		drawn: []
	};
}

function pairedScansIn(job: Job) {
	return job.sources.flatMap((s) => {
		const scan = s.imported_ocr?.scan;
		if (!scan) return [];
		const dims: [number, number][] = (s.imported_ocr?.pages ?? []).map((p) => [p.width, p.height]);
		return [{ source_id: s.id, scan: scanLookFor([scan.path], dims) }];
	});
}

export const isOcrXml = (path: string) => /\.xml$/i.test(path);

function picked(a: Record<string, unknown>): unknown {
	const { filters = [] } = (a.options ?? {}) as {
		filters?: { name?: string; extensions: string[] }[];
	};
	const offers = (extension: string) => filters.some((f) => f.extensions.includes(extension));
	const query = new URLSearchParams(location.search);
	if (offers('xml')) {
		if (query.get('ocrxml') === 'all') return [FOLIO_1, FOLIO_2, BROKEN_XML];
		if (query.get('ocrxml') === 'alto') return [GALLICA_ALTO];
		return [FOLIO_1, FOLIO_2];
	}
	if (filters[0]?.name === messages().ocrXml.scan) {
		return query.has('mismatch-scan') ? [MISMATCH_PDF] : [FOLIO_PDF];
	}
	return undefined;
}

export function importedOcrCommand(cmd: string, a: Record<string, unknown>): unknown {
	switch (cmd) {
		case 'plugin:dialog|open':
			return picked(a);
		case 'look_at_ocr_xml':
			return (a.paths as string[]).map(look);
		case 'look_at_scan':
			return scanLookFor(a.paths as string[], a.xmlPages as [number, number][]);
		case 'import_ocr_xml':
			window.__kalamuOcrXmlImported = a.import as OcrXmlImport;
			made = make(window.__kalamuOcrXmlImported);
			return made.job;
	}
	const correction = a.correction as Correction | undefined;
	const held = current();
	if (!held) return cmd === 'paired_scans' ? [] : undefined;
	if ((a.jobId ?? a.id ?? correction?.job_id) !== IMPORTED_OCR_JOB) {
		return cmd === 'paired_scans' ? [] : undefined;
	}
	switch (cmd) {
		case 'get_job':
			return held.job;
		case 'rename_job':
			held.job.name = String(a.name).trim() || held.job.name;
			return null;
		case 'source_pieces':
			return structuredClone(held.pieces.filter((p) => p.source_id === a.sourceId));
		case 'page_regions':
			return regionsFor(held, String(a.sourceId), Number(a.index));
		case 'job_scores':
			return { total: [], sources: [] };
		case 'compare_source':
			return { scores: [], pages: [], whole: [] };
		case 'job_progress':
			return progressOf(held.pieces, a.sources as string[]);
		case 'job_outputs':
			return { files: [], unplaced: null };
		case 'export_job_to':
			window.__kalamuJobExported = {
				jobId: IMPORTED_OCR_JOB,
				format: String(a.format),
				folder: String(a.folder),
				replace: a.replace === true
			};
			return {
				files: held.job.sources.map((s) => `${a.folder}\\${s.file_name}.${a.format}`),
				there: []
			};
		case 'save_correction': {
			const piece = held.pieces.find(
				(p) => p.source_id === correction!.source_id && p.index === correction!.index
			);
			if (!piece) return undefined;
			piece.corrected_text = correction!.text;
			piece.reviewed = correction!.reviewed;
			return {
				setup_id: correction!.setup_id,
				source_id: correction!.source_id,
				index: correction!.index,
				corrected_text: correction!.text,
				corrected_fields: null,
				reviewed: correction!.reviewed
			};
		}
		case 'paired_scans':
			return pairedScansIn(held.job);
		case 'pair_scan': {
			const source = held.job.sources.find((s) => s.id === a.sourceId);
			if (!source?.imported_ocr) return null;
			const scans = a.scans as string[] | null | undefined;
			const dims: [number, number][] = source.imported_ocr.pages.map((p) => [p.width, p.height]);
			const scan = scans && scans.length > 0 ? scanLookFor(scans, dims) : null;
			source.imported_ocr.scan = scan
				? {
						...sampleSource,
						path: scan.paths[0],
						file_name: scan.file_name,
						kind: scan.kind,
						page_count: scan.page_count ?? null
					}
				: undefined;
			return scan;
		}
		default:
			return undefined;
	}
}
