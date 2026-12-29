// Pure derivation for Settings › Offline models: task navigation, installed/available/interrupted
// filtering, active and interrupted download activity, and one authoritative suggested model per
// task (disk size, speed/device and limits read strictly from Catalog and OfflineStatus).

import type { Catalog } from './bindings/Catalog.js';
import type { EmbeddingModel } from './bindings/EmbeddingModel.js';
import type { EngineName } from './bindings/EngineName.js';
import type { ModelInfo } from './bindings/ModelInfo.js';
import type { OfflineEngine } from './bindings/OfflineEngine.js';
import type { OfflineModel } from './bindings/OfflineModel.js';
import type { OfflineStatus } from './bindings/OfflineStatus.js';
import type { Task } from './bindings/Task.js';
import { engineOf, modelsOf } from './offlineList.js';

export type OfflineTaskKey =
	'audio_transcription' | 'text_extraction' | 'analysis' | 'quick_decision' | 'meaning';

export type OfflineFilter = 'all' | 'installed' | 'available' | 'interrupted';

export type DeviceKind = 'cpu' | 'graphics';

export type OfflineRowState =
	'starting' | 'downloading' | 'installed' | 'interrupted' | 'available';

export type SuggestedSize =
	{ kind: 'bytes'; bytes: number } | { kind: 'range'; minBytes: number; maxBytes: number };

export type SuggestedSpeed =
	| { kind: 'timed'; seconds: number; device: DeviceKind }
	| { kind: 'untimed'; device: DeviceKind }
	| { kind: 'device'; device: DeviceKind };

export type SuggestedLimit =
	| { kind: 'languages'; count: number }
	| { kind: 'multilingual' }
	| { kind: 'max_words'; words: number }
	| { kind: 'max_chars'; chars: number }
	| { kind: 'max_questions'; count: number }
	| { kind: 'max_audio_minutes'; minutes: number }
	| { kind: 'max_pages'; pages: number }
	| { kind: 'no_pdf' }
	| { kind: 'no_language_detect' }
	| { kind: 'licence'; name: string }
	| { kind: 'blocked_cpu'; missing: string[] }
	| { kind: 'blocked_engine' };

export interface SuggestedModelInfo {
	id: string;
	name: string;
	status: OfflineModel | undefined;
	state: OfflineRowState;
	percent: number;
	size: SuggestedSize | null;
	speed: SuggestedSpeed | null;
	limits: SuggestedLimit[];
}

export interface OfflineTaskEntry {
	key: OfflineTaskKey;
	anchor: string;
	installed: number;
	downloading: number;
	interrupted: number;
	suggested: SuggestedModelInfo | null;
}

export interface DownloadActivityItem {
	id: string;
	name: string;
	task: OfflineTaskKey;
	anchor: string;
	state: 'starting' | 'downloading' | 'interrupted';
	receivedBytes: number;
	totalBytes: number;
	percent: number;
}

export interface OfflineNameLookup {
	diarisationName: string;
	embeddingName: string;
	embeddingMediaName: string;
	languageName: (id: string) => string;
}

export const OFFLINE_TASKS: readonly OfflineTaskKey[] = [
	'audio_transcription',
	'text_extraction',
	'analysis',
	'quick_decision',
	'meaning'
];

export const HARDWARE_ANCHOR = 'offline-hardware';
export const OLLAMA_ANCHOR = 'offline-ollama';

export function taskAnchor(task: OfflineTaskKey): string {
	return `offline-task-${task}`;
}

/** An engine's heading. */
export function engineAnchor(name: EngineName): string {
	return `offline-${name}`;
}

export function modelAnchor(id: string): string {
	return `offline-model-${id}`;
}

/** Same conversion as `crates/catalog/src/length.rs`: 4 characters per token, 6 per word,
 *  rounded down to two significant figures so limits never overstate what fits. */
const CHARS_PER_TOKEN = 4;
const CHARS_PER_WORD = 6;

export function maxWordsFromTokens(maxInputTokens: number): number {
	if (maxInputTokens <= 0) return 0;
	const raw = Math.floor((maxInputTokens * CHARS_PER_TOKEN) / CHARS_PER_WORD);
	let step = 1;
	while (Math.floor(raw / step) >= 100) step *= 10;
	return Math.floor(raw / step) * step;
}

export function downloadPercent(s: OfflineModel | undefined): number {
	const received = Number(s?.downloaded_bytes ?? 0);
	const total = Number(s?.bytes ?? 0);
	return Math.floor((100 * received) / Math.max(1, total));
}

