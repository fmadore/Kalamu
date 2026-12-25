<script lang="ts">
	// Add from a digital library (IIIF) (#286): a IIIF manifest's address pasted, read in Rust, its
	// rights shown before anything is fetched, its pages listed with their labels and
	// thumbnails, all or a range chosen, then fetched into the data folder. A collection lists
	// its volumes to choose one. Thumbnails are fetched by Rust as each row comes into view and
	// shown as `data:` addresses: the window itself never asks a library for anything.
	import type { Attachment } from 'svelte/attachments';
	import type { DescriptionField } from '#lib/bindings/DescriptionField.js';
	import type { FetchProgress } from '#lib/bindings/FetchProgress.js';
	import type { LibraryCollection } from '#lib/bindings/LibraryCollection.js';
	import type { LibraryFetched } from '#lib/bindings/LibraryFetched.js';
	import type { Volume } from '#lib/bindings/Volume.js';
	import { Action } from '#lib/action.svelte.js';
	import { describeError } from '#lib/errors.js';
	import { locale, messages } from '#lib/i18n/index.js';
	import {
		chosenCount,
		chosenPages,
		confirmAsked,
		offeredFrom,
		type PageChoice
	} from '#lib/library.js';
	import { api, listenWhileMounted, on } from '#lib/tauri.js';
	import Dialog from './Dialog.svelte';
	import Icon from './Icon.svelte';
	import TermLink from './TermLink.svelte';

	let {
		describe = false,
		onclose,
		ondone
	}: {
		/** Offer the manifest's description for the document's (in a project). */
		describe?: boolean;
		onclose: () => void;
		/** The pages fetched, the volume they came from, and the description parts ticked. */
		ondone: (fetched: LibraryFetched, volume: Volume, ticked: DescriptionField[]) => void;
	} = $props();

	const m = messages();
	const t = m.library;
	const language = locale();

	let address = $state('');
	let volume = $state<Volume | null>(null);
	/** Collections opened, the last shown; Back returns to the one before. */
	let collections = $state<LibraryCollection[]>([]);
	let all = $state(true);
	let from = $state(1);
	let to = $state(1);
	let ticked = $state<DescriptionField[]>([]);
	/** The shell asked for a confirmation of this many pages. */
	let askedToConfirm = $state<number | null>(null);
	let confirmed = $state(false);
	let progress = $state<FetchProgress | null>(null);
	let result = $state<LibraryFetched | null>(null);
	/** Stop was pressed: the pages already asked finish, no other is asked. */
	let stopping = $state(false);
	let thumbs = $state<Record<string, string | null>>({});
	const reading = new Action();
	const fetching = new Action();

	const choice = $derived<PageChoice>(all ? { all: true } : { all: false, from, to });
	const count = $derived(volume ? chosenCount(volume, choice) : 0);
	const collection = $derived(collections.at(-1) ?? null);
	const busy = $derived(reading.busy || fetching.busy);

	$effect(() => listenWhileMounted(() => on.libraryProgress((p) => (progress = p))));

	async function read(at: string) {
		result = null;
		askedToConfirm = null;
		confirmed = false;
		await reading.run(
			() => api.readLibraryAddress(at, language),
			(read) => {
				if (read.kind === 'collection') {
					collections = [...collections, read];
					volume = null;
				} else {
					volume = read;
					all = true;
					from = 1;
					to = read.pages.length;
					ticked = read.offered.map((o) => o.field);
				}
			}
		);
	}

	function back() {
		if (volume) {
			volume = null;
		} else {
			collections = collections.slice(0, -1);
		}
		result = null;
		reading.error = null;
	}

	/** Asks Rust for a row's thumbnail once the row is in view. */
	function thumbnail(url: string | undefined): Attachment | undefined {
		if (!url) return;
		return (node) => {
			const seen = new IntersectionObserver((entries) => {
				if (!entries.some((e) => e.isIntersecting) || url in thumbs) return;
				thumbs[url] = null;
				api.libraryThumbnail(url).then(
					(data) => (thumbs[url] = data),
					() => undefined
				);
				seen.disconnect();
			});
			seen.observe(node);
			return () => seen.disconnect();
		};
	}

	async function fetchPages() {
		if (!volume) return;
		const v = volume;
		progress = null;
		result = null;
		stopping = false;
		fetching.error = null;
		fetching.busy = true;
		try {
			const fetched = await api.fetchLibraryPages(
				v.address,
				chosenPages(v, choice),
				v.label,
				language,
				confirmed
			);
			result = fetched;
			if (fetched.document && fetched.failed.length === 0 && !fetched.stopped) {
				ondone(fetched, v, describe ? ticked : []);
			}
		} catch (e) {
			// Many pages: the shell asks for a confirmation first.
			const asked = confirmAsked(e);
			if (asked !== null && !confirmed) askedToConfirm = asked;
			else fetching.fail(e);
		} finally {
			fetching.busy = false;
			stopping = false;
		}
	}

	/** Stops the fetch: the pages already asked finish, and what was kept stays for later. */
	function stop() {
		stopping = true;
		api.stopLibraryFetch().catch((e: unknown) => {
			stopping = false;
			fetching.fail(e);
		});
	}

	function toggle(field: DescriptionField) {
		ticked = ticked.includes(field) ? ticked.filter((f) => f !== field) : [...ticked, field];
	}
