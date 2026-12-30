// The bridge's commands for reading a project's texts as a whole: a word in context, a draft's
// quotations checked, the passages documents share, and the documents over time. Kept beside
// `tauri.ts` so the one bridge does not keep growing.

import type { Concordance } from './bindings/Concordance.js';
import type { ConcordanceRequest } from './bindings/ConcordanceRequest.js';
import type { DecidedReuse } from './bindings/DecidedReuse.js';
import type { QuotationReport } from './bindings/QuotationReport.js';
import type { ReadDocument } from './bindings/ReadDocument.js';
import type { ReuseMark } from './bindings/ReuseMark.js';
import type { ReuseReport } from './bindings/ReuseReport.js';
import type { ReuseRequest } from './bindings/ReuseRequest.js';
import type { ReuseSaid } from './bindings/ReuseSaid.js';
import type { TextScope } from './bindings/TextScope.js';
import type { Timeline } from './bindings/Timeline.js';
import type { TimelineGroup } from './bindings/TimelineGroup.js';
import type { TimeStep } from './bindings/TimeStep.js';
import { invoke } from './tauriCore.js';

export const readingApi = {
	/** Every place a word stands in the project's documents, with the words around it. */
	concordance: (project: string, request: ConcordanceRequest) =>
		invoke<Concordance>('project_concordance', { project, request }),
	/** Writes every line of it, or its counts by document, as a workbook and CSV. */
	exportConcordance: (
		project: string,
		request: ConcordanceRequest,
		counts: boolean,
		path: string
	) => invoke<string[]>('export_concordance', { project, request, counts, path }),
	/** Looks for one quotation, and says what differs. */
	checkQuotation: (project: string, text: string, scope: TextScope) =>
		invoke<QuotationReport>('check_quotation', { project, text, scope }),
	/** Checks every quotation of a Word draft, which is only read. */
	checkDraft: (project: string, path: string, scope: TextScope) =>
		invoke<QuotationReport>('check_draft', { project, path, scope }),
	/** Writes what a check found as a workbook, CSV and a Word report. */
	exportQuotations: (report: QuotationReport, path: string) =>
		invoke<string[]>('export_quotations', { report, path }),
	/** The passages a document shares with the others, set side by side. */
	reused: (project: string, request: ReuseRequest) =>
		invoke<ReuseReport>('project_reused', { project, request }),
	/** The documents of projects a job's file is: where words of its text can be looked for. */
	documentsRead: (job: string, source: string) =>
		invoke<ReadDocument[]>('documents_read', { job, source }),
	/** Keeps what the researcher says of a passage, or takes it back; how it is marked then. */
	sayReused: (project: string, said: ReuseSaid) =>
		invoke<ReuseMark | null>('say_reused', { project, said }),
	/** Everything said of the project's passages. */
	reuseDecisions: (project: string) => invoke<DecidedReuse[]>('reuse_decisions', { project }),
	/** Writes the passages found as a workbook and CSV. */
	exportReused: (report: ReuseReport, path: string) =>
		invoke<string[]>('export_reused', { report, path }),
	exportReuseDecisions: (project: string, path: string) =>
		invoke<string[]>('export_reuse_decisions', { project, path }),
	timeline: (project: string, groups: TimelineGroup[], step: TimeStep) =>
		invoke<Timeline>('project_timeline', { project, groups, step }),
	exportTimeline: (project: string, groups: TimelineGroup[], step: TimeStep, path: string) =>
		invoke<string[]>('export_timeline', { project, groups, step, path })
};
