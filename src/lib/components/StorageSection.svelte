<script lang="ts">
	// Settings › Storage: the data folder, what each part of it takes and what clearing it costs,
	// and moving it to another disk: copied and checked while Kalamu runs, used from the next
	// launch, the old folder left until the researcher removes it (#288). Measured by the shell
	// off the window's thread; shown once it answers.
	import type { MoveProgress } from '#lib/bindings/MoveProgress.js';
	import type { MoveRefusal } from '#lib/bindings/MoveRefusal.js';
	import type { StorageReport } from '#lib/bindings/StorageReport.js';
	import { ask, pickFolder } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { leaveThen } from '#lib/nav.svelte.js';
	import { forSystem } from '#lib/platform.js';
	import { app } from '#lib/state.svelte.js';
	import { sayFailure, toast } from '#lib/toast.svelte.js';
	import { api, listenWhileMounted, on } from '#lib/tauri.js';

	let { refresh = 0 }: { refresh?: number } = $props();

	const m = messages();
	const size = (bytes: number) => m.settings.size(bytes);
	const count = (n: number) => new Intl.NumberFormat(m.locale.tag).format(n);

	let report = $state<StorageReport | null>(null);
	/** The copy under way, as the shell last said. */
	let progress = $state<MoveProgress | null>(null);
	/** How the last copy ended, said until the next. */
	let ended = $state<string | null>(null);

	async function load() {
		report = await api.storageReport().catch(() => null);
	}

	$effect(() => {
		void refresh;
		void load();
		return listenWhileMounted(() =>
			on.storageMove((event) => {
				progress = event.stage === 'copying' ? event : null;
				if (event.stage === 'stopped') ended = m.storage.stopped;
				if (event.stage === 'failed')
					ended = event.disk_full ? m.storage.copyFull : m.storage.copyFailed(event.reason);
				if (event.stage !== 'copying') void load();
			})
		);
	});

	// A move copies the job database at the restart, and restarting waits until no job runs.
	const jobsRunning = $derived(app.jobs.some((j) => j.status === 'running'));
	const copying = $derived(progress !== null || (report?.copying ?? false));
	const working = $derived(report?.measured.parts.find((p) => p.part === 'working')?.bytes ?? 0);

	function refusalText(refusal: MoveRefusal): string {
		const r = m.storage.refused;
		switch (refusal.kind) {
			case 'synced':
				return r.synced(refusal.service);
			case 'moved_from':
				return r.moved_from(refusal.folder);
			case 'not_empty':
				return r.not_empty(refusal.folder);
			case 'too_little_room':
				return r.too_little_room(size(refusal.needed), size(refusal.free));
			case 'unreachable':
				return r.unreachable(refusal.detail);
			case 'unreadable':
				return r.unreadable(refusal.path, refusal.detail);
			case 'not_absolute':
			case 'same':
			case 'inside_current':
			case 'holds_current':
			case 'redirected':
				return r[refusal.kind];
		}
	}

	/** The folder chosen, checked, asked about, then copied. */
	async function move() {
		const folder = await pickFolder();
		if (!folder) return;
		try {
			const checked = await api.checkDataMove(folder);
			if (checked.refusal) {
				toast(refusalText(checked.refusal), { kind: 'error' });
				return;
			}
			const plan = checked.plan;
			if (!plan) return;
			const question = [
				m.storage.moveAsk(plan.to, size(plan.bytes), size(plan.free)),
				plan.warning ? m.storage.moveWarning(plan.warning) : null
			]
				.filter(Boolean)
				.join('\n\n');
			if (!(await ask(question, { ok: m.storage.moveOk, cancel: m.common.cancel }))) return;
			ended = null;
			await api.moveDataFolder(folder);
			progress = {
				stage: 'copying',
				bytes: 0,
				total: plan.bytes,
				files: 0,
				total_files: plan.files
			};
		} catch (e) {
			sayFailure(e);
		}
	}

	/** Restarts to finish the move. The restart does not pass through the window's closing guard,
	 * so what is typed and not saved or sent is asked about first, as when the window closes. */
	function restart() {
		leaveThen(() => void api.restartToMove().catch(sayFailure), 'window');
	}

	async function cancelMove() {
		await api.cancelDataMove().catch(sayFailure);
		await load();
	}

	async function clearListening() {
		try {
			const freed = await api.clearListeningCopies();
			toast(m.storage.clearListeningDone(size(freed)));
			await load();
		} catch (e) {
			sayFailure(e);
		}
	}
