// Placed extractions imported from PAGE XML and ALTO XML (#699), as the import dialog holds
// them until imported: each file's offline preview, whether single-page files are combined into
// one ordered document or kept separate, optional paired scans/PDFs, languages and job name.
// No model is asked and nothing leaves this computer.

import type { Job } from './bindings/Job.js';
import type { OcrXmlDocumentImport } from './bindings/OcrXmlDocumentImport.js';
import type { OcrXmlLook } from './bindings/OcrXmlLook.js';
import type { OcrXmlPreview } from './bindings/OcrXmlPreview.js';
import type { ScanLook } from './bindings/ScanLook.js';
import { join } from './newJobStart.svelte.js';
import { refreshJobs, type FromProject } from './state.svelte.js';
import { api } from './tauri.js';
import { ocrXmlApi } from './tauriOcrXml.js';

/** Whether a scan has a clear page-count or aspect-ratio mismatch (unmeasured stays auto-pairable). */
const hasMismatch = (scan: ScanLook) => (scan.doubts ?? []).some((d) => d.kind !== 'unmeasured');

/** Strips `.xml`, `.page.xml`, `.alto.xml` for a sensible default name. */
export function xmlStem(fileName: string): string {
	return fileName.replace(/\.(?:(?:alto|page)\.)?xml$/i, '') || fileName;
}

/** One PAGE XML or ALTO XML file in the import dialog. */
export class OcrXmlFile {
	readonly look: OcrXmlLook;
	/** What it holds; null when refused or unreadable. */
	readonly preview: OcrXmlPreview | null;
	/** Optional scan/PDF paired with this file when imported as its own document. */
	scan = $state.raw<ScanLook | null>(null);

	constructor(look: OcrXmlLook) {
		this.look = look;
		this.preview = look.found.kind === 'parsed' ? look.found.preview : null;
		if (look.scan && !hasMismatch(look.scan)) this.scan = look.scan;
	}

	/** Page dimensions `(width, height)` for scan comparison. */
	dimensions(): [number, number][] {
		return (this.preview?.page_info ?? []).map((p) => [p.width, p.height]);
	}

	/** Pairs scan/PDF path(s) with this file: reuses `look.scan` when identical. */
	async pair(paths: string[]): Promise<void> {
		if (paths.length === 0) return;
		const beside = this.look.scan;
		if (
			beside &&
			beside.paths.length === paths.length &&
			beside.paths.every((p, i) => p === paths[i])
		) {
			this.scan = beside;
			return;
		}
		this.scan = await ocrXmlApi.lookAtScan(paths, this.dimensions());
	}
}

export class OcrXmlImportState {
	files = $state<OcrXmlFile[]>([]);
	/** Combine multiple single-page XML files into one ordered multi-page document. */
	combine = $state(true);
	/** Document name used when combining multiple single-page files into one document. */
	docName = $state('');
	/** Scan/PDF paired with the combined document when `combining` is true. */
	combinedScan = $state.raw<ScanLook | null>(null);
	/** Languages declared in the XML files or chosen by the researcher. */
	languages = $state<string[]>([]);
	/** Job name; blank uses the first document's stem. */
	name = $state('');

	/** Valid files ready to import. */
	readonly ready = $derived(this.files.filter((f) => f.preview !== null));
	/** Whether the combine toggle applies: at least two valid files, all single-page. */
	readonly canCombine = $derived(
		this.ready.length > 1 && this.ready.every((f) => (f.preview?.pages ?? 0) === 1)
	);
	readonly combining = $derived(this.canCombine && this.combine);
	/** How many documents the import will create. */
	readonly documentCount = $derived(this.combining ? 1 : this.ready.length);
	readonly firstName = $derived(xmlStem(this.ready[0]?.look.file_name ?? ''));
	/** Auto-discovered scan beside the first file when combining (e.g. a multi-page PDF). */
	readonly combinedBeside = $derived.by((): ScanLook | undefined => {
		if (!this.combining) return undefined;
		const first = this.ready[0]?.look.scan;
		if (!first) return undefined;
		if (first.kind === 'pdf') return first;
		return undefined;
	});

