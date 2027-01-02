// The default prompts' texts in the interface language, for reading only (#435): every text
// the defaults ship (`defaultPrompts.json`, written by the prompts crate's tests from the
// defaults themselves) has its French, made from that very English, and showing it or copying
// it changes nothing the app stores or sends.

import { createHash } from 'node:crypto';
import { afterEach, describe, expect, it } from 'vitest';

import type { Field } from '../bindings/Field.js';
import type { Preset } from '../bindings/Preset.js';
import shippedFieldsJson from './defaultFields.json';
import type { PromptText } from './en/index.js';
import { fr } from './fr/index.js';
import { de } from './de/index.js';
import {
	SHIPPED_PROMPTS,
	type ShippedPrompt,
	localisePreset,
	promptTranslation,
	setLocale,
	translatedCopy
} from './index.js';

const shippedFields = shippedFieldsJson as unknown as Record<string, Field[]>;

/**
 * What a translation was made from: the shipped English, word for word. A French text keeps
 * this in `from`; when the English changes, the fingerprint does and the French is stale.
 */
function promptFingerprint(text: ShippedPrompt): string {
	const whole = [text.instructions, text.user_prompt, text.merge_instructions ?? ''].join('\0');
	return createHash('sha256').update(whole, 'utf8').digest('hex').slice(0, 12);
}

/** The variables a text uses, `{languages}` and the like, sorted with their repeats. */
const variables = (text: string) => (text.match(/\{[a-z_]+\}/g) ?? []).sort();

