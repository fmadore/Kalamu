// The questions Kalamu's ready-made analyses ask of every text: the app's own, with the French it
// shows for them. The language an answer is written in is the one the visitor reads.

import fields from '../../../src/lib/i18n/defaultFields.json' with { type: 'json' };
import { appWords } from '../i18n.ts';
import type { Language } from '../paths.ts';

type Analysis = keyof typeof fields;

/** Each question, with what the model is told to answer. */
export function questions(id: Analysis, language: Language): [name: string, asked: string][] {
	const own = appWords(language).presets[id]?.fields as
		Record<string, { label: string; help?: string }> | undefined;
	const into = { en: 'English', fr: 'français' }[language];
	return fields[id].map(({ key, label, instructions }) => [
		own?.[key]?.label ?? label,
		(own?.[key]?.help ?? instructions).replaceAll('{languages}', into)
	]);
}
