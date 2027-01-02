// The bridge's commands for placed extractions imported from PAGE XML and ALTO XML (#699):
// the files looked at offline, imported as one finished job, and the scans or PDFs optionally
// paired with them. No model is asked and nothing is sent.

import type { Job } from './bindings/Job.js';
import type { OcrXmlImport } from './bindings/OcrXmlImport.js';
import type { OcrXmlLook } from './bindings/OcrXmlLook.js';
import type { PairedScan } from './bindings/PairedScan.js';
import type { ScanLook } from './bindings/ScanLook.js';
import { invoke } from './tauriCore.js';

export const ocrXmlApi = {
	/** What each PAGE or ALTO XML file holds, or why it cannot be imported, and any scan beside it. */
	look: (paths: string[]) => invoke<OcrXmlLook[]>('look_at_ocr_xml', { paths }),
	/** Checks candidate scan/PDF file(s) against XML page dimensions `(width, height)`. */
	lookAtScan: (paths: string[], xmlPages: [number, number][]) =>
		invoke<ScanLook>('look_at_scan', { paths, xmlPages }),
	/** Imports PAGE/ALTO XML documents as one finished placed-extraction job: all or none. */
	import: (asked: OcrXmlImport) => invoke<Job>('import_ocr_xml', { import: asked }),
	/** The scans/PDFs paired with a job's imported PAGE/ALTO XML sources. */
	scans: (jobId: string) => invoke<PairedScan[]>('paired_scans', { jobId }),
	/** Pairs scan/PDF file(s) with an imported XML extraction; null removes the pairing. */
	pair: (jobId: string, sourceId: string, scans: string[] | null) =>
		invoke<ScanLook | null>('pair_scan', { jobId, sourceId, scans })
};
