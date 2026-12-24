<script lang="ts">
	// A ticked model's *More choices* on a server's form: what it reads up to, the most it writes,
	// the side of a picture and its prices, each checked as it is typed; for an embedding model,
	// what it reads up to alone (#373). The form opens it and focuses the field at fault when
	// saving would refuse the limits, by the ids made from `prefix`.
	import type { FoundServerModel } from '#lib/bindings/FoundServerModel.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import {
		embedContextProblem,
		embedsOnly,
		IMAGE_SIDES,
		limitsProblem,
		sideProblem,
		trainedWords,
		type ModelChoices
	} from '#lib/servers.js';

	let {
		prefix,
		model,
		locked,
		choice = $bindable(),
		open = $bindable()
	}: {
		/** The start of the fields' ids: the form's id and the model's. */
		prefix: string;
		model: FoundServerModel;
		locked: boolean;
		choice: ModelChoices;
		open: boolean | undefined;
	} = $props();

	const m = messages();
	const s = m.servers;
	/** The bounds of a picture's side, written as the interface language writes numbers. */
	const sides = [IMAGE_SIDES.least, IMAGE_SIDES.most].map((n) =>
		new Intl.NumberFormat(m.locale.tag).format(n)
	) as [string, string];

	/** Under *Reads up to*: what the model was trained to read, where the server says, and that
	 *  more takes more memory. */
	function contextHint(): string {
		const trained = trainedWords(m, model.trained_context);
		return trained ? `${trained} ${s.contextHint}` : s.contextHint;
	}
</script>

{#if embedsOnly(model)}
	{const badContext = $derived(embedContextProblem(choice))}
	<details class="more" bind:open>
		<summary>{s.more}</summary>
		<div class="limits">
			<label class="field">
				<span>{s.context}</span>
				<input
					type="number"
					min="1"
					step="1"
					bind:value={choice.context}
					id="{prefix}-context"
					aria-invalid={badContext || undefined}
					disabled={locked}
				/>
				<small>{s.embedsContextHint}</small>
			</label>
			{#if badContext}
				<p class="err small" role="alert">
					{describeError({ id: 'server.context_too_small' }, m)}
				</p>
			{/if}
		</div>
	</details>
{:else}
	{const problem = $derived(limitsProblem(choice))}
	{const sideOut = $derived(sideProblem(choice))}
	{const limitsId = $derived(`${prefix}-limits`)}
	<details class="more" bind:open>
		<summary>{s.more}</summary>
		<div class="limits">
			<label class="field">
				<span>{s.context}</span>
				<input
					type="number"
					min="1"
					step="1"
					bind:value={choice.context}
					id="{prefix}-context"
					aria-invalid={problem === 'context_too_small'}
					aria-describedby={problem === 'context_too_small' ? limitsId : undefined}
					disabled={locked}
				/>
				<small>{contextHint()}</small>
			</label>
			<label class="field">
				<span>{s.maxOutput}</span>
				<input
					type="number"
					min="1"
					step="1"
					bind:value={choice.max_output}
					id="{prefix}-max"
					aria-invalid={problem !== null}
					aria-describedby={problem !== null ? limitsId : undefined}
					disabled={locked}
				/>
				<small>{s.maxOutputHint}</small>
			</label>
			{#if problem}
				<p class="err small wide" id={limitsId} aria-live="polite">
					{problem === 'no_answer_room' ? s.limitsNoAnswer : s.limitsTooSmall}
				</p>
			{/if}
			<label class="field">
				<span>{s.pictureSide}</span>
				<input
					type="number"
					min={IMAGE_SIDES.least}
					max={IMAGE_SIDES.most}
					step="1"
					bind:value={choice.image_side}
					id="{prefix}-side"
					aria-invalid={sideOut}
					disabled={locked}
				/>
				<small class={{ err: sideOut }} aria-live="polite">
					{sideOut ? s.pictureSideOut(...sides) : s.pictureSideHint(...sides)}
				</small>
			</label>
			<label class="field">
				<span>{s.priceIn}</span>
				<input type="number" min="0" step="any" bind:value={choice.input_price} disabled={locked} />
			</label>
			<label class="field">
				<span>{s.priceOut}</span>
				<input
					type="number"
					min="0"
					step="any"
					bind:value={choice.output_price}
					disabled={locked}
				/>
			</label>
			<p class="muted small wide">{s.priceHint}</p>
		</div>
	</details>
{/if}

<style>
	/* As the form's own paragraphs. */
	.limits p {
		margin: 0;
	}
	.small {
		font-size: var(--type-sm);
	}
	.err {
		color: var(--danger);
	}
	.more summary {
		width: fit-content;
		color: var(--text-secondary);
		font-size: var(--type-sm);
		cursor: pointer;
	}
	.limits {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: var(--space-3);
		margin-top: var(--space-3);
	}
	.limits .wide {
		grid-column: 1 / -1;
	}
	@media (max-width: 560px) {
		.limits {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
