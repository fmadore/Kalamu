<script lang="ts">
	// One threshold of *Sort and decide*: a slider and a number field that move together. The
	// slider is the system's own (`role="slider"`, arrow keys), with Page Up and Page Down added
	// where a webview leaves them out (a tenth of the range), and its value said in words.
	let {
		id,
		label,
		value,
		min,
		max,
		step,
		valueText,
		onmove
	}: {
		id: string;
		label: string;
		value: number;
		min: number;
		max: number;
		step: number;
		/** The value as the counts and a screen reader say it. */
		valueText: string;
		/** A value asked: the parent keeps it in range and on the step. */
		onmove: (value: number) => void;
	} = $props();

	function onkeydown(e: KeyboardEvent) {
		if (e.key !== 'PageUp' && e.key !== 'PageDown') return;
		e.preventDefault();
		const jump = (max - min) / 10;
		onmove(value + (e.key === 'PageUp' ? jump : -jump));
	}
</script>

<div class="threshold">
	<label for={id}>{label}</label>
	<div class="row">
		<input
			{id}
			type="range"
			{min}
			{max}
			{step}
			{value}
			aria-valuetext={valueText}
			oninput={(e) => onmove(e.currentTarget.valueAsNumber)}
			{onkeydown}
		/>
		<input
			class="num"
			type="number"
			aria-label={label}
			{min}
			{max}
			{step}
			{value}
			onchange={(e) => {
				const input = e.currentTarget;
				onmove(input.valueAsNumber);
				// A value kept in range may equal the one before: write it back over what was typed.
				requestAnimationFrame(() => (input.value = String(value)));
			}}
		/>
	</div>
</div>

<style>
	.threshold {
		display: grid;
		gap: var(--space-1);
		font-size: var(--type-sm);
	}
	label {
		color: var(--text-secondary);
	}
	.row {
		display: flex;
		gap: var(--space-3);
		align-items: center;
	}
	input[type='range'] {
		flex: 1;
		min-width: 8rem;
		accent-color: var(--ink);
	}
	.num {
		width: 5.5rem;
	}
</style>
