<script lang="ts">
	// Settings › Storage › Safety copies: the newest copy also kept in a folder the researcher
	// chooses (#304), off until asked for, with the way back; and a copy opened from another
	// folder, on a new computer. Nothing here for someone who never presses either button.
	import type { DatabaseCopies } from '#lib/bindings/DatabaseCopies.js';
	import { openCopy } from '#lib/databaseCopies.js';
	import { ask, pickDatabaseCopy, pickFolder } from '#lib/dialogs.js';
	import { formatDateTime, messages } from '#lib/i18n/index.js';
	import { forSystem } from '#lib/platform.js';
	import {
		askText,
		bringInRefusal,
		chosenText,
		refusalText,
		statusText
	} from '#lib/secondPlace.js';
	import { sayFailure, toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let { view, onchange }: { view: DatabaseCopies; onchange: (view: DatabaseCopies) => void } =
		$props();

	const m = messages();
	const size = (bytes: number) => m.settings.size(bytes);
	/** What is under way: a copy put there, or one brought in and checked. */
	let busy = $state<'sending' | 'bringing' | null>(null);

	const place = $derived(view.second_place);
	const notice = $derived(place ? statusText(place.status, size) : null);

	/** A folder chosen, checked, asked about, then used: the newest copy goes there at once. */
	async function choose() {
		const folder = await pickFolder();
		if (!folder) return;
		try {
			const checked = await api.checkSecondPlace(folder);
			const refused = refusalText(checked);
			if (refused) {
				toast(refused, { kind: 'error' });
				return;
			}
			if (!(await ask(askText(checked), { ok: m.secondPlace.ok, cancel: m.common.cancel }))) return;
			busy = 'sending';
			const chosen = await api.setSecondPlace(folder);
			onchange(chosen);
			const said = chosenText(chosen.second_place?.status ?? null, size);
			toast(said.text, said.error ? { kind: 'error' } : {});
		} catch (e) {
			sayFailure(e);
		} finally {
			busy = null;
		}
	}

	async function stop() {
		if (!place) return;
		const agreed = await ask(m.secondPlace.stopAsk(place.folder), {
			ok: m.secondPlace.stopOk,
			cancel: m.common.cancel
		});
		if (!agreed) return;
		try {
			onchange(await api.setSecondPlace(null));
		} catch (e) {
			sayFailure(e);
		}
	}

	/** A copy picked in another folder, brought in and checked, then offered as any copy. */
	async function bringIn() {
		const path = await pickDatabaseCopy();
		if (!path) return;
		busy = 'bringing';
		try {
			const result = await api.bringInDatabaseCopy(path);
			onchange(await api.databaseCopies());
			const refused = bringInRefusal(result, size);
			if (refused) toast(refused, { kind: 'error' });
			else if (result.kind === 'ready') openCopy(result.copy);
		} catch (e) {
			sayFailure(e);
		} finally {
			busy = null;
		}
	}
</script>

<h3 id="storage-second-place" class="sub">{m.secondPlace.title}</h3>
{#if place}
	{#if notice}<p class="notice" role="status">{notice}</p>{/if}
	<p class="muted small">{m.secondPlace.on}</p>
	<div class="row">
		<span class="path mono small">{place.folder}</span>
		<button
			class="btn sm ghost"
			onclick={() => void api.showFolder('second_place').catch(sayFailure)}
		>
			{forSystem(m.database.show)}
		</button>
	</div>
	<p class="small">
		{place.there
			? m.secondPlace.there(formatDateTime(place.there.made), size(place.there.bytes))
			: m.secondPlace.noneYet}
	</p>
	<div class="row">
		<button class="btn sm ghost" disabled={busy !== null} onclick={stop}>
			{m.secondPlace.stop}
		</button>
	</div>
{:else}
	<p class="muted small">{m.secondPlace.hint}</p>
	<div class="row">
		<button class="btn sm" disabled={busy !== null} onclick={choose}>
			{m.secondPlace.choose}
		</button>
	</div>
{/if}
{#if busy}
	<p class="muted small" role="status">
		{busy === 'sending' ? m.secondPlace.sending : m.secondPlace.bringing}
	</p>
{/if}
<p class="muted small">{m.secondPlace.bringInHint}</p>
<div class="row">
	<button class="btn sm ghost" disabled={busy !== null} onclick={bringIn}>
		{m.secondPlace.bringIn}
	</button>
</div>

<style>
	.small {
		font-size: var(--type-sm);
	}
	.sub {
		font-size: var(--type-md);
		margin: var(--space-2) 0 0;
	}
	p {
		margin: 0;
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
</style>
