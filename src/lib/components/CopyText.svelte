<script lang="ts">
	// *Copy text* in the text review's masthead: the text shown, as plain text, with the
	// researcher's corrections and speakers' names; beside it, where the document has more than
	// one piece, a small menu that also copies the whole document. Both are the text the `.txt`
	// export writes (`plain_text`, from the store), so there is one plain text, not two. Nothing
	// leaves the computer: the text goes to the clipboard only.
	import ActionMenu from './ActionMenu.svelte';
	import Icon from './Icon.svelte';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { copyLater } from '#lib/menu.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		jobId,
		setupId,
		sourceId,
		index,
		whole
	}: {
		jobId: string;
		/** The set-up being read, whose text is shown. */
		setupId: string;
		sourceId: string;
		/** The piece shown. */
		index: number;
		/** Whether the document has other pieces, so that copying it whole is offered. */
		whole: boolean;
	} = $props();
	const m = messages();

	let more = $state<HTMLButtonElement | null>(null);
	let menu = $state<{ x: number; y: number } | null>(null);

	/** Copies the piece shown, or the whole document. Called during the click: the clipboard is
	 * promised the text then (`copyLater`), as WebKit requires. */
	async function copy(all: boolean) {
		try {
			await copyLater(api.plainText(jobId, setupId, sourceId, all ? null : index));
			toast(all ? m.review.documentCopied : m.review.textCopied);
		} catch (e) {
			toast(describeError(e, m), { kind: 'error' });
		}
	}

	function openMenu() {
		const box = more?.getBoundingClientRect();
		menu = { x: box?.left ?? 0, y: box?.bottom ?? 0 };
	}
</script>

<span class={['copy', { split: whole }]}>
	<button
		class="btn icon"
		aria-label={m.review.copyText}
		title={m.review.copyTextHint}
		onclick={() => void copy(false)}
	>
		<Icon name="copy" size={14} />
	</button>
	{#if whole}
		<button
			bind:this={more}
			class="btn icon more"
			aria-label={m.review.copyMenu}
			title={m.review.copyMenu}
			aria-haspopup="menu"
			aria-expanded={menu !== null}
			onclick={openMenu}
		>
			<Icon name="expand" size={12} />
		</button>
	{/if}
</span>

{#if menu}
	<ActionMenu
		x={menu.x}
		y={menu.y}
		label={m.review.copyMenu}
		width="20rem"
		actions={[
			{ label: m.review.copyShown, icon: 'copy', run: () => void copy(false) },
			{ label: m.review.copyDocument, icon: 'file', run: () => void copy(true) }
		]}
		onclose={() => (menu = null)}
	/>
{/if}

<style>
	/* The two halves of one control: the copy itself, and the narrow arrow of its menu. */
	.copy {
		display: inline-flex;
		flex: none;
	}
	.split > .btn:first-child {
		border-top-right-radius: 0;
		border-bottom-right-radius: 0;
	}
	/* As wide as a pointer target must be (24 px); the copy's own border divides the two. */
	.more {
		width: 1.5rem;
		border-left-width: 0;
		border-top-left-radius: 0;
		border-bottom-left-radius: 0;
	}
</style>
