<script lang="ts">
	// A project's documents, found and sorted, each with its collections and what has been read
	// from it. Selected documents can be grouped, ungrouped, removed, or sent to New job, whose
	// job is then tied to them (`DocumentSelectionBar`). When an analysis has answered a choice
	// (whether a document speaks of the researcher's question), the table can be filtered by its
	// answer and that analysis exported as one table; while it is, each document's row is followed
	// by one that shows the answer, its reason and its passages across the row's width, from under
	// the title, with Keep and Set aside (`DocumentAnswer`). A question asked of the documents is
	// asked again of those added since (`AskAgain`).
	import { tick } from 'svelte';
	import AnswerFilter from './AnswerFilter.svelte';
	import AskAgain from './AskAgain.svelte';
	import DocumentAnswer from './DocumentAnswer.svelte';
	import DocumentMenu from './DocumentMenu.svelte';
	import DocumentSelectionBar from './DocumentSelectionBar.svelte';
	import Icon from './Icon.svelte';
	import MoreRows from './MoreRows.svelte';
	import type { ChoiceAnswers } from '#lib/bindings/ChoiceAnswers.js';
	import type { CollectionView } from '#lib/bindings/CollectionView.js';
	import type { DocumentRow } from '#lib/bindings/DocumentRow.js';
	import type { TagDecision } from '#lib/bindings/TagDecision.js';
	import type { TagView } from '#lib/bindings/TagView.js';
	import { Action } from '#lib/action.svelte.js';
	import { ask } from '#lib/dialogs.js';
	import {
		DocumentMenuController,
		focusAfterDocumentRemoval,
		type OpenDocumentMenu
	} from '#lib/documentMenu.svelte.js';
	import { formatDate, formatDateTime, listNames, messages } from '#lib/i18n/index.js';
	import { Paging, rowIndex } from '#lib/paging.svelte.js';
	import {
		shownDocuments,
		readDocumentTableView,
		sortDocuments,
		type DocumentSort
	} from '#lib/projects.js';
	import { answeredDocuments, rowAnswers } from '#lib/screening.js';
	import { Selection } from '#lib/selection.svelte.js';
	import { forgetDocuments, go } from '#lib/nav.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { keepFor, recallFor } from '#lib/stored.js';
	import { api } from '#lib/tauri.js';

	let {
		projectId,
		projectName,
		rows,
		collections,
		tags,
		choices = [],
		collectionId,
		onchange,
		onerror
	}: {
		projectId: string;
		projectName: string;
		rows: DocumentRow[];
		collections: CollectionView[];
		tags: TagView[];
		/** The choices the project's analyses answered, to filter by. */
		choices?: ChoiceAnswers[];
		collectionId?: string;
		onchange: () => Promise<void>;
		onerror: (message: string) => void;
	} = $props();
	const m = messages();

	// The sort and the tag filtered on as the project's table was left, remembered on this
	// computer for the projects opened last.
	const VIEW_KEY = 'kalamu.project.table';
	// svelte-ignore state_referenced_locally
	const left = recallFor(VIEW_KEY, projectId, readDocumentTableView);
	let query = $state('');
	let sort = $state<DocumentSort>(left?.sort ?? 'title');
	const selection = new Selection();
	/** A change to the documents chosen: the choice is cleared and the project read again. */
	const action = new Action({
		after: async () => {
			selection.clear();
			await onchange();
			await tick();
			if (!document.activeElement || document.activeElement === document.body) {
				(selectAll ?? searchInput)?.focus({ preventScroll: true });
			}
		},
		report: (message) => onerror(message)
	});
	/** A decision given from a row: the project read again, the choice of documents kept. */
	const deciding = new Action({ report: (message) => onerror(message) });
	let tag = $state(left?.tag ?? '');
	/** The answer filtered on, as `answerKey` names it; empty for none. */
	let answer = $state('');
	$effect(() => keepFor(VIEW_KEY, projectId, { sort, tag }, 100));
	/** The new name typed for the tag filtered on, while renaming it. */
	let renaming = $state<string | null>(null);

	// A tag no document carries any longer stops filtering; so does an answer no longer given.
	const filterTag = $derived(tags.some((t) => t.name === tag) ? tag : '');
	const answered = $derived(answeredDocuments(choices, answer));
	const filterAnswer = $derived(answered ? answer : '');
	const rowAnswered = $derived(rowAnswers(choices, filterAnswer));
	const shown = $derived(
		sortDocuments(
			shownDocuments(rows, collectionId, query, filterTag).filter(
				(r) => !answered || answered.has(r.document.id)
			),
			sort
		)
	);
	// A long list is drawn a page at a time, from its first page again when filtered or sorted.
	const paging = new Paging();
	const drawn = $derived(paging.of(shown));
	let table = $state<HTMLTableElement | null>(null);
	let searchInput = $state<HTMLInputElement | null>(null);
	let selectAll = $state<HTMLInputElement | null>(null);
	$effect(() => {
		void [query, filterTag, filterAnswer, sort, collectionId];
		paging.reset();
	});
	const hasFilters = $derived(query.trim().length > 0 || filterTag !== '' || filterAnswer !== '');
	const chosen = $derived(selection.of(shown, (r) => r.document.id));
	const allChosen = $derived(shown.length > 0 && chosen.length === shown.length);
	const names = $derived(new Map(collections.map((c) => [c.collection.id, c.collection.name])));
	/** The width the table has, which is that of the filters above it, not the window's: beside the
	 *  sidebar and the project's list, a window of 1000 px leaves it 440. Under 704 px it hides the
	 *  Kind and Added columns (the `narrow` style), and the answer's cell spans the three shown
	 *  after the check box's, not five, which would add two empty columns to the table. */
	let width = $state(0);
	const narrow = $derived(width > 0 && width < 704);
	/** Where each document's row stands among the table's rows (`aria-rowindex`), the row of its
	 *  answer counted after it, and how many rows the table holds, whether drawn yet or not. */
	const places = $derived.by(() => {
		const at: number[] = [];
		let next = rowIndex(0);
		for (const r of shown) {
			at.push(next);
			next += rowAnswered?.has(r.document.id) ? 2 : 1;
		}
		return { at, count: next - 1 };
	});

	/** Renames the tag filtered on across the project, and keeps filtering on it. */
	async function renameTag(e: SubmitEvent) {
		e.preventDefault();
		const from = filterTag;
		const to = renaming?.trim() ?? '';
		renaming = null;
		if (!from || !to || to === from) return;
		await action.run(
			() => api.renameTag(projectId, from, to),
			async (renamed) => {
				tag = renamed.name;
				await onchange();
				toast(m.projects.tagRenamed(renamed.changed));
			}
		);
	}

	/** Keep or Set aside one document from its row, in whatever language its decision was given
	 *  (Rust reads and gives it): the same again takes it off; the other, or either on a
	 *  conflict, leaves one decision tag. */
	async function decide(id: string, decision: TagDecision | null, keep: boolean) {
		const again = decision === (keep ? 'keep' : 'set_aside');
		await deciding.run(
			() =>
				api.decideDocuments(
					projectId,
					[id],
					again ? 'clear' : keep ? 'keep' : 'set_aside',
					m.locale.tag
				),
			async (decided) => {
				await onchange();
				toast(
					decided.given
						? m.screening.decided(decided.given, 1)
						: m.screening.decisionTakenOff(listNames(decided.taken_off))
				);
			}
		);
	}

	function clearFilters() {
		query = '';
		tag = '';
		answer = '';
		renaming = null;
		searchInput?.focus({ preventScroll: true });
	}

	function clearSelection() {
		selection.clear();
		selectAll?.focus({ preventScroll: true });
	}

	/** Toggles a row's selection; on the first selection (when the selection bar mounts above the
	 *  table), keeps its row in view so it is not pushed past the viewport, falling back to the
	 *  checkbox when the row is taller than the available viewport. */
	async function toggleRow(id: string, target: HTMLInputElement) {
		const wasEmpty = chosen.length === 0;
		selection.toggle(id);
		if (!wasEmpty || !selection.has(id)) return;
		await tick();
		if (!target.isConnected) return;
		const row = target.closest('tr');
		const scroller = target.closest('main');
		const viewport =
			scroller && scroller.clientHeight > 0 ? scroller.clientHeight : window.innerHeight;
		const bar = table?.parentElement?.querySelector<HTMLElement>('.selection-bar');
		const stickyHeight =
			bar && getComputedStyle(bar).position === 'sticky' ? bar.getBoundingClientRect().height : 0;
		const available = viewport - stickyHeight;
		const scrollTarget = row && row.getBoundingClientRect().height <= available ? row : target;
		scrollTarget.scrollIntoView({ block: 'nearest', inline: 'nearest' });
	}

	function open(id: string) {
		go({ name: 'projects', projectId, collectionId, documentId: id });
	}

	const rowMenu = new DocumentMenuController();

	/** Removes only the document named by the row menu, keeping any other ticked boxes intact
	 * (including those hidden by filters), then moves focus to a neighbouring row or remaining
	 * control. */
	async function removeDocument(at: OpenDocumentMenu) {
		if (action.busy) return;
		const doc = at.row.document;
		if (at.opener?.isConnected) at.opener.focus({ preventScroll: true });
		if (!(await ask(m.projects.removeDocumentConfirm(doc.title)))) {
			if (at.opener?.isConnected) at.opener.focus({ preventScroll: true });
			return;
		}
		const removedIndex = drawn.findIndex((r) => r.document.id === doc.id);
		const main = table?.closest('main') ?? null;
		await action.run(
			() => api.deleteDocuments(projectId, [doc.id]),
			async () => {
				forgetDocuments(projectId, [doc.id]);
				if (selection.has(doc.id)) selection.toggle(doc.id);
				await onchange();
				await tick();
				if (searchInput?.isConnected) selection.prune(rows.map((r) => r.document.id));
				focusAfterDocumentRemoval({
					table,
					rowCount: table?.isConnected ? drawn.length : 0,
					removedIndex,
					openerKind: at.openerKind,
					searchInput,
					main
				});
			}
		);
	}
