// The bridge's commands for a translation looked at beside its original (#679): how many of a
// job's passages are left to read again, one found right in the review, and the report. What a
// page's translation is told of comes with its piece (`PieceView`). No model is asked anything.

import type { TranslationChecks } from './bindings/TranslationChecks.js';
import { invoke } from './tauriCore.js';

export const translationApi = {
	/** How a job's translations stand; null for a job that translates nothing. */
	checks: (jobId: string) => invoke<TranslationChecks | null>('translation_checks', { jobId }),
	/** Keeps that a page's translation is right where it was to be read again, named by its key, or
	 * that it no longer is. */
	acceptDoubt: (
		jobId: string,
		setupId: string,
		sourceId: string,
		index: number,
		key: string,
		accepted: boolean
	) => invoke<void>('accept_translation_doubt', { jobId, setupId, sourceId, index, key, accepted }),
	/** Writes what is told of every page as JSON at `path`, with an Excel workbook and a CSV of the
	 * passages beside it; the names of those written under another name. */
	exportReport: (jobId: string, path: string) =>
		invoke<string[]>('export_translation_report', { jobId, path })
};
