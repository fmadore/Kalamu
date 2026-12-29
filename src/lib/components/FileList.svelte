<script lang="ts">
	// The files of a new job, with each file's input checks and the fixes they offer. A folder may
	// give thousands: the first are drawn, then more on asking, with every file further down that
	// has something to say (#584).
	import { tick } from 'svelte';
	import FilePages from './FilePages.svelte';
	import FileTips from './FileTips.svelte';
	import Icon from './Icon.svelte';
	import MoreRows from './MoreRows.svelte';
	import PagePrepare from './PagePrepare.svelte';
	import PhotoNotice from './PhotoNotice.svelte';
	import type { InspectedFile } from '#lib/bindings/InspectedFile.js';
	import type { InputWarning } from '#lib/bindings/InputWarning.js';
	import type { PreparedPage } from '#lib/bindings/PreparedPage.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import type { Task } from '#lib/bindings/Task.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { countsBySource, duration, recounted, warningText } from '#lib/fileNotes.js';
	import type { RecordingPieces } from '#lib/bindings/RecordingPieces.js';
	import { rulesFor } from '#lib/newJob.js';
	import { hasSomePages, type JobPages } from '#lib/newJobPages.svelte.js';
	import type { JobPhotos } from '#lib/newJobPhotos.svelte.js';
	import { pagesWords } from '#lib/pageRanges.js';
	import { drawnWith, Paging } from '#lib/paging.svelte.js';
	import { baseName } from '#lib/paths.js';
	import { preparable, preparedPageNumbers, preparedPages } from '#lib/prepare.js';
	import { app } from '#lib/state.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { pickFiles, pickFolder } from '#lib/dialogs.js';
	import { api } from '#lib/tauri.js';

	let {
		files = $bindable(),
		task,
		inspecting,
		onadd,
		photos = null,
		looking = false,
		pages = null,
		paged = new Set(),
		bibliography = false,
		onleaveout,
		onlibrary,
		onimport,
		onextracttext,
		recordings = []
	}: {
		files: InspectedFile[];
		task: Task;
		inspecting: boolean;
		onadd: (paths: string[]) => void | Promise<void>;
		/** The photographs checked against each other: retakes of one page, blurred photos. */
		photos?: JobPhotos | null;
		/** The pages of the other files are being looked at for those lying on their side. */
		looking?: boolean;
		/** The pages chosen in the files, and those of their bibliographies looked for. */
		pages?: JobPages | null;
		/** The sources some pages of which can be read and not others, by their ids. */
		paged?: ReadonlySet<string>;
		/** The job reads the works publications cite. */
		bibliography?: boolean;
		/** Takes a photograph out of this job's list; what puts it back. */
		onleaveout?: (sourceId: string) => (() => void) | null;
		/** Opens *Add from a digital library (IIIF)*, beside the other ways of adding sources,
		 * for a task that reads documents of pages; absent, the button is not offered. */
		onlibrary?: () => void;
		/** Opens *Import a transcript* (#674), for recordings; absent, the button is not offered. */
		onimport?: () => void;
		/** Switches to *Extract text* when a PDF's text layer cannot be read (#480). */
		onextracttext?: () => void;
		/** Each recording's pieces with the models chosen, from the estimate: a long
		 * recording's note counts them, not the twenty minutes assumed when it was added. */
		recordings?: RecordingPieces[];
	} = $props();

	const m = messages();
	const counts = $derived(countsBySource(recordings));
	/** The check at work on the files listed, in words; empty when none is. */
	const checking = $derived.by(() => {
		if (inspecting) return '';
		if (photos?.checking) return m.warning.photos.checking;
		return looking ? m.warning.sidewaysChecking : '';
	});

	const shownName = (file: InspectedFile) =>
		file.source?.derived_from ? file.source.file_name : baseName(file.path);
	const present = $derived(new Set(files.flatMap((f) => (f.source ? [f.source.id] : []))));
	const nameOf = (sourceId: string) => {
		const file = files.find((f) => f.source?.id === sourceId);
		return file ? shownName(file) : '';
	};

	let list = $state<HTMLUListElement>();
	const paging = new Paging();
	/** Whether something is said of a file: it cannot be read, a check found something, its pages
	 * were turned or cropped, or no bibliography was found in it. */
	const noted = (file: InspectedFile) =>
		file.error !== null ||
		preparedPages(file.source) > 0 ||
		(!!file.source && !!pages && notFound(file.source) !== null) ||
		(file.warnings.length > 0 && shownWarnings(file).length > 0) ||
		(!!file.source && !!photos?.warningsFor(file.source.id, present).length);
	/** The files drawn: the first ones, then those further down with something said of them, so
	 * that a file that cannot be read, which the job leaves out, is never left out unseen. */
	const drawn = $derived(drawnWith(files, paging.limit, noted));

	/** Puts the focus on the row of the photograph `sourceId`, once the list is drawn again: on
	 * the one drawn before it, where nothing is said of a photograph so far down any more. */
	async function focusRow(sourceId: string) {
		await tick();
		const at = files.findIndex((f) => f.source?.id === sourceId);
		const row = drawn.findLast((d) => d.at <= at);
		list
			?.querySelector<HTMLButtonElement>(`li[data-row="${row?.at}"] button[data-remove]`)
			?.focus();
	}

	/** Leaves a photograph out of this job's list, the toast offering to put it back. The focus
	 * goes to the photograph kept, or the one after it. */
	function leaveOut(sourceId: string, focusAfter: string | null) {
		const name = nameOf(sourceId);
		const at = files.findIndex((f) => f.source?.id === sourceId);
		const undo = onleaveout?.(sourceId);
		if (!undo) return;
		const next = focusAfter ?? files[Math.min(at, files.length - 1)]?.source?.id ?? null;
		if (next) void focusRow(next);
		toast(m.warning.photos.leftOut(name), {
			action: {
				label: m.common.undo,
				run: () => {
					undo();
					void focusRow(sourceId);
				}
			}
		});
	}

	function setSplit(index: number, split: boolean) {
		const source = files[index].source;
		if (source) source.split_spreads = split;
	}

	/** The warnings that matter to the task, as the engine says: double pages only where they
	 * are split; a text layer only where it is not what the task reads, and pages lying on their
	 * side only where they are looked at, not their text layer. The engine checks a page
	 * turned or cropped as it will be read (#53), and a spread among such pages is shown apart:
	 * its preparation, not *Split double pages*, decides whether it is read as two. What a word
	 * processor's file holds beside its words is said after its name: nothing is wrong with it. */
	function shownWarnings(file: (typeof files)[number]): InputWarning[] {
		const rule = rulesFor(app.rules, task);
		const prepared = preparedPageNumbers(file.source);
		return recounted(file, counts).warnings.flatMap((w): InputWarning[] => {
			if (w.kind === 'double_page_spread') {
				if (!rule.splits_spreads) return [];
				const plain = w.pages.filter((p) => !prepared.has(p));
				const done = w.pages.filter((p) => prepared.has(p));
				return [plain, done].filter((pages) => pages.length > 0).map((pages) => ({ ...w, pages }));
			}
			if (w.kind === 'has_text_layer' && rule.reads_text_layer) return [];
			if (w.kind === 'unreadable_text_layer' && !rule.reads_text_layer) return [];
			if (w.kind === 'sideways' && rule.reads_text_layer) return [];
			if (w.kind === 'only_words') return [];
			return [w];
		});
	}

	/** Whether some pages of a file can be chosen here: a text's only for a bibliography, which
	 * can be looked for in it. */
	const choosable = (source: SourceFile) =>
		pages !== null &&
		paged.has(source.id) &&
		hasSomePages(source) &&
		(source.kind !== 'text' || bibliography);

	/** The file whose pages are being chosen, by its source's id. */
	let choosing = $state<string | null>(null);

	/** Closes *Choose pages…* and gives the focus back to its button, as `closePrepare` does. */
	async function closePages(sourceId: string) {
		choosing = null;
		await tick();
		const opened = `li[data-source="${sourceId}"] button[data-pages]`;
		list?.querySelector<HTMLButtonElement>(opened)?.focus();
	}

	/** What to say under a file looked in for its bibliography, when none was found in it. */
	function notFound(source: SourceFile): string | null {
		const looked = bibliography && paged.has(source.id) ? pages?.found.get(source.id) : undefined;
		if (!looked || source.chosen_pages?.length) return null;
		if ('failed' in looked) return describeError(looked.failed, m);
		if (looked.pages.length > 0) return null;
		return looked.without_text ? m.newJob.choosePages.noText : m.newJob.choosePages.none;
	}

	/** The file whose pages are being turned or cropped (#53), by its source's id. */
	let preparing = $state<string | null>(null);
	const preparingFile = $derived(files.find((f) => f.source?.id === preparing) ?? null);

	/** Whether every page of a photo lies on its side, for them to be turned together. */
	const onItsSide = (file: InspectedFile) =>
		preparable(file.source) &&
		file.warnings.some(
			(w) => w.kind === 'sideways' && w.pages.length === (file.source?.page_count ?? 1)
		);

	/** Closes *Turn or crop…* and gives the focus back to the button that opened it. Done here,
	 * not left to the dialog: WebKit, as Safari on a Mac, does not focus a button that is
	 * clicked, so the dialog would have nothing to give the focus back to. */
	async function closePrepare(sourceId: string) {
		preparing = null;
		await tick();
		const opened = `li[data-source="${sourceId}"] .prepare`;
		const button = list?.querySelector<HTMLButtonElement>(opened);
		if (button) button.focus();
		else await focusRow(sourceId);
	}

	/** Puts the preparations now kept on the file's source, so its row and the estimate say
	 * them; the job reads them again from the database when it is made. */
	function setPrepared(sourceId: string, kept: PreparedPage[]) {
		const file = files.find((f) => f.source?.id === sourceId);
		const source = file?.source;
		if (!file || !source) return;
		source.prepared = kept;
		// The checks made again on the pages as now prepared (#53), so a warning follows what was
		// kept or put back. A check that fails leaves the warnings as they were.
		void api
			.sourceWarnings($state.snapshot(source))
			.then((warnings) => {
				if (file.source?.id === sourceId) file.warnings = warnings;
			})
			.catch(() => {});
	}

	function setEvenOut(index: number, on: boolean) {
		const source = files[index].source;
		if (source) source.even_out_volume = on;
	}
