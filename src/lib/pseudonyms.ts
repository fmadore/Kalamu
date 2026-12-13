// Pseudonyms (#214) as the interface shows them: whether a dictionary has any, the kind a
// suggestion starts with. The rules
// themselves (what is replaced, where) are the core's. Pure, so it is tested without the app.

import type { DictionaryRow } from './bindings/DictionaryRow.js';

/** Whether any row of the dictionary has a replacement: its Pseudonyms are then shown at once. */
export function anyReplacement(rows: readonly DictionaryRow[]): boolean {
	return rows.some((r) => r.replacement !== null);
}

/** The kind a suggested replacement starts with: the interface's word for a default field
 *  (`people` → Person), else the field's name as shown. */
export function suggestionKind(
	namespace: string,
	shownField: string,
	kinds: Record<string, string>
): string {
	return kinds[namespace] ?? shownField;
}
