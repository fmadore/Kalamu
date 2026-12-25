// What the form that adds a server, or changes one, holds and does (`ServerForm.svelte`, which
// draws it): the name, address and key typed; the server found there and its models, ticked and
// given their limits; each ticked model tried in turn; and the server saved with those whose
// trial showed something. The rules themselves (what is kept on connecting again, which limits
// saving refuses, what is sent) are `servers.ts`'s; the shell checks them again.

import { tick } from 'svelte';
import type { FoundServer } from './bindings/FoundServer.js';
import type { FoundServerModel } from './bindings/FoundServerModel.js';
import type { OwnServer } from './bindings/OwnServer.js';
import type { TrialServer } from './bindings/TrialServer.js';
import type { TrialState } from './components/TrialLine.svelte';
import { describeError, isAppError } from './errors.js';
import { messages } from './i18n/index.js';
import {
	didSomething,
	embedContextProblem,
	embedsOnly,
	forWork,
	keptModel,
	keptOnConnect,
	limitsProblem,
	memoryProblem,
	modelDraft,
	nameTaken,
	sameAddress,
	serverDraft,
	sideProblem,
	trialModel,
	typedHere,
	typedUnencrypted,
	type ModelChoices
} from './servers.js';
import { api } from './tauri.js';

/** How long Connect waits before the form says why it takes long, in milliseconds. */
const SAID_SLOW = 10_000;

export interface ServerFormOptions {
	/** The server changed; none when one is added. */
	editing: OwnServer | null;
	/** A server added with its name and address filled, and connected at once: Ollama found
	 *  on this computer (#374). */
	prefill: { name: string; address: string } | null;
	/** The names of the other servers saved, which this one may not take (`server.same_name`). */
	others: () => string[];
	/** The form's id, which its fields' ids start with: a model's limit refused is focused. */
	id: string;
	onsaved: (server: OwnServer) => void;
}

export class ServerFormState {
	/** The server changed, as the form opened on it; none when one is added. */
	readonly start: OwnServer | null;
	/** The name and address the form opened filled with, when adding. */
	readonly filled: { name: string; address: string } | null;
	readonly #options: ServerFormOptions;

	name = $state('');
	address = $state('');
	asksKey = $state(false);
	anotherComputer = $state(false);
	memoryGb = $state<number | null>(null);
	memoryField = $state<HTMLInputElement | null>(null);
	key = $state('');

	found = $state<FoundServer | null>(null);
	connecting = $state(false);
	/** Still no answer after {@link SAID_SLOW}: the form says why, and offers to stop. */
	slow = $state(false);
	connectError = $state<string | null>(null);
	/** The key asked for and left empty, said at the field (#388); the shell refuses it too. */
	keyError = $state<string | null>(null);
	keyField = $state<HTMLInputElement | null>(null);
	/** The name left empty or another server's, said at the field; the shell refuses both too. */
	nameError = $state<string | null>(null);
	nameField = $state<HTMLInputElement | null>(null);
	ticked = $state<Record<string, boolean>>({});
	choices = $state<Record<string, ModelChoices>>({});
	atOnce = $state(1);
	trials = $state<Record<string, TrialState>>({});
	running = $state(false);
	downloading = $state(false);
	readonly busy = $derived(this.running || this.downloading);
	error = $state<string | null>(null);
	saved = $state<OwnServer | null>(null);
	/** Each model's *More choices*, open or not: opened on a save its limits refuse. */
	moreOpen = $state<Record<string, boolean>>({});

