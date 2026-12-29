<script lang="ts" generics="T extends string">
	// A joined choice: its options side by side in one bordered strip, the chosen one lifted with
	// an ink ring, each named and explained in a line, a price beside the name where it has one.
	// New job chooses its line breaks and its pace with it.
	let {
		options,
		value = $bindable()
	}: {
		/** The options in order: their value, name, one-line explanation and, if any, price. */
		options: { value: T; label: string; hint: string; price?: string | null }[];
		value: T;
	} = $props();
</script>

<div class="strip">
	<div class="choices" style="--n: {options.length}">
		{#each options as option (option.value)}
			<label class={['choice', { selected: value === option.value }]}>
				<input type="radio" bind:group={value} value={option.value} />
				<span>
					<strong>
						{option.label}{#if option.price}<span class="mono price">{option.price}</span>{/if}
					</strong>
					<span class="hint">{option.hint}</span>
				</span>
			</label>
		{/each}
	</div>
</div>

<style>
	.hint {
		max-width: 60ch;
	}
	.strip {
		container-type: inline-size;
	}
	/* Side by side while each option has 10rem, else one under the other, whatever the window
	   and however many they are: `--beside` is then a length past any it is held to, and
	   `--under` one below zero, or the reverse. */
	.choices {
		--r: calc(var(--radius-card) - 1px);
		--beside: calc((100cqi - var(--n) * 10rem) * 999);
		--under: calc(-1 * var(--beside));
		display: flex;
		flex-wrap: wrap;
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
	}
	.choice {
		display: flex;
		flex: 1 1 var(--under);
		gap: var(--space-3);
		align-items: start;
		min-width: 0;
		padding: var(--space-3) var(--space-4);
		border: 0 solid var(--line);
		cursor: pointer;
		transition: background-color 120ms ease-out;
	}
	.choice + .choice {
		border-left-width: clamp(0px, var(--beside), 1px);
		border-top-width: clamp(0px, var(--under), 1px);
	}
	/* The strip's own corners: the top ones or the left ones for the first, the others for the
	   last. */
	.choice:first-child {
		border-radius: var(--r) clamp(0px, var(--under), var(--r)) 0 clamp(0px, var(--beside), var(--r));
	}
	.choice:last-child {
		border-radius: 0 clamp(0px, var(--beside), var(--r)) var(--r) clamp(0px, var(--under), var(--r));
	}
	.choice:hover {
		background: var(--surface-1);
	}
	.choice.selected {
		background: var(--surface-2);
		box-shadow: inset 0 0 0 1.5px var(--ink);
	}
	.choice input {
		margin-top: 0.25em;
	}
	.choice .price {
		margin-left: var(--space-2);
		font-weight: 400;
		color: var(--text-muted);
	}
	.choice > span {
		display: grid;
		gap: var(--space-1);
	}
	.choice strong {
		font-size: var(--type-sm);
		font-weight: 500;
		color: var(--text-bright);
	}
</style>
