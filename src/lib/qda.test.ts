import { describe, expect, it } from 'vitest';
import type { Job } from './bindings/Job.js';
import { quotingSetups } from './qda.js';

const setup = (id: string, type: string) => ({
	id,
	prompt: { schema: { fields: [{ key: 'f', label: 'F', kind: { type } }] } }
});

describe('quotingSetups', () => {
	it('keeps an analysis’s set-ups whose fields quote the text', () => {
		const job = {
			task: 'analysis',
			setups: [setup('a', 'text'), setup('b', 'cited'), { id: 'c', prompt: { schema: null } }]
		} as unknown as Job;
		expect(quotingSetups(job).map((s) => s.id)).toEqual(['b']);
	});

	it('offers nothing for another task', () => {
		const job = { task: 'audio_transcription', setups: [setup('b', 'cited')] } as unknown as Job;
		expect(quotingSetups(job)).toEqual([]);
	});
});