</script>

<section class="card block" aria-labelledby="storage-place">
	<h2 id="storage-place">{m.storage.title}</h2>
	{#if report?.missing}
		<p class="notice" role="alert">{m.storage.missing(report.missing)}</p>
	{/if}
	{#if report?.failed}
		<p class="notice" role="status">{m.storage.failed(report.failed)}</p>
	{/if}
	{#if report?.moved_from}
		<p class="notice" role="status">{m.storage.movedFrom(report.moved_from)}</p>
	{:else if report?.previous}
		<p class="muted small">{m.storage.previous(report.previous)}</p>
	{/if}
	<p class="muted small">{m.storage.hint}</p>
	{#if report}
		<div class="row">
			<span class="path mono small">{report.folder}</span>
			<button class="btn sm ghost" onclick={() => void api.showFolder('data').catch(sayFailure)}>
				{forSystem(m.storage.show)}
			</button>
		</div>
		<p class="small">
			{m.storage.total(size(report.measured.bytes), count(report.measured.files))}
			{#if report.free !== null}{m.storage.free(size(report.free))}{/if}
		</p>
		<ul class="parts" aria-label={m.storage.listLabel}>
			{#each report.measured.parts as part (part.part)}
				<li>
					<span class="name small">{m.storage.parts[part.part]}</span>
					<span class="size small">{size(part.bytes)}</span>
					<span class="cost muted small">{m.storage.costs[part.part]}</span>
				</li>
			{/each}
		</ul>
		{#if report.measured.unreadable > 0}
			<p class="muted small">{m.storage.unreadable(report.measured.unreadable)}</p>
		{/if}
		{#if working > 0}
			<div class="row">
				<button class="btn sm" onclick={clearListening}>{m.storage.clearListening}</button>
			</div>
		{/if}

		<h3 class="sub">{m.storage.moveTitle}</h3>
		{#if !report.can_move}
			<p class="muted small">{m.storage.moveStoreBuild}</p>
		{:else if copying}
			<p class="small" role="status">
				{#if progress?.stage === 'copying'}
					{m.storage.copying(
						size(progress.bytes),
						size(progress.total),
						count(progress.files),
						count(progress.total_files)
					)}
				{/if}
			</p>
			{#if progress?.stage === 'copying' && progress.total > 0}
				<progress max={progress.total} value={progress.bytes}></progress>
			{/if}
			<div class="row">
				<button class="btn sm" onclick={cancelMove}>{m.storage.stop}</button>
			</div>
		{:else if report.waiting}
			<p class="notice" role="status">{m.storage.copied(report.waiting)}</p>
			<div class="row">
				<button
					class="btn sm"
					disabled={jobsRunning}
					title={jobsRunning ? m.storage.moveBusy : undefined}
					onclick={restart}
				>
					{m.storage.restart}
				</button>
				<button class="btn sm ghost" onclick={cancelMove}>{m.storage.cancelMove}</button>
			</div>
		{:else}
			<p class="muted small">{m.storage.moveHint}</p>
			{#if ended}<p class="notice" role="status">{ended}</p>{/if}
			<div class="row">
				<button class="btn sm" id="storage-move" disabled={jobsRunning} onclick={move}>
					{m.storage.move}
				</button>
				{#if jobsRunning}<span class="muted small">{m.storage.moveBusy}</span>{/if}
			</div>
		{/if}
	{:else}
		<p class="muted small" role="status">{m.storage.measuring}</p>
	{/if}
</section>

<style>
	/* One section like the others in General: a heading, a line of text, a short list. */
	.block {
		padding: var(--space-4) 0 var(--space-5);
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
	}
	.block > * {
		margin: 0;
	}
	.small {
		font-size: var(--type-sm);
	}
	.sub {
		font-size: var(--type-md);
		margin-top: var(--space-2);
	}
	.path {
		overflow-wrap: anywhere;
	}
	.row {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-3);
		align-items: center;
	}
	/* Each part on a line: its name and size, then what clearing it costs below. */
	.parts {
		list-style: none;
		padding: 0;
		display: grid;
		gap: var(--space-2);
		max-width: 44rem;
	}
	.parts li {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 0 var(--space-3);
	}
	.size {
		font-variant-numeric: tabular-nums;
		text-align: right;
	}
	.cost {
		grid-column: 1 / -1;
	}
	progress {
		width: 100%;
		max-width: 28rem;
	}
</style>
