<script lang="ts">
	// Settings › General: the size of the interface (the same as Ctrl or ⌘ with + and −) and,
	// on its own, of the text being read. Both are remembered on this computer
	// (`textSize.svelte.ts`), not in the settings file.
	import { app } from '#lib/state.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { shortcut } from '#lib/platform.js';
	import {
		INTERFACE_SIZES,
		READING_SIZES,
		percent,
		setInterfaceSize,
		setReadingSize,
		textSize
	} from '#lib/textSize.svelte.js';

	const m = $derived.by(() => (app.locale, messages()));
	const t = $derived(m.textSize);
	const label = (size: number) => {
		const shown = percent(size, m.locale.tag);
		return size === 1 ? t.usual(shown) : shown;
	};
</script>

<section class="card block" aria-labelledby="text-size-settings">
	<h2 id="text-size-settings">{t.title}</h2>
	<label class="field narrow">
		<span>{t.interface}</span>
		<select
			value={textSize.interface}
			onchange={(e) => setInterfaceSize(Number(e.currentTarget.value))}
			aria-describedby="interface-size-hint"
		>
			{#each INTERFACE_SIZES as size (size)}
				<option value={size}>{label(size)}</option>
			{/each}
		</select>
	</label>
	<p class="muted small" id="interface-size-hint">
		{t.interfaceHint(shortcut('+'), shortcut('−'), shortcut('0'))}
	</p>
	<label class="field narrow">
		<span>{t.reading}</span>
		<select
			value={textSize.reading}
			onchange={(e) => setReadingSize(Number(e.currentTarget.value))}
			aria-describedby="reading-size-hint"
		>
			{#each READING_SIZES as size (size)}
				<option value={size}>{label(size)}</option>
			{/each}
		</select>
	</label>
	<p class="muted small" id="reading-size-hint">{t.readingHint}</p>
	<p class="sample" aria-hidden="true">{t.sample}</p>
</section>

<style>
	/* The same rhythm as the other sections of the tab (`SettingsView.svelte`). */
	.block {
		padding: var(--space-4) 0 var(--space-5);
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	.block > p {
		margin: 0;
	}
	.narrow {
		max-width: 18rem;
	}
	.small {
		font-size: var(--type-sm);
	}
	/* A line set as the text being read is, to see the size chosen. */
	.sample {
		max-width: 40rem;
		padding: var(--space-3) var(--space-4);
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		background: var(--surface-2);
		font-family: var(--font-text);
		font-size: var(--type-reading);
		line-height: 1.7;
		color: var(--text-body);
	}
</style>
