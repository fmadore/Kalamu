import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { en, fr } from './i18n/index.js';
import { IMPORTED_LABEL, shownLabel, shownModel } from './importedWords.js';

describe('what an imported transcript is called where a model would be', () => {
	it('knows it by the label the engine gives it', () => {
		const path = fileURLToPath(new URL('../../crates/core/src/setup.rs', import.meta.url));
		expect(readFileSync(path, 'utf8')).toContain(
			`const IMPORTED_LABEL: &str = "${IMPORTED_LABEL}";`
		);
	});

	it('says what it is, and leaves a model’s name and a set-up’s label alone', () => {
		expect(shownLabel(IMPORTED_LABEL, en)).toBe('Imported transcript');
		expect(shownLabel(IMPORTED_LABEL, fr)).toBe('Transcription importée');
		expect(shownLabel('careful', en)).toBe('careful');
		expect(shownModel('', fr)).toBe('aucun modèle');
		expect(shownModel('voxtral-mini', en)).toBe('voxtral-mini');
	});
});
