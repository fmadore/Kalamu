// The bridge's commands for pre-export register checks (#678): saved named check sets, field
// mapping preview, opt-in attachment, local evaluation, finding dispositions (acknowledge with
// note, defer, reopen) and exceptions export. Runs locally on corrected literal values: no model
// or network call is ever made.

import type { CheckPreview } from './bindings/CheckPreview.js';
import type { FindingDecisionKind } from './bindings/FindingDecisionKind.js';
import type { RegisterCheckReport } from './bindings/RegisterCheckReport.js';
import type { RegisterCheckSet } from './bindings/RegisterCheckSet.js';
import { invoke } from './tauriCore.js';

export const registerChecksApi = {
	listSets: () => invoke<RegisterCheckSet[]>('list_register_check_sets'),
	saveSet: (checkSet: RegisterCheckSet) =>
		invoke<RegisterCheckSet>('save_register_check_set', { checkSet }),
	duplicateSet: (id: string, name: string) =>
		invoke<RegisterCheckSet>('duplicate_register_check_set', { id, name }),
	deleteSet: (id: string) => invoke<void>('delete_register_check_set', { id }),
	exportSets: (ids: string[], path: string) =>
		invoke<void>('export_register_check_sets', { ids, path }),
	importSets: (path: string) => invoke<RegisterCheckSet[]>('import_register_check_sets', { path }),
	preview: (jobId: string, checkSet: RegisterCheckSet, setupId?: string) =>
		invoke<CheckPreview>('preview_register_checks', {
			jobId,
			setupId: setupId ?? null,
			checkSet
		}),
	attach: (jobId: string, checkSet: RegisterCheckSet, setupId?: string) =>
		invoke<RegisterCheckReport>('attach_register_checks', {
			jobId,
			setupId: setupId ?? null,
			checkSet
		}),
	detach: (jobId: string, setupId?: string) =>
		invoke<void>('detach_register_checks', { jobId, setupId: setupId ?? null }),
	report: (jobId: string, setupId?: string) =>
		invoke<RegisterCheckReport | null>('register_check_report', {
			jobId,
			setupId: setupId ?? null
		}),
	decide: (
		jobId: string,
		setupId: string,
		findingKey: string,
		decision: FindingDecisionKind,
		note: string
	) =>
		invoke<RegisterCheckReport>('decide_register_finding', {
			jobId,
			setupId,
			findingKey,
			decision,
			note
		}),
	reopen: (jobId: string, setupId: string, findingKey: string) =>
		invoke<RegisterCheckReport>('reopen_register_finding', { jobId, setupId, findingKey }),
	exportExceptions: (jobId: string, path: string, setupId?: string) =>
		invoke<string[]>('export_register_exceptions', {
			jobId,
			setupId: setupId ?? null,
			path
		})
};