export function rowState(s: OfflineModel | undefined, isStarting = false): OfflineRowState {
	if (isStarting && !s?.downloading) return 'starting';
	if (s?.downloading) return 'downloading';
	if (s?.installed) return 'installed';
	if (s && Number(s.downloaded_bytes) > 0) return 'interrupted';
	return 'available';
}

export function matchesOfflineFilter(
	s: OfflineModel | undefined,
	filter: OfflineFilter,
	isStarting = false
): boolean {
	switch (filter) {
		case 'all':
			return true;
		case 'installed':
			return Boolean(s?.installed);
		case 'available':
			return !s?.installed;
		case 'interrupted':
			return rowState(s, isStarting) === 'interrupted';
	}
}

function localModels(catalog: Catalog): ModelInfo[] {
	const localProviders = new Set(catalog.providers.filter((p) => p.local).map((p) => p.id));
	return catalog.models.filter((mod) => localProviders.has(mod.provider));
}

function findStatus(list: OfflineModel[], id: string): OfflineModel | undefined {
	return list.find((s) => s.id === id);
}

function isDownloadableTaskModel(mod: ModelInfo, task: Task): boolean {
	const kept = mod.only_for ?? [];
	const does = mod.tasks.includes(task) && (kept.length === 0 || kept.includes(task));
	return does && !mod.retired && !mod.successor;
}

function modelSpeed(id: string, offline: OfflineStatus): SuggestedSpeed | null {
	if (modelsOf(offline, 'ocr').some((s) => s.id === id)) {
		const device: DeviceKind = (offline.ocr_devices[id] ?? 'cpu') === 'cpu' ? 'cpu' : 'graphics';
		const raw = offline.ocr_seconds_per_page[id];
		if (raw !== undefined) {
			return { kind: 'timed', seconds: Math.max(1, Math.round(raw)), device };
		}
		return { kind: 'untimed', device };
	}
	if (modelsOf(offline, 'language').some((s) => s.id === id)) {
		const rawDevice = offline.llm_devices[id];
		if (rawDevice !== undefined) {
			return { kind: 'device', device: rawDevice === 'cpu' ? 'cpu' : 'graphics' };
		}
	}
	return null;
}

function modelLimits(
	mod: ModelInfo,
	task: Task,
	offline: OfflineStatus,
	enginePresent: boolean,
	needsCpu: boolean
): SuggestedLimit[] {
	const out: SuggestedLimit[] = [];
	if (!enginePresent) {
		out.push({ kind: 'blocked_engine' });
	} else if (needsCpu && offline.missing_cpu.length > 0) {
		out.push({ kind: 'blocked_cpu', missing: offline.missing_cpu });
	}
	if (Array.isArray(mod.languages) && mod.languages.length > 0) {
		out.push({ kind: 'languages', count: mod.languages.length });
	}
	if (mod.limits.max_input_tokens && mod.limits.max_input_tokens > 0) {
		const words = maxWordsFromTokens(mod.limits.max_input_tokens);
		if (words > 0) out.push({ kind: 'max_words', words });
	}
	if (mod.limits.max_questions && mod.limits.max_questions > 0) {
		out.push({ kind: 'max_questions', count: mod.limits.max_questions });
	}
	if (mod.limits.max_audio_minutes && mod.limits.max_audio_minutes > 0) {
		out.push({ kind: 'max_audio_minutes', minutes: mod.limits.max_audio_minutes });
	}
	if (mod.limits.max_pages && mod.limits.max_pages > 0) {
		out.push({ kind: 'max_pages', pages: mod.limits.max_pages });
	}
	if (task === 'analysis' && !mod.inputs.includes('application/pdf')) {
		out.push({ kind: 'no_pdf' });
	}
	if (mod.detects_language === false) {
		out.push({ kind: 'no_language_detect' });
	}
	if (task === 'quick_decision' && offline.decision_licence.name) {
		out.push({ kind: 'licence', name: offline.decision_licence.name });
	}
	return out;
}

interface Candidate {
	mod: ModelInfo;
	status: OfflineModel | undefined;
	enginePresent: boolean;
	needsCpu: boolean;
	downloadable: boolean;
}

function pickCandidate(candidates: Candidate[], task: Task): Candidate | null {
	if (candidates.length === 0) return null;
	const rank = (c: Candidate): number => {
		let score = 0;
		if (c.enginePresent) score += 100;
		if (c.downloadable) score += 20;
		if (c.mod.recommended_for.includes(task)) score += 10;
		else if (c.mod.provider_default_for.includes(task)) score += 5;
		return score;
	};
	const sorted = [...candidates].sort((a, b) => rank(b) - rank(a));
	return sorted[0] ?? null;
}

