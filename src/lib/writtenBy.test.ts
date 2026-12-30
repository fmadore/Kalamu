import { describe, expect, it } from 'vitest';
import type { WrittenBy } from './bindings/WrittenBy.js';
import { en, formatDate, fr } from './i18n/index.js';
import { writtenBy } from './writtenBy.js';

const by = (version?: string): WrittenBy => ({
	provider: 'gemini',
	model: 'gemini-3.8-flash',
	...(version ? { version } : {}),
	written_at: Date.UTC(2026, 11, 30, 12)
});

describe('who wrote an answer', () => {
	it('names the model and the day, and its version where its name does not tell it', () => {
		const day = formatDate(by().written_at);
		expect(writtenBy(by(), 'Gemini 3.8 Flash', en)).toBe(`Written by Gemini 3.8 Flash, ${day}.`);
		expect(writtenBy(by('gemini-3.8-flash-001'), 'Gemini 3.8 Flash', en)).toBe(
			`Written by Gemini 3.8 Flash (gemini-3.8-flash-001), ${day}.`
		);
		expect(writtenBy(by(), 'Gemini 3.8 Flash', fr)).toBe(
			`Texte écrit par Gemini 3.8 Flash, le ${day}.`
		);
	});

	it('shows a digest by its first twelve characters, and any other version whole', () => {
		const digest = '0123456789abcdef'.repeat(4);
		for (const given of [digest, `sha256:${digest}`])
			expect(writtenBy(by(given), 'Gemma', en)).toContain('Gemma (0123456789ab),');
		expect(writtenBy(by('2026-11-20'), 'Gemma', en)).toContain('Gemma (2026-11-20),');
	});
});
