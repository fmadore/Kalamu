// The prompts Kalamu ships, in the order the app lists them. Their text is the app's own
// (src/lib/i18n/defaultPrompts.json, which its tests write from crates/prompts/defaults/), with
// the French translation Kalamu shows for reading; the model is always sent the English.

import source from '../../../crates/prompts/src/defaults.rs?raw';
import texts from '../../../src/lib/i18n/defaultPrompts.json' with { type: 'json' };
import type { Language } from '../paths.ts';
import { appWords } from '../i18n.ts';

type Id = keyof typeof texts;
export type Task = keyof ReturnType<typeof appWords>['task'];

export interface Prompt {
	id: Id;
	task: Task;
	name: string;
	description: string;
	/** What the model is sent, in English. */
	sent: PromptText;
	/** The same, translated for reading. */
	translation?: PromptText;
}

interface PromptText {
	instructions: string;
	request: string;
	/** A table of contents' second step. */
	merge?: string | undefined;
}

const SHIPPED =
	/Default \{\s*id: "([^"]+)",\s*task: Task::(\w+),\s*name: "([^"]+)",\s*description:\s*"((?:[^"\\]|\\.)*)"/g;

const shipped = [...source.matchAll(SHIPPED)].map(([, id, task, name, description]) => ({
	id: id as Id,
	task: task!.replace(/(?<!^)([A-Z])/g, '_$1').toLowerCase() as Task,
	name: name!,
	description: description!
}));

const missing = Object.keys(texts).filter(
	(id) => id !== 'dictionary.merges' && !shipped.some((p) => p.id === id)
);
if (missing.length > 0) {
	throw new Error(`Not found in crates/prompts/src/defaults.rs: ${missing.join(', ')}`);
}

export function prompts(language: Language): Prompt[] {
	const words = appWords(language).presets;
	return shipped.map((prompt) => {
		const { instructions, user_prompt, ...rest } = texts[prompt.id];
		const merge = 'merge_instructions' in rest ? rest.merge_instructions : undefined;
		const own = words[prompt.id];
		return {
			...prompt,
			name: own?.name ?? prompt.name,
			description: own?.description ?? prompt.description,
			sent: { instructions, request: user_prompt, merge },
			...(own?.prompt && { translation: own.prompt })
		};
	});
}
