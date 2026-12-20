import { describe, expect, it, vi } from 'vitest';

vi.mock('./tauri.js', () => ({ api: {}, openUrl: async () => undefined }));

const { screenOf } = await import('./nav.svelte.js');

describe('screens', () => {
	it('tells a screen changed apart from a change inside it (#461)', () => {
		const project = screenOf({ name: 'projects', projectId: 'p1', pane: 'documents' });
		expect(screenOf({ name: 'projects', projectId: 'p1', pane: 'search' })).toBe(project);
		expect(screenOf({ name: 'projects', projectId: 'p1', documentId: 'd1' })).toBe(project);
		expect(screenOf({ name: 'projects', projectId: 'p2' })).not.toBe(project);
		expect(screenOf({ name: 'projects' })).not.toBe(project);
		const page = screenOf({ name: 'review', jobId: 'j', sourceId: 's', index: 0 });
		expect(screenOf({ name: 'review', jobId: 'j', sourceId: 's', index: 3 })).toBe(page);
		expect(screenOf({ name: 'review', jobId: 'j', sourceId: 't' })).not.toBe(page);
		expect(screenOf({ name: 'jobs', jobId: 'j' })).not.toBe(screenOf({ name: 'jobs' }));
	});
});
