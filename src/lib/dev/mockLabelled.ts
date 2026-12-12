// A job made in New job of photographs read as the pages of one document (#52), in the browser
// preview: kept, finished when started, and reviewed page by page, each page named by the label
// typed for it in New job, as the engine names it (`SourceFile::page_label`). Any other job is
// the other mocks'. Development builds only.

import type { Job } from '../bindings/Job.js';
import type { JobSummary } from '../bindings/JobSummary.js';
import type { NewJob } from '../bindings/NewJob.js';
import type { PageFile } from '../bindings/PageFile.js';
import type { PieceView } from '../bindings/PieceView.js';
import { job, setupA, summaries } from './mockJobs.js';

const made: Job[] = [];

/** A page's label as the engine keeps and shows it: trimmed, a library's only once taken. */
const ownLabel = (p: PageFile): string | undefined => {
	if (p.origin && !p.origin.label) return undefined;
	const label = p.label?.replace(/\s+/g, ' ').trim();
	return label || undefined;
};

/** The jobs made here, as the list shows them. */
export const labelledJobSummaries = (): JobSummary[] =>
	made.map((j) => ({
		...summaries[0],
		id: j.id,
		name: j.name,
		task: j.task,
		status: j.status,
		source_count: 1,
		setup_count: 1,
		pieces_total: j.sources[0]?.pages?.length ?? 0,
		pieces_finished: j.status === 'completed' ? (j.sources[0]?.pages?.length ?? 0) : 0,
		pieces_truncated: 0,
		models: [setupA.model]
	}));

function piecesOf(j: Job): PieceView[] {
	const source = j.sources[0];
	return (source?.pages ?? []).map((page, index) => ({
		setup_id: setupA.id,
		source_id: source.id,
		index,
		piece: { kind: 'page' as const, number: index + 1 },
		status: 'done' as const,
		error: null,
		ai_text: `Text read from ${page.file_name}.`,
		corrected_text: null,
		reviewed: false,
		model_version: `${setupA.model}-001`,
		cost_usd: 0.0012,
		segments: [],
		ai_fields: [],
		corrected_fields: null,
		speakers: [],
		speaker_names: {},
		source_text: null,
		truncated: false,
		original_file: page.path,
		page_label: ownLabel(page)
	}));
}

/** The commands about such a job; `undefined` for any other. */
export function labelledJobCommand(cmd: string, a: Record<string, unknown>): unknown {
	const mine = made.find((j) => j.id === (a.id ?? a.jobId));
	switch (cmd) {
		case 'create_job': {
			const request = a.job as NewJob;
			const source = request.sources[0];
			if (request.sources.length !== 1 || !source?.pages?.length) return undefined;
			const pages = source.pages.map((p) => ({ ...p, label: ownLabel(p) }));
			const created: Job = {
				...job,
				id: `00000000-0000-0000-0000-0000000005j${made.length}`,
				name: request.name,
				task: request.task,
				sources: [{ ...source, pages }],
				setups: [setupA],
				status: 'pending'
			};
			made.push(created);
			return created;
		}
		case 'get_job':
			return mine;
		case 'start_job':
			if (!mine) return undefined;
			mine.status = 'completed';
			return null;
		case 'source_pieces':
			return mine ? piecesOf(mine) : undefined;
		default:
			return undefined;
	}
}