	/** The saved key, which goes only to the address it was saved for. */
	readonly keyKept = $derived.by(
		() => this.start?.key === true && sameAddress(this.start.address, this.address)
	);
	/** Before connecting: an address that sends the files, and a key, unencrypted. */
	readonly plainHttp = $derived(typedUnencrypted(this.address));
	/** An address on this computer by its host: only there does the box mean something. */
	readonly here = $derived(typedHere(this.address));
	/** The box as the shell is told it: never for an address on the network. */
	readonly leadsElsewhere = $derived(this.here && this.anotherComputer);
	/** The memory typed, as saving would take it; none while it is refused. */
	readonly memoryTyped = $derived(
		this.leadsElsewhere && typeof this.memoryGb === 'number' && !memoryProblem(this.memoryGb)
			? this.memoryGb
			: null
	);
	readonly memoryRefused = $derived(this.leadsElsewhere && memoryProblem(this.memoryGb));

	readonly chosen = $derived(
		this.found?.models.filter((x) => this.ticked[x.id] && forWork(x)) ?? []
	);
	/** Models ticked that must be tried: those without a stored trial that still holds. */
	readonly toTry = $derived.by(() => {
		const found = this.found;
		return found ? this.chosen.filter((x) => !keptModel(this.start, found, x.id)) : [];
	});

	/** The models that may be tried, and those the server says write no answer, shown apart. */
	readonly offered = $derived(this.found?.models.filter((x) => x.apart === null) ?? []);
	readonly apart = $derived(this.found?.models.filter((x) => x.apart !== null) ?? []);
	readonly locked = $derived(this.connecting || this.busy || this.saved !== null);
	/** The models that may be ticked, and how many are: for *Select all the models*. */
	readonly tickable = $derived(this.offered.filter(forWork));
	readonly tickedCount = $derived(this.tickable.filter((x) => this.ticked[x.id]).length);

	/** What the server answered last, kept while typing in the address hides it: connecting again
	 *  keeps the ticks, choices and trials that still hold (`keptOnConnect`). */
	#lastFound: FoundServer | null = null;
	#unmounted = false;
	/** The trial or the search under way, by the name that stops it. */
	#activeTrial: string | null = null;

	constructor(options: ServerFormOptions) {
		this.#options = options;
		this.start = options.editing;
		this.filled = this.start ? null : options.prefill;
		this.name = this.start?.name ?? this.filled?.name ?? '';
		this.address = this.start?.address ?? this.filled?.address ?? '';
		this.asksKey = this.start?.key ?? false;
		this.anotherComputer = this.start?.another_computer ?? false;
		this.memoryGb = this.start?.memory_gb ?? null;
		this.atOnce = this.start?.at_once ?? 1;
	}

