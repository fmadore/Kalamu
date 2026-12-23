<script lang="ts">
	// A block's title in Settings › Offline models (the graphics processor, an engine, Ollama): it
	// starts below a stronger line and well clear of the one before, so a part such as
	// Tesseract's language download reads as the engine's above it. The index jumps to it.
	let { id, title }: { id?: string; title: string } = $props();
</script>

<h3 {id} tabindex="-1">{title}</h3>

<style>
	h3 {
		font-size: var(--type-md);
		margin-top: var(--space-5);
		padding-top: var(--space-5);
		border-top: 2px solid var(--line-strong);
	}
	h3:focus:not(:focus-visible) {
		outline: none;
	}
</style>
