// Whether New job can start, and what keeps it from starting: what Rust says of the set-ups
// (`resolve_setups`), and what the form itself still lacks.

import type { Blocker } from './bindings/Blocker.js';
import type { ExportFormat } from './bindings/ExportFormat.js';
import { messages } from './i18n/index.js';
import { fromLibrary } from './library.js';
import type { JobChoices } from './newJobChoices.svelte.js';
import type { JobCost } from './newJobCost.svelte.js';
import type { JobFiles } from './newJobFiles.svelte.js';
import { asksQuestion, findModel } from './newJobModels.js';
import { resolveStartBlocker } from './newJobSummary.js';

/** The form as its readiness is read. */
interface Form {
	choices: JobChoices;
	files: JobFiles;
	cost: JobCost;
	/** The formats ticked among those offered. */
	formats: () => ExportFormat[];
	/** New job was opened from a project. */
	fromProject: boolean;
}

export class JobReadiness {
	readonly #form: Form;
	readonly #m = messages();
	/** A video, or pages fetched from a library, have no folder to write beside. */
	readonly needsFolder = $derived.by(
		() =>
			this.#form.choices.mode === 'youtube' || this.#form.files.sources.some((s) => fromLibrary(s))
	);
	/** The name of the first offline model chosen that is not downloaded, which Start waits for
	 * (#379); none when every one is on this computer. Also covers offline speaker labelling when
	 * Label speakers is on for an offline speech model (#310). */
	readonly #notDownloaded = $derived.by(
		() =>
			this.#blockedName('not_downloaded') ??
			(this.#form.choices.blockers.some((b) => b.reason === 'speakers_not_downloaded')
				? this.#m.settings.diarisationName
				: null)
	);
	/** *Does it speak of my question?* chosen with no question written under it (#51). */
	readonly #questionMissing = $derived.by(() => {
		const { catalog, task, drafts } = this.#form.choices;
		return drafts.some((d) => asksQuestion(catalog, task, d) && !d.question?.trim());
	});
	readonly ready = $derived.by(() => {
		const { choices, files, cost, formats } = this.#form;
		return (
			files.sources.length > 0 &&
			// Started now, the job would leave out the files still being read.
			!files.inspecting &&
			!choices.offCatalog &&
			choices.languagesReady &&
			choices.drafts.length > 0 &&
			choices.setupsReady &&
			(!this.needsFolder || choices.destination.kind === 'folder') &&
			formats().length > 0 &&
			cost.tooLong === null &&
			!this.#questionMissing &&
			!choices.needsQuestions
		);
	});
	/** Why Start is unavailable, explained inline at Start. */
	readonly blocker = $derived.by(() => {
		const { choices, files, cost, formats, fromProject } = this.#form;
		return resolveStartBlocker({
			tooLong: cost.tooLong,
			notDownloaded: this.#notDownloaded,
			offCatalog: choices.offCatalog,
			kept: choices.kept,
			keptBy: choices.keptBy,
			fromProject,
			catalog: choices.catalog,
			mode: choices.mode,
			drafts: choices.drafts,
			blockers: choices.blockers,
			cannotRunHere: this.#blockedName('unavailable'),
			sourcesCount: files.sources.length,
			needsFolder: this.needsFolder,
			destination: choices.destination,
			languageBlocker: choices.languageBlocker,
			questionMissing: this.#questionMissing,
			needsQuestions: choices.needsQuestions,
			formatsCount: formats().length,
			m: this.#m
		});
	});

	constructor(form: Form) {
		this.#form = form;
	}

	/** The name of the model a blocker Rust named is about: a set-up's own, or the one that
	 * combines its table of contents. */
	#blockedName(reason: Blocker): string | null {
		const { catalog, blockers, drafts } = this.#form.choices;
		const found = blockers.find((b) => b.reason === reason);
		const d = found && drafts[found.setup];
		if (!found || !d) return null;
		const [provider, model] = found.merge ? [d.mergeProvider, d.mergeModel] : [d.provider, d.model];
		return findModel(catalog, provider, model)?.name ?? model;
	}
}