function buildSuggestedFromModel(
	candidate: Candidate,
	task: Task,
	offline: OfflineStatus,
	starting: string | null
): SuggestedModelInfo {
	const { mod, status, enginePresent, needsCpu } = candidate;
	const languageData = modelsOf(offline, 'tesseract');
	let size: SuggestedSize | null = null;
	if (status) {
		size = { kind: 'bytes', bytes: Number(status.bytes) };
	} else if (mod.provider === 'tesseract' && languageData.length > 0) {
		const sizes = languageData.map((d) => Number(d.bytes));
		size = { kind: 'range', minBytes: Math.min(...sizes), maxBytes: Math.max(...sizes) };
	}
	const isTesseract = mod.provider === 'tesseract';
	const tesseractDownloading = isTesseract ? languageData.find((d) => d.downloading) : undefined;
	const tesseractStarting = isTesseract
		? languageData.find((d) => d.id === starting && !d.downloading)
		: undefined;
	const tesseractInstalled = isTesseract && languageData.some((d) => d.installed);
	const tesseractInterrupted = isTesseract
		? languageData.find((d) => !d.installed && !d.downloading && Number(d.downloaded_bytes) > 0)
		: undefined;
	const state: OfflineRowState = isTesseract
		? tesseractStarting
			? 'starting'
			: tesseractDownloading
				? 'downloading'
				: tesseractInstalled
					? 'installed'
					: tesseractInterrupted
						? 'interrupted'
						: 'available'
		: rowState(status, starting === mod.id);
	const percent = isTesseract
		? downloadPercent(tesseractDownloading ?? tesseractInterrupted)
		: status
			? downloadPercent(status)
			: 0;
	return {
		id: mod.id,
		name: mod.name,
		status,
		state,
		percent,
		size,
		speed: modelSpeed(mod.id, offline),
		limits: modelLimits(mod, task, offline, enginePresent, needsCpu)
	};
}

function buildSuggestedEmbedding(
	catalog: Catalog,
	offline: OfflineStatus,
	starting: string | null,
	lookup: OfflineNameLookup
): SuggestedModelInfo | null {
	const models = modelsOf(offline, 'embedding');
	if (models.length === 0) return null;
	const catalogEntries = (catalog.embedding_models ?? []).filter((e) => e.local);
	let entry: EmbeddingModel | undefined;
	let status: OfflineModel | undefined;
	for (const candidate of catalogEntries) {
		const found = findStatus(models, candidate.id);
		if (found) {
			entry = candidate;
			status = found;
			break;
		}
	}
	if (!status) {
		status = models[0];
	}
	const isMedia = status.id === 'embeddinggemma-2-media';
	const name = entry?.name ?? (isMedia ? lookup.embeddingMediaName : lookup.embeddingName);
	const enginePresent = engineOf(offline, isMedia ? 'decision' : 'embedding')?.available ?? false;
	const limits: SuggestedLimit[] = [];
	if (!enginePresent) {
		limits.push({ kind: 'blocked_engine' });
	} else if (offline.missing_cpu.length > 0) {
		limits.push({ kind: 'blocked_cpu', missing: offline.missing_cpu });
	}
	if (entry && entry.max_chars > 0) {
		limits.push({ kind: 'max_chars', chars: entry.max_chars });
	}
	if (entry?.multilingual) {
		limits.push({ kind: 'multilingual' });
	}
	return {
		id: status.id,
		name,
		status,
		state: rowState(status, starting === status.id),
		percent: downloadPercent(status),
		size: { kind: 'bytes', bytes: Number(status.bytes) },
		speed: null,
		limits
	};
}

function tallyStatuses(
	list: (OfflineModel | undefined)[],
	starting: string | null
): { installed: number; downloading: number; interrupted: number } {
	let installed = 0;
	let downloading = 0;
	let interrupted = 0;
	for (const s of list) {
		if (!s) continue;
		const st = rowState(s, starting === s.id);
		if (st === 'installed') installed++;
		else if (st === 'downloading' || st === 'starting') downloading++;
		else if (st === 'interrupted') interrupted++;
	}
	return { installed, downloading, interrupted };
}

/** The part of the page an engine is listed under. */
export function sectionOf(engine: OfflineEngine): OfflineTaskKey {
	if (engine.name === 'diarisation') return 'audio_transcription';
	if (engine.name === 'embedding') return 'meaning';
	return engine.task as OfflineTaskKey;
}

