<script lang="ts">
	// The speakers of a recording, as an edition lists who speaks: each model label with the name
	// the researcher gives it. Names are a layer over the model's output, applied here and in
	// every file; the output keeps its own labels.
	import type { PieceView } from '#lib/bindings/PieceView.js';
	import type { Setup } from '#lib/bindings/Setup.js';
	import type { SpeakerRole } from '#lib/bindings/SpeakerRole.js';
	import { siglum } from '#lib/apparatus.js';
	import { Action } from '#lib/action.svelte.js';
	import { messages } from '#lib/i18n/index.js';
	import { toast } from '#lib/toast.svelte.js';
	import { api } from '#lib/tauri.js';

	let {
		jobId,
		sourceId,
		setups,
		views,
		manyPieces,
		onsaved
	}: {
		jobId: string;
		sourceId: string;
		setups: Setup[];
		/** The piece under review, one view per set-up. */
		views: PieceView[];
		/** A recording sent in several pieces, where a label may change person between pieces. */
		manyPieces: boolean;
		onsaved: () => void | Promise<void>;
	} = $props();

	const m = messages();
	let drafts = $state<Record<string, Record<string, string>>>({});
	let roleDrafts = $state<Record<string, Record<string, SpeakerRole | ''>>>({});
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

	// Start each set-up's fields from the names and roles already saved.
	$effect(() => {
		for (const { setup, view } of named) {
			drafts[setup.id] ??= { ...view.speaker_names };
			if (!roleDrafts[setup.id]) {
				const initial: Record<string, SpeakerRole | ''> = {};
				for (const [k, r] of Object.entries(view.speaker_roles ?? {})) {
					if (r) initial[k] = r;
				}
				roleDrafts[setup.id] = initial;
			}
		}
	});

	async function save(setup: Setup, view: PieceView) {
		saving = setup.id;
		await action.run(async () => {
			const names = { ...view.speaker_names, ...drafts[setup.id] };
			const mergedRoles = { ...(view.speaker_roles ?? {}), ...roleDrafts[setup.id] };
			const roles: Record<string, SpeakerRole> = {};
			for (const [k, r] of Object.entries(mergedRoles)) {
				if (r) roles[k] = r;
			}
			await api.saveSpeakerNames(jobId, { setup_id: setup.id, source_id: sourceId, names, roles });
			await onsaved();
			toast(m.review.namesSaved);
		});
		saving = null;
	}
</script>

{#if named.length > 0}
	<section class="speakers" aria-labelledby="speakers-title">
		<h2 id="speakers-title">{m.review.speakers}</h2>
		<p class="muted hint">{m.review.speakersHint}</p>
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
					<div class="row">
						<span class="label-name mono">{label}</span>
						<input
							type="text"
							dir="auto"
							placeholder={m.review.speakerPlaceholder}
							aria-label={m.review.speakerName(label)}
							value={drafts[setup.id]?.[label] ?? ''}
							oninput={(e) => {
								drafts[setup.id] = { ...drafts[setup.id], [label]: e.currentTarget.value };
							}}
						/>
						<select
							class="role-select"
							aria-label={m.review.speakerRole(label)}
							value={roleDrafts[setup.id]?.[label] ?? ''}
							onchange={(e) => {
								roleDrafts[setup.id] = {
									...roleDrafts[setup.id],
									[label]: e.currentTarget.value as SpeakerRole | ''
								};
							}}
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
		font-size: var(--type-xs);
		margin-bottom: var(--space-3);
	}
	.witness {
		display: grid;
		gap: var(--space-2);
		margin-bottom: var(--space-4);
	}
	.row {
		display: grid;
		grid-template-columns: minmax(5.5rem, 8.5rem) minmax(10rem, 1fr) minmax(8.5rem, 11.5rem);
		gap: var(--space-2) var(--space-3);
		align-items: center;
	}
	.row input,
	.row select {
		min-width: 0;
		width: 100%;
	}
	.label-name {
		font-size: var(--type-xs);
		color: var(--text-secondary);
		overflow-wrap: anywhere;
	}
	.actions {
		display: flex;
	}
	.error {
		color: var(--danger-text);
	}
	@container (max-width: 30rem) {
		.row {
			grid-template-columns: minmax(9rem, 1fr) minmax(8.5rem, 11rem);
			gap: var(--space-1) var(--space-2);
		}
		.label-name {
			grid-column: 1 / -1;
		}
	}
	@container (max-width: 20rem) {
		.row {
			grid-template-columns: 1fr;
			gap: var(--space-1);
		}
	}
	@media (max-width: 820px) {
		.row {
			grid-template-columns: 1fr;
			gap: var(--space-1);
		}
	}
</style>