/** The text quoted as code (`[illegible]`, `Speaker 1`): marks the model writes as they are. */
const quoted = (text: string) => [...new Set(text.match(/`[^`\n]+`/g) ?? [])];

/** Each English text beside its French, by the part of the prompt it is. */
function pairs(id: string, text: PromptText) {
	const shipped = SHIPPED_PROMPTS[id];
	return [
		{ part: `${id} › instructions`, en: shipped.instructions, fr: text.instructions },
		{ part: `${id} › request`, en: shipped.user_prompt, fr: text.request },
		...(shipped.merge_instructions
			? [{ part: `${id} › merge`, en: shipped.merge_instructions, fr: text.merge ?? '' }]
			: [])
	];
}

const translatedCatalogs = [
	['French', fr],
	['German', de]
] as const;

/** A default as `list_presets` gives it: its shipped text, unmodified. */
function preset(id: string, task: Preset['task'] = 'text_extraction'): Preset {
	const fields = shippedFields[id];
	return {
		id,
		task,
		name: 'Shipped name',
		description: 'Shipped description',
		...structuredClone(SHIPPED_PROMPTS[id]),
		builtin: true,
		modified: false,
		...(fields ? { schema: { fields: structuredClone(fields) } } : {})
	};
}

/** What a schema stores and the model answers with: everything but the words shown. */
function structure(fields: Field[]): unknown {
	return fields.map((f) => ({
		key: f.key,
		reason: f.reason,
		kind:
			f.kind.type === 'entries' || f.kind.type === 'cited'
				? { ...f.kind, fields: structure(f.kind.fields) }
				: f.kind
	}));
}

afterEach(() => setLocale('en'));

describe('the default prompts’ texts in French and German', () => {
	it('are read from the defaults themselves', () => {
		expect(Object.keys(SHIPPED_PROMPTS)).toEqual(
			expect.arrayContaining(['text_extraction.printed', 'contents.book', 'dictionary.merges'])
		);
		expect(SHIPPED_PROMPTS['contents.book'].merge_instructions).toBeTruthy();
	});

	for (const [name, catalog] of translatedCatalogs) {
		const translated = Object.entries(catalog.presets).flatMap(([id, text]) =>
			text.prompt ? [[id, text.prompt] as const] : []
		);

		it(`each have their instructions, request and instructions for combining in ${name}`, () => {
			const lacking = Object.entries(SHIPPED_PROMPTS).flatMap(([id, shipped]) => {
				const text = catalog.presets[id]?.prompt;
				if (!text) return [`${id}: no translation`];
				return [
					...(text.instructions.trim() ? [] : [`${id}: instructions`]),
					...(text.request.trim() ? [] : [`${id}: request`]),
					...(!!shipped.merge_instructions === !!text.merge?.trim() ? [] : [`${id}: merge`])
				];
			});
			expect(lacking).toEqual([]);
		});

		it(`keep no ${name} text for a default no longer shipped`, () => {
			const left = translated.map(([id]) => id).filter((id) => !SHIPPED_PROMPTS[id]);
			expect(left).toEqual([]);
		});

		it(`were made from the English shipped now, word for word (${name})`, () => {
			// A default's English changed: translate the change, then set `from` to the new value.
			const stale = translated
				.filter(([id]) => SHIPPED_PROMPTS[id])
				.flatMap(([id, text]) => {
					const now = promptFingerprint(SHIPPED_PROMPTS[id]);
					return text.from === now ? [] : [`${id}: from '${text.from}', now '${now}'`];
				});
			expect(stale).toEqual([]);
		});

		it(`keep every variable where the reader sees it filled (${name})`, () => {
			const changed = translated
				.filter(([id]) => SHIPPED_PROMPTS[id])
				.flatMap(([id, text]) => pairs(id, text))
				.filter(({ en, fr: tr }) => variables(en).join() !== variables(tr).join())
				.map(({ part }) => part);
			expect(changed).toEqual([]);
		});

		it(`keep the marks the model writes as the English writes them (${name})`, () => {
			const lost = translated
				.filter(([id]) => SHIPPED_PROMPTS[id])
				.flatMap(([id, text]) => pairs(id, text))
				.flatMap(({ part, en, fr: tr }) =>
					quoted(en)
						.filter((mark) => !tr.includes(mark))
						.map((mark) => `${part}: ${mark}`)
				);
			expect(lost).toEqual([]);
		});
	}
});

describe('promptTranslation', () => {
	it('shows an unmodified default in French, the English untouched', () => {
		setLocale('fr');
		const printed = preset('text_extraction.printed');
		const before = JSON.stringify(printed);
		const text = promptTranslation(printed);
		expect(text?.instructions).toMatch(/^# Document imprimé ou dactylographié/);
		expect(text?.request).toBe(
			'Transcrivez cette page en entier, en suivant les instructions données.'
		);
		expect(JSON.stringify(printed)).toBe(before);
		const book = promptTranslation(preset('contents.book', 'contents'));
		expect(book?.merge).toMatch(/^# La table des matières détaillée/);
		expect(book?.instructions).toContain('{languages}');
	});

	it('has none in English, the defaults’ own language', () => {
		expect(promptTranslation(preset('text_extraction.printed'))).toBeNull();
	});

	it('shows an edited default and the researcher’s own prompt as stored', () => {
		setLocale('fr');
		expect(promptTranslation({ ...preset('analysis.tone'), modified: true })).toBeNull();
		const own = { ...preset('analysis.tone'), id: 'user-1', builtin: false };
		expect(promptTranslation(own)).toBeNull();
		// A draft being edited, not yet saved: its text is no longer the shipped English.
		const draft = preset('analysis.tone');
		draft.instructions += '\nAlso say who wrote it.';
		expect(promptTranslation(draft)).toBeNull();
		const request = { ...preset('analysis.tone'), user_prompt: 'Read it.' };
		expect(promptTranslation(request)).toBeNull();
	});

	it('leaves what list_presets gives, and so what is saved and sent, in English', () => {
		setLocale('fr');
		const shipped = preset('analysis.entities', 'analysis');
		const shown = localisePreset(shipped);
		expect(shown.name).toBe('Personnes, lieux et organisations');
		const sent = ({ instructions, user_prompt, merge_instructions, schema }: Preset) => ({
			instructions,
			user_prompt,
			merge_instructions,
			schema
		});
		expect(sent(shown)).toEqual(sent(shipped));
	});
});

describe('translatedCopy', () => {
	it('makes the researcher’s own prompt in French, keys and choices as stored', () => {
		setLocale('fr');
		const tone = preset('analysis.tone', 'analysis');
		const before = JSON.stringify(tone);
		const copy = translatedCopy(tone, 'Tonalité du document (copie)');
		expect(JSON.stringify(tone)).toBe(before);
		if (!copy?.schema || !tone.schema) throw new Error('a copy with fields');
		expect(copy).toMatchObject({
			id: '',
			name: 'Tonalité du document (copie)',
			builtin: false,
			modified: false,
			instructions: fr.presets['analysis.tone'].prompt?.instructions,
			user_prompt: fr.presets['analysis.tone'].prompt?.request
		});
		expect(copy.schema.fields.map((f) => f.label)).toEqual([
			'Sujet principal',
			'Tonalité',
			'Faits ou opinions'
		]);
		expect(structure(copy.schema.fields)).toEqual(structure(tone.schema.fields));
		// Saved as it is: no label kept for the screen only.
		expect(JSON.stringify(copy.schema)).not.toContain('choiceLabels');
		// The researcher's own from then on: no translation of it, in any language.
		const saved = { ...copy, id: 'user-2' };
		expect(promptTranslation(saved)).toBeNull();
		setLocale('en');
		expect(localisePreset(saved)).toBe(saved);
	});

	it('translates a table of contents’ instructions for combining the pages', () => {
		setLocale('fr');
		const copy = translatedCopy(preset('contents.book', 'contents'), 'Livre (copie)');
		expect(copy?.merge_instructions).toBe(fr.presets['contents.book'].prompt?.merge);
		expect(copy?.schema?.fields[0].label).toBe('Niveau');
	});

	it('has nothing to copy in English or from an edited default', () => {
		expect(translatedCopy(preset('analysis.tone', 'analysis'), 'copy')).toBeNull();
		setLocale('fr');
		const edited = { ...preset('analysis.tone', 'analysis'), modified: true };
		expect(translatedCopy(edited, 'copie')).toBeNull();
	});
});