</script>

{#key rowMenu.current}
	{#if rowMenu.current}
		{const at = $derived(rowMenu.current)}
		<DocumentMenu
			{projectId}
			{projectName}
			{collectionId}
			row={at.row}
			x={at.x}
			y={at.y}
			onremove={() => void removeDocument(at)}
			onclose={() => rowMenu.close(at)}
		/>
	{/if}
{/key}

{#if rows.length === 0}
	<p class="muted">{m.projects.noDocuments}</p>
{:else}
	<div class="table-filters" bind:clientWidth={width}>
		<label class="table-search">
			<Icon name="search" size={14} />
			<input
				bind:this={searchInput}
				type="text"
				bind:value={query}
				data-find
				placeholder={m.projects.search}
				aria-label={m.projects.search}
			/>
		</label>
		{#if tags.length > 0}
			<select bind:value={() => filterTag, (v) => (tag = v)} aria-label={m.projects.tagFilter}>
				<option value="">{m.projects.anyTag}</option>
				{#each tags as t (t.name)}
					<option value={t.name}>{m.projects.tagCount(t.name, t.documents)}</option>
				{/each}
			</select>
			{#if filterTag && renaming !== null}
				<form class="rename-tag" onsubmit={renameTag}>
					<!-- svelte-ignore a11y_autofocus -->
					<input
						type="text"
						bind:value={renaming}
						aria-label={m.projects.renameTagTo(filterTag)}
						placeholder={m.projects.renameTagTo(filterTag)}
						autofocus
						onkeydown={(e) => e.key === 'Escape' && (renaming = null)}
					/>
					<button class="btn sm" disabled={!renaming.trim()}>{m.projects.renameTag}</button>
				</form>
			{:else if filterTag}
				<button type="button" class="btn ghost sm" onclick={() => (renaming = filterTag)}>
					<Icon name="edit" size={14} />{m.projects.renameTag}
				</button>
			{/if}
		{/if}
		<AnswerFilter
			{projectId}
			{projectName}
			{choices}
			value={filterAnswer}
			{action}
			onpick={(v) => (answer = v)}
		/>
		<label class="sort">
			<span>{m.projects.sortBy}</span>
			<select bind:value={sort}>
				<option value="title">{m.projects.sortTitle}</option>
				<option value="added">{m.projects.sortAdded}</option>
				<option value="run">{m.projects.sortRun}</option>
			</select>
		</label>
		{#if hasFilters}
			<button type="button" class="btn ghost sm" onclick={clearFilters}>
				{m.projects.clearDocumentFilters}
			</button>
		{/if}
	</div>

	<AskAgain project={{ id: projectId, name: projectName, collectionId }} {choices} />

	{#if chosen.length > 0}
		<DocumentSelectionBar
			{projectId}
			{projectName}
			{collectionId}
			{collections}
			{tags}
			{chosen}
			{action}
			deciding={!!filterAnswer}
			onclear={clearSelection}
			{onchange}
		/>
	{/if}

	{#if shown.length === 0}
		<p class="muted">{m.projects.noMatch}</p>
	{:else}
		<table class={['data-table', { narrow }]} bind:this={table} aria-rowcount={places.count}>
			<thead>
				<tr aria-rowindex={1}>
					<th class="check">
						<input
							bind:this={selectAll}
							type="checkbox"
							checked={allChosen}
							aria-label={m.projects.selectAll}
							onchange={() => selection.toggleAll(shown.map((r) => r.document.id))}
						/>
					</th>
					<th>{m.projects.columnTitle}</th>
					<th>{m.projects.columnKind}</th>
					<th>{m.projects.columnCollections}</th>
					<th>{m.projects.columnResults}</th>
					<th>{m.projects.columnDate}</th>
				</tr>
			</thead>
			<tbody>
				{#each drawn as row, i (row.document.id)}
					{const doc = $derived(row.document)}
					{const said = $derived(rowAnswered?.get(doc.id))}
					<tr
						data-row={i}
						aria-rowindex={places.at[i]}
						class={{ chosen: selection.has(doc.id), answered: !!said }}
						oncontextmenu={(e) => rowMenu.open(e, row)}
					>
						<td class="check">
							<input
								type="checkbox"
								checked={selection.has(doc.id)}
								aria-label={m.projects.select(doc.title)}
								onchange={(e) => void toggleRow(doc.id, e.currentTarget)}
							/>
						</td>
						<td>
							<div class="title">
								<div class="title-head">
									<button
										type="button"
										class="link"
										onclick={() => open(doc.id)}
										onkeydown={(e) => rowMenu.key(e, row)}
									>
										{doc.title}
									</button>
									<button
										type="button"
										class="btn ghost row-menu"
										aria-label={m.projects.documentMenu(doc.title)}
										title={m.projects.documentMenu(doc.title)}
										aria-haspopup="menu"
										aria-expanded={rowMenu.isOpen(doc.id)}
										onpointerdown={(e) => rowMenu.press(e, doc.id)}
										onclick={(e) => rowMenu.open(e, row)}
										onkeydown={(e) => rowMenu.key(e, row)}
									>
										<Icon name="more" size={14} />
									</button>
								</div>
								<span class="file mono" title={doc.source.path}>{doc.source.file_name}</span>
								{#if row.missing}
									<span class="chip danger" title={m.projects.missingHint}>
										{m.projects.missing}
									</span>
								{/if}
								{#if row.same_content > 0}
									<span class="chip warn">{m.projects.sameContent(row.same_content)}</span>
								{/if}
							</div>
						</td>
						<td class="muted">{m.projects.kind[doc.source.kind]}</td>
						<td>
							<div class="chips">
								{#each row.collections as id (id)}
									<span class="chip">{names.get(id)}</span>
								{/each}
								{#each doc.tags as name (name)}
									<button
										class={['chip tag', { on: name === filterTag }]}
										aria-pressed={name === filterTag}
										onclick={() => (tag = name === filterTag ? '' : name)}
									>
										<Icon name="tag" size={11} />{name}
									</button>
								{/each}
							</div>
						</td>
						<td class="results">
							{#if row.tasks.length === 0}
								<span class="muted">{m.projects.noResults}</span>
							{:else}
								{#each row.tasks as t (t.task)}
									{const said = $derived(
										m.projects.taskResults(m.task[t.task], t.results, t.reviewed, t.preferred)
									)}
									<!-- Each mark says what it counts on pointing. The whole is a button that opens
									     the document: named by the sentence, which it also shows when the keyboard
									     reaches it. -->
									<button
										class={['result', { reviewed: t.reviewed > 0 }]}
										title={said}
										aria-label={said}
										data-said={said}
										onclick={() => open(doc.id)}
									>
										<span class="mark" aria-hidden="true" title={m.task[t.task]}>
											<Icon name={t.task} size={13} />
										</span>
										<span class="num" aria-hidden="true" title={m.projects.resultCount(t.results)}>
											{t.results}
										</span>
										{#if t.reviewed > 0}<span
												class="mark"
												aria-hidden="true"
												title={m.projects.reviewedMark(t.reviewed)}
											>
												<Icon name="check" size={12} />
											</span>{/if}
										{#if t.preferred}<span
												class="mark"
												aria-hidden="true"
												title={m.projects.preferredMark}
											>
												<Icon name="star" size={12} filled />
											</span>{/if}
									</button>
								{/each}
							{/if}
						</td>
						<td class="num muted date" title={formatDateTime(doc.created_at)}>
							{formatDate(doc.created_at)}
						</td>
					</tr>
					{#if said}
						<!-- The answer has the width of the row, from under the title: the Document column
						     alone left it a narrow strip (#385). It follows its document's row, so the
						     keyboard and a screen reader reach it after that row's cells. -->
						<tr
							class={['answer-row', { chosen: selection.has(doc.id) }]}
							aria-rowindex={places.at[i] + 1}
						>
							<td class="check"></td>
							<td colspan={narrow ? 3 : 5}>
								<DocumentAnswer
									title={doc.title}
									answer={said}
									decision={row.decision}
									busy={deciding.busy}
									ondecide={(keep) => decide(doc.id, row.decision, keep)}
								/>
							</td>
						</tr>
					{/if}
				{/each}
			</tbody>
		</table>
		<MoreRows {paging} total={shown.length} {table} />
	{/if}
{/if}

<style>
	.table-filters {
		gap: var(--space-2);
	}
	.table-search {
		flex: 1 1 12rem;
		min-width: 0;
		max-width: 20rem;
	}
	.table-search input {
		min-width: 0;
	}
	.table-filters :global(input[type='text']),
	.table-filters :global(select) {
		min-height: var(--control-sm);
		font-size: var(--type-xs);
		max-width: 100%;
	}
	.table-filters :global(select) {
		min-width: 0;
	}
	.rename-tag {
		display: inline-flex;
		gap: var(--space-2);
		align-items: center;
		max-width: 100%;
	}
	.rename-tag input {
		width: min(14rem, 100%);
		min-width: 0;
	}
	.sort {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--type-xs);
		color: var(--text-secondary);
		min-width: 0;
		max-width: 100%;
	}
	.sort span {
		white-space: nowrap;
	}
	/* Collections and tags in one row that wraps, centred on each other: in the line of text a
	   chip that starts with an icon sat lower than one without. */
	.chips {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-1);
	}
	/* A long name wraps in its chip, so that one tag cannot push the table out of its place. */
	.chip {
		white-space: normal;
		text-align: start;
	}
	.chips .chip {
		width: max-content;
		max-width: 10rem;
	}
	.chip.tag {
		border: 0;
		cursor: pointer;
		gap: 0.25rem;
		font-family: inherit;
	}
	.chip.tag:hover,
	.chip.tag.on {
		background: var(--wash);
		color: var(--text-bright);
	}
	.title {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--space-1) var(--space-2);
		min-width: 0;
	}
	.title-head {
		display: flex;
		flex: 1 0 100%;
		align-items: flex-start;
		justify-content: space-between;
		gap: var(--space-2);
		width: 100%;
		min-width: 0;
	}
	.link {
		min-width: 0;
		padding: 0;
		border: 0;
		background: none;
		color: var(--text-bright);
		font-weight: 500;
		text-align: left;
		overflow-wrap: anywhere;
		cursor: pointer;
	}
	.link:hover {
		text-decoration: underline;
		text-underline-offset: 0.18em;
	}
	button.row-menu {
		flex: none;
		width: 1.5rem;
		height: 1.5rem;
		min-width: 1.5rem;
		min-height: 1.5rem;
		padding: 0;
		margin-block: calc((var(--type-sm) * 1.45 - 1.5rem) / 2);
		color: var(--text-secondary);
	}
	button.row-menu:hover,
	button.row-menu[aria-expanded='true'] {
		background: var(--wash);
		color: var(--text-bright);
	}
	.file {
		min-width: 0;
		max-width: 100%;
		overflow-wrap: anywhere;
		color: var(--text-muted);
		font-size: var(--type-xs);
	}
	.results {
		white-space: nowrap;
	}
	/* From three kinds of result on, they wrap, two or so to a line. */
	.results:has(.result:nth-child(3)) {
		min-width: 8.5rem;
		white-space: normal;
	}
	.result {
		position: relative;
		display: inline-flex;
		align-items: center;
		gap: 2px;
		margin-right: var(--space-2);
		padding: 1px 3px;
		border: 0;
		border-radius: var(--radius-tag);
		background: none;
		color: var(--text-secondary);
		font: inherit;
		cursor: pointer;
	}
	.result:hover {
		background: var(--wash);
	}
	/* Reached from the keyboard, the marks say in words what they count, under them. */
	.result:focus-visible::after {
		content: attr(data-said);
		position: absolute;
		top: calc(100% + 4px);
		right: 0;
		z-index: 2;
		width: max-content;
		max-width: 20rem;
		padding: var(--space-1) var(--space-2);
		border-radius: var(--radius-tag);
		background: var(--surface-2);
		box-shadow: var(--shadow-flyout);
		color: var(--text-bright);
		font-size: var(--type-xs);
		white-space: normal;
		text-align: left;
	}
	.result.reviewed {
		color: var(--ok-text);
	}
	.result .mark {
		display: inline-grid;
	}
	.date {
		white-space: nowrap;
	}
	/* A document's row and its answer's read as one: no line between them. */
	tr.answered td {
		border-bottom: 0;
	}
	tr.answer-row td {
		padding-top: 0;
	}
	.narrow th:nth-child(3),
	.narrow td:nth-child(3),
	.narrow th:nth-child(6),
	.narrow td:nth-child(6) {
		display: none;
	}
	/* The table fits its place: results wrap, each count kept with its mark, and long names and
	   tags break. */
	.narrow .results {
		white-space: normal;
	}
	.narrow td {
		overflow-wrap: anywhere;
	}
	.narrow .chip {
		width: auto;
	}
</style>
