<script lang="ts">
	// The window's messages: a confirmation shown a few seconds, with what it offers to undo, and
	// a failure kept until dismissed (`toast.svelte.ts`). Drawn once, by the window.
	import { tick } from 'svelte';
	import { messages } from '#lib/i18n/index.js';
	import { app } from '#lib/state.svelte.js';
	import { dismissError, holdToast, takeToastAction } from '#lib/toast.svelte.js';
	import Icon from './Icon.svelte';

	// Read again when the language changes.
	const m = $derived.by(() => (app.locale, messages()));

	let toasts = $state<HTMLElement | null>(null);
	/** What had the focus before it went into the messages, to give it back to. */
	let beforeToasts: HTMLElement | null = null;

	function intoToasts(e: FocusEvent) {
		const from = e.relatedTarget;
		if (from instanceof HTMLElement && !toasts?.contains(from)) beforeToasts = from;
	}

	/** Puts the failure away; the focus, when it was on the message, goes back to where it came
	 * from rather than to nothing. */
	async function dismissFailure() {
		const inside = toasts?.contains(document.activeElement) ?? false;
		dismissError();
		if (!inside) return;
		await tick();
		if (beforeToasts?.isConnected) beforeToasts.focus();
		beforeToasts = null;
	}
</script>

<!-- Mounted empty, so a message put into them is read out (VoiceOver misses a live region that
     arrives with its text): a failure at once, and kept until dismissed; a confirmation politely. -->
<div class="toasts" bind:this={toasts} onfocusin={intoToasts}>
	<div role="alert">
		{#if app.toastError}
			{#key app.toastError.n}
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<div
					class="toast error"
					onkeydown={(e) => {
						if (e.key === 'Escape') void dismissFailure();
					}}
				>
					<span class="dot" aria-hidden="true"></span>
					<span class="message">{app.toastError.text}</span>
					<button
						class="dismiss"
						aria-label={m.common.dismissMessage}
						title={m.common.dismissMessage}
						onclick={() => void dismissFailure()}
					>
						<Icon name="close" size={14} />
					</button>
				</div>
			{/key}
		{/if}
	</div>
	<div role="status">
		{#if app.toast}
			<!-- It stays while the pointer or the focus is on it, so its Undo is never taken away
			     from under the mouse. -->
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div
				class="toast"
				class:with-action={app.toastAction}
				onpointerenter={() => holdToast('pointer', true)}
				onpointerleave={() => holdToast('pointer', false)}
				onfocusin={() => holdToast('focus', true)}
				onfocusout={() => holdToast('focus', false)}
			>
				{app.toast}{#if app.toastAction}<button class="btn ghost sm" onclick={takeToastAction}>
						{app.toastAction.label}
					</button>{/if}
			</div>
		{/if}
	</div>
</div>

<style>
	/* The messages, bottom right over the work: a failure kept above a passing confirmation. */
	.toasts {
		position: fixed;
		bottom: var(--space-5);
		right: var(--space-5);
		z-index: 40;
		display: grid;
		justify-items: end;
		gap: var(--space-2);
		max-width: min(28rem, calc(100vw - 2 * var(--space-5)));
	}
	.toast {
		padding: var(--space-3) var(--space-4);
		background: var(--ink);
		color: var(--on-ink);
		border-radius: var(--radius-control);
		box-shadow: var(--shadow-flyout);
		font-size: var(--type-sm);
	}
	/* A failure: the same ink, marked by the danger dot, with its own way to put it away. */
	.toast.error {
		display: flex;
		align-items: baseline;
		gap: var(--space-3);
		padding-right: var(--space-2);
	}
	.dot {
		flex: none;
		width: 6px;
		height: 6px;
		border-radius: 3px;
		background: var(--on-ink-danger);
		transform: translateY(-0.1em);
	}
	.message {
		flex: 1;
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.dismiss {
		flex: none;
		display: grid;
		place-items: center;
		align-self: start;
		width: var(--control-sm);
		height: var(--control-sm);
		margin: calc(-1 * var(--space-1)) 0;
		padding: 0;
		border: 0;
		border-radius: var(--radius-tag);
		background: transparent;
		color: var(--on-ink-muted);
		cursor: pointer;
		transition: background-color 120ms ease-out;
	}
	.dismiss:hover {
		color: var(--on-ink);
		background: color-mix(in srgb, var(--on-ink) 14%, transparent);
	}
	.dismiss:focus-visible {
		color: var(--on-ink);
		outline-color: var(--on-ink);
		outline-offset: -2px;
	}
	/* A confirmation's action, a ghost button in the toast's own colours. */
	.toast.with-action {
		display: flex;
		align-items: center;
		gap: var(--space-3);
	}
	.with-action .btn {
		flex: none;
		margin: calc(-1 * var(--space-1)) calc(-1 * var(--space-2)) calc(-1 * var(--space-1)) auto;
		color: var(--on-ink);
	}
	.with-action .btn:hover {
		background: color-mix(in srgb, var(--on-ink) 14%, transparent);
	}
	.with-action .btn:focus-visible {
		outline-color: var(--on-ink);
	}
</style>
