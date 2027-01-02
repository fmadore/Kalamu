<script lang="ts">
	// What New job reads: the files or the videos' links, several images as the pages of one
	// document, a long document tried on a few pages first, a volume from a digital library, and
	// the files another task reads, set aside, or that no task does: subtitles, imported instead.
	import BibliographyOffer from './BibliographyOffer.svelte';
	import FileList from './FileList.svelte';
	import LibraryDialog from './LibraryDialog.svelte';
	import LinkList from './LinkList.svelte';
	import OcrXmlImport from './OcrXmlImport.svelte';
	import PageOrder from './PageOrder.svelte';
	import SampleOffer from './SampleOffer.svelte';
	import SetAsideNotice from './SetAsideNotice.svelte';
	import SubtitlesImport from './SubtitlesImport.svelte';
	import type { RecordingPieces } from '#lib/bindings/RecordingPieces.js';
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import type { Mode } from '#lib/newJob.js';
	import type { JobChoices } from '#lib/newJobChoices.svelte.js';
	import type { JobFiles } from '#lib/newJobFiles.svelte.js';
	import { longest, offersSample, SAMPLE_PAGES } from '#lib/newJobSample.js';
	import type { FromProject } from '#lib/state.svelte.js';

	let {
		files,
		choices,
		recordings,
		project,
		onpick,
		onerror
	}: {
		files: JobFiles;
		choices: JobChoices;
		/** The pieces each long recording is cut into, as the estimate counts them. */
		recordings: RecordingPieces[];
		/** The project New job was opened from. */
		project?: FromProject;
		/** Changes the form to another task. */
		onpick: (task: Mode) => Promise<void>;
		/** What to say went wrong; none once it no longer holds. */
		onerror: (message: string | null) => void;
	} = $props();
	const m = messages();

	const sources = $derived(files.sources);
	/** Add from a digital library (IIIF) is open. */
	let libraryOpen = $state(false);

	const failed = (e: unknown) => onerror(describeError(e, m));

	/** Moves the files set aside to a task that reads them. */
	async function switchTo(next: Mode) {
		const move = files.setAside?.move ?? [];
		files.setAside = null;
		await onpick(next);
		await files.add(move);
	}
</script>

<!-- The form's own state, written through functions: this step is handed it, never owns it. -->
{#if choices.mode === 'youtube'}
	<LinkList
		bind:links={() => files.list, (list) => (files.list = list)}
		bind:pasted={() => files.typedLinks, (typed) => (files.typedLinks = typed)}
		checking={files.inspecting}
		onadd={() => files.addLinks()}
	/>
{:else}
	<FileList
		bind:files={() => files.list, (list) => (files.list = list)}
		task={choices.task}
		inspecting={files.inspecting}
		onadd={(paths) => files.add(paths)}
		photos={files.photos}
		looking={files.sides.checking}
		pages={files.pages}
		paged={choices.pagedIds}
		bibliography={choices.bibliography}
		onleaveout={(id) => files.leaveOut(id)}
		onlibrary={choices.rule.page_documents ? () => (libraryOpen = true) : undefined}
		onimport={choices.task === 'audio_transcription' ? () => files.subtitles.open() : undefined}
		onimportocr={choices.task === 'text_extraction' ? () => files.ocrXml.open() : undefined}
		onextracttext={choices.rule.reads_text_layer
			? () => void onpick('text_extraction').catch(failed)
			: undefined}
		{recordings}
	/>
	{#if files.oneOffered}
		<PageOrder
			bind:grouping={() => files.grouping, (grouping) => (files.grouping = grouping)}
			bind:doc={() => files.pageDoc, (doc) => (files.pageDoc = doc)}
			bind:name={() => files.docName, (name) => (files.docName = name)}
			bind:byHand={() => files.byHand, (byHand) => (files.byHand = byHand)}
			sorting={files.sorting}
			onnatural={() => void files.orderPages(true)}
		/>
	{/if}
	{#if choices.bibliography}<BibliographyOffer pages={files.pages} />{/if}
	<!-- A long document: a few pages first, a sample the results step also shows. -->
	{#if offersSample(choices.task, choices.paged, sources) && (!choices.sample || choices.sampleSpread)}
		<SampleOffer
			pages={longest(sources)}
			n={choices.sample ? choices.samplePages : SAMPLE_PAGES}
			chosen={choices.sample}
			two={choices.drafts.length > 1}
			comparable={choices.drafts.length > 1 || choices.secondDraft() !== null}
			ontry={(two) => choices.trySample(two)}
			onevery={() => choices.readEveryPage()}
		/>
	{/if}
{/if}

{#if files.setAside}
	<SetAsideNotice
		aside={files.setAside}
		mode={choices.mode}
		onswitch={(reader) => switchTo(reader).catch(failed)}
		ondismiss={() => (files.setAside = null)}
	/>
{/if}

<SubtitlesImport subtitles={files.subtitles} {project} />
<OcrXmlImport ocrXml={files.ocrXml} {project} />

{#if libraryOpen}
	<LibraryDialog
		onclose={() => (libraryOpen = false)}
		ondone={(fetched) => {
			libraryOpen = false;
			files.addLibrary(fetched);
		}}
	/>
{/if}
