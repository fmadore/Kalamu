<script lang="ts">
	// New job's *Turn or crop…* (#53): a page of a photograph drawn as it was taken, turned as it
	// will be read, with what will be read marked on it: the part kept, what is cut off greyed
	// but still shown, so nothing is removed unseen, and the fold between two pages. Every page
	// of a document is prepared on its own; nothing is kept until *Keep*, and Escape or *Cancel*
	// leaves without keeping anything. *As photographed* puts a page back. Usable from the
	// keyboard alone: buttons, a checkbox, a slider for the fold, and the crop box moved by the
	// arrow keys and resized with Shift, as the review's regions are. *Do the same for pages … to
	// …* keeps the page shown's preparation for a range of a document's pages at once, the pages
	// not shown included, and *Do the same for the other photos* for every other photo in New
	// job's list, or those lying on their side as this one does; *Undo* puts each page back as it
	// was.
	import Dialog from './Dialog.svelte';
	import PageImage from './PageImage.svelte';
	import type { PhotoToPrepare } from '#lib/bindings/PhotoToPrepare.js';
	import type { PageChange } from '#lib/bindings/PageChange.js';
	import type { Preparation } from '#lib/bindings/Preparation.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { pageOfText } from '#lib/pageShown.js';
	import { isMac } from '#lib/platform.js';
	import {
		type Draft,
		type Kept,
		batchPreparation,
		firstCrop,
		foldWithin,
		keepsEnough,
		photographed,
		rotationOf,
		sameDraft,
		toDraft,
		toPreparation,
		turnDraft
	} from '#lib/prepare.js';
	import { dragBox, keyStep, pointIn, type Grip, type Point } from '#lib/regionBox.js';
	import type { Box } from '#lib/regions.js';
	import { api } from '#lib/tauri.js';

	let {
		source,
		name,
		others = [],
		lying = [],
		onclose,
		onkept
	}: {
		/** The image or document of images whose pages are prepared. */
		source: SourceFile;
		/** Its name, as the file list shows it. */
		name: string;
		/** The other photos in New job's list that can be prepared, offered the same. */
		others?: SourceFile[];
		/** Those of them that lie on their side, when the one shown does (#607). */
		lying?: SourceFile[];
		onclose: () => void;
		/** Each source changed, with its preparations as now kept, how many other photos were
		 * given the same, and what puts back the ones before. */
		onkept: (kept: Kept[], othersChanged: number, undo: () => Promise<Kept[]>) => void;
	} = $props();
	const m = messages();
	const p = m.prepare;

	/** Each page opened: what it was when opened, and the draft. */
	type Opened = { view: PhotoToPrepare; initial: Draft; draft: Draft };
	let pages = $state<Record<number, Opened>>({});
	// svelte-ignore state_referenced_locally
	const count = Math.max(source.page_count ?? 1, 1);
	let page = $state(1);
	let error = $state<string | null>(null);
	let saving = $state(false);

	const opened = $derived(pages[page] ?? null);
	const draft = $derived(opened?.draft ?? null);
	/** The photograph as the page's picture draws it, made once for each page opened. */
	const picture = $derived(opened ? pageOfText(opened.view.preview) : null);

	// Each page is asked for once, the first time it is shown.
	$effect(() => {
		const at = page;
		if (pages[at]) return;
		let gone = false;
		error = null;
		api
			.pageToPrepare($state.snapshot(source) as SourceFile, at)
			.then((view) => {
				if (gone) return;
				const split = view.page.split_as_photographed;
				const initial = toDraft(view.page.preparation, split);
				pages[at] = { view, initial, draft: initial };
			})
			.catch((e: unknown) => {
				if (!gone) error = describeError(e, m);
			});
		return () => {
			gone = true;
		};
	});

	function set(next: Draft) {
		const o = pages[page];
		if (o) o.draft = next;
	}

	const changed = $derived(Object.values(pages).some((o) => !sameDraft(o.draft, o.initial)));

	/* *Do the same for pages … to …*: the page shown's preparation, kept for the range. */
	let same = $state(false);
	let sameFrom = $state(1);
	let sameTo = $state(count);
	const rangeOk = $derived(
		Number.isInteger(sameFrom) &&
			Number.isInteger(sameTo) &&
			sameFrom >= 1 &&
			sameTo <= count &&
			sameFrom <= sameTo
	);
	const shownAsPhotographed = $derived(
		!!opened && !!draft && sameDraft(draft, photographed(opened.view.page.split_as_photographed))
	);
	/* *Do the same for the other photos*: the page shown's preparation, kept for every page of
	   every other photo in the list, or of those lying on their side. */
	let sameFor = $state<'others' | 'lying' | null>(null);
	const alike = $derived(sameFor === 'others' ? others : sameFor === 'lying' ? lying : []);
	const canKeep = $derived(!saving && (same || sameFor ? (!same || rangeOk) && !!opened : changed));

	/** The photograph's proportions as drawn now, width over height. */
	const aspect = $derived.by(() => {
		if (!opened || !draft) return 0.75;
		const { width, height } = opened.view.page;
		const sideways = draft.turns % 2 === 1;
		return sideways ? height / width : width / height;
	});

	/** What *Keep* saves, page by page: each page changed on its own, then the range given the
	 * page shown's preparation, which wins over a change made to a page within it. */
	function changesToKeep(): PageChange[] {
		const out = new Map<number, Preparation>();
		for (const [at, o] of Object.entries(pages)) {
			if (sameDraft(o.draft, o.initial)) continue;
			out.set(Number(at), toPreparation(o.draft, o.view.page.split_as_photographed));
		}
		if (same && opened && draft) {
			const shown = batchPreparation(draft, opened.view.page.split_as_photographed);
			for (let at = sameFrom; at <= sameTo; at++) out.set(at, shown);
		}
		return [...out.entries()]
			.sort(([a], [b]) => a - b)
			.map(([page, preparation]) => ({ page, preparation }));
	}

	/** Every page of `other`, given `preparation`. */
	function allPages(other: SourceFile, preparation: Preparation): PageChange[] {
		const pages = Math.max(other.page_count ?? 1, 1);
		return Array.from({ length: pages }, (_, i) => ({ page: i + 1, preparation }));
	}

	async function keep() {
		if (!canKeep || !opened || !draft) return;
		saving = true;
		error = null;
		const shown = batchPreparation(draft, opened.view.page.split_as_photographed);
		const plan: [SourceFile, PageChange[]][] = [
			[$state.snapshot(source) as SourceFile, changesToKeep()]
		];
		const alikeToo = alike.length;
		for (const other of alike) {
			const snapshot = $state.snapshot(other) as SourceFile;
			plan.push([snapshot, allPages(snapshot, shown)]);
		}
		const kept: Kept[] = [];
		const before: [SourceFile, PageChange[]][] = [];
		const putBack = async () => {
			const back: Kept[] = [];
			for (const [s, changes] of before) {
				back.push({ source: s.id, prepared: (await api.savePreparations(s, changes)).prepared });
			}
			return back;
		};
		try {
			for (const [s, changes] of plan) {
				if (changes.length === 0) continue;
				const saved = await api.savePreparations(s, changes);
				kept.push({ source: s.id, prepared: saved.prepared });
				before.push([s, saved.before]);
			}
		} catch (e) {
			// Nothing half kept: what was kept before the failure is put back.
			error = describeError(e, m);
			await putBack().catch(() => undefined);
			saving = false;
			return;
		}
		saving = false;
		onkept(kept, alikeToo, putBack);
		onclose();
	}

	/* The crop box: held by a grip or whole, as the review's regions are, in fractions of the
	   page as drawn (turned), which is where the draft keeps it. */
	let held: { grip: Grip; from: Box; start: Point; id: number } | null = null;
	let sheetEl = $state<HTMLElement | null>(null);

	function rectOf(): DOMRect | null {
		return sheetEl?.closest('.page-sheet')?.getBoundingClientRect() ?? null;
	}

	function moveTo(box: Box) {
		if (!draft || !keepsEnough(box)) return;
		set({ ...draft, crop: box });
	}

	function take(e: PointerEvent, grip: Grip) {
		const rect = rectOf();
		if (!rect || !draft?.crop || e.button !== 0) return;
		e.preventDefault();
		e.stopPropagation();
		// The default focus is prevented with the text selection: the box is given the keyboard
		// here, so the arrows move what was just clicked.
		(e.currentTarget as HTMLElement).closest<HTMLElement>('.frame')?.focus({ preventScroll: true });
		held = {
			grip,
			from: draft.crop,
			start: pointIn(rect, e.clientX, e.clientY),
			id: e.pointerId
		};
		(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
	}

	function moveHeld(e: PointerEvent) {
		const rect = rectOf();
		if (!held || e.pointerId !== held.id || !rect) return;
		const now = pointIn(rect, e.clientX, e.clientY);
		moveTo(dragBox(held.from, held.grip, now.x - held.start.x, now.y - held.start.y));
	}

	function letGo(e: PointerEvent) {
		if (!held || e.pointerId !== held.id) return;
		held = null;
	}

	function onboxkey(e: KeyboardEvent) {
		if (e.altKey || e.ctrlKey || e.metaKey || !draft?.crop) return;
		const step = keyStep(e.key, e.shiftKey, 0.01);
		if (!step) return;
		e.preventDefault();
		e.stopPropagation();
		moveTo(dragBox(draft.crop, step.grip, step.dx, step.dy));
	}

	const pct = (v: number) => `${v * 100}%`;
	const GRIPS: Grip[] = ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w'];
	const kept = $derived(draft?.crop ?? { x: 0, y: 0, width: 1, height: 1 });
	const foldAt = $derived(draft?.fold === null || !draft ? null : kept.x + draft.fold * kept.width);
	const shift = isMac ? '⇧' : m.keys.shift;
</script>

{#snippet marks()}
	{#if draft}
		<div class="marks" bind:this={sheetEl}>
			{#if draft.crop}
				{const b = $derived(draft.crop)}
				<!-- What is cut off: greyed, still seen. -->
				<span class="cut" style:left="0" style:top="0" style:width="100%" style:height={pct(b.y)}
				></span>
				<span
					class="cut"
					style:left="0"
					style:top={pct(b.y + b.height)}
					style:width="100%"
					style:height={pct(1 - b.y - b.height)}
				></span>
				<span
					class="cut"
					style:left="0"
					style:top={pct(b.y)}
					style:width={pct(b.x)}
					style:height={pct(b.height)}
				></span>
				<span
					class="cut"
					style:left={pct(b.x + b.width)}
					style:top={pct(b.y)}
					style:width={pct(1 - b.x - b.width)}
					style:height={pct(b.height)}
				></span>
				<!-- An application: its arrow keys move the box, not a screen reader's cursor. -->
				<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
				<div
					class="frame"
					role="application"
					tabindex="0"
					aria-label={p.cropBox}
					aria-describedby="prepare-crop-hint"
					aria-roledescription={p.crop}
					style:left={pct(b.x)}
					style:top={pct(b.y)}
					style:width={pct(b.width)}
					style:height={pct(b.height)}
					onkeydown={onboxkey}
					onpointerdown={(e) => take(e, 'move')}
					onpointermove={moveHeld}
					onpointerup={letGo}
					onpointercancel={letGo}
				>
					{#each GRIPS as g (g)}
						<span
							class="grip {g}"
							aria-hidden="true"
							onpointerdown={(e) => take(e, g)}
							onpointermove={moveHeld}
							onpointerup={letGo}
							onpointercancel={letGo}
						></span>
					{/each}
				</div>
			{/if}
			{#if foldAt !== null}
				<span
					class="fold"
					aria-hidden="true"
					style:left={pct(foldAt)}
					style:top={pct(kept.y)}
					style:height={pct(kept.height)}
				></span>
			{/if}
		</div>
	{/if}
{/snippet}

<Dialog
	labelledby="prepare-title"
	size="wide"
	onescape={() => {
		if (!saving) onclose();
	}}
>
	<h2 id="prepare-title">{p.title(name)}</h2>
	<p class="muted caption">{p.what}</p>

	{#if count > 1}
		<div class="row">
			<button class="btn sm" disabled={page <= 1} onclick={() => (page -= 1)}>{p.previous}</button>
			<span class="mono caption" aria-live="polite">{p.pageOf(page, count)}</span>
			<button class="btn sm" disabled={page >= count} onclick={() => (page += 1)}>{p.next}</button>
		</div>
	{/if}

	<div class="desk">
		{#if opened && draft}
			<div
				class="photo"
				role="img"
				aria-label={p.picture(opened.view.page.file_name)}
				style:width="min(100%, calc(40vh * {aspect}))"
			>
				<PageImage preview={picture} rotation={rotationOf(draft)} overlay={marks} />
			</div>
		{:else if !error}
			<p class="muted">{m.common.loading}</p>
		{/if}
	</div>

	{#if draft}
		<div class="row">
			<button class="btn sm" onclick={() => set(turnDraft(draft, -1))}>{p.turnLeft}</button>
			<button class="btn sm" onclick={() => set(turnDraft(draft, 1))}>{p.turnRight}</button>
			<label class="inline">
				<input
					type="checkbox"
					checked={draft.crop !== null}
					onchange={(e) => set({ ...draft, crop: e.currentTarget.checked ? firstCrop() : null })}
				/>
				{p.crop}
			</label>
			<label class="inline">
				<input
					type="checkbox"
					checked={draft.fold !== null}
					onchange={(e) => set({ ...draft, fold: e.currentTarget.checked ? 0.5 : null })}
				/>
				{p.twoPages}
			</label>
			{#if draft.fold !== null}
				<label class="inline fold-control">
					{p.fold}
					<input
						type="range"
						min="5"
						max="95"
						step="0.5"
						value={draft.fold * 100}
						aria-valuetext={p.foldValue(Math.round(draft.fold * 100))}
						oninput={(e) =>
							set({ ...draft, fold: foldWithin(Number(e.currentTarget.value) / 100) })}
					/>
				</label>
			{/if}
			<button
				class="btn sm ghost"
				title={p.photographedHint}
				disabled={!opened || sameDraft(draft, photographed(opened.view.page.split_as_photographed))}
				onclick={() => opened && set(photographed(opened.view.page.split_as_photographed))}
			>
				{p.photographed}
			</button>
		</div>
		{#if draft.crop}<p class="muted caption" id="prepare-crop-hint">{p.cropHint(shift)}</p>{/if}
	{/if}

	{#if count > 1 && draft}
		<div class="row same">
			<label class="inline">
				<input type="checkbox" bind:checked={same} />
				{p.same}
			</label>
			<input
				type="number"
				min="1"
				max={count}
				aria-label={p.sameFirst}
				disabled={!same}
				bind:value={sameFrom}
			/>
			<span class="caption">{p.sameTo}</span>
			<input
				type="number"
				min="1"
				max={count}
				aria-label={p.sameLast}
				disabled={!same}
				bind:value={sameTo}
			/>
		</div>
		{#if same}
			<p class="muted caption" aria-live="polite">
				{#if !rangeOk}
					{p.sameOrder}
				{:else if shownAsPhotographed}
					{p.sameAsPhotographed(sameFrom, sameTo)}
				{:else}
					{p.sameHint(page, sameFrom, sameTo)}
				{/if}
			</p>
		{/if}
	{/if}

	{#if draft && lying.length > 0 && lying.length < others.length}
		<label class="inline">
			<input
				type="checkbox"
				bind:checked={() => sameFor === 'lying', (on) => (sameFor = on ? 'lying' : null)}
			/>
			{p.sameLying(lying.length)}
		</label>
	{/if}
	{#if others.length > 0 && draft}
		<label class="inline">
			<input
				type="checkbox"
				bind:checked={() => sameFor === 'others', (on) => (sameFor = on ? 'others' : null)}
			/>
			{p.sameOthers(others.length)}
		</label>
	{/if}
	{#if alike.length > 0 && draft}
		<p class="muted caption" aria-live="polite">
			{shownAsPhotographed
				? p.sameOthersPhotographed(alike.length)
				: p.sameOthersHint(alike.length)}
			{#if lying.length > 0 && draft.turns % 2 === 1}{p.sameLyingHint(alike.length)}{/if}
		</p>
	{/if}

	{#if error}<p class="chip danger" role="alert">{error}</p>{/if}
	<p class="muted caption">{p.kept}</p>

	<div class="actions end">
		<button class="btn" disabled={saving} onclick={onclose}>{m.common.cancel}</button>
		<button class="btn primary" disabled={!canKeep} onclick={keep}>{p.keep}</button>
	</div>
</Dialog>

<style>
	h2 {
		margin: 0;
		font-size: var(--type-lg);
	}
	p {
		margin: 0;
	}
	/* The photograph on the review's lightbox, dark in both themes. */
	.desk {
		display: grid;
		place-items: center;
		min-height: 12rem;
		padding: var(--space-3);
		border-radius: var(--radius-card);
		background: var(--stage);
		color: var(--on-stage-muted);
	}
	.photo {
		max-width: 100%;
	}
	.fold-control input {
		width: 10rem;
	}
	.same input[type='number'] {
		width: 5rem;
	}
	.marks {
		position: absolute;
		inset: 0;
	}
	/* What is cut off: shaded, never hidden. */
	.cut {
		position: absolute;
		background: rgba(20, 20, 20, 0.55);
		pointer-events: none;
	}
	.frame {
		position: absolute;
		box-sizing: border-box;
		border: 2px solid var(--hand-on-page);
		cursor: move;
		touch-action: none;
	}
	.frame:focus-visible {
		outline: 2px solid var(--on-marker);
		outline-offset: 3px;
	}
	.fold {
		position: absolute;
		width: 0;
		border-left: 2px dashed var(--hand-on-page);
		transform: translateX(-1px);
		pointer-events: none;
	}
	.grip {
		position: absolute;
		width: 24px;
		height: 24px;
		margin: -12px 0 0 -12px;
		touch-action: none;
	}
	.grip::after {
		content: '';
		position: absolute;
		inset: 7px;
		border: 2px solid var(--hand-on-page);
		border-radius: 2px;
		background: white;
	}
	.nw {
		left: 0;
		top: 0;
		cursor: nwse-resize;
	}
	.n {
		left: 50%;
		top: 0;
		cursor: ns-resize;
	}
	.ne {
		left: 100%;
		top: 0;
		cursor: nesw-resize;
	}
	.e {
		left: 100%;
		top: 50%;
		cursor: ew-resize;
	}
	.se {
		left: 100%;
		top: 100%;
		cursor: nwse-resize;
	}
	.s {
		left: 50%;
		top: 100%;
		cursor: ns-resize;
	}
	.sw {
		left: 0;
		top: 100%;
		cursor: nesw-resize;
	}
	.w {
		left: 0;
		top: 50%;
		cursor: ew-resize;
	}
	/* A contrast theme: the box and the fold in the system's highlight, what is cut off hatched
	   so it is told by its pattern, not a shade alone. */
	@media (forced-colors: active) {
		.frame,
		.fold {
			border-color: Highlight;
		}
		.cut {
			forced-color-adjust: none;
			background: repeating-linear-gradient(45deg, Canvas 0 4px, CanvasText 4px 6px);
			opacity: 0.6;
		}
		.grip::after {
			border-color: Highlight;
			background: Canvas;
		}
	}
</style>
