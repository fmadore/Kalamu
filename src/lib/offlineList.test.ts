import { describe, expect, it } from 'vitest';
import type { EngineName } from './bindings/EngineName.js';
import type { HardwareProfile } from './bindings/HardwareProfile.js';
import type { OfflineEngine } from './bindings/OfflineEngine.js';
import type { OfflineModel } from './bindings/OfflineModel.js';
import type { OfflineStatus } from './bindings/OfflineStatus.js';
import { settings as en } from './i18n/en/settings.js';
import { settings as fr } from './i18n/fr/settings.js';
import {
	allOf,
	downloadedSummary,
	hardwareSummary,
	isKept,
	keptFirst,
	keptIds,
	memoryGb,
	modelsOf,
	withDownload
} from './offlineList.js';

const file = (id: string, over: Partial<OfflineModel> = {}): OfflineModel => ({
	id,
	bytes: 1_000_000,
	installed: false,
	downloading: false,
	downloaded_bytes: 0,
	in_use: false,
	languages: [],
	...over
});

const engine = (name: EngineName, ...models: OfflineModel[]): OfflineEngine => ({
	name,
	task: null,
	available: true,
	models
});

const status = (over: Partial<OfflineStatus> = {}): OfflineStatus => ({
	engines: [],
	tesseract_version: '5.5.1',
	ocr_seconds_per_page: {},
	ocr_devices: {},
	ocr_graphics_processor: null,
	graphics_processors: [],
	llm_devices: {},
	llm_licence: {
		name: 'Mistral 5 Ecosystem Open-Weight License',
		url: 'https://huggingface.co/'
	},
	decision_licence: { name: 'LFM Open License v1.0', url: 'https://huggingface.co/' },
	can_work: true,
	missing_cpu: [],
	hardware: {
		system_memory_bytes: 16 * 1024 * 1024 * 1024,
		graphics_name: null,
		graphics_memory_bytes: null,
		unified_memory: false,
		graphics_active: false
	},
	model_usability: {},
	...over
});

describe('Settings › Offline models, installed first', () => {
	it('counts as kept what is downloaded, downloading or stopped part-way', () => {
		expect(isKept(file('a', { installed: true }))).toBe(true);
		expect(isKept(file('a', { downloading: true }))).toBe(true);
		expect(isKept(file('a', { downloaded_bytes: 10 }))).toBe(true);
		expect(isKept(file('a'))).toBe(false);
		expect(isKept(undefined)).toBe(false);
	});

	it('lists the models kept before those on offer, each part in the catalogue’s order', () => {
		const rows = ['whisper-large-v3-turbo', 'whisper-large-v3', 'whisper-small', 'whisper-base'];
		const first = new Set(['whisper-base', 'whisper-large-v3']);
		expect(keptFirst(rows, first, (id) => id)).toEqual([
			'whisper-large-v3',
			'whisper-base',
			'whisper-large-v3-turbo',
			'whisper-small'
		]);
		expect(keptFirst(rows, new Set(), (id) => id)).toEqual(rows);
	});

	it('takes the kept ids from every engine, leaving Tesseract’s languages to their own order', () => {
		const s = status({
			engines: [
				engine('whisper', file('whisper-base', { installed: true }), file('whisper-small')),
				engine('tesseract', file('fra', { installed: true })),
				engine('ocr', file('glm-ocr', { downloaded_bytes: 5 })),
				engine('language', file('gemma-4-e2b', { downloading: true })),
				engine('decision', file('d1-2b', { installed: true }))
			]
		});
		expect([...keptIds(s)].sort()).toEqual(['d1-2b', 'gemma-4-e2b', 'glm-ocr', 'whisper-base']);
		expect(allOf(s).map((f) => f.id)).toContain('fra');
	});
});

describe('Settings › Offline models, the summary line', () => {
	it('counts the models and the languages downloaded, and sums their sizes', () => {
		const sum = downloadedSummary(
			[
				file('whisper-base', { installed: true, bytes: 60_000_000 }),
				file('whisper-small', { downloaded_bytes: 10 }),
				undefined,
				file('gemma-4-e4b', { installed: true, bytes: 6_100_000_000 })
			],
			[file('fra', { installed: true, bytes: 4_000_000 }), file('deu')]
		);
		expect(sum).toEqual({ models: 2, languages: 1, bytes: 6_164_000_000 });
	});

	it('counts nothing when nothing is downloaded', () => {
		expect(downloadedSummary([file('a', { downloading: true })], [])).toEqual({
			models: 0,
			languages: 0,
			bytes: 0
		});
	});
});

describe('the summary line in words', () => {
	it('names what is downloaded in English and French, each in the singular or plural', () => {
		expect(en.offlineSummary(4, 0, en.size(8_300_000_000))).toBe(
			'On this computer: 4 models, 8.3 GB.'
		);
		expect(en.offlineSummary(1, 2, en.size(700_000_000))).toBe(
			'On this computer: 1 model and 2 languages for Tesseract, 700 MB.'
		);
		expect(en.offlineSummary(0, 1, en.size(4_000_000))).toBe(
			'On this computer: 1 language for Tesseract, 4 MB.'
		);
		expect(fr.offlineSummary(4, 1, fr.size(8_300_000_000))).toBe(
			`Sur cet ordinateur\u00a0: 4 modèles et 1 langue pour Tesseract, ${fr.size(8_300_000_000)}.`
		);
	});
});

describe('a download saying how far it has come', () => {
	it('moves the one model, whichever engine lists it, and leaves the others as they are', () => {
		const before = status({
			engines: [engine('whisper', file('base'), file('small')), engine('embedding', file('gemma'))]
		});
		const after = withDownload(before, { id: 'gemma', downloaded_bytes: 500 });
		expect(modelsOf(after, 'embedding')[0]).toMatchObject({
			downloading: true,
			downloaded_bytes: 500
		});
		expect(modelsOf(after, 'whisper')).toBe(modelsOf(before, 'whisper'));
		// The same figure again changes nothing, nor does a model the status does not list.
		expect(withDownload(after, { id: 'gemma', downloaded_bytes: 500 })).toBe(after);
		expect(withDownload(after, { id: 'unknown', downloaded_bytes: 1 })).toBe(after);
	});
});

describe('this computer in a line', () => {
	const gb = 1024 ** 3;
	const computer = (over: Partial<HardwareProfile> = {}): HardwareProfile => ({
		system_memory_bytes: 15.7 * gb,
		graphics_name: null,
		graphics_memory_bytes: null,
		unified_memory: false,
		graphics_active: false,
		...over
	});

	it('says nothing while the memory is not known', () => {
		expect(hardwareSummary(null)).toBe('');
		expect(hardwareSummary(computer({ system_memory_bytes: 0 }))).toBe('');
		expect(memoryGb(undefined)).toBe(0);
	});

	it('names the graphics processor only when it is used, with memory of its own', () => {
		const card = { graphics_name: 'RTX 4070', graphics_memory_bytes: 12 * gb };
		expect(memoryGb(computer())).toBe(16);
		expect(hardwareSummary(computer(card))).toBe(en.hardwareSummary(16, en.hardwareProcessorOnly));
		expect(hardwareSummary(computer({ ...card, graphics_active: true }))).toBe(
			en.hardwareSummary(16, 'RTX 4070 (12 GB)')
		);
		const apple = { graphics_name: 'Apple Silicon (Metal)', graphics_memory_bytes: 16 * gb };
		expect(
			hardwareSummary(computer({ ...apple, unified_memory: true, graphics_active: true }))
		).toBe(en.hardwareSummary(16, 'Apple Silicon (Metal)'));
	});
});
