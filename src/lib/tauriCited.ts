// The bridge's commands for an analysis that quotes its text (an interview's themes and
// quotations), cross-interview theme matrices, analytic memos and pseudonymised snapshots, kept
// beside `tauri.ts` so the one bridge does not keep growing.

import type { CitedEdit } from './bindings/CitedEdit.js';
import type { CitedSource } from './bindings/CitedSource.js';
import type { CrossInterviewEstimate } from './bindings/CrossInterviewEstimate.js';
import type { Memo } from './bindings/Memo.js';
import type { MemoTarget } from './bindings/MemoTarget.js';
import type { NextInterviewBrief } from './bindings/NextInterviewBrief.js';
import type { QdaExported } from './bindings/QdaExported.js';
import type { SourceFile } from './bindings/SourceFile.js';
import type { ThemeMatrix } from './bindings/ThemeMatrix.js';
import type { ThemeSynthesisResult } from './bindings/ThemeSynthesisResult.js';
import { invoke } from './tauriCore.js';

export const citedApi = {
	/** Makes one change to the entries of a field that quotes the text (an entry's field typed,
	 * an entry added, or an entry/quotation removed), in the piece's corrected answers. */
	editCited: (
		jobId: string,
		setupId: string,
		sourceId: string,
		index: number,
		key: string,
		change: CitedEdit
	) => invoke<void>('edit_cited', { jobId, setupId, sourceId, index, key, change }),
	/** The text one source of such an analysis read, with its turns, to show each quotation in
	 * place. */
	citedSource: (jobId: string, sourceId: string) =>
		invoke<CitedSource>('cited_source', { jobId, sourceId }),
	/** Whole-project Case × Theme comparison matrix, reconciled through the project dictionary. */
	projectThemeMatrix: (project: string) => invoke<ThemeMatrix>('project_theme_matrix', { project }),
	/** Exports the Case × Theme matrix as an Excel workbook and CSV beside it. */
	exportThemeMatrixCsv: (project: string, path: string) =>
		invoke<string[]>('export_theme_matrix_csv', { project, path }),
	/** Exports quotations for one theme (or all themes) as an Excel workbook and CSV. */
	exportThemeQuotationsCsv: (project: string, theme: string | null, path: string) =>
		invoke<string[]>('export_theme_quotations_csv', { project, theme, path }),
	/** Exports the whole project as a REFI-QDA package (`.qdpx`). */
	exportProjectQda: (project: string, path: string) =>
		invoke<QdaExported>('export_project_qda', { project, path }),
	/** Estimates cost and size of synthesising a theme across interviews; the request is built
	 * from the project's matrix in Rust, in the interface's language. */
	estimateThemeSynthesis: (
		project: string,
		theme: string,
		provider: string,
		model: string,
		counterReading: boolean
	) =>
		invoke<CrossInterviewEstimate>('estimate_theme_synthesis', {
			project,
			theme,
			provider,
			model,
			counterReading
		}),
	/** Synthesises a reconciled theme across interviews with word-for-word quotation checks. */
	synthesiseTheme: (
		project: string,
		theme: string,
		provider: string,
		model: string,
		counterReading: boolean
	) =>
		invoke<ThemeSynthesisResult>('synthesise_theme', {
			project,
			theme,
			provider,
			model,
			counterReading
		}),
	/** Estimates cost and size of building the next-interview fieldwork brief, from the
	 * project's matrix and what was typed (the guide and the leads one a line). */
	estimateNextInterview: (
		project: string,
		researchQuestion: string,
		guide: string,
		leads: string,
		provider: string,
		model: string
	) =>
		invoke<CrossInterviewEstimate>('estimate_next_interview', {
			project,
			researchQuestion,
			guide,
			leads,
			provider,
			model
		}),
	/** Prepares a structured brief for the next fieldwork interview from corpus coverage. */
	nextInterviewBrief: (
		project: string,
		researchQuestion: string,
		guide: string,
		leads: string,
		provider: string,
		model: string
	) =>
		invoke<NextInterviewBrief>('next_interview_brief', {
			project,
			researchQuestion,
			guide,
			leads,
			provider,
			model
		}),
	/** Lists a project's analytic memos, optionally filtered to one target. */
	listMemos: (project: string, target: MemoTarget | null = null) =>
		invoke<Memo[]>('list_memos', { project, target }),
	/** Creates or updates a researcher analytic memo. */
	saveMemo: (
		project: string,
		target: MemoTarget,
		title: string,
		body: string,
		id: string | null = null
	) => invoke<Memo>('save_memo', { project, target, title, body, id }),
	/** Deletes an analytic memo by id. */
	deleteMemo: (project: string, id: string) => invoke<void>('delete_memo', { project, id }),
	/** Exports all analytic memos of a project as Markdown at `path`. */
	exportMemosMarkdown: (project: string, path: string) =>
		invoke<void>('export_memos_markdown', { project, path }),
	/** Freezes a document's pseudonymised copy as a text snapshot for analysis or screening. */
	createPseudonymisedSnapshot: (
		project: string,
		document: string,
		sha256: string,
		madeWith: string
	) =>
		invoke<SourceFile>('create_pseudonymised_snapshot', {
			project,
			document,
			sha256,
			madeWith
		})
};
