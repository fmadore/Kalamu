// The documents kept in a project, given to a saved pipeline (#671): which pipeline and which
// documents, remembered for the project; what it would read, asked of Rust again at every
// choice and whenever the project changes; and the start, once the researcher agrees to what is
// sent. Rust says what goes on and what keeps it from going on, and makes nothing of a selection
// that changed since it was shown: this holds the choices, and drops a slower answer to an
// earlier asking.

import type { DocumentRow } from './bindings/DocumentRow.js';
import type { HandoffAsk } from './bindings/HandoffAsk.js';
import type { HandoffPreview } from './bindings/HandoffPreview.js';
import type { HandoffReads } from './bindings/HandoffReads.js';
import type { HandoffSummary } from './bindings/HandoffSummary.js';
import type { Pipeline } from './bindings/Pipeline.js';
import type { QuestionPicked } from './bindings/QuestionPicked.js';
import { askForFolders, mayStart } from './dialogs.js';
import { describeError } from './errors.js';
import { leftBehind } from './handoff.js';
import { exchangeRate, messages } from './i18n/index.js';
import { go } from './nav.svelte.js';
import { launch } from './newJobStart.svelte.js';
import { formatCeilingInput, parseCeilingInCurrency } from './spending.js';
import { app } from './state.svelte.js';
import { keepFor, recallFor } from './stored.js';
import { api } from './tauri.js';

/** The pipeline and the collection last chosen in each project, on this computer. */
const KEY = 'kalamu.project.continue';

interface Remembered {
	pipeline: string;
	collection: string;
}

const remembered = (v: unknown): Remembered | null => {
	const r = v as Partial<Remembered> | null;
	return r && typeof r.pipeline === 'string' && typeof r.collection === 'string'
		? { pipeline: r.pipeline, collection: r.collection }
		: null;
};

export class Continuing {
	readonly #project: string;
	/** Raised by each asking, so a slower answer to an earlier one is dropped. */
	#ticket = 0;

	/** The saved pipelines; null until they are read. */
	pipelines = $state.raw<Pipeline[] | null>(null);
	/** The selections of the project that went on, the last one first. */
	before = $state.raw<HandoffSummary[]>([]);
	/** The pipeline chosen, by its id; empty while none is. */
	pipelineId = $state('');
	/** The collection whose documents are taken; empty for the whole project. */
	collection = $state('');
	/** The documents alone that are taken, chosen in a comparison table; null for all of them. */
	documents = $state.raw<string[] | null>(null);
	/** What the pipeline is given of each document; the first its task offers when not chosen. */
	reads = $state<HandoffReads | undefined>(undefined);
	question = $state.raw<QuestionPicked>({ kind: 'suggested' });
	/** Read again what an earlier selection already gave, unchanged. */
	again = $state(false);
	/** Where the results go, when not where the pipeline says. */
	folder = $state<string | null>(null);
	name = $state('');
	/** Stop at…, as typed, in the currency shown. */
	ceiling = $state('');
	/** The selection as Rust last answered it; null before the first answer and after a refusal. */
	preview = $state.raw<HandoffPreview | null>(null);
	/** The last start found another selection than the one shown: `preview` is as it stands. */
	changed = $state(false);
	loading = $state(false);
	starting = $state(false);
	/** Why the pipelines or the selection could not be read. */
	error = $state<string | null>(null);
	/** Why the last start made or started nothing. */
	refused = $state<string | null>(null);
	/** The documents the researcher agreed to leave behind, as `leftBehind` names them. */
	#agreed = $state<string | null>(null);

	readonly pipeline = $derived(this.pipelines?.find((p) => p.id === this.pipelineId) ?? null);
	/** What is asked of Rust, as the choices stand. */
	readonly ask = $derived.by<HandoffAsk>(() => ({
		project: this.#project,
		...(this.documents
			? { documents: this.documents }
			: this.collection
				? { collection: this.collection }
				: {}),
		...(this.reads ? { reads: this.reads } : {}),
		question: this.question,
		again: this.again,
		...(this.folder ? { folder: this.folder } : {})
	}));
	/** The same as one value, which changes only when a choice does. */
	readonly asked = $derived(JSON.stringify([this.pipelineId, this.ask]));
	readonly #behind = $derived(leftBehind(this.preview?.documents ?? []));

	/** `opening` is what a comparison table gives it: a pipeline, and the documents to read. */
	constructor(
		project: string,
		collection: string | undefined,
		opening: { pipelineId?: string; documents?: string[] } = {}
	) {
		this.#project = project;
		const last = recallFor(KEY, project, remembered);
		this.pipelineId = opening.pipelineId ?? last?.pipeline ?? '';
		this.documents = opening.documents ?? null;
		this.collection = collection ?? last?.collection ?? '';
		this.ceiling = formatCeilingInput(app.settings?.default_ceiling_usd, exchangeRate());
	}

