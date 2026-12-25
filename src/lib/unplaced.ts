// Formats that need to know where the text sits on the page (a searchable PDF, ALTO and PAGE
// XML), for the models that do not report it: said under New job's formats before the job
// starts, and under the files it wrote. Which models those are comes from Rust
// (`resolve_setups`, `job_outputs`); here it is only put in words.

import type { Catalog } from './bindings/Catalog.js';
import type { ExportFormat } from './bindings/ExportFormat.js';
import type { Job } from './bindings/Job.js';
import type { Unplaced } from './bindings/Unplaced.js';
import { modelNameOf } from './catalogText.js';
import { listNames, type Messages } from './i18n/index.js';
import { LAYOUT_FORMATS } from './newJob.js';

/** The formats as a sentence names them: "ALTO XML or PAGE XML". */
function named(formats: ExportFormat[], m: Messages): string {
	const words: Partial<Record<ExportFormat, string>> = m.jobs.placedFormat;
	return listNames(
		formats.map((f) => words[f] ?? m.format[f]),
		'disjunction'
	);
}

/** Of the formats chosen, those the models named (each once) write nothing in; `null` when they
 * write every one. */
export function unplacedModels(
	chosen: ExportFormat[],
	models: string[],
	m: Messages
): string | null {
	const formats = chosen.filter((f) => LAYOUT_FORMATS.includes(f));
	const names = [...new Set(models)];
	return formats.length > 0 && names.length > 0
		? m.jobs.unplaced(named(formats, m), listNames(names), names.length)
		: null;
}

/** What a job did not write, and for which of its models or files. */
export function unplacedWords(
	left: Unplaced,
	job: Job,
	catalog: Catalog,
	m: Messages
): string | null {
	if (left.files.length > 0) {
		return m.jobs.unplacedFiles(named(left.formats, m), left.files.length);
	}
	const models = job.setups
		.filter((s) => left.setups.includes(s.id))
		.map((s) => modelNameOf(catalog, s.provider, s.model));
	return unplacedModels(left.formats, models, m);
}
