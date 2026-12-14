// The English interface: the default prompts in the interface language. Assembled with the other
// parts in `index.ts`.

/** A default field's words in another language: shown, never stored or sent to a model. */
export interface FieldText {
	label: string;
	help: string;
	/** A choice field's choices, by the English value the model answers with and Kalamu stores. */
	values?: Record<string, string>;
	/** The fields of each entry of a repeating group or of entries that quote the text, by key. */
	fields?: Record<string, FieldText>;
}

/**
 * A default prompt's text in another language, for reading only (#435): the model is always
 * sent the shipped English, and none of this is stored or sent.
 */
export interface PromptText {
	/**
	 * The fingerprint of the shipped English this translates (`promptFingerprint` in the tests):
	 * when the default's English changes, the tests fail until the translation follows it.
	 */
	from: string;
	/** The instructions (system prompt), its variables (`{languages}`) kept as written. */
	instructions: string;
	/** The request sent with each page or document. */
	request: string;
	/** A table of contents' instructions for combining the pages. */
	merge?: string;
}

/** A default prompt's name and description, and its fields by key, in another language. */
export interface PresetText {
	name: string;
	description: string;
	fields?: Record<string, FieldText>;
	prompt?: PromptText;
}

/**
 * The default prompts' names and descriptions, by id, where the interface language differs
 * from the core's English, and their fields' labels, help and choices by field key (shown by
 * `localiseFields`); empty here, since the core's text is English.
 */
export const presets = {} as Record<string, PresetText>;
