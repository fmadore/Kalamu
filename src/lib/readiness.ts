// What the app was told of this computer (`app.keys`, `app.offline`), read for what is shown:
// a provider's key saved, something installed offline, language data present, an offline
// model's pace. Whether a model can run now is not worked out here: Rust says it of each model
// a form is offered and of each set-up chosen (`task_choices`, `resolve_setups`, #498; read
// through `taskChoices.svelte.ts`).

import { modelsOf } from './offlineList.js';
import { app } from './state.svelte.js';

export function hasKey(provider: string): boolean {
	return app.keys.some((k) => k.provider === provider && k.saved);
}

/** Whether something installed on this computer can run a job without a key, as Rust says of
 * its engines and their files (`OfflineStatus.can_work`). */
export function canWorkOffline(): boolean {
	return app.offline?.can_work ?? false;
}

/** Whether Kalamu can work yet: a key saved for a provider, a server of the researcher's own
 * that asks for none, or something installed offline. An engine on this computer asks for no key
 * either, but runs nothing until something is installed for it. Until then Kalamu opens on
 * Settings, with a welcome there. */
export function readyToWork(): boolean {
	return app.keys.some((k) => k.saved && !k.local) || canWorkOffline();
}

/** The languages a download of language data reads, by its id (`tesseract-fra`); `null` for an
 * id that is not language data. */
export function languageDataOf(id: string): string[] | null {
	return modelsOf(app.offline, 'tesseract').find((d) => d.id === id)?.languages ?? null;
}

/**
 * For an offline OCR model, the seconds a page has taken on this computer, rounded, or `null`
 * before it has read any; `undefined` for any other model.
 */
export function secondsPerPage(model: string): number | null | undefined {
	if (!modelsOf(app.offline, 'ocr').some((s) => s.id === model)) return undefined;
	const seconds = app.offline?.ocr_seconds_per_page[model];
	return seconds === undefined ? null : Math.max(1, Math.round(seconds));
}

/** Whether an offline OCR model's next page uses the graphics processor, wholly or in part. */
export function onGraphics(model: string): boolean {
	return (app.offline?.ocr_devices[model] ?? 'cpu') !== 'cpu';
}

/** The chosen languages whose language data, for an engine that needs it, is not downloaded. */
export function missingLanguageData(codes: string[]): string[] {
	const data = modelsOf(app.offline, 'tesseract');
	return codes.filter((code) => {
		const file = data.find((d) => d.languages.includes(code));
		return file !== undefined && !file.installed;
	});
}
