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
