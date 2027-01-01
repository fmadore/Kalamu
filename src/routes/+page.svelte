<script lang="ts">
	import { onMount } from 'svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import AllJobs from '#lib/components/AllJobs.svelte';
	import AnalysisReview from '#lib/components/AnalysisReview.svelte';
	import ContentsReview from '#lib/components/ContentsReview.svelte';
	import DecisionReview from '#lib/components/DecisionReview.svelte';
	import CloseDialog from '#lib/components/CloseDialog.svelte';
	import JobsView from '#lib/components/JobsView.svelte';
	import NewJob from '#lib/components/NewJob.svelte';
	import ProjectsView from '#lib/components/ProjectsView.svelte';
	import PromptsView from '#lib/components/PromptsView.svelte';
	import ReviewView from '#lib/components/ReviewView.svelte';
	import SettingsView from '#lib/components/SettingsView.svelte';
	import GlossaryView from '#lib/components/GlossaryView.svelte';
	import WorkflowsView from '#lib/components/WorkflowsView.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import ScreenFailed from '#lib/components/ScreenFailed.svelte';
	import Sidebar from '#lib/components/Sidebar.svelte';
	import Toasts from '#lib/components/Toasts.svelte';
	import { Boot } from '#lib/boot.svelte.js';
	import { samePlace } from '#lib/history.js';
	import { messages } from '#lib/i18n/index.js';
	import { isBack, primary } from '#lib/platform.js';
	import { api, zoomInterface } from '#lib/tauri.js';
	import { back, draftHeld, go, readScrollWith, takeReturnScroll } from '#lib/nav.svelte.js';
	import { app, shortcutsHeld, type View } from '#lib/state.svelte.js';
	import { toast, undoFromToast } from '#lib/toast.svelte.js';
	import { scrollBack } from '#lib/scrollBack.js';
	import { keep, recall } from '#lib/stored.js';
	import {
		LARGEST_INTERFACE,
		INTERFACE_SIZES,
		changeInterfaceSize,
		followSystemSize,
		percent,
		sizeKey,
		textSize
	} from '#lib/textSize.svelte.js';

	// Read again when the language changes; the screens below are drawn anew with it.
	const m = $derived.by(() => (app.locale, messages()));
	/** The start-up reading, its failure and its way to try again (`boot.svelte.ts`). */
	const boot = new Boot();
	function breakScreen(): never {
		throw new Error('A screen made to fail (?mock&broken)');
	}

	// The theme is always set on the page, so the dark tokens are written once (`app.css`):
	// the system's until the settings are read, then the one they ask for, following the
	// system's as it changes when they say so.
	const systemDark = new MediaQuery('prefers-color-scheme: dark');
	$effect(() => {
		const theme = app.settings?.theme ?? 'system';
		const dark = theme === 'dark' || (theme !== 'light' && systemDark.current);
		document.documentElement.setAttribute('data-theme', dark ? 'dark' : 'light');
	});

	// The interface's size is the webview's zoom, set again at every launch; the text being read
	// has a size of its own, a factor on `--type-reading` (`textSize.svelte.ts`).
	followSystemSize();
	$effect(() => {
		void zoomInterface(textSize.interface).catch(() => undefined);
	});
	$effect(() => {
		document.documentElement.style.setProperty('--reading-scale', String(textSize.reading));
	});

	/** Ctrl (⌘) with +, − or 0 sizes the whole interface, once a screen's own use of the key
	 * (the scan's zoom, on the document) has not taken it; said in a message, as a browser's
	 * zoom shows its level. */
	function sizeInterface(e: KeyboardEvent): boolean {
		const how = sizeKey(e);
		if (!how) return false;
		e.preventDefault();
		const now = changeInterfaceSize(how);
		const size = now ?? textSize.interface;
		const shown = percent(size, m.locale.tag);
		const t = m.textSize;
		if (now === null && how === 'larger' && size === LARGEST_INTERFACE) toast(t.largest(shown));
		else if (now === null && how === 'smaller' && size === INTERFACE_SIZES[0])
			toast(t.smallest(shown));
		else toast(t.changed(shown));
		return true;
	}

	// The job list folds to a rail of icons, leaving the room to the work; remembered on this
	// computer, and unfolded when storage is unavailable.
	const SIDEBAR_KEY = 'kalamu.sidebar.collapsed';
	let collapsed = $state(recall(SIDEBAR_KEY, (v) => v === 1, false));
	$effect(() => keep(SIDEBAR_KEY, collapsed ? 1 : 0));
	// A narrow window sets the sidebar above the work, folded to one row until it is unfolded
	// there; the choice made in a wide window is kept for when the window widens again.
	const narrow = new MediaQuery('max-width: 760px');
	let narrowOpen = $state(false);
	// Give review the width of the job list on a laptop. Opening it here never changes
	// the preference for other screens or a wider window.
	const laptop = new MediaQuery('max-width: 1080px');
	const reading = $derived(app.view.name === 'review' && laptop.current && !narrow.current);
	let readingOpen = $state(false);
	const folded = $derived(narrow.current ? !narrowOpen : reading ? !readingOpen : collapsed);
	function fold(to: boolean) {
		if (narrow.current) narrowOpen = !to;
		else if (reading) readingOpen = !to;
		else collapsed = to;
	}

	// The work area is the window's one scroll: a screen opened starts at its top, rather than at
	// the place the screen left was scrolled to (rc2's test pass: a click meant for a tab of
	// Settings landed on a button lower down). Within one place (a review's page, a project's pane,
	// a tab of Settings) the screen keeps where it is; New job, drawn afresh at each opening, starts
	// at its top too. Before the screen is drawn, so one that scrolls to what it opens on (an
	// entry of the glossary) does so from there.
	// Going back from a review, though, finds the list it was opened from where it was left (#388:
	// Search's results, back from a quotation's review), once it is drawn again.
	let work = $state<HTMLElement | null>(null);
	let shownView: View | null = null;
	/** Stops keeping the screen gone back to where it was left. */
	let letGo = () => {};
	readScrollWith(() => work?.scrollTop ?? 0);
	$effect.pre(() => {
		const view = app.view;
		const before = shownView;
		shownView = view;
		const returned = takeReturnScroll();
		if (!before || !work) return;
		if (!samePlace(before, view) || (view.name === 'new' && view !== before)) {
			letGo();
			work.scrollTop = 0;
		}
		if (returned) letGo = scrollBack(work, returned);
	});

	/** The skip link moves the focus, not only the view, into the work area: focusable for that
	 *  moment, so a click there later does not take the focus from the page. */
	function skipToWork() {
		if (!work) return;
		work.tabIndex = -1;
		work.addEventListener('blur', () => work?.removeAttribute('tabindex'), { once: true });
		work.focus({ preventScroll: true });
	}

	/** Whether a key is typed into a field, where the arrows and letters are the field's. */
	const typing = (e: Event) =>
		(e.target as HTMLElement | null)?.closest?.('input, textarea, select, [contenteditable]');

	// The window's shortcuts. A screen's own come first (the review's are on the document) and
	// take the key, as a review takes Alt and the arrows to turn its pages.
	function onKey(e: KeyboardEvent) {
		if (e.defaultPrevented) return;
		// The size answers in a dialog too: the text there must be readable as well.
		if (sizeInterface(e) || shortcutsHeld()) return;
		if (isBack(e)) {
			if (typing(e)) return;
			e.preventDefault();
			back();
			return;
		}
		if (!primary(e)) return;
		const key = e.key.toLowerCase();
		if (key === 'n') {
			e.preventDefault();
			go({ name: 'new' });
		} else if (key === 'b') {
			e.preventDefault();
			fold(!folded);
		} else if (key === 'z') {
			// Undoes what the toast reports, as its Undo button does; a field keeps the key for
			// its own typing.
			if (!typing(e) && undoFromToast()) e.preventDefault();
		} else if (key === ',') {
			// On a Mac the application menu's Settings… takes the key first (`openSettings`).
			e.preventDefault();
			go({ name: 'settings' });
		} else if (key === 'f') {
			// The screen's filter or search field, marked `data-find`.
			const field = document.querySelector<HTMLInputElement>('main [data-find]');
			if (!field) return;
			e.preventDefault();
			field.focus();
			field.select();
		}
	}

	// The shell asks before the window closes or the app quits while changes are not saved: it
	// is told each time that changes, and asks back through `closeRequested`.
	let draftTold = false;
	$effect(() => {
		const held = draftHeld();
		if (held === draftTold) return;
		draftTold = held;
		void api.setDraftOpen(held).catch(() => undefined);
	});

	/** The mouse's back button goes back, as in a browser. */
	function onMouseUp(e: MouseEvent) {
		if (e.button !== 3 || shortcutsHeld()) return;
		e.preventDefault();
		back();
	}

	onMount(() => boot.start());
