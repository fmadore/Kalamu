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

	it('is not mistaken for the works a publication cites, which are an analysis too', () => {
		expect(shownTask({ task: 'analysis', references: true })).toBe('references');
		expect(shownTask({ task: 'analysis' })).toBe('analysis');
	});

	it('is not a transcription when no model made it', () => {
		expect(shownTask({ task: 'audio_transcription', imported: true })).toBe('imported');
		expect(shownReading('audio_transcription', 'captions')).toBe('imported');
		// Its text may well be given to a model.
		expect(shownReading('translation', 'captions')).toBe('translation');
	});

	it('is its transcript among a document’s readings, an analysis keeping its name', () => {
		const shown = (task: Task) => shownReading(task, 'youtube');
		expect(shown('audio_transcription')).toBe('youtube');
		expect(shown('analysis')).toBe('analysis');
		expect(shownReading('audio_transcription', 'audio')).toBe('audio_transcription');
	});
});
