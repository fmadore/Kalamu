import { describe, expect, it } from 'vitest';
import type { ProjectSummary } from './bindings/ProjectSummary.js';
import { isKept } from './keptHere.js';

function summary(id: string, kept: boolean): ProjectSummary {
	return {
		project: {
			id,
			name: id,
			description: '',
			archived: false,
			source_defaults: {},
			kept_here: kept ? 1_700_000_000_000 : undefined,
			created_at: 0,
			updated_at: 0
		},
		documents: 0,
		collections: 0,
		jobs: 0
	};
}

describe('a project kept on this computer', () => {
	it('is told from the list of projects', () => {
		const projects = [summary('a', true), summary('b', false)];
		expect(isKept(projects, 'a')).toBe(true);
		expect(isKept(projects, 'b')).toBe(false);
		expect(isKept(projects, 'c')).toBe(false);
		expect(isKept(projects, undefined)).toBe(false);
	});
});