</script>

<Dialog labelledby="library-title" size="wide" onescape={busy ? undefined : onclose}>
	<h2 id="library-title">{t.title}<TermLink term="iiif" /></h2>

	{#if !volume && !collection}
		<p class="muted">{t.lede}</p>
		<form
			class="address"
			onsubmit={(e) => {
				e.preventDefault();
				void read(address);
			}}
		>
			<label for="library-address">{t.addressLabel}</label>
			<div class="row">
				<input
					id="library-address"
					type="url"
					spellcheck="false"
					autocomplete="off"
					placeholder={t.addressPlaceholder}
					bind:value={address}
					disabled={reading.busy}
				/>
				<button class="btn primary" type="submit" disabled={reading.busy || !address.trim()}>
					<Icon name="link" size={14} />{t.read}
				</button>
			</div>
		</form>
		<p class="muted small">{t.privacy}</p>
		{#if reading.busy}<p class="muted" role="status">{t.reading}</p>{/if}
		{#if reading.error}<p class="chip danger" role="alert">{reading.error}</p>{/if}
		<div class="actions">
			<button class="btn ghost" onclick={onclose}>{t.cancel}</button>
		</div>
	{:else if !volume && collection}
		<p>{t.collection(collection.label)}</p>
		<ul class="parts">
			{#each collection.parts as part (part.address)}
				<li>
					<button class="btn ghost" disabled={reading.busy} onclick={() => void read(part.address)}>
						<Icon name={part.collection ? 'collection' : 'glossary'} size={14} />{part.label}
						{#if part.collection}<span class="muted small">{t.collectionWithin}</span>{/if}
					</button>
				</li>
			{/each}
		</ul>
		{#if reading.busy}<p class="muted" role="status">{t.reading}</p>{/if}
		{#if reading.error}<p class="chip danger" role="alert">{reading.error}</p>{/if}
		<div class="actions">
			<button class="btn ghost" onclick={back} disabled={reading.busy}>
				<Icon name="back" size={14} />{t.back}
			</button>
			<button class="btn ghost" onclick={onclose}>{t.cancel}</button>
		</div>
	{:else if volume}
		<h3 class="label">{volume.label}</h3>
		{#if volume.summary}<p class="muted">{volume.summary}</p>{/if}

		<section aria-labelledby="library-rights" class="rights">
			<h3 id="library-rights">{t.rightsTitle}</h3>
			{#if volume.rights.statement}
				<p>
					<strong>{volume.rights.statement.label || t.attribution}</strong>{m.common.colon}
					{volume.rights.statement.value}
				</p>
			{/if}
			{#if volume.rights.licence}
				<p>
					<strong>{t.licence}</strong>{m.common.colon}
					<span class="path">{volume.rights.licence}</span>
				</p>
			{/if}
			{#if !volume.rights.statement && !volume.rights.licence}<p>{t.rightsNone}</p>{/if}
			<p class="muted small">{t.responsible}</p>
		</section>

		{#if describe && volume.offered.length > 0}
			<section aria-labelledby="library-described">
				<h3 id="library-described">{t.descriptionTitle}</h3>
				<p class="muted small">{t.useDescription}</p>
				<ul class="offered">
					{#each volume.offered as offered (offered.field)}
						<li>
							<label>
								<input
									type="checkbox"
									checked={ticked.includes(offered.field)}
									onchange={() => toggle(offered.field)}
								/>
								<span>
									<strong>{m.projects.describe.fields[offered.field]}</strong>
									{offered.value}
									<span class="muted small">{offeredFrom(offered, m)}</span>
								</span>
							</label>
						</li>
					{/each}
				</ul>
			</section>
		{/if}

		<section aria-labelledby="library-pages">
			<h3 id="library-pages">{t.pagesTitle(volume.pages.length)}</h3>
			<div class="choice" role="radiogroup" aria-labelledby="library-pages">
				<label><input type="radio" bind:group={all} value={true} />{t.all}</label>
				<label>
					<input type="radio" bind:group={all} value={false} />{t.range}
					{t.rangeFrom}
					<input
						type="number"
						min="1"
						max={volume.pages.length}
						bind:value={from}
						onfocus={() => (all = false)}
					/>
					{t.rangeTo}
					<input
						type="number"
						min="1"
						max={volume.pages.length}
						bind:value={to}
						onfocus={() => (all = false)}
					/>
				</label>
			</div>
			<ol class="pages">
				{#each volume.pages as page, i (page.index)}
					<li
						class={{ chosen: all || (i + 1 >= Math.min(from, to) && i + 1 <= Math.max(from, to)) }}
						{@attach thumbnail(page.thumbnail)}
					>
						{#if page.thumbnail && thumbs[page.thumbnail]}
							<img src={thumbs[page.thumbnail]} alt="" />
						{:else}
							<span class="thumb" aria-hidden="true"></span>
						{/if}
						<span class="num">{i + 1}</span>
						<span class="page-label">{page.label}</span>
						{#if !page.image}
							<span class="chip warn small">{t.noImage}</span>
						{:else if page.images > 1}
							<span class="muted small">{t.pieces(page.images)}</span>
						{/if}
					</li>
				{/each}
			</ol>
			<p class="muted small">{t.sizeNote}</p>
		</section>

		{#if askedToConfirm !== null}
			<label class="confirm">
				<input type="checkbox" bind:checked={confirmed} />{t.confirmMany(askedToConfirm)}
			</label>
		{/if}
		{#if fetching.busy && progress}
			<p class="muted" role="status">
				{t.fetching(progress.done, progress.total)}{#if stopping}. {t.stopping}{/if}
			</p>
		{/if}
		{#if fetching.error}<p class="chip danger" role="alert">{fetching.error}</p>{/if}
		{#if result}
			{#if result.stopped}<p class="muted" role="status">{t.stopped}</p>{/if}
			{#if result.failed.length > 0}
				<div class="failed" role="alert">
					<p>{t.failed(result.failed.length)}</p>
					<ul>
						{#each result.failed as failed (failed.index)}
							<li>
								{t.failedPage(failed.label)}{m.common.colon}
								{describeError({ id: failed.error, detail: failed.detail }, m)}
							</li>
						{/each}
					</ul>
				</div>
			{/if}
		{/if}

		<div class="actions">
			{#if fetching.busy}
				<button class="btn ghost" disabled={stopping} onclick={stop}>
					<Icon name="pause" size={14} />{t.stop}
				</button>
			{:else}
				<button class="btn ghost" onclick={back}>
					<Icon name="back" size={14} />{t.back}
				</button>
				<button class="btn ghost" onclick={onclose}>{t.cancel}</button>
				{#if result?.document && (result.failed.length > 0 || result.stopped)}
					<button
						class="btn"
						onclick={() =>
							result?.document && volume && ondone(result, volume, describe ? ticked : [])}
					>
						{t.addFetched(result.document.source.pages?.length ?? 0)}
					</button>
				{/if}
				<button
					class="btn primary"
					disabled={count === 0 || (askedToConfirm !== null && !confirmed)}
					onclick={() => void fetchPages()}
				>
					<Icon name="download" size={14} />{result ? t.retry : t.fetch(count)}
				</button>
			{/if}
		</div>
	{/if}
</Dialog>

<style>
	.address .row {
		display: flex;
		gap: var(--space-2);
	}
	.address input {
		flex: 1;
		min-width: 0;
	}
	h3 {
		font-size: var(--type-sm);
		margin: var(--space-3) 0 var(--space-1);
	}
	h3.label {
		font-size: var(--type-md, 1rem);
	}
	.rights p,
	.offered span {
		overflow-wrap: anywhere;
	}
	.parts,
	.offered {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-1);
	}
	.offered label {
		display: flex;
		gap: var(--space-2);
		align-items: baseline;
	}
	.choice {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-3);
		align-items: center;
		margin-bottom: var(--space-2);
	}
	.choice input[type='number'] {
		width: 5.5em;
	}
	.pages {
		list-style: none;
		margin: 0;
		padding: 0;
		max-height: 40vh;
		overflow-y: auto;
		display: grid;
		gap: 2px;
	}
	.pages li {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: 2px var(--space-1);
		opacity: 0.55;
	}
	.pages li.chosen {
		opacity: 1;
	}
	.pages img,
	.thumb {
		width: 40px;
		height: 52px;
		object-fit: contain;
		flex: none;
		background: var(--surface-sunken, rgba(127, 127, 127, 0.15));
		border-radius: 2px;
	}
	.num {
		min-width: 2.5em;
		text-align: right;
		font-variant-numeric: tabular-nums;
	}
	.page-label {
		flex: 1;
		overflow-wrap: anywhere;
	}
	.confirm {
		display: flex;
		gap: var(--space-2);
		margin-top: var(--space-2);
	}
	.failed ul {
		margin: 0;
		padding-left: var(--space-4);
	}
	.actions {
		display: flex;
		justify-content: flex-end;
		flex-wrap: wrap;
		gap: var(--space-2);
		margin-top: var(--space-4);
	}
</style>
