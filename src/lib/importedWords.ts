// An imported transcript (#674) or placed XML extraction (#699) has no model to be named by:
// where a list or a review names a reading by its set-up or by its model, it is called what it is.

import type { Task } from './bindings/Task.js';
import type { Messages } from './i18n/index.js';

/** The label `core` gives an imported job's set-up (`Setup::imported`). */
export const IMPORTED_LABEL = 'imported';

/** A set-up's label as the interface shows it. */
export function shownLabel(label: string, m: Messages, task?: Task): string {
	if (label !== IMPORTED_LABEL) return label;
	return task === 'text_extraction' ? m.task.imported_ocr : m.task.imported;
}

/** The model a reading came from as the interface shows it, or that none did. */
export function shownModel(model: string, m: Messages): string {
	return model || m.transcripts.noModel;
}
