// The names of a source's pieces in the review: in the menu of pages, over the source, under
// each page in the strip.

import type { CutReason } from './bindings/CutReason.js';
import type { OtherLetters } from './bindings/OtherLetters.js';
import type { PieceRef } from './bindings/PieceRef.js';
import type { PieceView } from './bindings/PieceView.js';
import type { ResultWarning } from './bindings/ResultWarning.js';
import type { Segment } from './bindings/Segment.js';
import type { SetupId } from './bindings/SetupId.js';
import { formatUsd, type Messages } from './i18n/index.js';

/** A time in a recording, as hours, minutes and seconds: "01:02:03". */
export function clock(ms: number): string {
	const s = Math.floor(ms / 1000);
	return [s / 3600, (s / 60) % 60, s % 60]
		.map((n) => String(Math.floor(n)).padStart(2, '0'))
		.join(':');
}

/** Whether a line is being heard `seconds` into its recording. */
export function sounding(segment: Segment, seconds: number): boolean {
	return seconds * 1000 >= Number(segment.start_ms) && seconds * 1000 < Number(segment.end_ms);
}

/** The line to go to for moment `ms` of a piece: the one that begins then, else the last begun by
 * then; -1 when none is. */
export function lineAt(segments: readonly Segment[], ms: number): number {
	const begins = segments.findIndex((s) => Number(s.start_ms) === ms);
	return begins >= 0 ? begins : segments.findLastIndex((s) => Number(s.start_ms) <= ms);
}

/** A piece's text as the review shows it: the correction, else the model's. */
export function shownText(v: PieceView | undefined): string {
	return v?.corrected_text ?? v?.ai_text ?? '';
}

/** A piece's full name: "Page 3", "Page 3, left half", "Passage 2", "From 00:10:00". A whole
 * YouTube video is a video, any other whole source a document. */
export function pieceLabel(piece: PieceRef, m: Messages, online = false): string {
	switch (piece.kind) {
		case 'page':
			return piece.half
				? m.review.pageHalf(piece.number, piece.half)
				: m.review.page(String(piece.number));
		case 'whole':
			return online ? m.review.video : m.review.document;
		case 'passage':
			return m.review.passage(piece.number);
		case 'chapter':
			return m.review.chapter(piece.number, piece.title ?? null, piece.part ?? null);
		case 'turns':
			return m.review.turns(piece.number, piece.first, piece.last);
		case 'segment':
			return m.review.segment(clock(piece.start_ms));
	}
}

/** A piece's name in the review: as [`pieceLabel`] names it, with the label the researcher gave
 * a page of a document of images in New job (#52) after it. */
export function pieceName(
	view: { piece: PieceRef; page_label?: string },
	m: Messages,
	online = false
): string {
	const base = pieceLabel(view.piece, m, online);
	return view.page_label ? m.review.pageLabelled(base, view.page_label) : base;
}

/** A piece's short name in the strip: the number of a page ("3", "3l") or of a passage, which
 * need not follow one another (some chosen, a sample spread through a document); any other piece
 * its place among the source's, counted from 0 and named from 1. */
export function pieceNumber(piece: PieceRef, place: number, m: Messages): string {
	if (piece.kind === 'page' && piece.half) {
		return m.review.pageHalfShort(piece.number, piece.half);
	}
	return String('number' in piece ? piece.number : place + 1);
}

/**
 * A list of pages as the engine writes it ("1, 3-5, 8 (left)"), with the halves named in the
 * interface language ("8 (gauche)"), for reading and correcting.
 */
export function typedPages(pages: string, m: Messages): string {
	return pages.replace(
		/\((left|right)\)/g,
		(_, half: 'left' | 'right') => `(${m.units.halves[half]})`
	);
}

/** A list of pages as typed in the interface language, with the halves as the engine reads them. */
export function enginePages(pages: string, m: Messages): string {
	// The words are letters only, so they need no escaping in a pattern.
	return (['left', 'right'] as const).reduce(
		(text, half) => text.replace(new RegExp(m.units.halves[half], 'gi'), half),
		pages
	);
}

/** What a piece cost, after its model's name: " · $0.003", or " · From cache" for a piece
 * answered from an earlier reading, which was not paid for again (the result keeps the cost
 * of the call that made it); nothing when the cost is not known. */
export function pieceCost(view: PieceView | undefined, m: Messages): string {
	if (view?.status === 'cached') return ` · ${m.status.cached}`;
	return view?.cost_usd ? ` · ${formatUsd(view.cost_usd)}` : '';
}

/** Why an answer stopped before its end, as the review says it: at the model's length limit,
 * by the provider's filter, for another reason, or by Kalamu for repeating itself (a reason a
 * kept answer never has, the piece failing instead, but said all the same). */
export function cutOffText(reason: CutReason | undefined, m: Messages): string {
	switch (reason) {
		case 'filter':
			return m.review.truncatedFilter;
		case 'other':
			return m.review.truncatedOther;
		case 'repetition':
			return m.review.truncatedRepetition;
		case 'limit':
		case undefined:
			return m.review.truncated;
	}
}

/** The set-ups, by their place, whose answer for this piece stopped before its end, gathered by
 * why it stopped, each with its sentence: the limit first, then a filter, then the rest. */
export function cutOffNotes(
	setups: readonly SetupId[],
	current: readonly PieceView[],
	m: Messages
): { text: string; setups: number[] }[] {
	const reasons: CutReason[] = ['limit', 'filter', 'other', 'repetition'];
	return reasons.flatMap((reason) => {
		const cut = setups.flatMap((id, i) => {
			const view = current.find((v) => v.setup_id === id);
			return view?.truncated && (view.cut_reason ?? 'limit') === reason ? [i] : [];
		});
		return cut.length > 0 ? [{ text: cutOffText(reason, m), setups: cut }] : [];
	});
}

