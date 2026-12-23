// How Settings › Offline models orders its rows and sums up what is downloaded: within each
// engine the models on this computer, wholly or in part, before those only on offer, otherwise
// in the catalogue's order; at the top, what the page lists as downloaded, counted and summed.

import type { OfflineModel } from './bindings/OfflineModel.js';
import type { OfflineStatus } from './bindings/OfflineStatus.js';

/** On this computer, wholly or in part: downloaded, downloading, or stopped part-way. */
export function isKept(s: OfflineModel | undefined): boolean {
	return !!s && (s.installed || s.downloading || Number(s.downloaded_bytes) > 0);
}

/** Every file the status lists: each engine's models, and Tesseract's languages. */
export function allOf(status: OfflineStatus): OfflineModel[] {
	return [
		...status.models,
		...status.cohere_models,
		...status.gigaam_models,
		...status.diarisation_models,
		...status.language_data,
		...status.ocr_models,
		...status.llm_models,
		...status.decision_models,
		...status.embedding_models
	];
}

/** The ids of every model the status lists as kept (Tesseract's languages have their own order). */
export function keptIds(status: OfflineStatus): Set<string> {
	const languages = new Set(status.language_data.map((s) => s.id));
	return new Set(
		allOf(status)
			.filter((s) => isKept(s) && !languages.has(s.id))
			.map((s) => s.id)
	);
}

/** Rows whose id is in `first` before the others, each part in its own order. */
export function keptFirst<T>(rows: T[], first: Set<string>, id: (row: T) => string): T[] {
	return [...rows.filter((r) => first.has(id(r))), ...rows.filter((r) => !first.has(id(r)))];
}

/** What is downloaded among the models and languages listed: how many of each, and the bytes. */
export function downloadedSummary(
	models: (OfflineModel | undefined)[],
	languages: OfflineModel[]
): { models: number; languages: number; bytes: number } {
	const kept = models.filter((s): s is OfflineModel => !!s?.installed);
	const read = languages.filter((s) => s.installed);
	const bytes = [...kept, ...read].reduce((sum, s) => sum + Number(s.bytes), 0);
	return { models: kept.length, languages: read.length, bytes };
}

/** The status with what a download's progress says of its model: downloading, and the bytes
 * received so far. The status itself when it lists no such model, or says the same already. */
export function withDownload(
	status: OfflineStatus,
	progress: { id: string; downloaded_bytes: number }
): OfflineStatus {
	const now = (list: OfflineModel[]): OfflineModel[] =>
		list.some(
			(s) =>
				s.id === progress.id &&
				(!s.downloading || Number(s.downloaded_bytes) !== progress.downloaded_bytes)
		)
			? list.map((s) =>
					s.id === progress.id
						? { ...s, downloading: true, downloaded_bytes: progress.downloaded_bytes }
						: s
				)
			: list;
	const next: OfflineStatus = {
		...status,
		models: now(status.models),
		cohere_models: now(status.cohere_models),
		gigaam_models: now(status.gigaam_models),
		diarisation_models: now(status.diarisation_models),
		language_data: now(status.language_data),
		ocr_models: now(status.ocr_models),
		llm_models: now(status.llm_models),
		decision_models: now(status.decision_models),
		embedding_models: now(status.embedding_models)
	};
	return allOf(next).every((s, i) => s === allOf(status)[i]) ? status : next;
}
