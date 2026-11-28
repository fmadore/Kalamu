// A project kept on this computer (#282): what the interface offers for its documents. The
// shell and the engine refuse any other engine whatever is offered; this only keeps the choices
// to those that would be accepted.

import type { Catalog } from './bindings/Catalog.js';
import type { ProjectSummary } from './bindings/ProjectSummary.js';
import { staysHere } from './catalogText.js';

/** Whether the project is kept on this computer, among the projects listed. */
export function isKept(projects: ProjectSummary[], projectId: string | undefined): boolean {
	if (!projectId) return false;
	return projects.some((p) => p.project.id === projectId && p.project.kept_here != null);
}

/** The catalogue with only the providers on this computer and their models: an engine inside
 * Kalamu, or a server of the researcher's own at a local address. */
export function onThisComputer(catalog: Catalog): Catalog {
	const kept = new Set(catalog.providers.filter((p) => staysHere(catalog, p.id)).map((p) => p.id));
	return {
		...catalog,
		providers: catalog.providers.filter((p) => kept.has(p.id)),
		models: catalog.models.filter((m) => kept.has(m.provider))
	};
}

/** The catalogue a project's choices offer: kept, only what is on this computer. */
export function catalogFor(catalog: Catalog, kept: boolean): Catalog {
	return kept ? onThisComputer(catalog) : catalog;
}
