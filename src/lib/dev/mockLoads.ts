// How a server's model runs, and how long its pages took, in the browser preview (#375), as the
// engine reports them: the trial of a model that reads pages says what `/api/ps` said of it
// (gemma3:12b partly in the graphics memory, as in Ollama's documented answer; any other on the
// processor, as on a computer with no graphics card); a job started on a server says it once the
// model is loaded; and once a model has read pages on a server, New job says how long a page
// took. Development builds only.

import { emit } from '@tauri-apps/api/event';
import type { ModelLoad } from '../bindings/ModelLoad.js';
import type { PagePace } from '../bindings/PagePace.js';

/** The models that have read pages on a server, by `provider/model`. */
const read = new Set<string>();

/** What the server says of `model` once loaded. */
export function loadOf(model: string): ModelLoad {
	const size = model === 'gemma3:12b' ? 10342436864 : 5_100_000_000;
	const graphics = model === 'gemma3:12b' ? 6442450944 : 0;
	return {
		model,
		size_bytes: size,
		graphics_bytes: graphics,
		context: 16384,
		until: new Date(Date.now() + 15 * 60 * 1000).toISOString(),
		place: graphics === 0 ? 'processor' : graphics < size ? 'partly' : 'graphics',
		graphics_percent: Math.floor((graphics * 100) / size)
	};
}

/** A job started on `provider`'s `model`: the server says how it runs, and its pages count. */
export function loadedForJob(job: string, provider: string, model: string): void {
	read.add(`${provider}/${model}`);
	void emit('progress', {
		type: 'model_loaded',
		job_id: job,
		provider,
		model,
		load: loadOf(model)
	});
}

/** How long a page took for a model that has read pages on its server; nothing otherwise. */
export function paceOf(provider: string, model: string): PagePace | undefined {
	return read.has(`${provider}/${model}`)
		? { seconds: 14.2, pages: 2, loading_seconds: 9.5 }
		: undefined;
}
