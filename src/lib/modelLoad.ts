// How a model runs on its server, and how long a page takes there, put into words (#375). Where
// the model runs is the engine's (`LoadPlace`, from the two sizes the server gave); this only
// chooses the sentence and formats the figures in the interface's language.

import type { ModelLoad } from './bindings/ModelLoad.js';
import type { PagePace } from './bindings/PagePace.js';
import type { Messages } from './i18n/index.js';

/** A size in memory, in gigabytes with one decimal (megabytes under one). */
export function memorySize(m: Messages, bytes: number): string {
	const number = (value: number, decimals: number) =>
		new Intl.NumberFormat(m.locale.tag, { maximumFractionDigits: decimals }).format(value);
	return bytes >= 1e9
		? m.modelLoad.gigabytes(number(bytes / 1e9, 1))
		: m.modelLoad.megabytes(number(bytes / 1e6, 0));
}

/** Seconds as said: one decimal under ten, whole above. */
export function seconds(value: number, tag: string): string {
	return new Intl.NumberFormat(tag, { maximumFractionDigits: value < 10 ? 1 : 0 }).format(value);
}

/** The one sentence for where the model runs: wholly in the graphics memory, partly (with
 * what helps), or on the processor (said as what it is, not as a fault). */
export function loadSentence(m: Messages, load: ModelLoad): string {
	const size = memorySize(m, load.size_bytes);
	switch (load.place) {
		case 'graphics':
			return m.modelLoad.graphics(load.model, size);
		case 'partly':
			return m.modelLoad.partly(
				load.model,
				new Intl.NumberFormat(m.locale.tag, { style: 'percent' }).format(
					load.graphics_percent / 100
				),
				size
			);
		case 'processor':
			return m.modelLoad.processor(load.model, size);
	}
}

/** The details beside it, where the server gave them: the context, and when it unloads. */
export function loadDetails(m: Messages, load: ModelLoad): string[] {
	const details: string[] = [];
	if (load.context) {
		details.push(m.modelLoad.context(new Intl.NumberFormat(m.locale.tag).format(load.context)));
	}
	const until = load.until ? new Date(load.until) : null;
	if (until && !Number.isNaN(until.getTime())) {
		details.push(m.modelLoad.until(until.toLocaleTimeString(m.locale.tag, { timeStyle: 'short' })));
	}
	return details;
}

/** How long a page took on a server, for New job's estimate. */
export function paceSentence(m: Messages, pace: PagePace): string {
	const tag = m.locale.tag;
	return pace.loading_seconds
		? m.modelLoad.paceLoading(seconds(pace.seconds, tag), seconds(pace.loading_seconds, tag))
		: m.modelLoad.pace(seconds(pace.seconds, tag));
}
