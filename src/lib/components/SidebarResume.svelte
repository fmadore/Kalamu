<script lang="ts">
	// The sidebar's foot: the job that waits for the researcher to go on, paused or cut short by
	// a quit or a crash, seen from any screen with its Resume. The one stopped last is shown;
	// the others stopped too are one click away under it, each with its own Resume, so the foot
	// stays short however many there are. Resuming asks the engine as the job's page does
	// (`start_job`); once the job runs it leaves the foot, and the focus goes to the next one to
	// resume, or to the job in the list, never to nothing. Consent is asked first for every provider
	// the job sends to (`mayResume`), as New job asks it. In the rail, only the latest, as an
	// icon named by its tooltip.
	import { tick } from 'svelte';
	import Icon from './Icon.svelte';
	import JobMenu from './JobMenu.svelte';
	import type { JobSummary } from '#lib/bindings/JobSummary.js';
	import { Action } from '#lib/action.svelte.js';
	import { mayResume } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { focusName, jobMenuAt, RowRename } from '#lib/jobActions.svelte.js';

	import { api } from '#lib/tauri.js';
	import { go } from '#lib/nav.svelte.js';
	import { liveJob } from '#lib/progress.svelte.js';
	import { app, refreshJobs } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';

	let {
		jobs,
		collapsed,
		showOthers = $bindable(false),
		fallback
	}: {
		jobs: JobSummary[];
		collapsed: boolean;
		/** Whether the remaining resumable jobs are unfolded under the latest. */
		showOthers?: boolean;
		/** Where the focus goes when nothing nearer is left to take it. */
		fallback: () => HTMLElement | null;
	} = $props();
	const m = messages();

	const others = $derived(jobs.slice(1));
	const shown = $derived(showOthers ? jobs : jobs.slice(0, 1));

	/** The job whose row menu is open, and where; keeps paused jobs manageable here too. */
	let menu = $state<{ job: JobSummary; x: number; y: number } | null>(null);
	let list = $state<HTMLUListElement | null>(null);
	const rename = new RowRename(
		(id) =>
			list?.querySelector<HTMLButtonElement>(`button[data-job-menu="${CSS.escape(id)}"]`) ?? null
	);

	function openMenu(e: MouseEvent, job: JobSummary) {
		menu = jobMenuAt(e, job);
	}

	/** The job the main area shows, whether as its detail or in review. */
	const openJob = $derived(
		app.view.name === 'review'
			? app.view.jobId
			: app.view.name === 'jobs'
				? (app.view.jobId ?? app.jobs[0]?.id)
				: undefined
	);

	/** The job being resumed, while the engine is asked. */
	let busy = $state<string | null>(null);
	/** What the refusal of a job's Resume depended on: the job as listed, and which projects
	 * are kept on this computer. */
	const groundOf = (id: string) => {
		const job = app.jobs.find((j) => j.id === id);
		const kept = app.projects.map((p) => `${p.project.id}:${p.project.kept_here ?? ''}`);
		return `${job?.status}|${job?.updated_at}|${kept.join(',')}`;
	};
	/** What went wrong last, and for which job: said under the foot until the next attempt, or
	 * until what it depended on changes (a project's lock lifted, the job changed). The rail has
	 * no room for it, so there it is the toast's failure, read out and kept the same. */
	let failure = $state<{ id: string; text: string; ground: string } | null>(null);
	const action = new Action({
		report: (text) => {
			if (collapsed) toast(text, { kind: 'error' });
			else if (busy) failure = { id: busy, text, ground: groundOf(busy) };
		}
	});
	const failed = $derived(
		failure && jobs.some((j) => j.id === failure?.id) && groundOf(failure.id) === failure.ground
			? failure.text
			: ''
	);

	/** The Resume buttons by job, to move the focus between them. */
	const buttons = $state<Record<string, HTMLButtonElement>>({});

	async function resume(job: JobSummary, button: HTMLButtonElement) {
		if (busy) return;
		busy = job.id;
		failure = null;
		const next = jobs.find((j) => j.id !== job.id);
		// Consent first, as for a new job: declined, the job waits as it was.
		let declined = false;
		const ok = await action.run(async () => {
			if (!(await mayResume(job.id, app.catalog))) {
				declined = true;
				return;
			}
			liveJob(job.id);
			await api.startJob(job.id);
			await refreshJobs();
		});
		busy = null;
		if (!ok || declined) return;
		toast(m.shell.resumed(job.name));
		await tick();
		// The row went with the job: its focus goes to the next to resume, the job in the list,
		// or the tools, so a keyboard or a screen reader is never left at the top of the page.
		if (button.isConnected) return;
		const inList = document.querySelector<HTMLElement>(
			`#job-list:not([hidden]) [data-job="${CSS.escape(job.id)}"]`
		);
		((next && buttons[next.id]) || inList || fallback())?.focus();
	}