	/** Combined XML page dimensions across all ready files, in order. */
	combinedDimensions(): [number, number][] {
		return this.ready.flatMap((f) => f.dimensions());
	}

	/** Reads PAGE/ALTO XML files (or folders containing them), listing each valid path once.
	 * A previously refused file is re-read in case the researcher corrected it. */
	async add(given: string[]): Promise<number> {
		const expanded = await api.expandPaths(given, null);
		const found = expanded.ocr_xml ?? [];
		const listed = new Set(this.ready.map((f) => f.look.path));
		const fresh = found.filter((path) => !listed.has(path));
		if (fresh.length === 0) return found.length;
		const read = (await ocrXmlApi.look(fresh)).map((look) => new OcrXmlFile(look));
		const again = new Set(read.map((f) => f.look.path));
		this.files = [...this.files.filter((f) => !again.has(f.look.path)), ...read];
		for (const { preview } of read) {
			for (const lang of preview?.languages ?? []) {
				if (!this.languages.includes(lang)) this.languages = [...this.languages, lang];
			}
		}
		await this.#refreshCombinedScan();
		return found.length;
	}

	remove(file: OcrXmlFile) {
		this.files = this.files.filter((f) => f !== file);
		if (!this.combining) this.combinedScan = null;
	}

	/** Moves a file up or down in the page order when combining single-page XML files. */
	move(index: number, delta: -1 | 1) {
		const to = index + delta;
		if (to < 0 || to >= this.files.length) return;
		const next = [...this.files];
		const [item] = next.splice(index, 1);
		next.splice(to, 0, item);
		this.files = next;
	}

	/** Pairs scan/PDF path(s) with the combined multi-page document. */
	async pairCombined(paths: string[]): Promise<void> {
		if (paths.length === 0) return;
		this.combinedScan = await ocrXmlApi.lookAtScan(paths, this.combinedDimensions());
	}

	/** When combining multiple single-page XMLs that each sit beside an image or share one PDF,
	 * check if we can suggest a matching combined scan automatically. */
	async #refreshCombinedScan(): Promise<void> {
		if (!this.combining || this.combinedScan) return;
		const dims = this.combinedDimensions();
		// Case 1: every page references/sits beside the same single PDF.
		const pdfs = [
			...new Set(
				this.ready.flatMap((f) =>
					f.look.scan?.kind === 'pdf' && f.look.scan.paths.length === 1 ? f.look.scan.paths : []
				)
			)
		];
		if (pdfs.length === 1) {
			const checked = await ocrXmlApi.lookAtScan(pdfs, dims).catch(() => null);
			if (checked && !hasMismatch(checked)) this.combinedScan = checked;
			return;
		}
		// Case 2: each single-page XML sits beside its own single image.
		const images = this.ready.flatMap((f) =>
			f.look.scan?.kind === 'image' && f.look.scan.paths.length === 1 ? f.look.scan.paths : []
		);
		if (images.length === this.ready.length && new Set(images).size === images.length) {
			const checked = await ocrXmlApi.lookAtScan(images, dims).catch(() => null);
			if (checked && !hasMismatch(checked)) this.combinedScan = checked;
		}
	}

	/** Imports the ready XML files as one finished extraction job, in `project` when asked from one. */
	async import(project: FromProject | undefined): Promise<Job> {
		const languages = $state.snapshot(this.languages);
		const documents: OcrXmlDocumentImport[] = this.combining
			? [
					{
						name: this.docName.trim() || this.name.trim() || undefined,
						files: this.ready.map((f) => f.look.path),
						scan_paths: this.combinedScan?.paths
					}
				]
			: this.ready.map((f) => ({
					files: [f.look.path],
					scan_paths: f.scan?.paths
				}));
		const job = await ocrXmlApi.import({
			name: this.name.trim() || (this.combining ? this.docName.trim() : ''),
			documents,
			languages: languages.length > 0 ? { mode: 'explicit', languages } : { mode: 'auto' }
		});
		await join(job.id, project);
		await refreshJobs();
		return job;
	}
}
