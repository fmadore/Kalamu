// Pure derivation for Settings › Offline models: task navigation, installed/available/interrupted
// filtering, active and interrupted download activity, and one authoritative suggested model per
// task (disk size, speed/device and limits read strictly from Catalog and OfflineStatus).

import type { Catalog } from './bindings/Catalog.js';
import type { EmbeddingModel } from './bindings/EmbeddingModel.js';
import type { ModelInfo } from './bindings/ModelInfo.js';
import type { OfflineModel } from './bindings/OfflineModel.js';
import type { OfflineStatus } from './bindings/OfflineStatus.js';
import type { Task } from './bindings/Task.js';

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
	return mod.tasks.includes(task) && !mod.retired && !mod.successor;
}

function modelSpeed(id: string, offline: OfflineStatus): SuggestedSpeed | null {
	if (offline.ocr_models.some((s) => s.id === id)) {
		const device: DeviceKind = (offline.ocr_devices[id] ?? 'cpu') === 'cpu' ? 'cpu' : 'graphics';
		const raw = offline.ocr_seconds_per_page[id];
		if (raw !== undefined) {
			return { kind: 'timed', seconds: Math.max(1, Math.round(raw)), device };
		}
		return { kind: 'untimed', device };
	}
	if (offline.llm_models.some((s) => s.id === id)) {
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
	let size: SuggestedSize | null = null;
	if (status) {
		size = { kind: 'bytes', bytes: Number(status.bytes) };
	} else if (mod.provider === 'tesseract' && offline.language_data.length > 0) {
		const sizes = offline.language_data.map((d) => Number(d.bytes));
		size = { kind: 'range', minBytes: Math.min(...sizes), maxBytes: Math.max(...sizes) };
	}
	const isTesseract = mod.provider === 'tesseract';
	const tesseractDownloading = isTesseract
		? offline.language_data.find((d) => d.downloading)
		: undefined;
	const tesseractStarting = isTesseract
		? offline.language_data.find((d) => d.id === starting && !d.downloading)
		: undefined;
	const tesseractInstalled = isTesseract && offline.language_data.some((d) => d.installed);
	const tesseractInterrupted = isTesseract
		? offline.language_data.find(
				(d) => !d.installed && !d.downloading && Number(d.downloaded_bytes) > 0
			)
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
	if (offline.embedding_models.length === 0) return null;
	const catalogEntries = (catalog.embedding_models ?? []).filter((e) => e.local);
	let entry: EmbeddingModel | undefined;
	let status: OfflineModel | undefined;
	for (const candidate of catalogEntries) {
		const found = findStatus(offline.embedding_models, candidate.id);
		if (found) {
			entry = candidate;
			status = found;
			break;
		}
	}
	if (!status) {
		status = offline.embedding_models[0];
	}
	const isMedia = status.id === 'embeddinggemma-2-media';
	const name = entry?.name ?? (isMedia ? lookup.embeddingMediaName : lookup.embeddingName);
	const enginePresent = isMedia ? offline.decision_engine : offline.embedding_engine;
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
	const entries: OfflineTaskEntry[] = [];

	// 1. Transcribe audio: Whisper, Cohere Transcribe 2, GigaAM, Speaker labelling.
	const whisperModels = local.filter((m) => findStatus(offline.models, m.id));
	// What transcribe.cpp's helper runs: Cohere Transcribe 2 and GigaAM.
	const helperStatuses = [...offline.cohere_models, ...offline.gigaam_models];
	const helperModels = local.filter((m) => findStatus(helperStatuses, m.id));
	const transcriptionStatuses: (OfflineModel | undefined)[] = [
		...whisperModels.map((m) => findStatus(offline.models, m.id)),
		...helperModels.map((m) => findStatus(helperStatuses, m.id)),
		...offline.diarisation_models
	];
	if (transcriptionStatuses.length > 0) {
		const candidates: Candidate[] = [
			...whisperModels
				.filter((m) => isDownloadableTaskModel(m, 'audio_transcription'))
				.map((mod) => ({
					mod,
					status: findStatus(offline.models, mod.id),
					enginePresent: !missingCpu,
					needsCpu: true,
					downloadable: true
				})),
			...helperModels
				.filter((m) => isDownloadableTaskModel(m, 'audio_transcription'))
				.map((mod) => ({
					mod,
					status: findStatus(helperStatuses, mod.id),
					enginePresent: offline.transcribe_engine && !missingCpu,
					needsCpu: true,
					downloadable: true
				}))
		];
		const chosen = pickCandidate(candidates, 'audio_transcription');
		const counts = tallyStatuses(transcriptionStatuses, starting);
		entries.push({
			key: 'audio_transcription',
			anchor: taskAnchor('audio_transcription'),
			...counts,
			suggested: chosen
				? buildSuggestedFromModel(
						{
							...chosen,
							enginePresent: findStatus(helperStatuses, chosen.mod.id)
								? offline.transcribe_engine
								: true
						},
						'audio_transcription',
						offline,
						starting
					)
				: null
		});
	}

	// 2. Extract text: Tesseract (built-in language data) and OCR vision models.
	const tesseractModels = local.filter((m) => m.provider === 'tesseract');
	const hasTesseract = tesseractModels.length > 0 && offline.language_data.length > 0;
	const ocrModels = local.filter((m) => findStatus(offline.ocr_models, m.id));
	const extractionStatuses: (OfflineModel | undefined)[] = [
		...(hasTesseract ? offline.language_data : []),
		...ocrModels.map((m) => findStatus(offline.ocr_models, m.id))
	];
	if (extractionStatuses.length > 0) {
		const candidates: Candidate[] = [
			...ocrModels
				.filter((m) => isDownloadableTaskModel(m, 'text_extraction'))
				.map((mod) => ({
					mod,
					status: findStatus(offline.ocr_models, mod.id),
					enginePresent: offline.ocr_engine && !missingCpu,
					needsCpu: true,
					downloadable: true
				})),
			...(hasTesseract
				? tesseractModels
						.filter((m) => isDownloadableTaskModel(m, 'text_extraction'))
						.map((mod) => ({
							mod,
							status: undefined,
							enginePresent: true,
							needsCpu: false,
							downloadable: false
						}))
				: [])
		];
		const chosen = pickCandidate(candidates, 'text_extraction');
		const counts = tallyStatuses(extractionStatuses, starting);
		entries.push({
			key: 'text_extraction',
			anchor: taskAnchor('text_extraction'),
			...counts,
			suggested: chosen
				? buildSuggestedFromModel(
						{
							...chosen,
							enginePresent: chosen.mod.provider === 'tesseract' ? true : offline.ocr_engine
						},
						'text_extraction',
						offline,
						starting
					)
				: null
		});
	}

	// 3. Analyse texts: offline language models.
	const llmModels = local.filter((m) => findStatus(offline.llm_models, m.id));
	if (llmModels.length > 0) {
		const candidates: Candidate[] = llmModels
			.filter((m) => isDownloadableTaskModel(m, 'analysis'))
			.map((mod) => ({
				mod,
				status: findStatus(offline.llm_models, mod.id),
				enginePresent: offline.llm_engine,
				needsCpu: true,
				downloadable: true
			}));
		const chosen = pickCandidate(candidates, 'analysis');
		const counts = tallyStatuses(
			llmModels.map((m) => findStatus(offline.llm_models, m.id)),
			starting
		);
		entries.push({
			key: 'analysis',
			anchor: taskAnchor('analysis'),
			...counts,
			suggested: chosen ? buildSuggestedFromModel(chosen, 'analysis', offline, starting) : null
		});
	}

	// 4. Quick decision: offline decision models.
	const decisionModels = local.filter((m) => findStatus(offline.decision_models, m.id));
	if (decisionModels.length > 0) {
		const candidates: Candidate[] = decisionModels
			.filter((m) => isDownloadableTaskModel(m, 'quick_decision'))
			.map((mod) => ({
				mod,
				status: findStatus(offline.decision_models, mod.id),
				enginePresent: offline.decision_engine,
				needsCpu: true,
				downloadable: true
			}));
		const chosen = pickCandidate(candidates, 'quick_decision');
		const counts = tallyStatuses(
			decisionModels.map((m) => findStatus(offline.decision_models, m.id)),
			starting
		);
		entries.push({
			key: 'quick_decision',
			anchor: taskAnchor('quick_decision'),
			...counts,
			suggested: chosen
				? buildSuggestedFromModel(chosen, 'quick_decision', offline, starting)
				: null
		});
	}

	// 5. Search by meaning: offline embedding models.
	if (offline.embedding_models.length > 0) {
		const counts = tallyStatuses(offline.embedding_models, starting);
		entries.push({
			key: 'meaning',
			anchor: taskAnchor('meaning'),
			...counts,
			suggested: buildSuggestedEmbedding(catalog, offline, starting, lookup)
		});
	}

	return entries;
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
	const nameById = new Map(local.map((m) => [m.id, m.name]));
	const hasTesseract = local.some((m) => m.provider === 'tesseract');

	const active: DownloadActivityItem[] = [];
	const interrupted: DownloadActivityItem[] = [];

	const inspect = (
		list: OfflineModel[],
		task: OfflineTaskKey,
		nameFor: (s: OfflineModel) => string
	) => {
		for (const s of list) {
			const st = rowState(s, starting === s.id);
			if (st !== 'starting' && st !== 'downloading' && st !== 'interrupted') continue;
			const item: DownloadActivityItem = {
				id: s.id,
				name: nameFor(s),
				task,
				anchor: modelAnchor(s.id),
				state: st,
				receivedBytes: Number(s.downloaded_bytes),
				totalBytes: Number(s.bytes),
				percent: downloadPercent(s)
			};
			if (st === 'interrupted') interrupted.push(item);
			else active.push(item);
		}
	};

	const listed = (s: OfflineModel) => nameById.has(s.id);
	const named = (s: OfflineModel) => nameById.get(s.id) ?? s.id;
	inspect(offline.models.filter(listed), 'audio_transcription', named);
	inspect(offline.cohere_models.filter(listed), 'audio_transcription', named);
	inspect(offline.gigaam_models.filter(listed), 'audio_transcription', named);
	inspect(offline.diarisation_models, 'audio_transcription', () => lookup.diarisationName);
	if (hasTesseract) {
		inspect(offline.language_data, 'text_extraction', (s) => lookup.languageName(s.id));
	}
	inspect(offline.ocr_models.filter(listed), 'text_extraction', named);
	inspect(offline.llm_models.filter(listed), 'analysis', named);
	inspect(offline.decision_models.filter(listed), 'quick_decision', named);
	inspect(offline.embedding_models, 'meaning', (s) =>
		s.id === 'embeddinggemma-2-media' ? lookup.embeddingMediaName : lookup.embeddingName
	);

	return { active, interrupted };
}
