<script lang="ts">
	// The speakers of a recording, as an edition lists who speaks: each model label, or name of an
	// imported transcript, with the name the researcher gives it. Names are a layer over the
	// output, applied here and in every file; the output keeps its own labels. What is typed is the review's to hold
	// (`SpeakerNames`), as this list goes while the transcript is corrected.
	import type { PieceView } from '#lib/bindings/PieceView.js';
	import type { Setup } from '#lib/bindings/Setup.js';
	import type { SpeakerRole } from '#lib/bindings/SpeakerRole.js';
	import { siglum } from '#lib/apparatus.js';
	import { Action } from '#lib/action.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import type { Role, SpeakerNames } from '#lib/speakerNames.svelte.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		jobId,
		sourceId,
		setups,
		views,
		typed,
		manyPieces,
		imported = false,
		onsaved
	}: {
		jobId: string;
		sourceId: string;
		setups: Setup[];
		/** The piece under review, one view per set-up. */
		views: PieceView[];
		/** The names and roles typed, not saved yet. */
		typed: SpeakerNames;
		/** A recording sent in several pieces, where a label may change person between pieces. */
		manyPieces: boolean;
		/** A transcript imported from a subtitle file, whose names are the file's. */
		imported?: boolean;
		onsaved: () => void | Promise<void>;
	} = $props();

	const m = messages();
	/** Saving names, what went wrong said under the list. */
	const action = new Action();
	/** The set-up whose names are being saved, whose button waits meanwhile. */
	let saving = $state<string | null>(null);

	const ROLES: SpeakerRole[] = ['interviewer', 'interlocutor', 'interpreter', 'other'];

	/** The set-ups that labelled speakers in this piece, with their siglum. */
	const named = $derived(
		setups.flatMap((s, i) => {
			const v = views.find((x) => x.setup_id === s.id);
			const labels = v ? [...new Set([...v.speakers, ...Object.keys(v.speaker_names)])] : [];
			return v && labels.length > 0 ? [{ setup: s, siglum: siglum(i), view: v, labels }] : [];
		})
	);

	async function save(setup: Setup, view: PieceView) {
		saving = setup.id;
		await action.run(async () => {
			const sent = typed.whole(view);
			await api.saveSpeakerNames(jobId, { setup_id: setup.id, source_id: sourceId, ...sent });
			await onsaved();
			typed.saved(setup.id, sent);
			toast(imported ? m.transcripts.namesSaved : m.review.namesSaved);
		});
		saving = null;
	}
</script>

{#if named.length > 0}
	<section class="speakers" aria-labelledby="speakers-title">
		<h2 id="speakers-title">{m.review.speakers}</h2>
		<p class="muted hint">{imported ? m.transcripts.speakersHint : m.review.speakersHint}</p>
		{#each named as { setup, siglum: s, view, labels } (setup.id)}
			<form
				class="witness"
				onsubmit={(e) => {
					e.preventDefault();
					void save(setup, view);
				}}
			>
				{#if named.length > 1}<i class="siglum">{s}</i>{/if}
				{#each labels as label (label)}
					<div class="speaker">
						<span class="label-name mono">{label}</span>
						<input
							type="text"
							dir="auto"
							placeholder={m.review.speakerPlaceholder}
							aria-label={m.review.speakerName(label)}
							value={typed.name(view, label)}
							oninput={(e) => typed.typeName(setup.id, label, e.currentTarget.value)}
						/>
						<select
							aria-label={m.review.speakerRole(label)}
							value={typed.role(view, label)}
							onchange={(e) => typed.chooseRole(setup.id, label, e.currentTarget.value as Role)}
						>
							<option value="">{m.review.speakerRoles.none}</option>
							{#each ROLES as role (role)}
								<option value={role}>{m.review.speakerRoles[role]}</option>
							{/each}
						</select>
					</div>
				{/each}
				<div class="actions">
					<button class="btn sm" type="submit" disabled={saving === setup.id}>
						{m.review.saveNames}
					</button>
				</div>
			</form>
		{/each}
		{#if manyPieces}<p class="muted hint">{m.review.speakersPieces}</p>{/if}
		{#if action.error}<p class="error" role="alert">{action.error}</p>{/if}
	</section>
{/if}

<style>
	.speakers {
		margin-top: var(--space-6);
		padding-top: var(--space-4);
		border-top: 1px solid var(--line);
		container-type: inline-size;
	}
	.speakers h2 {
		font-size: var(--type-sm);
		margin-bottom: var(--space-1);
	}
	.hint {
		margin-bottom: var(--space-3);
	}
	.witness {
		display: grid;
		gap: var(--space-2);
		margin-bottom: var(--space-4);
	}
	.speaker {
		display: grid;
		grid-template-columns: minmax(5.5rem, 8.5rem) minmax(10rem, 1fr) minmax(8.5rem, 11.5rem);
		gap: var(--space-2) var(--space-3);
		align-items: center;
	}
	.speaker input,
	.speaker select {
		min-width: 0;
		width: 100%;
	}
	.label-name {
		font-size: var(--type-xs);
		color: var(--text-secondary);
		overflow-wrap: anywhere;
	}
	@container (max-width: 30rem) {
		.speaker {
			grid-template-columns: minmax(9rem, 1fr) minmax(8.5rem, 11rem);
			gap: var(--space-1) var(--space-2);
		}
		.label-name {
			grid-column: 1 / -1;
		}
	}
	@container (max-width: 20rem) {
		.speaker {
			grid-template-columns: 1fr;
			gap: var(--space-1);
		}
	}
	@media (max-width: 820px) {
		.speaker {
			grid-template-columns: 1fr;
			gap: var(--space-1);
		}
	}
</style>
