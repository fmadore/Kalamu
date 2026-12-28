<script lang="ts">
	// What is new in the folders a project's documents came from (#589): each folder with the
	// files that came into it, ticked to be added until the researcher unticks one; those left
	// out, on asking; the folders Kalamu does not look in, and another to look in. The project's
	// page adds what is ticked, and can then open New job on it, set up as the project's last job
	// of the kind was.
	import { onMount } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import type { FolderAsk } from '#lib/bindings/FolderAsk.js';
	import type { NewFile } from '#lib/bindings/NewFile.js';
	import type { NewFiles } from '#lib/bindings/NewFiles.js';
	import { Action } from '#lib/action.svelte.js';
	import { pickFolder } from '#lib/dialogs.js';
	import { messages } from '#lib/i18n/index.js';
	import { alike, sorted, type Alike } from '#lib/newFiles.svelte.js';
	import { api, listenWhileMounted, on } from '#lib/tauri.js';
	import Dialog from './Dialog.svelte';
	import NewFilesFolder from './NewFilesFolder.svelte';

	let {
		projectId,
		collection,
		onclose,
		onadd
	}: {
		projectId: string;
		/** The collection shown, which the files added join. */
		collection?: string;
		onclose: () => void;
		/** Adds `add` and leaves `leave` out, then opens New job on `then`'s files if any. */
		onadd: (add: NewFile[], leave: NewFile[], then: Alike | null) => void;
	} = $props();
	const t = messages().newFiles;

	let found = $state.raw<NewFiles | null>(null);
	/** How many files the look under way has met. */
	let looked = $state(0);
	/** Whether the files left out are listed too. */
	let leftOut = $state(false);
	const switched = new SvelteSet<string>();
	/** The job whose set-up New job opens with once the files are added; none to stay here. */
	let then = $state('');
	const looking = new Action();

	const chosen = $derived(sorted(found, switched));
	const jobs = $derived(alike(found?.like ?? [], chosen.add));
	const nothing = $derived(chosen.add.length + chosen.leave.length === 0);

	/** Looks again, once `first` is done; what is listed stays until the answer comes. */
	async function look(first?: () => Promise<void>) {
		looked = 0;
		await looking.run(async () => {
			await first?.();
			found = await api.findNewFiles(projectId, leftOut);
		});
	}

	function ask(folder: string, what: FolderAsk) {
		return look(() => api.askOfProjectFolder(projectId, folder, what));
	}

	async function lookElsewhere() {
		const folder = await pickFolder();
		if (folder) await ask(folder, 'through');
	}

	onMount(() => {
		void look();
		return listenWhileMounted(() =>
			on.newFilesProgress((p) => {
				if (looking.busy) looked = p.looked_at;
			})
		);
	});
</script>

<Dialog labelledby="new-files-title" size="wide" onescape={onclose}>
	<h2 id="new-files-title">{t.title}</h2>
	<p class="muted">{t.lede}</p>

	{#if looking.error}<p class="chip danger" role="alert">{looking.error}</p>{/if}
	{#if looking.busy}
		<div class="row" role="status">
			<span>{t.looking(looked)}</span>
			<button type="button" class="btn sm" onclick={() => void api.stopLookingForNewFiles()}>
				{t.stop}
			</button>
		</div>
	{:else if found?.stopped}
		<p role="status">{t.stopped}</p>
	{/if}

	{#if found}
		<div class="folders">
			{#each found.folders as folder (folder.folder)}
				<NewFilesFolder
					{folder}
					{switched}
					busy={looking.busy}
					onstop={() => void ask(folder.folder, 'stop')}
					onchoose={() => void lookElsewhere()}
				/>
			{:else}
				{#if !found.stopped}<p>{t.noFolder}</p>{/if}
			{/each}
			{#if found.not_looked_in.length > 0}
				<section aria-labelledby="not-looked-in">
					<h3 id="not-looked-in">{t.notLookedIn}</h3>
					<ul>
						{#each found.not_looked_in as other (other.folder)}
							<li>
								<div class="other">
									<span>{other.name}</span>
									<span class="path hint">{other.folder}</span>
									<span class="hint">{other.stopped ? t.youStopped : t.mostlyOthers}</span>
								</div>
								<button
									type="button"
									class="btn ghost sm"
									aria-label={t.lookIn(other.name)}
									disabled={looking.busy}
									onclick={() => void ask(other.folder, 'look')}
								>
									{t.look}
								</button>
							</li>
						{/each}
					</ul>
				</section>
			{/if}
		</div>

		{#if found.folders.length > 0 && !leftOut}
			<button
				type="button"
				class="btn ghost sm more"
				disabled={looking.busy}
				onclick={() => {
					leftOut = true;
					void look();
				}}
			>
				{t.showLeftOut}
			</button>
		{:else if leftOut && !looking.busy && found.folders.every((f) => f.left_out.length === 0)}
			<p class="muted small" role="status">{t.noneLeftOut}</p>
		{/if}

		{#if jobs.length > 0}
			<fieldset>
				<legend>{t.then}</legend>
				<label class="inline">
					<input type="radio" name="new-files-then" value="" bind:group={then} />{t.stay}
				</label>
				{#each jobs as job (job.job)}
					<label class="inline">
						<input type="radio" name="new-files-then" value={job.job} bind:group={then} />
						{t.read(job.files.length, chosen.add.length, job.name)}
					</label>
				{/each}
			</fieldset>
		{/if}
		{#if chosen.leave.length > 0}<p class="hint">{t.willLeave(chosen.leave.length)}</p>{/if}
		{#if collection && chosen.add.length > 0}<p class="hint">{t.joins(collection)}</p>{/if}
	{/if}

	<div class="actions end">
		<button type="button" class="btn ghost" onclick={onclose}>{t.close}</button>
		<button
			type="button"
			class={['btn', { primary: found && nothing }]}
			disabled={looking.busy}
			onclick={() => void lookElsewhere()}
		>
			{t.another}
		</button>
		{#if !nothing}
			<button
				type="button"
				class="btn primary"
				disabled={looking.busy}
				onclick={() =>
					onadd(chosen.add, chosen.leave, jobs.find((job) => job.job === then) ?? null)}
			>
				{chosen.add.length > 0 ? t.add(chosen.add.length) : t.leave(chosen.leave.length)}
			</button>
		{/if}
	</div>
</Dialog>

<style>
	/* The files scroll on their own, in what the rest leaves of the dialog's 90vh, so that what is
	   done with them stays in view. The rules say where the list is cut. */
	.folders {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-4);
		max-height: max(12rem, 90vh - 28rem);
		padding-block: var(--space-3);
		border-block: 1px solid var(--line);
		overflow: auto;
	}
	section,
	.other {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-1);
	}
	h3 {
		font-size: var(--type-md);
	}
	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		align-items: start;
		justify-content: space-between;
		gap: var(--space-3);
		padding: var(--space-2) 0;
		border-top: 1px solid var(--line-soft);
	}
	li .btn {
		flex: none;
	}
	.other {
		font-size: var(--type-sm);
	}
	.more {
		justify-self: start;
	}
	fieldset {
		display: grid;
		justify-items: start;
		gap: var(--space-2);
		margin: 0;
		padding: 0;
		border: 0;
	}
	legend {
		margin-bottom: var(--space-2);
		padding: 0;
		font-size: var(--type-xs);
		color: var(--text-muted);
	}
	.inline {
		align-items: baseline;
	}
</style>