</script>

<svelte:window onkeydown={onKey} onmouseup={onMouseUp} />

<!-- Every screen takes its text and display currency once, when drawn: a change draws them again. -->
{#key `${app.locale}/${app.currency}`}
	<!-- Tab's first stop, seen once it has the focus: past the sidebar's many stops, to the
	     screen's own. -->
	<!-- A button, not a link: on a Mac, WebKit's Tab stops at fields only unless the system's
	     keyboard navigation is on, and then at buttons but still not at links; Option+Tab
	     stops at every control. -->
	<button type="button" class="skip" onclick={skipToWork}>{m.shell.skipToContent}</button>
	<div class={['shell', { collapsed: folded }]}>
		<Sidebar bind:collapsed={() => folded, fold} />

		<main bind:this={work}>
			<!-- A screen that breaks as it is drawn is replaced by what happened and the way out;
			     the sidebar beside it keeps working, and opening another screen draws it afresh.
			     The failure goes to the log from `hooks.client.ts`, where it is still whole. -->
			<svelte:boundary>
				{#if import.meta.env.DEV && boot.brokenView === app.view.name}{breakScreen()}{/if}
				{#if boot.error}
					<div class="sheet">
						<div class="start-failed">
							<p class="chip danger">{boot.error}</p>
							<button class="btn sm" disabled={boot.retrying} onclick={() => void boot.load()}>
								{m.unexpected.retry}
							</button>
						</div>
					</div>
				{:else if !app.catalog || !app.settings}
					<div class="sheet"><p class="muted">{m.common.loading}</p></div>
				{:else if app.view.name === 'new'}
					<!-- Opened afresh each time it is asked for: with the form left, or blank. -->
					{#key app.view}
						<NewJob opening={app.view} />
					{/key}
				{:else if app.view.name === 'jobs'}
					<JobsView jobId={app.view.jobId} look={app.view.look} />
				{:else if app.view.name === 'allJobs'}
					<AllJobs />
				{:else if app.view.name === 'review'}
					{const { jobId, sourceId, index, setupId, find, at, answer } = $derived(app.view)}
					{const task = $derived(app.jobs.find((j) => j.id === jobId)?.task)}
					<!-- Another source, or another set-up shown first, is another review, loaded afresh;
				     another page of it is not. -->
					{#key `${jobId}/${sourceId}/${setupId ?? ''}`}
						{#if task === 'analysis'}
							<AnalysisReview {jobId} {sourceId} start={index} lead={setupId} {find} {answer} />
						{:else if task === 'contents'}
							<ContentsReview {jobId} {sourceId} start={index} lead={setupId} {find} />
						{:else if task === 'quick_decision'}
							<DecisionReview {jobId} {sourceId} start={index} lead={setupId} />
						{:else}
							<ReviewView {jobId} {sourceId} start={index} lead={setupId} {find} {at} />
						{/if}
					{/key}
				{:else if app.view.name === 'projects'}
					<ProjectsView
						projectId={app.view.projectId}
						collectionId={app.view.collectionId}
						documentId={app.view.documentId}
						pane={app.view.pane}
						selection={app.view.selection}
						handoffId={app.view.handoffId}
						pipelineId={app.view.pipelineId}
						documents={app.view.documents}
						reuse={app.view.reuse}
					/>
				{:else if app.view.name === 'workflows'}
					<WorkflowsView
						workflowId={app.view.workflowId}
						example={app.view.example}
						runId={app.view.runId}
						paths={app.view.paths}
						sources={app.view.sources}
						project={app.view.project}
					/>
				{:else if app.view.name === 'prompts'}
					<PromptsView
						presetId={app.view.presetId}
						tab={app.view.tab}
						questionSetId={app.view.questionSetId}
					/>
				{:else if app.view.name === 'settings'}
					<SettingsView />
				{:else if app.view.name === 'glossary'}
					<GlossaryView opening={app.view} />
				{/if}
				{#snippet failed(_error, reset)}
					<ScreenFailed {reset} />
				{/snippet}
			</svelte:boundary>
		</main>

		<!-- Files dragged over the window, over the screen that takes them. -->
		{#if app.filesOver && app.dropTarget}
			<div class="drop-target" aria-hidden="true">
				<span class="drop-label"><Icon name="add-file" size={16} />{app.dropTarget.label}</span>
			</div>
		{/if}
	</div>

	{#if app.closeRequested}
		<CloseDialog work={app.closeRequested} />
	{/if}
{/key}

<Toasts />

<style>
	.shell {
		display: grid;
		grid-template-columns: 18rem minmax(0, 1fr);
		grid-template-rows: minmax(0, 1fr);
		height: 100vh;
	}
	.shell.collapsed {
		grid-template-columns: 3.25rem minmax(0, 1fr);
	}
	/* Positioned, so what is placed absolutely inside a screen (the links' screen-reader text)
	   scrolls with it instead of stretching the window below the shell. */
	main {
		grid-column: -2;
		grid-row: -2;
		position: relative;
		overflow: auto;
		min-width: 0;
		background: var(--surface-0);
	}
	/* Off the window until the focus reaches it, then over the sidebar's top, in the toast's ink. */
	.skip {
		position: fixed;
		top: var(--space-2);
		left: var(--space-2);
		z-index: 50;
		padding: var(--space-2) var(--space-3);
		border: 0;
		border-radius: var(--radius-control);
		font-family: inherit;
		cursor: pointer;
		background: var(--ink);
		color: var(--on-ink);
		box-shadow: var(--shadow-flyout);
		font-size: var(--type-sm);
		font-weight: 500;
		transform: translateY(calc(-100% - var(--space-4)));
	}
	.skip:focus-visible,
	.skip:focus {
		transform: none;
		outline-color: var(--on-ink);
		outline-offset: -4px;
	}
	/* The work area holds the focus only for the skip link's moment: its edge is not drawn. */
	main:focus {
		outline: none;
	}
	/* The start-up failure, with the way to try again beside it. */
	.start-failed {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-3);
	}
	/* Over the work area, in the cell `main` takes: a dashed line, as a slot that adds
	   something, and what dropping does. The window still takes the drop. */
	.drop-target {
		grid-column: -2;
		grid-row: -2;
		display: grid;
		place-items: center;
		margin: var(--space-3);
		border: 2px dashed var(--line-strong);
		border-radius: var(--radius-card);
		background: var(--wash);
		pointer-events: none;
		/* Over a dialog too: one that takes the files says so there. */
		z-index: 60;
	}
	.drop-label {
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-4);
		border-radius: var(--radius-control);
		background: var(--surface-2);
		box-shadow: var(--shadow-raised);
		color: var(--text-bright);
		font-size: var(--type-sm);
		font-weight: 500;
	}
	/* A narrow window: the list sits above the work, short enough to leave it room. */
	@media (max-width: 760px) {
		.shell {
			grid-template-columns: minmax(0, 1fr);
			grid-template-rows: auto minmax(0, 1fr);
		}
		.shell.collapsed {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