</script>

{#if menu}
	{const at = $derived(menu)}
	<JobMenu
		job={at.job}
		x={at.x}
		y={at.y}
		onrename={() => rename.start(at.job)}
		onclose={() => (menu = null)}
	/>
{/if}

{#if jobs.length > 0}
	{#if collapsed}
		{const job = $derived(jobs[0])}
		<button
			bind:this={buttons[job.id]}
			class="tool resume-icon"
			aria-label={m.shell.resumeJob(job.name)}
			aria-disabled={busy === job.id}
			title="{m.shell.resumeJob(job.name)} · {m.status[job.status]} · {m.jobs.progress(
				job.pieces_finished,
				job.pieces_total
			)}"
			onclick={(e) => void resume(job, e.currentTarget)}
		>
			<Icon name="play" size={16} />
		</button>
	{:else}
		<section class="resume" aria-labelledby="resume-head">
			<!-- With others, the head is where they are shown, so the foot keeps to one job's
			     height in a short window. -->
			<div class="head">
				<h2 id="resume-head">{m.shell.toResume}</h2>
				{#if others.length > 0}
					<button
						class="others"
						aria-expanded={showOthers}
						aria-controls="resume-list"
						onclick={() => (showOthers = !showOthers)}
					>
						{m.shell.resumeOthers(others.length)}<span class={['turn', { open: showOthers }]}>
							<Icon name="chevron" size={14} />
						</span>
					</button>
				{/if}
			</div>
			<ul id="resume-list" bind:this={list}>
				{#each shown as job (job.id)}
					<li class={{ 'menu-open': menu?.job.id === job.id }}>
						{#if rename.editing?.id === job.id}
							<input
								class="rename"
								aria-label={m.jobs.nameLabel}
								bind:value={rename.editing.name}
								onkeydown={rename.keys}
								onblur={rename.commit}
								{@attach focusName}
							/>
							<span class="meta" id="resume-meta-{job.id}">
								{m.status[job.status]} ·
								<span class="num">{m.jobs.progress(job.pieces_finished, job.pieces_total)}</span>
							</span>
						{:else}
							<div class="row">
								<button
									class={['job', { current: openJob === job.id }]}
									data-job={job.id}
									aria-current={openJob === job.id ? 'page' : undefined}
									onclick={() => go({ name: 'jobs', jobId: job.id })}
									oncontextmenu={(e) => openMenu(e, job)}
								>
									<span class="name">
										<Icon name={job.task} size={14} />
										<span class="ellipsis">{job.name}</span>
									</span>
									<span class="meta" id="resume-meta-{job.id}">
										{m.status[job.status]} ·
										<span class="num">
											{m.jobs.progress(job.pieces_finished, job.pieces_total)}
										</span>
									</span>
								</button>
								<button
									class="more btn ghost sm icon"
									data-job-menu={job.id}
									aria-label={m.shell.jobMenu(job.name)}
									title={m.shell.jobMenu(job.name)}
									aria-haspopup="menu"
									onclick={(e) => openMenu(e, job)}
								>
									<Icon name="more" size={16} />
								</button>
							</div>
						{/if}
						<button
							bind:this={buttons[job.id]}
							class="btn sm resume-btn"
							aria-label={m.shell.resumeJob(job.name)}
							aria-describedby="resume-meta-{job.id} resume-failure"
							aria-disabled={busy === job.id}
							onclick={(e) => void resume(job, e.currentTarget)}
						>
							<Icon name="play" size={12} />{m.jobs.resume}
						</button>
					</li>
				{/each}
			</ul>
			<!-- Always there while a job is offered, empty until something fails, so the words
			     put in are read out at once in both webviews. A live region rather than an alert:
			     the toast is the window's one alert. -->
			<p
				class={['failure', { quiet: !failed }]}
				id="resume-failure"
				aria-live="assertive"
				aria-atomic="true"
			>
				{failed}
			</p>
		</section>
	{/if}
{/if}

<style>
	.resume {
		display: grid;
		gap: var(--space-1);
		padding-bottom: var(--space-2);
		border-bottom: 1px solid var(--line);
	}
	.head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		min-height: 1.5rem;
		padding: 0 0 0 var(--space-2);
	}
	/* Like the job list's group heads. */
	h2 {
		font-size: var(--type-xs);
		font-weight: 500;
		letter-spacing: 0;
		color: var(--text-muted);
	}
	ul {
		max-height: min(28vh, 18rem);
		overflow-y: auto;
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-2);
	}
	/* The job row (opening it or its menu), then its Resume under it: each as wide as the foot, so
	   neither the name nor the state is cut beside the button. */
	li {
		display: grid;
		gap: 0.2rem;
	}
	.row {
		position: relative;
		min-width: 0;
	}
	.job {
		width: 100%;
		display: grid;
		gap: 0.2rem;
		padding: var(--space-1) 0.625rem;
		border: 0;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--text-bright);
		text-align: left;
		cursor: pointer;
		transition: background-color 120ms ease-out;
	}
	.job:hover {
		background: var(--wash);
	}
	.job.current {
		background: var(--surface-0);
		box-shadow: var(--shadow-raised);
	}
	.more {
		position: absolute;
		top: var(--space-1);
		right: var(--space-1);
		opacity: 0;
		transition: opacity 120ms ease-out;
	}
	.row:hover .more,
	.row:focus-within .more,
	li.menu-open .more {
		opacity: 1;
	}
	.row:hover .job,
	.row:focus-within .job,
	li.menu-open .job {
		padding-right: calc(var(--control-sm) + var(--space-1));
	}
	.rename {
		width: 100%;
		min-height: 2.25rem;
		font-size: var(--type-sm);
		font-weight: 500;
	}
	.resume-btn {
		justify-self: start;
		margin: 0.1rem 0 0 calc(0.625rem + 1.375rem);
	}
	.name {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		min-width: 0;
		font-size: var(--type-sm);
		font-weight: 500;
		color: var(--text-bright);
	}
	.name :global(.icon) {
		flex: none;
		color: var(--text-secondary);
	}
	.meta {
		padding-left: 1.375rem;
		font-size: var(--type-xs);
		color: var(--warn-text);
	}
	li > .meta {
		padding-left: calc(0.625rem + 1.375rem);
	}
	.btn[aria-disabled='true'] {
		opacity: 0.45;
		cursor: progress;
	}
	.others {
		display: flex;
		align-items: center;
		gap: 0.125rem;
		min-height: 1.5rem;
		padding: 0 var(--space-1) 0 var(--space-2);
		border: 0;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--text-secondary);
		font-size: var(--type-xs);
		cursor: pointer;
	}
	.others:hover {
		background: var(--wash);
		color: var(--text-bright);
	}
	.turn {
		display: grid;
		transition: transform 120ms ease-out;
	}
	.turn.open {
		transform: rotate(90deg);
	}
	.failure {
		padding: 0 0.625rem;
		font-size: var(--type-xs);
		color: var(--danger-text);
	}
	/* Kept in the page while empty (a live region hidden away may not be read once filled), its
	   place in the grid taken back. */
	.failure.quiet {
		margin-top: calc(-1 * var(--space-1));
	}
	/* The rail's Resume: a tool like the others round it. */
	.resume-icon {
		display: grid;
		place-items: center;
		width: 2.25rem;
		min-height: var(--control-md);
		padding: 0;
		border: 0;
		border-radius: var(--radius-control);
		background: transparent;
		color: var(--warn-text);
		cursor: pointer;
	}
	.resume-icon:hover {
		background: var(--wash);
	}
	.resume-icon[aria-disabled='true'] {
		opacity: 0.45;
		cursor: progress;
	}
</style>
