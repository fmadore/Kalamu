<script lang="ts">
	// The graphics processor the offline engines use, on Windows and Linux: Whisper, the OCR
	// models and the language models follow the one checkbox, and the choice of card when there
	// are two or more. Shown by Settings › Offline models above the first engine, under a heading
	// of its own, once Whisper's helper or the llama.cpp builds found a device.
	import { describeError } from '#lib/errors.js';
	import { messages } from '#lib/i18n/index.js';
	import { api } from '#lib/tauri.js';
	import { app, refreshOffline } from '#lib/state.svelte.js';
	import { sayFailure, toast } from '#lib/toast.svelte.js';

	let {
		graphics
	}: {
		/** The graphics processor in use (the one chosen when it is there, else Kalamu's own). */
		graphics: string;
	} = $props();

	const m = messages();

	/** The usable graphics processors, best first: a choice among them only when there are two.
	 *  Two identical cards share a name, which chooses the first: listed once. */
	const devices = $derived([...new Set(app.offline?.graphics_processors ?? [])]);
	/** The device chosen, or `''` for Kalamu's own choice, as it is when the name stored is no
	 *  longer among those found. */
	const chosenDevice = $derived.by(() => {
		const name = app.settings?.graphics_processor ?? null;
		return name !== null && devices.includes(name) ? name : '';
	});

	/** Another device chosen: saved as the checkbox is, the checkbox's name following it. */
	function chooseDevice(name: string) {
		if (!app.settings) return;
		app.settings.graphics_processor = name === '' ? null : name;
		void useGraphics();
	}

	/** Saved, then the status read again: the speeds shown follow the device. */
	async function useGraphics() {
		if (!app.settings) return;
		try {
			await api.saveSettings($state.snapshot(app.settings));
		} catch (e) {
			toast(describeError(e, m), { kind: 'error' });
		} finally {
			await refreshOffline().catch(sayFailure);
		}
	}
</script>

{#if app.settings}
	<div class="graphics">
		<label class="inline small">
			<input
				type="checkbox"
				bind:checked={app.settings.ocr_graphics_processor}
				onchange={useGraphics}
			/>
			{m.settings.ocrGraphics(graphics)}
		</label>
		<p class="muted small">{m.settings.ocrGraphicsHint}</p>
		{#if devices.length > 1}
			<label class="field device">
				<span>{m.settings.graphicsDevice}</span>
				<select
					value={chosenDevice}
					disabled={!app.settings.ocr_graphics_processor}
					onchange={(e) => chooseDevice(e.currentTarget.value)}
					aria-describedby="graphics-device-hint"
				>
					<option value="">{m.settings.graphicsDeviceAuto(devices[0])}</option>
					{#each devices as name (name)}
						<option value={name}>{name}</option>
					{/each}
				</select>
			</label>
			<p class="muted small" id="graphics-device-hint">{m.settings.graphicsDeviceHint}</p>
		{/if}
	</div>
{/if}

<style>
	.graphics {
		display: grid;
		gap: var(--space-1);
	}
	.small {
		font-size: var(--type-sm);
	}
	/* Wide enough for a card's full name, as narrow as Settings' other choices otherwise. */
	.device {
		max-width: 24rem;
		margin-top: var(--space-2);
	}
	.inline {
		display: inline-flex;
		gap: var(--space-2);
		align-items: center;
	}
</style>
