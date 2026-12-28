<script lang="ts">
	// The review of a text: the source beside the text. The first set-up's text (with the
	// researcher's corrections) is the text shown; where the other set-ups, or the model under a
	// correction, read differently, the words are highlighted, and pointing at them shows the
	// readings over the text, any of which can be taken as a correction. Another set-up's whole
	// text can open in a third pane beside it. A search finds words across every page of the text
	// shown, corrections included, and goes to each match (a recording plays from its line).
	// A recording's transcript is shown once, as this text: the player's pane holds the turns to
	// listen from, and the passage being heard is marked here and followed while it plays.
	// *Copy text* copies the text shown, or the whole document, as the `.txt` file has it.
	import { onMount, tick, untrack } from 'svelte';
	import AudioPane from './AudioPane.svelte';
	import CompareBar from './CompareBar.svelte';
	import CompareMenu from './CompareMenu.svelte';
	import ComparePane from './ComparePane.svelte';
	import CopyText from './CopyText.svelte';
	import CorrectionEditor from './CorrectionEditor.svelte';
	import Icon from './Icon.svelte';
	import MarkedText from './MarkedText.svelte';
	import PageStrip, { type StripItem } from './PageStrip.svelte';
	import PassageCorrection from './PassageCorrection.svelte';
	import PiecePager from './PiecePager.svelte';
	import ReadingsPopover from './ReadingsPopover.svelte';
	import ReviewFrame from './ReviewFrame.svelte';
	import ScoreFoot from './ScoreFoot.svelte';
	import SearchBar from './SearchBar.svelte';
	import SiglaKey from './SiglaKey.svelte';
	import SpeakerList from './SpeakerList.svelte';
	import VideoPane from './VideoPane.svelte';
	import { lines, siglum, type Entry } from '#lib/apparatus.js';
	import type { PieceView } from '#lib/bindings/PieceView.js';
	import type { Setup } from '#lib/bindings/Setup.js';
	import { caretTop, growWithText, placeInText, reveal } from '#lib/caret.js';
	import { Comparison, witnessesOf, witnessName } from '#lib/compare.svelte.js';
	import { Differences } from '#lib/differences.svelte.js';
	import { failureText } from '#lib/errors.js';
	import { followHeard } from '#lib/heard.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { shifted } from '#lib/platform.js';
	import type { Chosen } from '#lib/passage.js';
	import {
		cutOffNotes,
		otherLettersNotes,
		pieceAt,
		pieceName,
		pieceNumber,
		resultWarningNotes,
		shownText
	} from '#lib/pieces.js';
	import { Readings, wordsIn } from '#lib/readings.svelte.js';
	import { followRegions, Regions } from '#lib/regions.svelte.js';
	import { layout, Review } from '#lib/review.svelte.js';
	import { cutOtherwise, partsOf } from '#lib/reviewParts.js';
	import { ReviewSearch } from '#lib/reviewSearch.svelte.js';
	import { FIELDS } from '#lib/keys.js';
	import { describeScore } from '#lib/scores.js';
	import { SpeakerNames } from '#lib/speakerNames.svelte.js';
	import { go, guardDraft, leaveThen } from '#lib/nav.svelte.js';
	import { shortcutsHeld, type ReviewFind } from '#lib/state.svelte.js';

	let {
		jobId,
		sourceId,
		find: opening,
		start,
		lead: leadSetup,
		at
	}: {
		jobId: string;
		sourceId: string;
		/** A match chosen in a project's search, to go to. */
		find?: ReviewFind;
		/** The piece to open on, from 0: the one chosen in the list of what to check. */
		start?: number;
		/** The set-up to show first: an item's from the list of what to check. */
		lead?: string;
		/** A moment of the recording to play from, on its clock, once its pieces are read. */
		at?: number;
	} = $props();
	const m = messages();
	// svelte-ignore state_referenced_locally
	// A match can belong to a different reading of the same file. Lead with its text.
	const review = new Review(jobId, sourceId, { scored: true, lead: leadSetup ?? opening?.setupId });

	// svelte-ignore state_referenced_locally
	let index = $state(start ?? 0);
	// Stepping through the list of what to check turns to the next piece of the same source.
	$effect(() => {
		const at = start;
		if (at !== undefined) untrack(() => goTo(at));
	});
	/** The text being corrected, and the text it was opened on, to tell whether it changed. */
	let editing = $state<{ setupId: string; text: string; from: string } | null>(null);
	/** The names typed for a recording's speakers. */
	const typedNames = new SpeakerNames();
	let showDiff = $state(true);
	let textPane = $state<HTMLElement | null>(null);
	let comparePane = $state<HTMLElement | null>(null);

	const job = $derived(review.job);
	const source = $derived(review.source);
	const views = $derived(review.views);
	const report = $derived(review.report);
	const setups = $derived(review.setups);
	/** The parts turned through, as the text shown cut the source, and the one shown: every
	 * set-up's reading of the same page, or of the same minutes. */
	const parts = $derived(partsOf(views, setups[0]?.id));
	const indices = $derived(parts.map((p) => p.index));
	const part = $derived(parts.find((p) => p.index === index));
	const current = $derived(part?.views ?? []);
	/** What the set-ups' text for this page is warned of, by reason: an answer that stopped before
	 * its end, a quality warning (#466), words in letters of another alphabet (#607). */
	const cutOff = $derived(
		[cutOffNotes, resultWarningNotes, otherLettersNotes].flatMap((notes) =>
			notes(
				setups.map((s) => s.id),
				current,
				m
			)
		)
	);
	/** A single model's error rate on this document, once pages are reviewed. */
	const ownScore = $derived(
		job && report && setups.length === 1 && report.scores[0]
			? describeScore(report.scores[0], job.task, m)
			: null
	);
	/** A YouTube video is transcribed like a recording but watched on YouTube. */
	const online = $derived(source?.kind === 'youtube');
	const recording = $derived(source?.kind === 'audio' || source?.kind === 'video' || online);
	const timed = $derived(current.find((v) => v.segments.length > 0) ?? current[0]);
	/** The turn the player is at (from 0 in `timed`'s lines, -1 for none) and whether it plays. */
	let heard = $state({ line: -1, playing: false });

	function viewFor(setup: Setup | undefined): PieceView | undefined {
		return setup ? current.find((v) => v.setup_id === setup.id) : undefined;
	}

	const lead = $derived(viewFor(setups[0]));
	/** A PDF whose text layer a correction or a translation read: its page keeps the source
	 * pane, and the text the model read is one click away, on every page until switched back. */
	const readText = $derived(source?.kind === 'pdf' && typeof lead?.source_text === 'string');
	let originalChosen = $state(false);
	const showOriginal = $derived(readText && originalChosen);
	const base = $derived(shownText(lead));
	const corrected = $derived(lead?.corrected_text != null);

	/** Where the text sits on a scan, and the researcher's own regions, drawn over it on request
	 * (#84): read again for the page shown and whenever its text changes, so places follow a
	 * correction. */
	const offerRegions = $derived(review.paged && !showOriginal);
	// svelte-ignore state_referenced_locally
	const regions = new Regions(jobId, sourceId);
	$effect(() =>
		regions.load(setups[0]?.id, index, base, offerRegions, (lead ?? current[0])?.piece)
	);

	/** The witnesses compared with the text shown: each other set-up, and the model itself when
	 * its text was corrected. */
	const witnesses = $derived(witnessesOf(setups, viewFor, job?.task, m));
	const comparison = new Comparison(() => witnesses);

	const differences = new Differences(
		() => base,
		() => witnesses
	);
	const spans = $derived(differences.spans);
	const entries: Entry[] = $derived(differences.entries);
	const reading = $derived(lines(base, entries));
	/** The speakers a transcript's lines open with. */
	const speakers = $derived(
		recording
			? current.flatMap((v) => v.segments.flatMap((s) => (s.speaker ? [s.speaker] : [])))
			: []
	);
	/** The readings open over the text, and the difference last reached. */
	const readings = new Readings({
		entries: () => entries,
		textPane: () => textPane,
		comparePane: () => comparePane
	});
	/** The readings opened while another is still being saved stay at their words once it is. */
	let shownLead: PieceView | undefined;
	$effect.pre(() => {
		const now = lead;
		const before = shownLead;
		shownLead = now;
		if (before && before !== now)
			untrack(() => readings.follow((at) => review.placeNow(before, at)));
	});
	followRegions(regions, {
		pane: () => textPane,
		text: () => base,
		editing: () => editing !== null,
		redrawn: () => [reading, showDiff, readings.selected]
	});

	// The passage the player is at is marked in the text and kept in view while it plays.
	followHeard({
		pane: () => textPane,
		text: () => base,
		editing: () => editing !== null,
		redrawn: () => [reading, showDiff, readings.selected],
		recording: () => recording,
		turns: () => (timed?.segments ?? []).map((s) => s.text),
		heard: () => heard
	});

	// Once the readings used are in the text and its differences are worked out again, the focus
	// goes back to the place of the last, or to the next one if it no longer differs.
	$effect(() => {
		const want = refocus;
		if (
			!want ||
			taking > 0 ||
			differences.rounds <= want.round ||
			differences.received < witnesses.length
		)
			return;
		const target = entries.find((x) => x.start >= want.at) ?? entries.at(-1);
		untrack(() => {
			refocus = null;
			if (target) readings.stepped = target.id;
		});
		void tick().then(() => {
			const words = target ? wordsIn(textPane, target.id) : null;
			if (words) words.focus({ preventScroll: true });
			else if (textPane?.hasAttribute('tabindex')) textPane.focus({ preventScroll: true });
		});
	});
	/** An entry whose readings include the model's own text marks a correction. */
	const isCorrection = (e: Entry) => corrected && e.readings.some((r) => r.siglum === siglum(0));

	/** Who reads what: the first set-up's model output under a correction, or another set-up. */
	const nameOf = (s: string) => witnessName(s, setups, m);

	/** Waits for what is still being saved, so that a text opened to be corrected holds it.
	 * False when the researcher went to another piece, or opened a text, meanwhile. */
	async function settled(): Promise<boolean> {
		const piece = index;
		await review.settled();
		await tick();
		return index === piece && editing === null;
	}

	/** Opens another set-up's text for correction. */
	async function correctOther(setup: Setup) {
		if (!(await settled())) return;
		const text = shownText(viewFor(setup));
		editing = { setupId: setup.id, text, from: text };
	}

	/** Opens the main text for correction where the researcher is reading, the caret there and
	 * that line where it stood on screen; the focus goes into it even where that place is not
	 * known, as the button that opened it is gone. */
	async function correctHere(setupId: string) {
		if (!(await settled())) return;
		const place = placeInText(textPane, base);
		editing = { setupId, text: base, from: base };
		await tick();
		const pane = textPane;
		const area = pane?.querySelector<HTMLTextAreaElement>('textarea.editor');
		if (!pane || !area) return;
		area.focus({ preventScroll: true });
		if (!place) return;
		area.setSelectionRange(place.start, place.end);
		const areaTop =
			area.getBoundingClientRect().top - pane.getBoundingClientRect().top + pane.scrollTop;
		pane.scrollTop = areaTop + caretTop(area, place.start) - place.below;
	}

	/** Where the focus goes once a reading used from the readings is in the text and the
	 * differences are worked out again: the place it was, or the next one. */
	let refocus = $state.raw<{ at: number; round: number } | null>(null);
	/** How many readings used are still being saved. */
	let taking = $state(0);

	/** Takes a reading into the text as a correction of the first set-up; the model's text stays. */
	async function useReading(e: Entry, text: string) {
		if (!lead) return;
		const back = readings.leave(e.id) ? { at: e.start, round: differences.rounds } : null;
		if (back) refocus = back;
		taking++;
		const at = await review.take(lead, e, text);
		taking--;
		// Not taken, the focus still goes back when another reading changed the text meanwhile.
		if (!back || refocus !== back) return;
		if (at !== null) refocus = { ...back, at };
		else if (differences.rounds === back.round) refocus = null;
	}

	const labelOf = (v: PieceView | undefined) => (v ? pieceName(v, m, online) : '');
	const pages: StripItem[] = $derived(
		parts.map(({ index, views: [v, ...others] }, place) => ({
			index,
			label: labelOf(v),
			number: v ? pieceNumber(v.piece, place, m) : String(place + 1),
			done: [v, ...others].some((x) => x?.reviewed)
		}))
	);

	/** Opens the review on the text of a set-up that cut the recording otherwise, where it holds
	 * the moment shown. */
	const showText = (setupId: string) =>
		go(
			{
				name: 'review',
				jobId,
				sourceId,
				setupId,
				index: cutOtherwise(views, part, setupId) ?? undefined
			},
			{ replace: true }
		);

	// svelte-ignore state_referenced_locally
	const finder = new ReviewSearch(
		{
			views: () => views,
			lead: () => setups[0]?.id,
			indices: () => indices,
			index: () => index,
			recording: () => recording,
			labelOf,
			goTo,
			compare: (setupId) => comparison.show(setupId)
		},
		opening
	);

	// Opened on a moment of the recording (a quotation's turn): its piece, played from there.
	let played = false;
	$effect(() => {
		const first = setups[0]?.id;
		const timedViews = views.filter((v) => v.setup_id === first);
		const to = at === undefined || played ? null : pieceAt(timedViews, at);
		if (!to) return;
		played = true;
		untrack(() => {
			if (to.index !== index) goTo(to.index);
			finder.seek = { ms: to.ms, id: (finder.seek?.id ?? 0) + 1 };
		});
	});

	// The page image follows the page.
	$effect(() => review.showPage(index));

	async function save(setup: Setup, text: string | null, reviewed: boolean): Promise<boolean> {
		const saved = await review.save({ setup, index, text, reviewed });
		if (saved) editing = null;
		return saved;
	}

	function toggleReviewed() {
		const first = setups[0];
		if (first && lead && lead.ai_text !== null) void review.mark(first, index, !lead.reviewed);
	}

	/** Turns to another piece, asking first when a correction holds changes; the names typed for
	 * the speakers are the recording's, and stay. */
	function goTo(i: number) {
		leaveThen(() => {
			index = i;
			editing = null;
			readings.reset();
			refocus = null;
		}, 'turn');
	}

	function step(delta: number) {
		const next = indices[indices.indexOf(index) + delta];
		if (next !== undefined) goTo(next);
	}

	function onKey(e: KeyboardEvent) {
		if (shortcutsHeld()) return;
		const target = e.target as HTMLElement;
		const inField = target.closest(FIELDS) !== null;
		// Escape closes the readings from anywhere but another field, their own included.
		if (
			e.key === 'Escape' &&
			readings.selected !== null &&
			(!inField || target.closest('.readings'))
		) {
			if (readings.pinned) void readings.close();
			else readings.hide();
			return;
		}
		if (inField) return;
		if (!e.ctrlKey && !e.metaKey && !e.altKey && e.key.toLowerCase() === 'f' && !editing) {
			e.preventDefault();
			readings.step(e.shiftKey ? -1 : 1, true);
		}
	}

	const editedSetup = $derived(setups.find((s) => s.id === editing?.setupId));

	/** A passage of the text shown can be corrected by a model: a text read, not being edited. */
	const offerPassage = $derived(
		!editing &&
			lead !== undefined &&
			lead.ai_text !== null &&
			lead.status !== 'failed' &&
			job !== null &&
			job.task !== 'analysis' &&
			job.task !== 'contents'
	);
	/** The text selected in the text shown, while there is some, and what asks a model to
	 * correct it. */
	let chosen = $state<Chosen | null>(null);
	let passage = $state<{ correct: (at: Chosen) => void } | null>(null);

	onMount(() => {
		void review.load();
		const releases = [
			guardDraft({
				dirty: () => editing !== null && editing.text !== editing.from,
				discard: () => (editing = null)
			}),
			guardDraft({
				dirty: () => typedNames.unsaved(views),
				discard: () => typedNames.discard(),
				lostBy: 'screen'
			})
		];
		return () => releases.forEach((release) => release());
	});
