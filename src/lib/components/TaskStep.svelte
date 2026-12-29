<script lang="ts">
	// New job's task step: the task, and the diagram of its work drawn with the form's own files,
	// prompt and models.
	import PipelineDiagram from './PipelineDiagram.svelte';
	import TaskPicker from './TaskPicker.svelte';
	import type { Catalog } from '#lib/bindings/Catalog.js';
	import type { ExportFormat } from '#lib/bindings/ExportFormat.js';
	import type { InspectedFile } from '#lib/bindings/InspectedFile.js';
	import type { ModelInfo } from '#lib/bindings/ModelInfo.js';
	import type { Preset } from '#lib/bindings/Preset.js';
	import type { RecordingPieces } from '#lib/bindings/RecordingPieces.js';
	import type { SourceFile } from '#lib/bindings/SourceFile.js';
	import { localiseFields, messages } from '#lib/i18n/index.js';
	import type { Mode, YoutubeAsk } from '#lib/newJob.js';
	import { type Draft, givesTimestamps, mergeInfo } from '#lib/newJobModels.js';
	import { columnsOf } from '#lib/records.js';
	import { countsBySource, recounted } from '#lib/fileNotes.js';

	let {
		mode,
		ask = 'transcript',
		suggested = [],
		forVideos = false,
		files,
		sources,
		presets,
		drafts,
		records,
		bibliography = false,
		questions = [],
		catalog,
		offeredFormats,
		namesOf,
		sample,
		samplePageNumbers = [],
		recordings = [],
		play,
		onpick
	}: {
		mode: Mode;
		/** What a YouTube video is asked for, which the diagram draws. */
		ask?: YoutubeAsk;
		suggested?: Mode[];
		forVideos?: boolean;
		files: InspectedFile[];
		/** The files as the job reads them: images read as one document are one source. */
		sources: SourceFile[];
		presets: Preset[];
		drafts: Draft[];
		/** Whether the analysis is records: one row per entry, read page by page. */
		records: boolean;
		/** Whether those entries are the works publications cite. */
		bibliography?: boolean;
		/** The closed questions a quick decision asks, as the chosen set words them. */
		questions?: string[];
		catalog: Catalog;
		/** Export formats offered for the chosen set-ups, from Rust (`resolve_setups`). */
		offeredFormats: ExportFormat[];
		/** Distinct names of the chosen models matching a test. */
		namesOf: (test: (model: ModelInfo | undefined) => boolean) => string[];
		/** Pages of each document a sample reads; null for all. */
		sample: number | null;
		/** The pages read of the first document when they are a sample's or those chosen, as the
		 * estimate gives them. */
		samplePageNumbers?: number[];
		/** Each recording's pieces with the models chosen, as the estimate counts them. */
		recordings?: RecordingPieces[];
		/** Times a task was picked, so its diagram plays; opening New job shows it at rest. */
		play: number;
		onpick: (mode: Mode) => void;
	} = $props();
	const m = messages();

	/** The files as the job reads them, for the diagram: the document in place of its images.
	 * Each is found in an index, so a folder of thousands is not gone through for each (#584). */
	const readFiles = $derived.by<InspectedFile[]>(() => {
		const added = new Map(files.map((f) => [f.source?.id, f]));
		const counts = countsBySource(recordings);
		return sources.map((s) =>
			recounted(
				added.get(s.id) ?? { path: s.path, source: s, warnings: [], error: null, pieces: null },
				counts
			)
		);
	});
	/** The chosen analysis's fields; for records, the columns of their repeating group. */
	const chosenFields = $derived.by(() => {
		const preset = presets.find((p) => p.id === drafts[0]?.presetId);
		const schema = localiseFields(preset?.id, preset?.schema);
		return (records ? columnsOf(schema) : (schema?.fields ?? [])).map((f) => f.label);
	});
	/** The models that combine a table of contents' pages, for the diagram. */
	const mergeNames = $derived([
		...new Set(drafts.map((d) => mergeInfo(catalog, d)?.name ?? d.mergeModel).filter(Boolean))
	]);
	/** The chosen models that can also write a searchable PDF, for the diagram. */
	const searchableFrom = $derived(
		offeredFormats.includes('searchable_pdf') ? namesOf((model) => model?.layout === true) : []
	);
</script>

<section class="step" aria-labelledby="task-label">
	<h2 id="task-label">{m.newJob.taskLabel}</h2>
	<TaskPicker {mode} {suggested} {forVideos} {onpick} />
	<PipelineDiagram
		{mode}
		{ask}
		files={readFiles}
		fields={chosenFields}
		{records}
		{bibliography}
		{questions}
		models={namesOf((model) => model !== undefined)}
		mergeModels={mergeNames}
		searchable={searchableFrom}
		untimed={namesOf((model) => model !== undefined && !givesTimestamps(model))}
		{sample}
		{samplePageNumbers}
		pieceMinutes={recordings[0]?.piece_minutes}
		{play}
	/>
</section>