/** What the page lists of an engine: the models the catalogue offers, or every file of an engine
 *  whose files the app names itself (Tesseract's languages, the speaker labelling, the search by
 *  meaning). */
export function listedModels(engine: OfflineEngine, local: ModelInfo[]): OfflineModel[] {
	if (engine.name === 'diarisation' || engine.name === 'embedding') return engine.models;
	if (engine.name === 'tesseract') {
		return local.some((m) => m.provider === 'tesseract') ? engine.models : [];
	}
	return engine.models.filter((s) => local.some((m) => m.id === s.id));
}

/** The models an engine could be suggested for a task by, in the catalogue's order. */
function candidatesOf(
	engine: OfflineEngine,
	task: Task,
	local: ModelInfo[],
	missingCpu: boolean
): Candidate[] {
	// Tesseract is built in and runs on any processor; its languages are downloaded, not itself.
	const builtIn = engine.name === 'tesseract';
	if (builtIn && engine.models.length === 0) return [];
	return local
		.filter((mod) => (builtIn ? mod.provider === 'tesseract' : findStatus(engine.models, mod.id)))
		.filter((mod) => isDownloadableTaskModel(mod, task))
		.map((mod) => ({
			mod,
			status: builtIn ? undefined : findStatus(engine.models, mod.id),
			enginePresent: engine.available && (builtIn || !missingCpu),
			needsCpu: !builtIn,
			downloadable: !builtIn
		}));
}

/** Builds the per-task navigation entries with installed/interrupted counts and one authoritative
 *  suggested model per task. Tasks with no offline models are omitted. */
export function buildTaskIndex(
	catalog: Catalog,
	offline: OfflineStatus,
	starting: string | null,
	lookup: OfflineNameLookup
): OfflineTaskEntry[] {
	const local = localModels(catalog);
	const missingCpu = offline.missing_cpu.length > 0;
	return OFFLINE_TASKS.flatMap((key) => {
		const engines = offline.engines.filter((engine) => sectionOf(engine) === key);
		const listed = engines.flatMap((engine) => listedModels(engine, local));
		if (listed.length === 0) return [];
		let suggested: SuggestedModelInfo | null;
		if (key === 'meaning') {
			suggested = buildSuggestedEmbedding(catalog, offline, starting, lookup);
		} else {
			const candidates = engines.flatMap((engine) =>
				candidatesOf(engine, key, local, missingCpu).map((candidate) => ({ candidate, engine }))
			);
			const chosen = pickCandidate(
				candidates.map(({ candidate }) => candidate),
				key
			);
			const engine = candidates.find(({ candidate }) => candidate === chosen)?.engine;
			// A processor that lacks what it needs is said apart from an engine not there.
			suggested = chosen
				? buildSuggestedFromModel(
						{ ...chosen, enginePresent: engine?.available ?? false },
						key,
						offline,
						starting
					)
				: null;
		}
		return [{ key, anchor: taskAnchor(key), ...tallyStatuses(listed, starting), suggested }];
	});
}

/** Active (starting or downloading) and interrupted (partially downloaded, stopped) items across
 *  every offline engine, in page order. */
export function buildDownloadActivity(
	catalog: Catalog,
	offline: OfflineStatus,
	starting: string | null,
	lookup: OfflineNameLookup
): { active: DownloadActivityItem[]; interrupted: DownloadActivityItem[] } {
	const local = localModels(catalog);
	const active: DownloadActivityItem[] = [];
	const interrupted: DownloadActivityItem[] = [];

	const nameFor = (engine: OfflineEngine, s: OfflineModel): string => {
		if (engine.name === 'diarisation') return lookup.diarisationName;
		if (engine.name === 'embedding') {
			return s.id === 'embeddinggemma-2-media' ? lookup.embeddingMediaName : lookup.embeddingName;
		}
		if (engine.name === 'tesseract') return lookup.languageName(s.id);
		return local.find((m) => m.id === s.id)?.name ?? s.id;
	};

	for (const engine of offline.engines) {
		for (const s of listedModels(engine, local)) {
			const st = rowState(s, starting === s.id);
			if (st !== 'starting' && st !== 'downloading' && st !== 'interrupted') continue;
			const item: DownloadActivityItem = {
				id: s.id,
				name: nameFor(engine, s),
				task: sectionOf(engine),
				anchor: modelAnchor(s.id),
				state: st,
				receivedBytes: Number(s.downloaded_bytes),
				totalBytes: Number(s.bytes),
				percent: downloadPercent(s)
			};
			if (st === 'interrupted') interrupted.push(item);
			else active.push(item);
		}
	}

	return { active, interrupted };
}
