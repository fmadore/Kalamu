// Who wrote an answer made outside any job, which no document's provenance tells of (a theme's
// synthesis, the next interview's brief, an answer from the passages found): the sentence shown
// under it and copied with it.

import type { WrittenBy } from './bindings/WrittenBy.js';
import { formatDate, type Messages } from './i18n/index.js';

/** A model's digest as a server gives it, longer than anyone reads. */
const DIGEST = /^(?:sha256:)?([0-9a-f]{12})[0-9a-f]{28,}$/i;

/** `by` in a sentence: the model by its name (`model`), its exact version where the name does not
 * tell it (a digest by its first twelve characters, as `ollama list` shows it), and the day. */
export function writtenBy(by: WrittenBy, model: string, m: Messages): string {
	const version = by.version?.replace(DIGEST, '$1');
	return m.common.writtenBy(version ? `${model} (${version})` : model, formatDate(by.written_at));
}
