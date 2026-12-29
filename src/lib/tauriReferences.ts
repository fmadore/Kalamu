// The bridge's commands for the works a publication cites (#664): the pages of a document to
// read, typed in New job or looked for as those of its bibliography; a document's references in
// the review, changed one at a time; and those of a whole job written as one file. Only the job
// itself asks a model anything.

import type { DocumentReferences } from './bindings/DocumentReferences.js';
import type { ExportFormat } from './bindings/ExportFormat.js';
import type { JobReferences } from './bindings/JobReferences.js';
import type { PageRange } from './bindings/PageRange.js';
import type { PrintedAt } from './bindings/PrintedAt.js';
import type { ReferenceAt } from './bindings/ReferenceAt.js';
import type { ReferenceEdit } from './bindings/ReferenceEdit.js';
import type { ReferencesWritten } from './bindings/ReferencesWritten.js';
import type { SourceFile } from './bindings/SourceFile.js';
import { invoke } from './tauriCore.js';

export const referencesApi = {
	/** The pages typed for a document (`24-31, 60`); none when nothing, or every page, was. */
	typedPages: (source: SourceFile, typed: string) =>
		invoke<PageRange[]>('typed_pages', { source, typed }),
	/** The pages a document prints its bibliography on, looked for in the text it has. Nothing is
	 * sent. */
	bibliographyPages: (source: SourceFile) => invoke<PrintedAt>('bibliography_pages', { source }),
	/** The references read in one document, as the researcher left them. */
	documentReferences: (jobId: string, setupId: string, sourceId: string) =>
		invoke<DocumentReferences>('document_references', { jobId, setupId, sourceId }),
	/** Changes one of them, named by the page and the place of its first row. */
	editReference: (
		jobId: string,
		setupId: string,
		sourceId: string,
		at: ReferenceAt,
		change: ReferenceEdit
	) => invoke<void>('edit_reference', { jobId, setupId, sourceId, at, change }),
	/** How many each document has, and the whole job, and what became of them. */
	referenceCounts: (jobId: string, setupId: string) =>
		invoke<JobReferences>('reference_counts', { jobId, setupId }),
	/** Writes those of every document at `path`, the table that says where each was read beside
	 * it. */
	exportReferences: (jobId: string, setupId: string, format: ExportFormat, path: string) =>
		invoke<ReferencesWritten>('export_references', { jobId, setupId, format, path })
};
