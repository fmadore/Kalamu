<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import Dialog from './Dialog.svelte';
	import type { AtWork } from '#lib/bindings/AtWork.js';
	import { messages } from '#lib/i18n/index.js';
	import { osNames } from '#lib/platform.js';
	import { describeError } from '#lib/errors.js';
	import { api, listenWhileMounted, notify, on } from '#lib/tauri.js';
	import { app } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';

	/** What ran when the window was asked to close. */
	let { work }: { work: AtWork } = $props();

	const m = messages();
	let quitting = $state(false);

	/** Answers asked outside a job and awaited. */
	let answers = $state(untrack(() => work.answers));
	onMount(() =>
		listenWhileMounted(() =>
			on.progress((event) => {
				if (event.type === 'answers_awaited') answers = event.answers;
			})
		)
	);
	/** Answers sent for and not yet back, a job's pieces and those asked alone: quitting waits for
	 * them, since they are paid for. */
	const inFlight = $derived(
		Object.values(app.live).reduce(
			(n, live) => n + Object.values(live.pieces).filter((p) => p.status === 'running').length,
			answers
		)
	);

	/** Whether a job still runs. The list can be a moment behind the shell, which said so: until
	 * it shows one running, the shell is believed. */
	const jobRunning = $derived(app.jobs.some((j) => j.status === 'running'));
	let sawJob = $state(false);
	$effect(() => {
		if (jobRunning) sawJob = true;
	});
	const jobs = $derived(jobRunning || (work.jobs && !sawJob));

	/** The projects still being prepared for the search by meaning. */
	let preparing = $state(untrack(() => [...work.preparing]));
	onMount(() =>
		listenWhileMounted(() =>
			on.meaningProgress((p) => {
				if (p.run.state !== 'running') preparing = preparing.filter((id) => id !== p.project_id);
			})
		)
	);

	// The question goes once all it was asked about has finished behind it: it would say it is
	// still running.
	const running = $derived(jobs || preparing.length > 0 || answers > 0);
	$effect(() => {
		if (!running && !quitting) app.closeRequested = null;
	});

	/** The words for what still runs; for what the question was asked about once nothing does,
	 * while the app closes. */
	const words = $derived.by(() => {
		const jobsRun = running ? jobs : work.jobs;
		if ((running ? preparing : work.preparing).length > 0)
			return jobsRun ? m.close.both : m.close.preparing;
		return jobsRun ? m.close : m.close.answers;
	});

	/** Quits, waiting for the answers sent for; if the app cannot, the question is asked again. */
	async function quit() {
		quitting = true;
		await quitNow();
	}

	/** Asked again while it waits, the app quits at once. */
	async function quitNow() {
		try {
			await api.quitApp();
		} catch (e) {
			quitting = false;
			toast(describeError(e, m), { kind: 'error' });
		}
	}

	/** Escape answers "Stay", unless quitting is already under way. */
	function stay() {
		if (!quitting) app.closeRequested = null;
	}

	async function background() {
		app.closeRequested = null;
		await api.hideWindow();
		void notify(m.app.name, m.close.hidden(osNames().reopen), true);
	}
</script>

<Dialog labelledby="close-title" describedby="close-body" alert onescape={stay}>
	<h2 id="close-title">{words.title}</h2>
	<p id="close-body" aria-live="polite">
		{quitting && inFlight > 0 ? m.close.waiting(inFlight) : words.body(osNames().tray)}
	</p>
	<div class="actions end">
		{#if quitting}
			<button class="btn" onclick={quitNow}>{m.close.quitNow}</button>
		{:else}
			<button class="btn" onclick={stay}>{m.close.stay}</button>
			<button class="btn" onclick={quit}>{'quit' in words ? words.quit : m.close.quit}</button>
			<button class="btn primary" onclick={background}>{m.close.background}</button>
		{/if}
	</div>
</Dialog>
