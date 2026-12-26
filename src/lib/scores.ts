// Error rates against the researcher's review, as the engine computes them (`job_scores`,
// `compare_source`), said in plain words for the job page and the review.

import type { MeasuredAgainst } from './bindings/MeasuredAgainst.js';
import type { ReferenceFrom } from './bindings/ReferenceFrom.js';
import type { SetupScore } from './bindings/SetupScore.js';
import type { Task } from './bindings/Task.js';
import { formatDate, formatPercent, type Messages } from './i18n/index.js';

/**
 * An error rate as "one in how many": `none` when nothing was wrong, `many` at one in two or
 * worse, otherwise a whole number rounded as people say it: to two significant figures (1 in
 * 71, not 1 in 71.4; 1 in 830, not 1 in 833).
 */
export function oneIn(rate: number): number | 'none' | 'many' {
	if (rate <= 0) return 'none';
	const n = 1 / rate;
	if (n < 2) return 'many';
	return n < 10 ? Math.round(n) : Number(n.toPrecision(2));
}

/**
 * A rate as a percentage, or past 100% said as such: a model whose text is much longer than the
 * corrected one has more errors than it has characters, and *1,170.2%* reads as a fault (#418).
 */
export function formatRate(rate: number, m: Messages): string {
	return rate > 1 ? m.scores.over : formatPercent(rate);
}

/**
 * A set-up's score in a sentence: "1.4% of characters and 5.2% of words wrong (about 1
 * character in 71), on 12 reviewed pages". `null` when no page has a reference.
 */
export function describeScore(score: SetupScore, task: Task, m: Messages): string | null {
	if (score.cer === null || score.wer === null) return null;
	const n = score.scored_pages;
	const on = task === 'audio_transcription' ? m.scores.parts(n) : m.scores.pages(n);
	const plain = oneIn(score.cer);
	// The same characters, white space aside, are the same words too.
	if (plain === 'none') return m.scores.noErrors(on);
	const said = m.scores.rates(formatRate(score.cer, m), formatRate(score.wer, m));
	// A sentence of its own, even where it begins with *more than 100%*.
	const rates = said.charAt(0).toLocaleUpperCase(m.locale.tag) + said.slice(1);
	const words =
		plain === 'many'
			? m.scores.many
			: m.scores.oneIn(new Intl.NumberFormat(m.locale.tag).format(plain));
	return m.scores.summary(rates, words, on);
}

/** A sentence on a comparison's reference: `{job}` in it is where the name of `job` goes. */
export interface AgainstLine {
	text: string;
	job: ReferenceFrom | null;
}

/**
 * What a comparison made from finished work is measured against (#361), in a sentence: the
 * earlier job (its name a link to it; none once it is deleted), the day its corrections were
 * frozen, and how much they cover. When several jobs gave it (#643), one for all of them, then
 * one for each.
 */
export function describeAgainst(against: MeasuredAgainst, task: Task, m: Messages): AgainstLine[] {
	const t = m.jobs.compare;
	const amount = task === 'audio_transcription' ? t.parts : t.pages;
	const much = (x: MeasuredAgainst | ReferenceFrom) =>
		[amount(x.pages), t.documents(x.documents), x.corrected_pages] as const;
	const s = m.scores;
	const say = (job: ReferenceFrom, named: typeof s.against, deleted: typeof s.against) => {
		const words = job.job_name === null ? deleted : named;
		return { text: words(formatDate(job.frozen_at), ...much(job)), job };
	};
	if (against.from.length === 1) {
		return [say(against.from[0], s.against, s.againstDeleted)];
	}
	return [
		{ text: s.againstSeveral(against.from.length, ...much(against)), job: null },
		...against.from.map((job) => say(job, s.againstFrom, s.againstFromDeleted))
	];
}

/** The same with the jobs' names in their places, a line each. */
export function againstText(against: MeasuredAgainst, task: Task, m: Messages): string {
	return describeAgainst(against, task, m)
		.map((line) => line.text.replace('{job}', () => line.job?.job_name ?? ''))
		.join('\n');
}

/** What a set-up's score in a comparison leaves out: the pages of the reference it could not be
 * scored on, and the documents scored whole because it cut them otherwise. */
export function scoreNotes(score: SetupScore, task: Task, m: Messages): string[] {
	const notes: string[] = [];
	const unscored = score.unscored_pages ?? 0;
	if (unscored > 0) {
		const t = m.jobs.compare;
		notes.push(
			m.scores.unscored(
				unscored,
				task === 'audio_transcription' ? t.parts(unscored) : t.pages(unscored)
			)
		);
	}
	if ((score.whole_documents ?? 0) > 0) notes.push(m.scores.whole(score.whole_documents ?? 0));
	return notes;
}
