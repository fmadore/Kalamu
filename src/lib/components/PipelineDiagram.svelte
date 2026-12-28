<script lang="ts">
	// How a task's work is split and put back together, drawn with the user's own files once
	// they are added: a PDF's pages, a recording's pieces, the prompt's fields, the model that
	// combines a table of contents' pages. It plays once when
	// a task is chosen and on request; at rest, and under reduced motion, it shows its last frame.
	// Each step is a list item with its words, so the drawing itself is only decoration.
	import Icon from './Icon.svelte';
	import type { InspectedFile } from '#lib/bindings/InspectedFile.js';
	import { messages } from '#lib/i18n/index.js';
	import type { Mode, YoutubeAsk } from '#lib/newJob.js';
	import {
		diagramSources,
		fieldNamesOf,
		isLaidOut,
		pageCount,
		pieceCount,
		questionsOf,
		stagesFor
	} from '#lib/pipeline.js';
	import PipelineDrawing from './PipelineDrawing.svelte';
	import PipelineLayout from './PipelineLayout.svelte';

	let {
		mode,
		ask = 'transcript',
		files,
		fields,
		records = false,
		bibliography = false,
		questions = [],
		models,
		mergeModels = [],
		searchable = [],
		untimed = [],
		sample = null,
		samplePageNumbers = [],
		pieceMinutes,
		play
	}: {
		mode: Mode;
		/** What a YouTube video is asked for: a transcript, or a description or summary drawn
		 * as an analysis's fields. */
		ask?: YoutubeAsk;
		files: InspectedFile[];
		/** The chosen prompt's fields, for an analysis or a table of contents' entries; for
		 * records, their columns. */
		fields: string[];
		/** Whether the analysis is records: one row per entry, read page by page. */
		records?: boolean;
		/** Whether those entries are the works publications cite. */
		bibliography?: boolean;
		/** The closed questions asked, as the chosen set words them. */
		questions?: string[];
		/** Names of the chosen models. */
		models: string[];
		/** Names of the models that combine a table of contents' pages. */
		mergeModels?: string[];
		/** Names of the chosen models that report where text sits, so a searchable PDF can be
		 * written: none when they return text only. */
		searchable?: string[];
		/** Names of the chosen transcription models that give no timestamps. */
		untimed?: string[];
		/** Pages of each document a sample reads (*Try on a few pages first*); null for all. */
		sample?: number | null;
		/** The pages read of the first document when they are not all of them, as the engine gives
		 * them: a sample's, spread through it (#215), or those chosen in it (#664). Empty
		 * otherwise, the pages then counted from 1. */
		samplePageNumbers?: number[];
		/** How long a recording's pieces are with the models chosen, in minutes; twenty while
		 * not known. */
		pieceMinutes?: number;
		/** Counts the times a task was chosen; each one plays the diagram again. */
		play: number;
	} = $props();

	const m = messages();

	let replays = $state(0);
	const run = $derived(play + replays);

	const sources = $derived(diagramSources(files));
	const first = $derived(sources[0]);
	const videos = $derived(mode === 'youtube');
	/** Closed questions are asked: of files, or of a YouTube video. */
	const deciding = $derived(mode === 'quick_decision' || (videos && ask === 'quick_decision'));
	const fieldNames = $derived(deciding ? questionsOf(questions, m) : fieldNamesOf(fields, m));
	const stages = $derived(
		stagesFor(
			{
				mode,
				ask,
				files,
				fields,
				records,
				bibliography,
				models,
				mergeModels,
				searchable,
				untimed,
				pieceMinutes
			},
			m
		)
	);

	/** The pages the job reads: those chosen, or a sample's few, not the document's. */
	const pages = $derived(sample === null ? pageCount(first) : Math.min(pageCount(first), sample));
	const pieces = $derived(pieceCount(first));
</script>