	/** The key typed, sent only while the server is said to ask for one. */
	#typedKey(): string | null {
		return this.asksKey && this.key.trim() ? this.key.trim() : null;
	}

	/** What Kalamu fills for a model found, and what the researcher gave a model added before. */
	#choiceOf = (x: FoundServerModel): ModelChoices => {
		const own = this.start?.models.find((o) => o.id === x.id);
		return {
			context: x.context,
			max_output: x.max_output,
			input_price: own?.input_per_mtok ?? null,
			output_price: own?.output_per_mtok ?? null,
			image_side: x.image_max_side
		};
	};

	/** The server at the address typed, waited for while it starts, until {@link stopSearch}. */
	async #search(): Promise<FoundServer> {
		const search = crypto.randomUUID();
		this.#activeTrial = search;
		const said = setTimeout(() => (this.slow = true), SAID_SLOW);
		try {
			return await api.findServer(
				this.address,
				this.#typedKey(),
				this.start?.id ?? null,
				this.asksKey,
				this.leadsElsewhere,
				search
			);
		} finally {
			clearTimeout(said);
			this.slow = false;
			if (this.#activeTrial === search) this.#activeTrial = null;
		}
	}

	/** Stops waiting for the server: the fields as they were typed can be changed again. */
	stopSearch = (): void => {
		if (this.#activeTrial) this.stop(this.#activeTrial);
	};

	connect = async (): Promise<void> => {
		const m = messages();
		this.connectError = null;
		this.keyError = null;
		this.error = null;
		if (this.asksKey && !this.key.trim() && !this.keyKept) {
			this.keyError = describeError({ id: 'server.key_empty' }, m);
			this.keyField?.focus();
			return;
		}
		this.connecting = true;
		const before = this.#lastFound
			? {
					found: this.#lastFound,
					ticked: this.ticked,
					choices: this.choices,
					trials: this.trials
				}
			: null;
		this.found = null;
		try {
			const answer = await this.#search();
			const kept = keptOnConnect(before, answer, this.#choiceOf);
			this.ticked = kept.ticked;
			this.choices = kept.choices;
			this.trials = kept.trials;
			this.found = answer;
			this.#lastFound = answer;
		} catch (e) {
			if (isAppError(e) && e.id === 'server.key_empty') this.keyError = describeError(e, m);
			else if (!isAppError(e) || e.id !== 'server.search_stopped')
				this.connectError = describeError(e, m);
		} finally {
			this.connecting = false;
		}
	};

	/** The form is drawn: one opened filled connects at once. */
	mounted(): void {
		if (this.filled) void this.connect();
	}

	/** The form is gone: a trial or a search under way is stopped, and nothing more is tried or
	 *  shown. */
	destroy(): void {
		this.#unmounted = true;
		if (this.#activeTrial) {
			void api.cancelServerTrial(this.#activeTrial).catch(() => undefined);
			this.#activeTrial = null;
		}
	}

	/** A model Ollama on this computer has just downloaded (#374): the server is asked again for
	 *  its models, what was ticked and tried kept, and the new model ticked and tried at once
	 *  through the usual trial. */
	pulled = async (model: string): Promise<void> => {
		this.running = true;
		try {
			let answer: FoundServer;
			try {
				answer = await this.#search();
			} catch (e) {
				this.connectError = describeError(e, messages());
				return;
			}
			for (const x of answer.models) this.choices[x.id] ??= this.#choiceOf(x);
			this.found = answer;
			this.#lastFound = answer;
			const x = answer.models.find((y) => y.id === model);
			if (!x) return;
			this.ticked[model] = true;
			await this.#tryOne(
				{
					id: this.start?.id ?? null,
					name: this.name.trim(),
					address: answer.address,
					dialect: answer.dialect,
					asks_key: this.asksKey
				},
				x
			);
		} finally {
			this.running = false;
		}
	};

	/** The box changed: where the server is, as found, no longer stands; asked again, what was
	 *  ticked and chosen kept. */
	boxChanged = (): void => {
		if (this.found !== null && !this.busy) void this.connect();
	};

	/** The address changed: what was found there no longer stands. What was ticked and chosen is
	 *  kept for the next Connect, which keeps what still holds there. */
	addressChanged = (): void => {
		this.found = null;
		this.connectError = null;
	};

	async #tryOne(server: TrialServer, x: FoundServerModel): Promise<void> {
		if (this.#unmounted) return;
		const trial = crypto.randomUUID();
		this.#activeTrial = trial;
		this.trials[x.id] = { stage: 'trying', trial };
		try {
			const result = await api.tryServerModel(trial, server, trialModel(x), this.#typedKey());
			if (!this.#unmounted) this.trials[x.id] = { stage: 'done', result };
		} catch (e) {
			if (!this.#unmounted) {
				this.trials[x.id] =
					isAppError(e) && e.id === 'server.trial_stopped'
						? { stage: 'stopped' }
						: { stage: 'failed', error: describeError(e, messages()) };
			}
		} finally {
			if (this.#activeTrial === trial) this.#activeTrial = null;
		}
	}

	/** Whether `x` is already saved as a speech-only model: no text token limits or picture side
	 *  apply. Multimodal models that also report `audio: true` (such as Gemma 4 on `llama-server`)
	 *  still keep their text and image limits. */
	isAudioOnly = (x: FoundServerModel): boolean => {
		const own = this.start?.models.find((o) => o.id === x.id);
		return own !== undefined && own.transcribes_audio && !own.reads_pages && !own.fills_forms;
	};

	/** The first model ticked whose limits, as typed, saving would refuse: its *More choices*
	 *  opened and the field at fault focused, its sentence already under the two fields. The shell
	 *  checks again on saving. */
	async #limitsRefused(): Promise<boolean> {
		const id = this.#options.id;
		const faulty = this.chosen.find((x) => {
			if (this.isAudioOnly(x)) return false;
			return embedsOnly(x)
				? embedContextProblem(this.choices[x.id])
				: limitsProblem(this.choices[x.id]) !== null || sideProblem(this.choices[x.id]);
		});
		if (!faulty) return false;
		this.moreOpen[faulty.id] = true;
		await tick();
		if (embedsOnly(faulty)) {
			document.getElementById(`${id}-${faulty.id}-context`)?.focus();
			return true;
		}
		const problem = limitsProblem(this.choices[faulty.id]);
		const field =
			problem === 'no_answer_room' ? 'max' : problem === 'context_too_small' ? 'context' : 'side';
		document.getElementById(`${id}-${faulty.id}-${field}`)?.focus();
		return true;
	}

	tryAndAdd = async (): Promise<void> => {
		const at = this.found;
		if (!at) return;
		const start = this.start;
		this.error = null;
		this.nameError = null;
		if (!this.name.trim()) {
			this.#refuseName({ id: 'server.no_name' });
			return;
		}
		// Before any trial, which can take minutes: the shell would refuse it on saving.
		if (nameTaken(this.name, this.#options.others())) {
			this.#refuseName({ id: 'server.same_name', params: { name: this.name.trim() } });
			return;
		}
		if (await this.#limitsRefused()) return;
		if (this.memoryRefused) {
			this.memoryField?.focus();
			return;
		}
		this.running = true;
		const models = this.chosen;
		const server: TrialServer = {
			id: start?.id ?? null,
			name: this.name.trim(),
			address: at.address,
			dialect: at.dialect,
			asks_key: this.asksKey
		};
		this.trials = Object.fromEntries(
			models.map((x): [string, TrialState] => {
				const kept = keptModel(start, at, x.id);
				// Tried already in this form, after Ollama downloaded it: not tried twice.
				const tried = this.trials[x.id];
				if (!kept && tried?.stage === 'done' && !tried.result.failure && didSomething(tried.result))
					return [x.id, tried];
				return [x.id, kept ? { stage: 'kept', model: kept } : { stage: 'waiting' }];
			})
		);
		for (const x of models) {
			if (this.#unmounted) {
				this.running = false;
				return;
			}
			if (this.trials[x.id]?.stage === 'waiting') await this.#tryOne(server, x);
		}
		if (this.#unmounted) {
			this.running = false;
			return;
		}
		const keep = models.filter((x) => {
			const t = this.trials[x.id];
			return t?.stage === 'kept' || (t?.stage === 'done' && didSomething(t.result));
		});
		if (keep.length === 0 && models.length > 0) {
			this.error = messages().servers.notSaved;
			this.running = false;
			return;
		}
		try {
			this.saved = await api.saveServer(
				serverDraft({
					editing: start,
					name: this.name,
					found: at,
					asksKey: this.asksKey,
					atOnce: this.atOnce,
					anotherComputer: this.leadsElsewhere,
					memoryGb: this.memoryTyped,
					models: keep.map((x) => modelDraft(x.id, this.choices[x.id]))
				}),
				this.#typedKey()
			);
			this.#options.onsaved(this.saved);
		} catch (e) {
			if (isAppError(e) && (e.id === 'server.same_name' || e.id === 'server.no_name'))
				this.#refuseName(e);
			else this.error = describeError(e, messages());
		} finally {
			this.running = false;
		}
	};

	/** A name saving refuses, said at the name field, which is focused. */
	#refuseName(e: unknown): void {
		this.nameError = describeError(e, messages());
		this.nameField?.focus();
	}

	/** Stops a trial under way. */
	stop = (trial: string): void => {
		void api.cancelServerTrial(trial).catch(() => undefined);
	};
}
