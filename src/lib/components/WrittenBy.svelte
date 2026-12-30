<script lang="ts">
	// Who wrote an answer made outside any job, and when, under it: a theme's synthesis, the next
	// interview's brief, an answer from the passages found.
	import type { WrittenBy } from '#lib/bindings/WrittenBy.js';
	import { modelNameOf } from '#lib/catalogText.js';
	import { messages } from '#lib/i18n/index.js';
	import { app } from '#lib/state.svelte.js';
	import { writtenBy } from '#lib/writtenBy.js';

	let { by }: { by: WrittenBy } = $props();
</script>

<p class="muted caption" data-testid="written-by">
	{writtenBy(by, modelNameOf(app.catalog!, by.provider, by.model), messages())}
</p>
