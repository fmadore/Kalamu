<script lang="ts">
	// A name cut to its room with its last part kept whole: a project opened twice is named
	// "… (2026-12-07)", and that date is what tells the two apart. The whole name shows on hover.
	let { name }: { name: string } = $props();

	const tail = $derived(/\s*\([^()]*\)$/.exec(name)?.[0] ?? '');
	const head = $derived(tail ? name.slice(0, -tail.length) : name);
</script>

<span class="cut" title={name}>
	<span class="ellipsis">{head}</span>{#if tail}<span class="tail">{tail}</span>{/if}
</span>

<style>
	.cut {
		display: inline-flex;
		min-width: 0;
		max-width: 100%;
	}
	.cut .ellipsis {
		min-width: 0;
	}
	.tail {
		flex: none;
		white-space: pre;
	}
</style>
