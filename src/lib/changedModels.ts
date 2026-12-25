// A model of the researcher's own server that changed since its trial (#372): `ollama pull` of
// a newer version, or another model copied under its name. Before a job starts, resumes or
// retries its failed pages, and above a job whose pages failed, each server its set-ups use is
// asked quietly what it holds now, and a model whose digest is no longer its trial's is said
// to have changed, with the offer to try it again. The job is never refused for it. A server that
// gave no digest at the trial cannot tell, and is not asked.

import type { OwnServer } from './bindings/OwnServer.js';
import type { Setup } from './bindings/Setup.js';
import { listNames, messages } from './i18n/index.js';
import { changedOnServer } from './servers.js';
import { api } from './tauri.js';

/** A model a job uses, as its set-ups name it. */
export interface UsedModel {
	provider: string;
	model: string;
}

/** A model changed on its server since its trial. */
export interface ChangedModel {
	server: OwnServer;
	model: string;
}

/** The models of `used` (the step that combines included) on servers of the researcher's own
 *  whose digest on the server is no longer their trial's. A server that does not answer, or
 *  gives no digest, says nothing: the job's first page will say it if it matters. Only the
 *  servers `may` allows are asked: any before a job, which wakes its server anyway. */
export async function changedModels(
	used: UsedModel[],
	may: (server: OwnServer) => boolean = () => true
): Promise<ChangedModel[]> {
	let servers: OwnServer[];
	try {
		servers = (await api.listServers()).filter(may);
	} catch {
		return [];
	}
	const found = await Promise.all(
		servers.map(async (server) => {
			const models = server.models.filter(
				(o) => o.digest && used.some((u) => u.provider === server.id && u.model === o.id)
			);
			if (models.length === 0) return [];
			try {
				const now = await api.findServer(
					server.address,
					null,
					server.id,
					server.key,
					server.another_computer
				);
				return models
					.filter((o) =>
						changedOnServer(
							o,
							now.models.find((x) => x.id === o.id)
						)
					)
					.map((o) => ({ server, model: o.id }));
			} catch {
				return [];
			}
		})
	);
	return found.flat();
}

/** The models used by set-ups, the step that combines each included. */
export function usedBy(
	setups: { provider: string; model: string; merge?: { provider: string; model: string } | null }[]
): UsedModel[] {
	return setups.flatMap((s) => [
		{ provider: s.provider, model: s.model },
		...(s.merge ? [{ provider: s.merge.provider, model: s.merge.model }] : [])
	]);
}

/** The changed models named, “model” on “server”, as one list. */
export function namesOf(changed: ChangedModel[]): string {
	const s = messages().servers;
	return listNames(changed.map((c) => s.modelOn(c.model, c.server.name)));
}

/**
 * Says the changed models before work starts, offering to try them again first: true to go on.
 * Choosing to try them first opens Settings › Ollama and other servers, where *Try again* is.
 */
export async function mayUseChanged(used: UsedModel[]): Promise<boolean> {
	const changed = await changedModels(used);
	if (changed.length === 0) return true;
	const s = messages().servers;
	const { ask } = await import('./dialogs.js');
	const go = await ask(s.changedBeforeJob(namesOf(changed), changed.length), {
		ok: s.startAnyway,
		cancel: s.tryFirst
	});
	if (go) return true;
	const nav = await import('./nav.svelte.js');
	nav.go({ name: 'settings', tab: 'servers' });
	return false;
}

/** As {@link mayUseChanged}, for a job already made, resumed or its failed pages retried: its
 *  set-ups as the app keeps them. A job that cannot be read goes on, as before this was asked. */
export async function mayResumeChanged(job: string): Promise<boolean> {
	let setups: Setup[];
	try {
		setups = (await api.getJob(job)).setups;
	} catch {
		return true;
	}
	return mayUseChanged(usedBy(setups));
}
