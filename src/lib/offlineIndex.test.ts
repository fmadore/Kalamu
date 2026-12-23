import { describe, expect, it } from 'vitest';
import catalogJson from '../../crates/catalog/catalog.json';
import type { Catalog } from './bindings/Catalog.js';
import type { EngineName } from './bindings/EngineName.js';
import type { OfflineEngine } from './bindings/OfflineEngine.js';
import type { OfflineModel } from './bindings/OfflineModel.js';
import type { OfflineStatus } from './bindings/OfflineStatus.js';
import type { Task } from './bindings/Task.js';
import { buildDownloadActivity, buildTaskIndex } from './offlineIndex.js';

const catalog = catalogJson as unknown as Catalog;

const file = (id: string, over: Partial<OfflineModel> = {}): OfflineModel => ({
	id,
	bytes: 1000,
	installed: false,
	downloading: false,
	downloaded_bytes: 0,
	in_use: false,
	languages: [],
	...over
});

const engine = (
	name: EngineName,
	task: Task | null,
	models: OfflineModel[],
	available = true
): OfflineEngine => ({ name, task, available, models });

const status = (engines: OfflineEngine[], missing_cpu: string[] = []) =>
	({
		engines,
		missing_cpu,
		ocr_seconds_per_page: {},
		ocr_devices: {},
		llm_devices: {}
	}) as unknown as OfflineStatus;

const names = {
	diarisationName: 'Speakers',
	embeddingName: 'Meaning',
	embeddingMediaName: 'Meaning, pictures',
	languageName: (id: string) => id
};

describe('the offline engines by task', () => {
	it('lists each engine under its task, those that run none beside what they serve', () => {
		const index = buildTaskIndex(
			catalog,
			status([
				engine('gigaam', 'audio_transcription', [
					file('gigaam-multilingual-v2', { installed: true })
				]),
				engine('diarisation', null, [file('speaker-diarisation', { installed: true })]),
				engine('ocr', 'text_extraction', [file('glm-ocr'), file('not-in-the-catalogue')]),
				engine('embedding', null, [file('embeddinggemma-2', { downloaded_bytes: 5 })])
			]),
			null,
			names
		);
		expect(index.map((e) => [e.key, e.installed, e.interrupted, e.suggested?.id])).toEqual([
			['audio_transcription', 2, 0, 'gigaam-multilingual-v2'],
			['text_extraction', 0, 0, 'glm-ocr'],
			['meaning', 0, 1, 'embeddinggemma-2']
		]);
	});

	it('suggests an engine this copy carries, and says what blocks the only one there is', () => {
		const whisper = engine('whisper', 'audio_transcription', [file('whisper-base')]);
		const absent = engine('gigaam', 'audio_transcription', [file('gigaam-multilingual-v2')], false);
		const suggested = (engines: OfflineEngine[], missing: string[] = []) =>
			buildTaskIndex(catalog, status(engines, missing), null, names)[0].suggested;
		expect(suggested([absent, whisper])?.id).toBe('whisper-base');
		expect(suggested([absent])?.limits[0]).toEqual({ kind: 'blocked_engine' });
		expect(suggested([whisper], ['AVX2'])?.limits[0]).toEqual({
			kind: 'blocked_cpu',
			missing: ['AVX2']
		});
	});

	it('names each download under way or stopped, whichever engine it is for', () => {
		const { active, interrupted } = buildDownloadActivity(
			catalog,
			status([
				engine('tesseract', 'text_extraction', [file('tesseract-kaz', { downloaded_bytes: 250 })]),
				engine('gigaam', 'audio_transcription', [file('gigaam-multilingual-v2')])
			]),
			'gigaam-multilingual-v2',
			names
		);
		expect(active.map((a) => [a.id, a.task, a.state])).toEqual([
			['gigaam-multilingual-v2', 'audio_transcription', 'starting']
		]);
		expect(interrupted.map((a) => [a.name, a.percent])).toEqual([['tesseract-kaz', 25]]);
	});
});