/** A quality warning noticed on a piece's answer (#466), as the review says it. */
export function resultWarningText(warning: ResultWarning, m: Messages): string {
	switch (warning) {
		case 'no_speakers':
			return m.review.warningNoSpeakers;
		case 'empty_transcript':
			return m.review.warningEmptyTranscript;
		case 'bad_timestamps':
			return m.review.warningBadTimestamps;
		case 'untranslated':
			return m.review.warningUntranslated;
	}
}

/** The set-ups, by their place, whose answer for this piece carried a quality warning (#466),
 * gathered by warning in a fixed order. */
export function resultWarningNotes(
	setups: readonly SetupId[],
	current: readonly PieceView[],
	m: Messages
): { text: string; setups: number[] }[] {
	const kinds: ResultWarning[] = [
		'no_speakers',
		'empty_transcript',
		'bad_timestamps',
		'untranslated'
	];
	return kinds.flatMap((warning) => {
		const flagged = setups.flatMap((id, i) => {
			const view = current.find((v) => v.setup_id === id);
			return view?.warnings?.includes(warning) ? [i] : [];
		});
		return flagged.length > 0 ? [{ text: resultWarningText(warning, m), setups: flagged }] : [];
	});
}

/** Stretches without words named one by one, before the others are only counted. */
const STRETCHES_NAMED = 5;

/** The set-ups, by their place, whose transcript of this piece says nothing for a minute or more
 * (#687), with when, in the recording: a silence of it, or speech the model left out. */
export function wordlessNotes(
	setups: readonly SetupId[],
	current: readonly PieceView[],
	m: Messages
): { text: string; setups: number[] }[] {
	const list = new Intl.ListFormat(m.locale.tag, { type: 'conjunction' });
	const notes: { text: string; setups: number[] }[] = [];
	setups.forEach((id, i) => {
		const view = current.find((v) => v.setup_id === id);
		const stretches = view?.wordless ?? [];
		if (!view || stretches.length === 0) return;
		const begins = view.piece.kind === 'segment' ? Number(view.piece.start_ms) : 0;
		const named = stretches
			.slice(0, STRETCHES_NAMED)
			.map((s) => m.review.fromTo(clock(begins + s.from_ms), clock(begins + s.to_ms)));
		const more = stretches.length - named.length;
		const text = m.review.wordless(
			list.format(more > 0 ? [...named, m.review.moreStretches(more)] : named)
		);
		const same = notes.find((note) => note.text === text);
		if (same) same.setups.push(i);
		else notes.push({ text, setups: [i] });
	});
	return notes;
}

/** `Cyrillic in “dáлары”`, each word kept apart from the sentence, whose order an Arabic one would
 * turn round. */
function lettersText(found: OtherLetters, m: Messages, list: Intl.ListFormat): string {
	const words = found.words.map((word) => m.review.quotedWord(`\u2068${word}\u2069`));
	if (found.more > 0) words.push(m.review.moreWords(found.more));
	const named = list.format(words);
	if (found.alphabet === 'other') return named;
	return m.review.lettersIn(m.review.alphabets[found.alphabet], named);
}

/** The set-ups, by their place, whose text for this piece holds words in letters of another
 * alphabet than its languages' (#607), gathered by those words. */
export function otherLettersNotes(
	setups: readonly SetupId[],
	current: readonly PieceView[],
	m: Messages
): { text: string; setups: number[] }[] {
	const list = new Intl.ListFormat(m.locale.tag, { type: 'conjunction' });
	const notes: { text: string; setups: number[] }[] = [];
	setups.forEach((id, i) => {
		const found = current.find((v) => v.setup_id === id)?.other_letters ?? [];
		if (found.length === 0) return;
		const named = list.format(found.map((letters) => lettersText(letters, m, list)));
		const text = m.review.otherLetters(named);
		const same = notes.find((note) => note.text === text);
		if (same) same.setups.push(i);
		else notes.push({ text, setups: [i] });
	});
	return notes;
}

/** The set-ups, by their place, whose correction has lost the times of its lines (#674): imported
 * subtitles and a translated transcript no longer have one paragraph for each, and a model's
 * transcript was written anew. */
export function timesLostNotes(
	setups: readonly SetupId[],
	current: readonly PieceView[],
	m: Messages
): { text: string; setups: number[] }[] {
	return setups.flatMap((id, i) => {
		const view = current.find((v) => v.setup_id === id);
		const lost = view?.times_lost;
		if (!lost) return [];
		const { timesLost, linesLost, writtenAnew } = m.transcripts;
		if (lost.kind === 'rewritten') return [{ text: writtenAnew, setups: [i] }];
		const say = view.segments.some((s) => s.cue) ? timesLost : linesLost;
		return [{ text: say(lost.paragraphs, lost.lines), setups: [i] }];
	});
}

/** The piece of a recording that holds moment `ms` of it, and how far into that piece it is:
 * the last piece starting at or before it (a whole recording is one piece from 0); none while
 * there are no pieces. */
export function pieceAt(
	views: readonly PieceView[],
	ms: number
): { index: number; ms: number } | null {
	let found: { index: number; ms: number } | null = null;
	for (const v of [...views].sort((a, b) => a.index - b.index)) {
		const start = v.piece.kind === 'segment' ? Number(v.piece.start_ms) : 0;
		if (start <= ms || found === null) found = { index: v.index, ms: Math.max(0, ms - start) };
	}
	return found;
}
