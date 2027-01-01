import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { ProjectSummary } from './bindings/ProjectSummary.js';

const {
	listProjects,
	updateProject,
	archiveProjectApi,
	deleteProjectApi,
	projectView,
	ask,
	forgetBrief
} = vi.hoisted(() => ({
	listProjects: vi.fn<() => Promise<ProjectSummary[]>>(),
	updateProject: vi.fn<(id: string, name: string, description: string) => Promise<void>>(),
	archiveProjectApi: vi.fn<(id: string, archived: boolean) => Promise<void>>(),
	deleteProjectApi: vi.fn<(id: string) => Promise<void>>(),
	projectView: vi.fn<(id: string) => Promise<{ copied_originals: number }>>(),
	ask: vi.fn<(message: string) => Promise<boolean>>(),
	forgetBrief: vi.fn<(id: string) => void>()
}));

vi.mock('./tauri.js', () => ({
	api: {
		listProjects,
		updateProject,
		archiveProject: archiveProjectApi,
		deleteProject: deleteProjectApi,
		projectView
	},
	listenWhileMounted: () => () => {},
	onDrop: () => Promise.resolve(() => {})
}));
vi.mock('./dialogs.js', () => ({ ask }));
vi.mock('./interviewBrief.svelte.js', () => ({ forgetBrief }));

import { archiveProject, deleteProject, renameProject } from './projectActions.svelte.js';
import { app } from './state.svelte.js';

const summary = (
	id: string,
	name: string,
	description = 'Notes',
	archived = false
): ProjectSummary => ({
	project: {
		id,
		name,
		description,
		archived,
		source_defaults: {},
		created_at: 1,
		updated_at: 1
	},
	documents: 2,
	collections: 1,
	jobs: 1
});

beforeEach(() => {
	listProjects.mockReset();
	updateProject.mockReset();
	archiveProjectApi.mockReset();
	deleteProjectApi.mockReset();
	projectView.mockReset();
	ask.mockReset();
	forgetBrief.mockReset();

	app.projects = [summary('p1', 'Archive A', 'Keep this description'), summary('p2', 'Archive B')];
	app.view = { name: 'projects', projectId: 'p1' };
	listProjects.mockResolvedValue(app.projects);
	updateProject.mockResolvedValue(undefined);
	archiveProjectApi.mockResolvedValue(undefined);
	deleteProjectApi.mockResolvedValue(undefined);
	projectView.mockResolvedValue({ copied_originals: 0 });
	ask.mockResolvedValue(true);
});

describe('renameProject', () => {
	it('trims the new name, preserves the description and refreshes the list', async () => {
		const renamed = await renameProject('p1', '  Renamed Archive  ');
		expect(renamed).toBe(true);
		expect(updateProject).toHaveBeenCalledWith('p1', 'Renamed Archive', 'Keep this description');
		expect(listProjects).toHaveBeenCalledTimes(1);
	});

	it('skips empty or unchanged names without calling the shell', async () => {
		expect(await renameProject('p1', '   ')).toBe(false);
		expect(await renameProject('p1', 'Archive A')).toBe(false);
		expect(updateProject).not.toHaveBeenCalled();
	});
});

describe('archiveProject', () => {
	it('navigates away to Projects home when archiving the currently open project', async () => {
		app.view = { name: 'projects', projectId: 'p1' };
		await archiveProject('p1', true);
		expect(archiveProjectApi).toHaveBeenCalledWith('p1', true);
		expect(app.view).toEqual({ name: 'projects' });
		expect(listProjects).toHaveBeenCalledTimes(1);
	});

	it('keeps the current screen when archiving a different project or restoring one', async () => {
		app.view = { name: 'projects', projectId: 'p1' };
		await archiveProject('p2', true);
		expect(app.view).toEqual({ name: 'projects', projectId: 'p1' });

		await archiveProject('p1', false);
		expect(app.view).toEqual({ name: 'projects', projectId: 'p1' });
	});
});

describe('deleteProject', () => {
	it('uses copied_originals in the confirmation prompt and cancels cleanly when declined', async () => {
		projectView.mockResolvedValue({ copied_originals: 3 });
		ask.mockResolvedValue(false);
		const deleted = await deleteProject('p1');
		expect(deleted).toBe(false);
		expect(ask).toHaveBeenCalledWith(expect.stringContaining('the 3 files'));
		expect(deleteProjectApi).not.toHaveBeenCalled();
		expect(app.view).toEqual({ name: 'projects', projectId: 'p1' });
	});

	it('deletes the project, clears its brief, navigates away and refreshes the list', async () => {
		app.view = { name: 'projects', projectId: 'p1', documentId: 'd1' };
		const deleted = await deleteProject('p1');
		expect(deleted).toBe(true);
		expect(deleteProjectApi).toHaveBeenCalledWith('p1');
		expect(forgetBrief).toHaveBeenCalledWith('p1');
		expect(app.view).toEqual({ name: 'projects' });
		expect(listProjects).toHaveBeenCalledTimes(1);
	});
});
