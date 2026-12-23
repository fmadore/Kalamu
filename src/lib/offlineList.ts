// How Settings › Offline models orders its rows and sums up what is downloaded: within each
// engine the models on this computer, wholly or in part, before those only on offer, otherwise
// in the catalogue's order; at the top, what the page lists as downloaded, counted and summed.

import type { EngineName } from './bindings/EngineName.js';
import type { HardwareProfile } from './bindings/HardwareProfile.js';
import type { OfflineEngine } from './bindings/OfflineEngine.js';
import type { OfflineModel } from './bindings/OfflineModel.js';
import type { OfflineStatus } from './bindings/OfflineStatus.js';
import { messages } from './i18n/index.js';

/** On this computer, wholly or in part: downloaded, downloading, or stopped part-way. */
export function isKept(s: OfflineModel | undefined): boolean {
	return !!s && (s.installed || s.downloading || Number(s.downloaded_bytes) > 0);
}

/** An engine inside Kalamu, by name. */
export function engineOf(
	status: OfflineStatus | null | undefined,
	name: EngineName
): OfflineEngine | undefined {
	return status?.engines.find((engine) => engine.name === name);
}

/** An engine's models, or for Tesseract its language data. */
export function modelsOf(
	status: OfflineStatus | null | undefined,
	name: EngineName
): OfflineModel[] {
	return engineOf(status, name)?.models ?? [];
}

/** Every file the status lists: each engine's models, and Tesseract's languages. */
export function allOf(status: OfflineStatus): OfflineModel[] {
	return status.engines.flatMap((engine) => engine.models);
}

/** The ids of every model the status lists as kept (Tesseract's languages have their own order). */
export function keptIds(status: OfflineStatus): Set<string> {
	const languages = new Set(modelsOf(status, 'tesseract').map((s) => s.id));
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
	const moved = (s: OfflineModel) =>
		s.id === progress.id &&
		(!s.downloading || Number(s.downloaded_bytes) !== progress.downloaded_bytes);
	if (!allOf(status).some(moved)) return status;
	return {
		...status,
		engines: status.engines.map((engine) =>
			engine.models.some(moved)
				? {
						...engine,
						models: engine.models.map((s) =>
							moved(s)
								? { ...s, downloading: true, downloaded_bytes: progress.downloaded_bytes }
								: s
						)
					}
				: engine
		)
	};
}

const gigabytes = (bytes: number | bigint) => Math.round(Number(bytes) / (1024 * 1024 * 1024));

/** This computer's memory in gigabytes, 0 while not known. */
export function memoryGb(hardware: HardwareProfile | null | undefined): number {
	return gigabytes(hardware?.system_memory_bytes ?? 0);
}

/** This computer's memory and graphics processor in a line; empty while not known. */
export function hardwareSummary(hardware: HardwareProfile | null | undefined): string {
	const m = messages();
	const memory = memoryGb(hardware);
	if (!hardware || memory === 0) return '';
	let gpu = m.settings.hardwareProcessorOnly;
	if (hardware.graphics_name && (hardware.unified_memory || hardware.graphics_active)) {
		const own = hardware.unified_memory ? 0 : gigabytes(hardware.graphics_memory_bytes ?? 0);
		gpu =
			own > 0
				? m.settings.hardwareGpuWithVram(hardware.graphics_name, own)
				: hardware.graphics_name;
	}
	return m.settings.hardwareSummary(memory, gpu);
}
