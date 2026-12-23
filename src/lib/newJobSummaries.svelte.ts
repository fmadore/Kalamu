// What Start says of New job's form before it runs: what is read, where it goes and what is
// written, kept up to date as the form changes.

import type { ExportFormat } from './bindings/ExportFormat.js';
import { messages } from './i18n/index.js';
import { isKept } from './keptHere.js';
import type { JobChoices } from './newJobChoices.svelte.js';
import type { JobFiles } from './newJobFiles.svelte.js';
import type { JobReadiness } from './newJobReady.svelte.js';
import { describeDestinations, summarizeInput, summarizeOutput } from './newJobSummary.js';
import type { FollowingAnalysis } from './newJobThen.svelte.js';
import { app, type FromProject } from './state.svelte.js';

/** The form as its summaries are read. */
interface Form {
	choices: JobChoices;
	files: JobFiles;
	following: FollowingAnalysis;
	readiness: JobReadiness;
	/** The formats ticked among those offered. */
	formats: () => ExportFormat[];
	project: FromProject | undefined;
}

export class JobSummaries {
	readonly #form: Form;
	readonly #m = messages();
	/** A recording among the files says no length, so its cost cannot be told. */
	readonly lengthUnknown = $derived.by(() =>
		this.#form.files.sources.some(
			(s) => (s.kind === 'audio' || s.kind === 'video') && s.duration_ms === null
		)
	);
	readonly #keptName = $derived.by(() => {
		const { choices, project } = this.#form;
		return project && isKept(app.projects, project.id)
			? project.name
			: (choices.keptBy?.name ?? null);
	});
	readonly destination = $derived.by(() => {
		const { choices, following } = this.#form;
		return describeDestinations({
			catalog: choices.catalog,
			fullCatalog: app.catalog,
			drafts: choices.activeDrafts,
			task: choices.task,
			mode: choices.mode,
			followingDraft: following.chosen() ? following.draft : null,
			kept: choices.kept,
			keptName: this.#keptName,
			offCatalog: choices.offCatalog,
			m: this.#m
		});
	});
	readonly input = $derived.by(() => {
		const { choices, files } = this.#form;
		return summarizeInput({
			sources: files.sources,
			mode: choices.mode,
			sample: choices.sample,
			paged: choices.paged,
			samplePages: choices.samplePages,
			sampleSpread: choices.sampleSpread,
			lengthUnknown: this.lengthUnknown,
			m: this.#m
		});
	});
	readonly output = $derived.by(() =>
		summarizeOutput({
			formats: this.#form.formats(),
			destination: this.#form.choices.destination,
			needsFolder: this.#form.readiness.needsFolder,
			m: this.#m
		})
	);

	constructor(form: Form) {
		this.#form = form;
	}
}
