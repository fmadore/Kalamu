<script lang="ts">
	// The result the researcher relies on for a document, marked the same wherever a result is
	// listed: a filled star and the word. An outlined star offers to choose it (`DocumentResults`).
	import Icon from './Icon.svelte';
	import { messages } from '#lib/i18n/index.js';

	let {
		id
	}: {
		/** For what is described by the mark (`aria-describedby`). */
		id?: string;
	} = $props();
	const m = messages();
</script>

<span class="chip" {id}>
	<Icon name="star" size={12} filled />{m.projects.document.preferred}
</span>
