// Words for a model Kalamu suggests downloading to Ollama on this computer, and for how far its
// download has come (#374). What is suggested, and whether a model is already there, is the
// shell's to say (`ollama_suggestions`); this only words it.

import type { PullProgress } from './bindings/PullProgress.js';
import type { SuggestedModel } from './bindings/SuggestedModel.js';
import { listNames, type Messages } from './i18n/index.js';

/** What a suggested model is for, its download size, the memory of a computer it is suggested
 *  for, whether it fits the server's memory where the shell knows it (`fits`, #502), and whether
 *  it thinks: one line beside its name. */
export function suggestionWords(
	m: Messages,
	s: SuggestedModel,
	fits: boolean | null = null
): string {
	const o = m.ollamaHere;
	return [
		o.forTasks(listNames(s.tasks.map((task) => o.tasks[task]))),
		s.download_bytes !== null ? o.downloadSize(m.settings.size(s.download_bytes)) : null,
		s.for_memory_gb !== null ? o.forMemory(s.for_memory_gb) : null,
		fits === true ? o.fits : fits === false ? o.tooBig : null,
		s.thinks ? o.thinks : null
	]
		.filter((part): part is string => !!part)
		.join(' · ');
}

/** Where a download stands, in words; with the bytes while the files come down. */
export function pullWords(m: Messages, p: PullProgress): string {
	const o = m.ollamaHere.stage;
	switch (p.stage) {
		case 'starting':
			return o.starting;
		case 'downloading':
			return p.total > 0
				? o.downloading(m.settings.size(p.completed), m.settings.size(p.total))
				: o.starting;
		case 'checking':
			return o.checking;
		case 'finishing':
			return o.finishing;
		case 'done':
			return o.done;
	}
}