</script>

<section class="step block" aria-labelledby="files-title">
	<div class="head">
		<h2 id="files-title">{m.newJob.filesTitle}</h2>
		{#if files.length > 0}
			<!-- The messages occupy one slot so a check that starts late cannot move the
			     page order list under the pointer during a drag. -->
			<span class="hint file-status">
				<span class={{ inactive: checking }}>{m.newJob.dropHint}</span>
				<span class="inactive" aria-hidden="true">{m.warning.photos.checking}</span>
				<span class="inactive" aria-hidden="true">{m.warning.sidewaysChecking}</span>
				<span role="status">{checking}</span>
			</span>
		{/if}
		<div class="actions file-actions">
			<button class="btn sm" onclick={async () => onadd(await pickFiles(task))}>
				<Icon name="plus" size={14} />{m.newJob.addFiles}
			</button>
			<button
				class="btn sm"
				onclick={async () => {
					const folder = await pickFolder();
					if (folder) await onadd([folder]);
				}}
			>
				<Icon name="folder" size={14} />{m.newJob.addFolder}
			</button>
			{#if onlibrary}
				<button class="btn sm" title={m.library.openHint} onclick={onlibrary}>
					<Icon name="link" size={14} />{m.library.open}
				</button>
			{/if}
			{#if onimport}
				<button class="btn sm" title={m.transcripts.openHint} onclick={onimport}>
					<Icon name="imported" size={14} />{m.transcripts.open}
				</button>
			{/if}
		</div>
	</div>
	{#if inspecting}
		<p class="hint">{m.newJob.inspecting}</p>
	{/if}
	{#if files.length === 0 && !inspecting}
		<div class="empty">
			<p class="empty-title">{m.newJob.noFiles}</p>
			<p class="hint">{m.newJob.dropHint}</p>
		</div>
	{:else if files.length > 0}
		<ul class="files" bind:this={list}>
			{#each drawn as { row: file, at } (file.source?.id ?? file.path)}
				<!-- Frozen text and an item's pages are named after their document, not the stored copy. -->
				{const fileName = $derived(
					file.source?.derived_from ? file.source.file_name : baseName(file.path)
				)}
				{const warnings = $derived(shownWarnings(file))}
				{const beside = $derived(file.warnings.find((w) => w.kind === 'only_words'))}
				{const prepared = $derived(preparedPageNumbers(file.source))}
				{const photoWarnings = $derived(
					photos && file.source ? photos.warningsFor(file.source.id, present) : []
				)}
				<li
					class={{ warned: warnings.length > 0 || photoWarnings.length > 0, failed: !!file.error }}
					data-source={file.source?.id}
					data-row={at}
				>
					<div class="file">
						<span class="file-name mono">{fileName}</span>
						<div class="file-controls">
							<span class="meta mono">
								{#if file.source?.derived_from}{file.source.derived_from.unit
										? m.newJob.itemPages
										: m.newJob.frozenText}{/if}
								{#if file.source}{pagesWords(
										paged.has(file.source.id)
											? file.source
											: { ...file.source, chosen_pages: undefined },
										m
									)}{/if}
								{#if file.source?.duration_ms}{duration(Number(file.source.duration_ms), m)}{/if}
								{#if beside}{warningText(beside, m)}{/if}
								{#if preparedPages(file.source)}<span class="prepared">
										{m.prepare.prepared(preparedPages(file.source))}
									</span>{/if}
							</span>
							{#if file.source && choosable(file.source)}
								{const id = $derived(file.source.id)}
								<button
									class="btn sm prepare"
									data-pages
									aria-expanded={choosing === id}
									title={m.newJob.choosePages.openHint}
									aria-label="{m.newJob.choosePages.open} {fileName}"
									onclick={() => (choosing = choosing === id ? null : id)}
								>
									<Icon name="file" size={14} />{m.newJob.choosePages.open}
								</button>
							{/if}
							{#if file.source && preparable(file.source)}
								{const id = $derived(file.source.id)}
								<button
									class="btn sm prepare"
									title={m.prepare.openHint}
									aria-label="{m.prepare.open} {fileName}"
									onclick={() => (preparing = id)}
								>
									<Icon name="crop" size={14} />{m.prepare.open}
								</button>
							{/if}
							<button
								class="btn sm icon ghost"
								data-remove
								aria-label="{m.newJob.remove} {fileName}"
								title={m.newJob.remove}
								onclick={() => (files = files.filter((_, j) => j !== at))}
							>
								<Icon name="close" size={14} />
							</button>
						</div>
					</div>
					{#if file.error}
						<p class="problem danger">{describeError(file.error, m)}</p>
					{/if}
					{#if file.source && pages}
						{const id = $derived(file.source.id)}
						{const missed = $derived(notFound(file.source))}
						{#if missed}<p class="missed">{missed}</p>{/if}
						{#if choosing === id && choosable(file.source)}
							<FilePages
								source={file.source}
								name={fileName}
								{pages}
								{bibliography}
								onclose={() => closePages(id)}
							/>
						{/if}
					{/if}
					{#each warnings as w (w.kind + ('pages' in w ? w.pages.join() : ''))}
						<div class="problem">
							<span>
								{warningText(w, m, undefined, prepared)}
								{#if w.kind === 'sideways'}
									{preparable(file.source) ? m.warning.sidewaysTurn : m.warning.sidewaysPdf}
								{/if}
							</span>
							{#if w.kind === 'double_page_spread' && file.source && !w.pages.every( (p) => prepared.has(p) )}
								<label class="inline">
									<input
										type="checkbox"
										checked={file.source.split_spreads}
										onchange={(e) => setSplit(at, e.currentTarget.checked)}
									/>
									{m.newJob.splitSpreads}
								</label>
							{/if}
							{#if w.kind === 'quiet_recording' && file.source}
								<label class="inline">
									<input
										type="checkbox"
										checked={file.source.even_out_volume}
										onchange={(e) => setEvenOut(at, e.currentTarget.checked)}
									/>
									{m.newJob.evenOut}
								</label>
							{/if}
							{#if w.kind === 'unreadable_text_layer' && onextracttext}
								<button type="button" class="btn sm" onclick={onextracttext}>
									{m.warning.useExtractText}
								</button>
							{/if}
						</div>
					{/each}
					{#if photos && file.source}
						{const here = $derived(file.source.id)}
						{#each photoWarnings as w (w.kind + (w.kind === 'same_page' ? w.other : ''))}
							<PhotoNotice
								warning={w}
								{nameOf}
								viewOf={(id) => photos.view(id)}
								onleaveout={(id) =>
									leaveOut(id, w.kind === 'same_page' ? (id === here ? w.other : here) : null)}
								onkeep={() => {
									photos.keep(w);
									void focusRow(here);
								}}
							/>
						{/each}
					{/if}
				</li>
			{/each}
		</ul>
		<MoreRows {paging} total={files.length} shown={drawn.length} table={list} />
	{/if}
	{#if preparingFile?.source}
		{const source = $derived(preparingFile.source)}
		{const name = $derived(source.derived_from ? source.file_name : baseName(preparingFile.path))}
		<PagePrepare
			{source}
			{name}
			others={files
				.map((f) => f.source)
				.filter((s): s is SourceFile => preparable(s) && s?.id !== source.id)}
			lying={onItsSide(preparingFile)
				? files.flatMap((f) =>
						f.source && f.source.id !== source.id && onItsSide(f) ? [f.source] : []
					)
				: []}
			onclose={() => closePrepare(source.id)}
			onkept={(kept, othersChanged, undo) => {
				for (const k of kept) setPrepared(k.source, k.prepared);
				const said = othersChanged
					? m.prepare.savedOthers(name, othersChanged)
					: m.prepare.saved(name);
				toast(said, {
					action: {
						label: m.common.undo,
						run: () =>
							void undo().then((back) => {
								for (const k of back) setPrepared(k.source, k.prepared);
							})
					}
				});
			}}
		/>
	{/if}
	<FileTips {task} {bibliography} />
</section>

<style>
	.head h2 {
		flex: 1 1 auto;
	}
	.file-status {
		display: grid;
	}
	.file-status > span {
		grid-area: 1 / 1;
	}
	.inactive {
		visibility: hidden;
	}
	/* The files as a table: name, size, remove; a check's fix right under its file. */
	.files {
		list-style: none;
		padding: 0;
		margin: 0;
		border: 1px solid var(--line);
		border-radius: var(--radius-card);
		overflow: hidden;
	}
	.files li {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-2) var(--space-2) var(--space-4);
		border-top: 1px solid var(--line-soft);
	}
	.files li:first-child {
		border-top: 0;
	}
	.file {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-2) var(--space-3);
	}
	/* Keep the file name at a readable width: when page counts, preparation notes and
	   *Turn or crop…* do not fit beside it, the controls wrap cleanly onto a second line. */
	.file-name {
		flex: 1 1 min(12rem, 100%);
		min-width: 0;
		overflow-wrap: anywhere;
		color: var(--text-bright);
	}
	.file-controls {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: var(--space-2) var(--space-3);
		margin-inline-start: auto;
		max-width: 100%;
	}
	.file-name::before {
		content: '';
		display: inline-block;
		width: 6px;
		height: 6px;
		margin-right: var(--space-3);
		border-radius: 3px;
		background: var(--ok);
		vertical-align: middle;
	}
	.warned .file-name::before {
		background: var(--warn);
	}
	.failed .file-name::before {
		background: var(--danger);
	}
	.meta {
		font-size: var(--type-xs);
		color: var(--text-secondary);
	}
	.meta .prepared {
		margin-left: var(--space-2);
	}
	/* Outlined, with its icon, so it reads as a control and not as loose text beside the
	   page count; set apart from the remove ✕, the row's only ghost control (#394). */
	.prepare {
		white-space: nowrap;
		margin-inline-end: var(--space-2);
	}
	.problem {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2) var(--space-4);
		align-items: center;
		justify-content: space-between;
		margin: 0 var(--space-2) var(--space-1) 1.125rem;
		padding: var(--space-2) var(--space-3);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		color: var(--warn-text);
		font-size: var(--type-xs);
	}
	.problem.danger {
		background: var(--danger-wash);
		color: var(--danger-text);
	}
	.empty {
		display: grid;
		gap: var(--space-1);
		padding: var(--space-4);
		text-align: center;
		border: 1px dashed var(--line-strong);
		border-radius: var(--radius-card);
		color: var(--text-muted);
		font-size: var(--type-sm);
	}
	.empty-title {
		color: var(--text-secondary);
		font-weight: 500;
	}
	@media (max-width: 520px) {
		.file-actions .btn {
			white-space: normal;
			text-align: left;
			height: auto;
			padding-block: var(--space-1);
		}
	}
	.inline {
		white-space: nowrap;
		font-size: inherit;
		font-weight: 500;
	}
	/* Nothing is wrong with the file: every page of it is read. */
	.missed {
		margin: 0 var(--space-2) var(--space-1) 1.125rem;
		font-size: var(--type-xs);
		color: var(--text-secondary);
	}
	/* A contrast theme repaints the dot's colour away; the file's problem is said under it. */
	@media (forced-colors: active) {
		.file-name::before {
			forced-color-adjust: none;
			background: CanvasText;
		}
	}
</style>