	/** Going on without the documents kept that cannot be read, or whose reading is not chosen:
	 * agreed for those shown, and asked again when they are others. */
	get leaveBehind(): boolean {
		return this.#behind !== '' && this.#agreed === this.#behind;
	}
	set leaveBehind(agreed: boolean) {
		this.#agreed = agreed ? this.#behind : null;
	}

	/** Everything Rust asks for is there: Start makes and starts the job. */
	get ready(): boolean {
		return (
			this.preview !== null &&
			!this.loading &&
			!this.starting &&
			this.preview.blockers.length === 0 &&
			(this.#behind === '' || this.leaveBehind)
		);
	}

	/** Reads the saved pipelines and what went on before, and settles on a pipeline when the one
	 * remembered is gone or none is: the last selection's, else the only one saved. */
	async open(): Promise<void> {
		try {
			const [pipelines, before] = await Promise.all([
				api.listPipelines(),
				api.handoffs(this.#project)
			]);
			const saved = (id: string | undefined) => pipelines.some((p) => p.id === id);
			this.before = before;
			if (!saved(this.pipelineId)) {
				const last = before[0]?.pipeline_id;
				const only = pipelines.length === 1 ? pipelines[0].id : '';
				this.pipelineId = last && saved(last) ? last : only;
			}
			this.pipelines = pipelines;
		} catch (e) {
			this.error = describeError(e, messages());
			this.pipelines = [];
		}
	}

	/** Another pipeline: what was chosen for the last one goes with it. */
	choosePipeline(id: string): void {
		this.pipelineId = id;
		this.reads = undefined;
		this.again = false;
		this.#remember();
	}

	/** The documents of another collection, or of the whole project. */
	chooseCollection(id: string): void {
		this.collection = id;
		this.question = { kind: 'suggested' };
		this.again = false;
		this.#remember();
	}

	/** Every document of the collection again, not only those chosen in a comparison table. */
	takeAll(): void {
		this.documents = null;
		this.question = { kind: 'suggested' };
		this.again = false;
	}

	#remember(): void {
		keepFor(KEY, this.#project, { pipeline: this.pipelineId, collection: this.collection }, 100);
	}

	/** Asks Rust how the selection stands. The one shown stays until the answer comes. */
	async load(): Promise<void> {
		const mine = ++this.#ticket;
		if (!this.pipeline) {
			this.preview = null;
			this.loading = false;
			return;
		}
		this.loading = true;
		this.changed = false;
		this.refused = null;
		try {
			const read = await api.handoffPreview(this.pipelineId, this.ask, messages().locale.tag);
			if (mine !== this.#ticket) return;
			this.preview = read;
			this.error = null;
		} catch (e) {
			if (mine !== this.#ticket) return;
			this.preview = null;
			this.error = describeError(e, messages());
		} finally {
			if (mine === this.#ticket) this.loading = false;
		}
	}

	/** Makes the job of the selection shown and starts it, its page opened: once the researcher
	 * agrees to what is sent, and only if the selection is still the one shown. Otherwise
	 * nothing is made, and it is shown as it stands. */
	async start(): Promise<void> {
		const { preview, pipeline } = this;
		if (!preview || !pipeline || !this.ready) return;
		this.starting = true;
		this.refused = null;
		try {
			if (!(await mayStart(pipeline.setups, app.catalog, [], false))) return;
			if (!(await askForFolders(preview.beside))) return;
			const made = await api.approveHandoff(
				pipeline.id,
				this.ask,
				{
					digest: preview.digest,
					leave_behind: this.leaveBehind,
					...(this.name.trim() ? { name: this.name.trim() } : {})
				},
				messages().locale.tag
			);
			if (made.kind === 'changed') {
				this.preview = made.preview;
				this.changed = true;
				return;
			}
			// Recorded before the first start, none included, so the default does not replace it.
			const ceiling = parseCeilingInCurrency(this.ceiling, exchangeRate());
			await api.setJobCeiling(made.job.id, ceiling);
			await launch(made.job.id, undefined);
			go({ name: 'jobs', jobId: made.job.id });
		} catch (e) {
			this.refused = describeError(e, messages());
		} finally {
			this.starting = false;
		}
	}
}

/** The documents of the project the choices take: all, the collection's, or those chosen. */
export function taken(
	rows: DocumentRow[],
	collection: string,
	chosen: string[] | null = null
): DocumentRow[] {
	if (chosen) return rows.filter((r) => chosen.includes(r.document.id));
	return collection ? rows.filter((r) => r.collections.includes(collection)) : rows;
}
