// `?view=review-cut-otherwise`: the interview of 42 minutes read by two models that cut it at
// different lengths, as a comparison made from finished work leaves it: in two parts of 21
// minutes and in three of 14. Development builds only.

import type { Job } from '../bindings/Job.js';
import type { PieceView } from '../bindings/PieceView.js';
import type { SetupScore } from '../bindings/SetupScore.js';
import { audioJob, audioPieces, audioSetup } from './mockJobs.js';

const shorter = {
	...audioSetup,
	id: '00000000-0000-0000-0000-0000000000c2',
	label: 'gemini-transcribe-1',
	provider: 'gemini',
	model: 'gemini-transcribe-1'
};

export const cutJob: Job = {
	...audioJob,
	id: '00000000-0000-0000-0000-0000000000jc',
	name: 'Entretiens Ouagadougou (comparaison)',
	setups: [audioSetup, shorter],
	status: 'completed'
};

/** The parts of one set-up, each `minutes` long, with what it read in each. */
function cut(setup: typeof audioSetup, minutes: number, texts: string[]): PieceView[] {
	const length = minutes * 60_000;
	return texts.map((text, index) => ({
		...audioPieces()[0],
		setup_id: setup.id,
		index,
		piece: {
			kind: 'segment',
			index,
			start_ms: index * length,
			end_ms: (index + 1) * length
		},
		ai_text: text,
		model_version: setup.model,
		segments: [{ start_ms: 0, end_ms: 1_800, speaker: 'Speaker 1', text }]
	}));
}

/** The pieces of both, which keep what is corrected in the session. */
export const cutPieces: PieceView[] = [
	...cut(audioSetup, 21, ['Premier tiers, moitié du deuxième', 'La suite, jusqu’à la fin']),
	...cut(shorter, 14, ['Premier tiers', 'Deuxième tiers', 'Troisième tiers'])
];

/** Where a set-up's own part is heard on the stand-in tone: six seconds of it for the first,
 * four for the second, which tells whose part plays. */
export function cutAudio(setupId: string): { start_ms: number; end_ms: number } {
	return setupId === shorter.id
		? { start_ms: 1_000, end_ms: 5_000 }
		: { start_ms: 2_000, end_ms: 8_000 };
}

/** The first set-up's two parts reviewed: the second is scored over the whole recording. */
export function cutScores(): SetupScore[] {
	const score = { wer: 0.05, cost_usd: 0.02 };
	return [
		{ ...score, setup_id: audioSetup.id, label: audioSetup.label, cer: 0, scored_pages: 1 },
		{
			...score,
			setup_id: shorter.id,
			label: shorter.label,
			cer: 0.031,
			scored_pages: 2,
			whole_documents: 1
		}
	];
}
