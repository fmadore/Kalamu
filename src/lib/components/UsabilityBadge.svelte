<script lang="ts">
	// Traffic-light usability pill (green / yellow / red) for an offline model on this computer.
	// Never communicates by colour alone: pairs a coloured indicator dot with high-contrast words
	// and a tooltip explaining why (based on detected RAM and active GPU).
	import type { ModelUsability } from '#lib/bindings/ModelUsability.js';
	import { messages } from '#lib/i18n/index.js';

	let {
		usability
	}: {
		usability: ModelUsability;
	} = $props();

	const m = messages();

	const label = $derived(
		usability.level === 'good'
			? m.settings.usabilityGood
			: usability.level === 'tight'
				? m.settings.usabilityTight
				: m.settings.usabilityUnlikely
	);

	const reason = $derived(m.settings.usabilityReasons[usability.reason] ?? '');
</script>

<span
	class="fit {usability.level}"
	title={reason}
	aria-label="{label}{m.common.colon} {reason}"
	data-usability={usability.level}
>
	<span class="dot" aria-hidden="true"></span>
	<span>{label}</span>
</span>

<style>
	.fit {
		display: inline-flex;
		align-items: center;
		gap: 0.35rem;
		padding: 0.125rem 0.5rem;
		border-radius: var(--radius-pill);
		font-size: var(--type-xs);
		font-weight: 500;
		line-height: 1.35;
		white-space: nowrap;
	}
	.dot {
		width: 0.45rem;
		height: 0.45rem;
		border-radius: 50%;
		flex-shrink: 0;
	}
	.good {
		background: var(--ok-wash);
		color: var(--ok-text);
	}
	.good .dot {
		background: var(--ok);
	}
	.tight {
		background: var(--warn-wash);
		color: var(--warn-text);
		border: 1px solid var(--warn-border);
	}
	.tight .dot {
		background: var(--warn);
	}
	.unlikely {
		background: var(--danger-wash);
		color: var(--danger-text);
		border: 1px solid var(--danger-border);
	}
	.unlikely .dot {
		background: var(--danger);
	}
</style>
