<script lang="ts">
	// The parts of a source's description, grouped into archival provenance and fieldwork
	// context: the archive, fonds, shelfmark, and interview site, interlocutor, languages and
	// consent. A part the project gives every document shows its value as a hint, so the
	// researcher sees what an empty field stands for.
	import { ARCHIVAL_FIELDS, FIELDWORK_FIELDS, LONG, type Draft } from '#lib/described.js';
	import { messages } from '#lib/i18n/index.js';

	let { value = $bindable(), inherited = {} }: { value: Draft; inherited?: Draft } = $props();
	const m = messages();
</script>

{#snippet fieldGrid(group: typeof ARCHIVAL_FIELDS)}
	<div class="fields">
		{#each group as field (field)}
			{const hint = $derived(inherited[field])}
			<label class={['field', { long: LONG.includes(field) }]}>
				<span>{m.projects.describe.fields[field]}</span>
				{#if LONG.includes(field)}
					<textarea
						class="own-direction"
						rows="2"
						bind:value={value[field]}
						placeholder={hint ?? ''}></textarea>
				{:else}
					<input
						type="text"
						dir="auto"
						inputmode={field === 'url' ? 'url' : undefined}
						bind:value={value[field]}
						placeholder={hint ?? ''}
					/>
				{/if}
				{#if hint && !value[field]?.trim()}
					<small class="muted">{m.projects.describe.fromProject}</small>
				{/if}
			</label>
		{/each}
	</div>
{/snippet}

<div class="groups">
	<fieldset class="group">
		<legend>{m.projects.describe.archivalGroup}</legend>
		{@render fieldGrid(ARCHIVAL_FIELDS)}
	</fieldset>
	<fieldset class="group">
		<legend>{m.projects.describe.fieldworkGroup}</legend>
		{@render fieldGrid(FIELDWORK_FIELDS)}
	</fieldset>
</div>

<style>
	.groups {
		display: grid;
		gap: var(--space-4);
	}
	.group {
		margin: 0;
		padding: 0;
		border: 0;
		display: grid;
		gap: var(--space-2);
	}
	legend {
		padding: 0;
		font-size: var(--type-xs);
		font-weight: 600;
		color: var(--text-muted);
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}
	.fields {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr));
		gap: var(--space-3);
		/* A field with the project's hint under it is taller: its neighbours keep their height. */
		align-items: start;
	}
	.long {
		grid-column: 1 / -1;
	}
	small {
		font-size: var(--type-xs);
	}
</style>