</script>

<svelte:window onkeydown={onKey} onpointerdown={readings.onPointerDown} />

{#snippet pager()}
	<PiecePager items={pages} {index} onstep={step} ongoto={goTo} />
{/snippet}

{#snippet actions()}
	{#if lead && lead.ai_text !== null && lead.status !== 'failed' && !editing}
		<CopyText {jobId} setupId={lead.setup_id} {sourceId} {index} whole={indices.length > 1} />
	{/if}
	{#if witnesses.length > 0}
		<!-- Labels in `.label`, which the masthead hides first when the window narrows. -->
		<button
			class="btn toggle"
			aria-pressed={comparison.open}
			title={m.review.compare}
			onclick={() => layout.toggleCompare()}
		>
			<Icon name="compare" size={14} /><span class="label">{m.review.compare}</span>
		</button>
	{/if}
	{#if chosen && offerPassage}
		{const at = $derived(chosen)}
		<!-- Pressed without taking the selection away, so it stays marked in the text. -->
		<button
			class="btn"
			title={m.passage.buttonHint}
			onmousedown={(e) => e.preventDefault()}
			onclick={() => passage?.correct(at)}
		>
			<Icon name="text_correction" size={14} /><span class="label">{m.passage.button}</span>
		</button>
	{/if}
	{#if lead && lead.ai_text !== null && setups[0] && !editing}
		{const first = $derived(setups[0])}
		<button class="btn" title={m.review.edit} onclick={() => correctHere(first.id)}>
			<Icon name="edit" size={14} /><span class="label">{m.review.edit}</span>
		</button>
	{/if}
{/snippet}

{#snippet player()}
	{#if online && source}
		<VideoPane
			url={source.path}
			title={source.title ?? null}
			segments={timed?.segments ?? []}
			seek={finder.seek}
			onheard={(line, playing) => (heard = { line, playing })}
		/>
	{:else}
		<AudioPane
			{jobId}
			setupId={current[0]?.setup_id}
			{sourceId}
			{index}
			offsetMs={timed?.piece.kind === 'segment' ? Number(timed.piece.start_ms) : 0}
			segments={timed?.segments ?? []}
			seek={finder.seek}
			onheard={(line, playing) => (heard = { line, playing })}
		/>
	{/if}
{/snippet}

{#snippet searchBar()}
	<SearchBar
		bind:query={finder.query}
		placeholder={m.review.searchText}
		summary={finder.summary}
		matches={finder.listed}
		current={finder.at}
		onpick={finder.goToHit}
		onclose={() => (finder.searching = false)}
	/>
{/snippet}

{#snippet tools()}
	{#if witnesses.length > 0 && !editing}
		{#if entries.length > 0}
			<!-- The highlight is switched where it is explained: a line of words of its own beside the
			     count took a second row in a window 1280 px wide. -->
			<label class="count" title={m.review.showDiff}>
				<input
					type="checkbox"
					bind:checked={showDiff}
					aria-label={m.review.showDifferences(entries.length)}
				/>
				<span class="swatch" aria-hidden="true"></span>{m.review.differences(entries.length)}
			</label>
			<button
				class="btn sm icon"
				aria-label={m.review.previousDifference}
				title="{m.review.previousDifference} ({shifted('F')})"
				data-step
				onclick={() => readings.step(-1)}
			>
				<Icon name="up" size={14} />
			</button>
			<button
				class="btn sm icon"
				aria-label={m.review.nextDifference}
				title="{m.review.nextDifference} (F)"
				data-step
				onclick={() => readings.step(1)}
			>
				<Icon name="down" size={14} />
			</button>
		{:else if differences.received === witnesses.length}
			<span class="count">{m.review.noDifferences}</span>
		{/if}
	{/if}
{/snippet}

{#snippet foot()}
	<ScoreFoot
		{report}
		{setups}
		{ownScore}
		{lead}
		compared={witnesses.length > 0}
		correction={job?.task === 'text_correction'}
		{corrected}
		task={job?.task}
	/>
{/snippet}

{#snippet compareBar()}
	<CompareBar
		compared={comparison.compared}
		{witnesses}
		{nameOf}
		onchoose={(key) => (comparison.key = key)}
		onclose={() => layout.toggleCompare()}
	/>
{/snippet}

{#snippet compareText()}
	<ComparePane
		compared={comparison.compared}
		{base}
		{spans}
		{entries}
		marked={showDiff}
		selected={readings.selected}
		hovered={readings.hovered}
		stop={readings.stop}
		onpick={(id, keyboard) => void readings.choose(id, comparePane, keyboard)}
		onmove={(id) => (readings.stepped = id)}
		onhover={(id) => (readings.hovered = id)}
	/>
{/snippet}

{#snippet strip()}
	{#if indices.length > 1}
		<PageStrip
			{jobId}
			{sourceId}
			paged={review.paged}
			tally
			current={index}
			items={pages}
			onselect={goTo}
		/>
	{/if}
{/snippet}

<ReviewFrame
	{jobId}
	{sourceId}
	jobName={job?.name ?? null}
	fileName={source?.file_name ?? ''}
	error={review.error}
	{pager}
	{actions}
	search={searchBar}
	bind:searching={finder.searching}
	showResult={editing !== null || readings.pinned}
	reviewed={lead && lead.ai_text !== null && !editing ? lead.reviewed : null}
	onreviewed={toggleReviewed}
	onstep={step}
	source={recording ? 'player' : source?.kind === 'text' || showOriginal ? 'text' : 'scan'}
	piece={labelOf(lead ?? current[0])}
	original={current[0]?.original_file ?? null}
	preview={review.preview}
	text={lead?.source_text ?? review.text}
	{player}
	switchable={readText ? { onswitch: () => (originalChosen = !originalChosen) } : null}
	regions={offerRegions ? regions : undefined}
	regionPage={{ text: base, review }}
	witness={{
		label: setups[0]?.label ?? '',
		siglum: setups.length > 1 ? siglum(0) : null,
		corrected
	}}
	label={m.review.readingText}
	{tools}
	{foot}
	bind:textPane
	third={comparison.open && comparison.compared ? compareText : undefined}
	thirdLabel={m.review.compareWith}
	thirdBar={compareBar}
	bind:thirdPane={comparePane}
	{strip}
>
	{#if editing && editedSetup}
		{const target = $derived(editedSetup)}
		{const kept = $derived(viewFor(target))}
		<CorrectionEditor
			label={target.label}
			siglum={setups.length > 1 ? siglum(setups.indexOf(target)) : null}
			onsave={() => editing && save(target, editing.text, true)}
			ondiscard={() => (editing = null)}
			onrevert={kept?.corrected_text != null
				? () => save(target, null, kept?.reviewed ?? false)
				: undefined}
		>
			<textarea
				class="editor own-direction"
				bind:value={editing.text}
				aria-label="{m.review.edit} {target.label}"
				{@attach growWithText}></textarea>
		</CorrectionEditor>
	{:else if !lead || (lead.ai_text === null && lead.status !== 'failed')}
		<p class="muted">{m.review.notDone}</p>
	{:else if lead.status === 'failed'}
		<p class="error">{failureText(lead.error, lead.reason, m)}</p>
	{:else}
		{#each cutOff as note (note.text)}
			<p class="cut-off" role="note">
				{#if setups.length > 1}{#each note.setups as i (i)}<i class="siglum">
							{siglum(i)}
						</i>{/each}{/if}
				{note.text}
			</p>
		{/each}
		<MarkedText
			lines={reading}
			{speakers}
			{entries}
			marked={showDiff}
			selected={readings.selected}
			hovered={readings.hovered}
			corrected={(id) => {
				const e = entries.find((x) => x.id === id);
				return e !== undefined && isCorrection(e);
			}}
			emptyLabel={m.review.addedHere}
			controls="readings"
			find={finder.searching ? finder.query : ''}
			current={finder.here}
			onfound={(at) => {
				if (!finder.revealing) return;
				finder.revealing = false;
				reveal(textPane, at);
			}}
			stop={readings.stop}
			onpick={(id, keyboard) =>
				readings.selected === id && readings.pinned
					? readings.hide()
					: void readings.choose(id, textPane, keyboard)}
			onmove={(id) => (readings.stepped = id)}
			onpoint={readings.pointAt}
			onaway={readings.pointAway}
		/>
		{#if readings.open && textPane}
			{const e = $derived(readings.open)}
			{const pane = $derived(textPane)}
			{#key readings.key}
				<ReadingsPopover
					id="readings"
					entry={e}
					place={{ n: entries.findIndex((x) => x.id === e.id) + 1, total: entries.length }}
					heading={isCorrection(e)
						? m.review.corrected_here
						: job?.task === 'text_correction'
							? m.review.changedHere
							: m.review.disagree}
					inUse={corrected ? m.review.yourCorrections : (setups[0]?.label ?? '')}
					witnessName={nameOf}
					{pane}
					onuse={(text) => useReading(e, text)}
					onclose={() => void readings.close()}
					onenter={readings.hold}
					onleave={readings.pointAway}
					onpin={() => (readings.pinned = true)}
				/>
			{/key}
		{/if}
	{/if}

	{#if !editing && recording}
		<SpeakerList
			{jobId}
			{sourceId}
			{setups}
			views={current}
			typed={typedNames}
			manyPieces={indices.length > 1}
			onsaved={() => review.refresh()}
		/>
	{/if}

	{#if !editing && setups.length > 1}
		<SiglaKey
			{setups}
			viewOf={viewFor}
			answered={(v) => v.ai_text !== null}
			corrected={(v) => v.corrected_text != null}
			onedit={(s) => void correctOther(s)}
			onreviewed={(s, v, on) => void review.mark(s, v.index, on)}
			elsewhere={(s) => cutOtherwise(views, part, s.id) !== null}
			onshow={(s) => showText(s.id)}
		/>
	{/if}
</ReviewFrame>

{#if comparison.open}
	<CompareMenu
		pane={comparePane}
		compared={comparison.compared}
		{entries}
		canUse={!editing && !!lead}
		onuse={(e, text) => void useReading(e, text)}
		onshow={(id) => void readings.choose(id, comparePane)}
	/>
{/if}

<PassageCorrection
	bind:this={passage}
	bind:chosen
	{review}
	{sourceId}
	{index}
	{base}
	{textPane}
	offered={offerPassage}
/>

<style>
	/* A view that is on reads as pressed in, not as an action. */
	.toggle[aria-pressed='true'] {
		background: var(--wash);
		border-color: var(--control-line-hover);
	}
	.count {
		white-space: nowrap;
		display: inline-flex;
		align-items: center;
		gap: var(--space-2);
		min-height: 1.5rem;
		margin-right: var(--space-1);
		color: var(--text-secondary);
	}
	.swatch {
		width: 0.75rem;
		height: 0.75rem;
		border-radius: 2px;
		background: var(--marker);
	}
	/* The model stopped at its length limit: the end of the page may be missing. */
	.cut-off {
		display: flex;
		align-items: baseline;
		gap: var(--space-2);
		margin: 0 0 var(--space-4);
		padding: var(--space-2) var(--space-3);
		border: 1px solid var(--warn-border);
		border-radius: var(--radius-control);
		background: var(--warn-wash);
		color: var(--warn-text);
		font-size: var(--type-sm);
	}
	/* As tall as its text, so the pane scrolls it as it scrolls the text read; where the webview
	   cannot size it so, `growWithText` does. */
	.editor {
		width: 100%;
		min-height: 24rem;
		field-sizing: content;
		resize: none;
		font-family: var(--font-text);
		font-size: var(--type-reading);
		line-height: 1.65;
	}
	@media (forced-colors: active) {
		.swatch {
			forced-color-adjust: none;
			background: Highlight;
			outline: 1px solid CanvasText;
		}
	}
</style>
