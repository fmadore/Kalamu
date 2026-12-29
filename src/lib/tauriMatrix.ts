// The bridge's commands for a project's comparison table (#675): its documents side by side with
// what its analyses answered of each. Rust gathers what is stored, filters it and writes its
// files; opening the table asks no model anything.

import type { MatrixAsk } from './bindings/MatrixAsk.js';
import type { MatrixPage } from './bindings/MatrixPage.js';
import { invoke } from './tauriCore.js';

export const matrixApi = {
	/** The rows asked for from `from`, `most` of them at most, with the analyses, their columns
	 * and the counts of the whole selection. */
	answerMatrix: (ask: MatrixAsk, from: number, most: number, language: string) =>
		invoke<MatrixPage>('answer_matrix', { ask, from, most, language }),
	/** Writes the rows and the columns shown as an Excel workbook with a CSV beside it, or, with
	 * an export profile, as its JSON with both tables. Gives the files that were written under
	 * another name than the chosen one's, one of the researcher's having theirs. */
	exportAnswerMatrix: (ask: MatrixAsk, profile: string | null, path: string, language: string) =>
		invoke<string[]>('export_answer_matrix', { ask, profile, path, language }),
	/** Writes the passages behind the rows shown, a row each, as an Excel workbook and a CSV. */
	exportMatrixEvidence: (ask: MatrixAsk, path: string, language: string) =>
		invoke<string[]>('export_matrix_evidence', { ask, path, language })
};
