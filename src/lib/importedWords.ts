// A transcript imported from a subtitle file (#674) has no model to be named by: where a list or a
// review names a reading by its set-up or by its model, it is called what it is.

import type { Messages } from './i18n/index.js';

/** The label `core` gives an imported transcript's set-up (`Setup::imported`). */
export const IMPORTED_LABEL = 'imported';

/** A set-up's label as the interface shows it. */
export function shownLabel(label: string, m: Messages): string {
	return label === IMPORTED_LABEL ? m.task.imported : label;
}

/** The model a reading came from as the interface shows it, or that none did. */
export function shownModel(model: string, m: Messages): string {
	return model || m.transcripts.noModel;
}
