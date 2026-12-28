import { describe, expect, it } from 'vitest';
import type { Task } from './bindings/Task.js';
import { YOUTUBE_ASKS } from './newJob.js';
import { shownReading, shownTask } from './shownTask.js';

describe('what a YouTube video is listed as', () => {
	it('is what New job calls it, whatever was asked of it', () => {
		for (const { task } of YOUTUBE_ASKS) {
			expect(shownTask({ task, youtube: true })).toBe('youtube');
			expect(shownTask({ task })).toBe(task);
		}
	});

	it('is its transcript among a document’s readings, an analysis keeping its name', () => {
		const shown = (task: Task) => shownReading(task, 'youtube');
		expect(shown('audio_transcription')).toBe('youtube');
		expect(shown('analysis')).toBe('analysis');
		expect(shownReading('audio_transcription', 'audio')).toBe('audio_transcription');
	});
});
