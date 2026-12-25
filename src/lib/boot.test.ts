import { describe, expect, it, vi } from 'vitest';
import type { JobSummary } from './bindings/JobSummary.js';
import type { ProjectSummary } from './bindings/ProjectSummary.js';
import type { Settings } from './bindings/Settings.js';

// The app's answers after a command `kalamu-cli` handed to it changed them.
const shell = vi.hoisted(() => ({
	settings: {} as unknown,
	keys: [] as unknown[],
	jobs: [] as unknown[],
	projects: [] as unknown[],
	labels: 0
}));
vi.mock('./tauri.js', () => ({
	api: {
		getSettings: async () => shell.settings,
		keyStatus: async () => shell.keys,
		listJobs: async () => shell.jobs,
		listProjects: async () => shell.projects,
		setShellLabels: async () => {
			shell.labels++;
		}
	},
	on: {},
	onDragging: async () => () => undefined,
	openUrl: async () => undefined
}));

const { app, serversChanged } = await import('./state.svelte.js');
const { applyStateChanged } = await import('./boot.svelte.js');

describe('what the command line changed through the app', () => {
	it('has the settings read again, so a save from the window does not put the old ones back', async () => {
		app.settings = { language: 'en', theme: 'light' } as unknown as Settings;
		shell.settings = { language: 'en', theme: 'dark' };
		applyStateChanged('settings');
		await vi.waitFor(() => expect(app.settings?.theme).toBe('dark'));
		// The language did not move: the words outside the window are not sent again.
		expect(shell.labels).toBe(0);
		shell.settings = { language: 'fr', theme: 'dark' };
		applyStateChanged('settings');
		await vi.waitFor(() => expect(app.locale).toBe('fr'));
		expect(shell.labels).toBe(1);
	});

	it('has the keys read again, and the servers listed again by what lists them', async () => {
		shell.keys = [{ provider: 'gemini', saved: true, local: false }];
		applyStateChanged('keys');
		await vi.waitFor(() => expect(app.keys).toEqual(shell.keys));
		const before = serversChanged.times;
		applyStateChanged('servers');
		expect(serversChanged.times).toBe(before + 1);
	});

	it('shows a job under its new name, and leaves the screens of those deleted', async () => {
		const job = (id: string, name: string) => ({ id, name }) as unknown as JobSummary;
		app.jobs = [job('letters', 'Letters'), job('diary', 'Diary')];
		app.view = { name: 'jobs', jobId: 'letters' };
		shell.jobs = [job('letters', 'Letters, 1912'), job('diary', 'Diary')];
		applyStateChanged('jobs');
		await vi.waitFor(() => expect(app.jobs[0].name).toBe('Letters, 1912'));
		expect(app.view).toEqual({ name: 'jobs', jobId: 'letters' });

		shell.jobs = [job('diary', 'Diary')];
		applyStateChanged('jobs');
		await vi.waitFor(() => expect(app.view).toEqual({ name: 'jobs' }));
		expect(app.jobs.map((j) => j.id)).toEqual(['diary']);
	});

	it('lists the projects again, and leaves the screens of those deleted', async () => {
		const project = (id: string, kept: boolean) =>
			({ project: { id, kept_here: kept } }) as unknown as ProjectSummary;
		app.projects = [project('letters', false), project('interviews', false)];
		app.view = { name: 'projects', projectId: 'interviews' };
		shell.projects = [project('letters', true), project('interviews', false)];
		applyStateChanged('projects');
		await vi.waitFor(() => expect(app.projects).toEqual(shell.projects));
		expect(app.view).toEqual({ name: 'projects', projectId: 'interviews' });

		shell.projects = [project('letters', true)];
		applyStateChanged('projects');
		await vi.waitFor(() => expect(app.view).toEqual({ name: 'projects' }));
	});
});
