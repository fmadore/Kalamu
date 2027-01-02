<script lang="ts">
	// The review of a text: the source beside the text. The first set-up's text (with the
	// researcher's corrections) is the text shown; where the other set-ups, or the model under a
	// correction, read differently, the words are highlighted, and pointing at them shows the
	// readings over the text, any of which can be taken as a correction. Another set-up's whole
	// text can open in a third pane beside it. A search finds words across every page of the text
	// shown, corrections included, and goes to each match (a recording plays from its line).
	// A recording's transcript is shown once, as this text: the player's pane holds the turns to
	// listen from, and the passage being heard is marked here and followed while it plays. One
	// imported from a subtitle file may have no recording: its lines then find their words here.
	// *Copy text* copies the text shown, or the whole document, as the `.txt` file has it.
	import { onMount, tick, untrack } from 'svelte';
	import AudioPane from './AudioPane.svelte';
	import CompareBar from './CompareBar.svelte';
	import CompareMenu from './CompareMenu.svelte';
	import ComparePane from './ComparePane.svelte';
	import CopyText from './CopyText.svelte';
	import CorrectionEditor from './CorrectionEditor.svelte';
	import DifferencesBar from './DifferencesBar.svelte';
	import Icon from './Icon.svelte';
	import ImportedOcrPane from './ImportedOcrPane.svelte';
	import ImportedPane from './ImportedPane.svelte';
	import MarkedText from './MarkedText.svelte';
	import PageStrip, { type StripItem } from './PageStrip.svelte';
	import PassageCorrection from './PassageCorrection.svelte';
	import PieceNotes from './PieceNotes.svelte';
	import PiecePager from './PiecePager.svelte';
	import ReadingsPopover from './ReadingsPopover.svelte';
	import ReviewFrame from './ReviewFrame.svelte';
	import ScanChoice from './ScanChoice.svelte';
	import ScoreFoot from './ScoreFoot.svelte';
	import SearchBar from './SearchBar.svelte';
	import SiglaKey from './SiglaKey.svelte';
	import SpeakerList from './SpeakerList.svelte';
	import TranslationDoubts from './TranslationDoubts.svelte';
	import VideoPane from './VideoPane.svelte';
	import { lines, siglum, type Entry } from '#lib/apparatus.js';
	import type { PieceView } from '#lib/bindings/PieceView.js';
	import type { Setup } from '#lib/bindings/Setup.js';
	import { caretTop, growWithText, placeInText, reveal } from '#lib/caret.js';
	import { Comparison, witnessesOf, witnessName } from '#lib/compare.svelte.js';
	import { Differences } from '#lib/differences.svelte.js';
	import { Elsewhere } from '#lib/elsewhere.svelte.js';
	import { failureText } from '#lib/errors.js';
	import { followHeard, type Heard } from '#lib/heard.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import type { Chosen } from '#lib/passage.js';
	import { pieceAt, pieceName, pieceNumber, shownText } from '#lib/pieces.js';
	import { Readings } from '#lib/readings.svelte.js';
	import { ReadingsTaken } from '#lib/readingsTaken.svelte.js';
	import { followRegions, Regions } from '#lib/regions.svelte.js';
	import { layout, Review } from '#lib/review.svelte.js';
	import { cutOtherwise, partsOf } from '#lib/reviewParts.js';
	import { ReviewSearch } from '#lib/reviewSearch.svelte.js';
	import { Scans } from '#lib/scans.svelte.js';
	import { FIELDS } from '#lib/keys.js';
	import { describeScore } from '#lib/scores.js';
	import { SpeakerNames } from '#lib/speakerNames.svelte.js';
	import { go, guardDraft, leaveThen } from '#lib/nav.svelte.js';
	import { shortcutsHeld, type ReviewFind } from '#lib/state.svelte.js';
	import { TranslationDoubts as Doubts } from '#lib/translationDoubts.svelte.js';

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
	/** A single model's error rate on this document, once pages are reviewed. */
	const ownScore = $derived(
		job && report && setups.length === 1 && report.scores[0]
			? describeScore(report.scores[0], job.task, m)
			: null
	);
	/** A YouTube video is transcribed like a recording but watched on YouTube. */
	const online = $derived(source?.kind === 'youtube');
	/** A transcript imported from a subtitle file (#674), with its recording or none. */
	const imported = $derived(source?.kind === 'captions');
	/** A placed extraction imported from PAGE or ALTO XML (#699), with a scan or none. */
	const importedOcr = $derived(source?.kind === 'ocr_xml');
	// svelte-ignore state_referenced_locally
	const scans = new Scans(jobId, () => review.reloadScan());
	let scansLoaded = false;
	$effect(() => {
		if (importedOcr && !scansLoaded) {
			scansLoaded = true;
			void scans.load();
		}
	});
	const pairedScan = $derived(source && importedOcr ? scans.of(source.id) : null);
	const hasPairedScan = $derived(
		importedOcr && (pairedScan !== null || source?.imported_ocr?.scan != null)
	);
	const recording = $derived(
		source?.kind === 'audio' || source?.kind === 'video' || online || imported
	);
	const timed = $derived(current.find((v) => v.segments.length > 0) ?? current[0]);
	/** The turn the player is at (from 0 in `timed`'s lines, -1 for none) and whether it plays. */
	let heard = $state<Heard>({ line: -1, playing: false });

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
	const loadRegions = $derived(offerRegions || importedOcr);
	// svelte-ignore state_referenced_locally
	const regions = new Regions(jobId, sourceId);
	$effect(() => regions.load(setups[0]?.id, index, base, loadRegions, (lead ?? current[0])?.piece));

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

	// Where a translation is worth reading again: the passage chosen, marked in both texts.
	const doubts = new Doubts(review, () => lead);
	doubts.follow({
		pane: () => textPane,
		text: () => base,
		editing: () => editing !== null,
		redrawn: () => [reading, showDiff, readings.selected]
	});

	const taken = new ReadingsTaken(readings, differences, {
		textPane: () => textPane,
		witnesses: () => witnesses.length,
		take: async (e, text) => (lead ? review.take(lead, e, text) : null)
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
			taken.forget();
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
	// svelte-ignore state_referenced_locally
	/** Where it can be looked for: the other documents of a project this one is in. */
	const elsewhere = new Elsewhere(jobId, sourceId);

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
			class="btn"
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
		<!-- In several projects, the passage's menu names each. -->
		{#if elsewhere.documents.length === 1}
			{const of = $derived(elsewhere.documents[0])}
			<button
				class="btn"
				title={m.reuse.elsewhereHint}
				onmousedown={(e) => e.preventDefault()}
				onclick={() => elsewhere.find(of, base.slice(at.start, at.end))}
			>
				<Icon name="elsewhere" size={14} /><span class="label">{m.reuse.elsewhere}</span>
			</button>
		{/if}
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
	{:else if imported && source}
		<ImportedPane
			{jobId}
			setupId={current[0]?.setup_id}
			{source}
			{index}
			segments={timed?.segments ?? []}
			seek={finder.seek}
			onheard={(now) => (heard = now)}
		/>
	{:else if importedOcr && source && !hasPairedScan}
		<ImportedOcrPane {source} {index} {scans} {regions} />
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

{#snippet band()}
	{#if importedOcr && source && hasPairedScan && scans.ready}
		<div class="scan-band">
			<ScanChoice
				file={source.file_name}
				scan={pairedScan}
				none={m.ocrXml.noneHere}
				busy={scans.action.busy}
				onpair={(paths) => void scans.pair(source.id, paths)}
				onunpair={() => scans.unpair(source.id)}
			/>
			{#if scans.action.error}
				<p class="error" role="alert">{scans.action.error}</p>
			{/if}
		</div>
	{/if}
	<TranslationDoubts
		{doubts}
		pageName={labelOf}
		onshow={() => (originalChosen = true)}
		ongoto={goTo}
	/>
{/snippet}

{#snippet tools()}
	{#if witnesses.length > 0 && !editing}
		<DifferencesBar
			count={entries.length}
			compared={differences.received === witnesses.length}
			none={setups.length > 1 ? m.review.noDifferences : m.review.noneChanged}
			bind:marked={showDiff}
			onstep={(delta) => readings.step(delta)}
		/>
	{/if}
{/snippet}

{#snippet foot()}
	<ScoreFoot
		{report}
		{setups}
		{ownScore}
		{lead}
		compared={witnesses.some((w) => w.key !== 'model')}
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
	{band}
	showResult={editing !== null || readings.pinned}
	foundIn={heard.chosen ? heard : null}
	reviewed={lead && lead.ai_text !== null && !editing ? lead.reviewed : null}
	onreviewed={toggleReviewed}
	onstep={step}
	source={recording
		? 'player'
		: importedOcr
			? hasPairedScan
				? 'scan'
				: 'player'
			: source?.kind === 'text' || showOriginal
				? 'text'
				: 'scan'}
	piece={labelOf(lead ?? current[0])}
	original={current[0]?.original_file ?? null}
	preview={review.preview}
	text={lead?.source_text ?? review.text}
	span={doubts.inOriginal}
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
			hint={imported
				? m.transcripts.editHint
				: job?.task === 'translation' && kept?.segments.length
					? m.transcripts.editLinesHint
					: undefined}
			revert={imported
				? m.transcripts.backToImported
				: importedOcr
					? m.ocrXml.backToImported
					: undefined}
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
		<PieceNotes {setups} views={current} />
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
					onuse={(text) => void taken.use(e, text)}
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
			{imported}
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
		onuse={(e, text) => void taken.use(e, text)}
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
	{elsewhere}
/>

<style>
	.scan-band {
		display: grid;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-5);
		border-bottom: 1px solid var(--line);
		background: var(--surface-1);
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
</style>
