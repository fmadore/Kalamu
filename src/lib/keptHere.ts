// A project kept on this computer (#282). What is offered for its documents is Rust's to say
// (`task_choices` and `resolve_setups` asked with `kept_here`, which keep the choices to the
// engines on this computer); the shell and the engine refuse any other engine whatever is
// offered. The interface only tells which projects are kept.

import type { ProjectSummary } from './bindings/ProjectSummary.js';

/** Whether the project is kept on this computer, among the projects listed. */
export function isKept(projects: ProjectSummary[], projectId: string | undefined): boolean {
	if (!projectId) return false;
	return projects.some((p) => p.project.id === projectId && p.project.kept_here != null);
}