<figure class={['diagram', { playing: run > 0 }]}>
	<figcaption class="head">
		<span class="title">{m.pipeline.title}</span>
		<button class="btn sm ghost replay" onclick={() => replays++}>
			<Icon name="replay" size={14} />{m.pipeline.replay}
		</button>
	</figcaption>
	{#key run}
		<ol
			class={[
				'stages',
				{
					analysis: (mode === 'analysis' && !records) || mode === 'quick_decision',
					records: mode === 'references' || (mode === 'analysis' && records),
					contents: mode === 'contents'
				}
			]}
			style="--n: {stages.length}"
		>
			{#each stages as stage, i (stage.art)}
				<li class="stage" style="--i: {i}">
					{#if i > 0}<span class="connector">
							<Icon name={stage.also ? 'plus' : 'chevron'} size={14} />
						</span>{/if}
					<div class="art" aria-hidden="true">
						{#if isLaidOut(stage.art)}
							<PipelineLayout
								kind={stage.art}
								{pages}
								pageNumbers={samplePageNumbers}
								{sources}
								{videos}
								{fieldNames}
							/>
						{:else}
							<PipelineDrawing
								kind={stage.art}
								{pages}
								{pieces}
								pageNumbers={samplePageNumbers}
								pieced={mode === 'audio_transcription' && pieces > 1}
							/>
						{/if}
					</div>
					<p class="caption">{stage.caption}</p>
					{#each stage.detail ?? [] as line (line)}<p class="detail mono" title={line}>
							{line}
						</p>{/each}
					{#if stage.note}<p class="note">{stage.note}</p>{/if}
				</li>
			{/each}
		</ol>
	{/key}
</figure>

<style>
	/* A quiet panel under the tasks; each step is a column, read left to right. */
	.diagram {
		container-type: inline-size;
		margin: var(--space-3) 0 0;
		padding: var(--space-2) var(--space-4) var(--space-4);
		border-radius: var(--radius-card);
		background: var(--surface-1);
	}

	.title {
		font-size: var(--type-xs);
		font-weight: 500;
		color: var(--text-secondary);
	}

	.stages {
		display: grid;
		grid-template-columns: repeat(var(--n), minmax(0, 1fr));
		gap: var(--space-5);
		margin: var(--space-2) 0 0;
		padding: 0;
		list-style: none;
	}

	/* An analysis and a quick decision have three steps, and their table needs the room. */
	.stages.analysis {
		grid-template-columns: minmax(0, 0.8fr) minmax(0, 1fr) minmax(0, 1.3fr);
	}

	/* Records end with their table of entries, which needs the room. */
	.stages.records {
		grid-template-columns: minmax(0, 0.8fr) minmax(0, 1fr) minmax(0, 1fr) minmax(0, 1.3fr);
	}

	/* A table of contents ends with its table, which needs room for titles. */
	.stages.contents {
		grid-template-columns: minmax(0, 0.8fr) minmax(0, 1fr) minmax(0, 1fr) minmax(0, 1.4fr);
	}

	.stage {
		position: relative;
		display: grid;
		align-content: start;
		gap: var(--space-1);
		min-width: 0;
	}

	.connector {
		position: absolute;
		top: calc(44px - 7px);
		left: calc(-1 * var(--space-5) / 2 - 7px);
		color: var(--line-hover);
	}

	.art {
		display: grid;
		place-items: center;
		height: 88px;
	}

	/* A drawing never leaves its step; one with a width of its own keeps it. */
	:where(.art) > :global(*) {
		min-width: 0;
		max-width: 100%;
	}

	.caption {
		margin: 0;
		font-size: var(--type-xs);
		line-height: 1.4;
		color: var(--text-secondary);
		text-align: center;
	}

	.note {
		margin: 0;
		font-size: 0.75rem;
		line-height: 1.4;
		color: var(--text-muted);
		text-align: center;
	}

	.detail {
		margin: 0;
		overflow: hidden;
		font-size: 0.75rem;
		color: var(--text-muted);
		text-align: center;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	/* Playing: each step in turn, then its marks. The resting styles are the last frame, so
	   reduced motion (which removes every animation) shows it whole. */
	.playing .stage {
		--at: calc(var(--i) * 650ms);
		animation: appear 360ms ease-out var(--at) both;
	}

	.playing .connector {
		animation: appear 240ms ease-out calc(var(--at) - 120ms) both;
	}

	@keyframes appear {
		from {
			opacity: 0;
			transform: translateY(3px);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.replay {
			display: none;
		}
	}

	/* A narrow form: two steps a row, read in order, without the arrows. */
	@container (max-width: 34rem) {
		.stages,
		.stages.analysis,
		.stages.records,
		.stages.contents {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			row-gap: var(--space-4);
		}
		.connector {
			display: none;
		}
		/* The table, the point of both, keeps a whole row. */
		.analysis .stage:last-child {
			grid-column: 1 / -1;
		}
	}
</style>
