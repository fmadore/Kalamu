import { describe, expect, it } from 'vitest';
import { en, fr } from './i18n/index.js';
import type { PieceView } from './bindings/PieceView.js';
import type { Segment } from './bindings/Segment.js';
import type { TimesLost } from './bindings/TimesLost.js';
import {
	clock,
	cutOffNotes,
	cutOffText,
	enginePages,
	lineAt,
	otherLettersNotes,
	pieceCost,
	pieceLabel,
	pieceName,
	pieceNumber,
	resultWarningNotes,
	resultWarningText,
	timesLostNotes,
	typedPages,
	wordlessNotes
} from './pieces.js';

describe('the names of pieces', () => {
	it('names a labelled page by its number and its label, in both languages', () => {
		const piece = { kind: 'page' as const, number: 3 };
		expect(pieceName({ piece, page_label: 'f. 12v' }, en)).toBe('Page 3 · f. 12v');
		expect(pieceName({ piece, page_label: 'f. 12v' }, fr)).toBe('Page 3 · f. 12v');
		expect(pieceName({ piece }, en)).toBe('Page 3');
	});

	it('names pages, their halves, passages, chapters and whole sources', () => {
		expect(pieceLabel({ kind: 'page', number: 3 }, en)).toBe('Page 3');
		expect(pieceLabel({ kind: 'page', number: 3, half: 'left' }, en)).toBe('Page 3, left half');
		expect(pieceLabel({ kind: 'passage', number: 2 }, en)).toBe('Passage 2');
		expect(pieceLabel({ kind: 'chapter', number: 2 }, en)).toBe('Chapter 2');
		expect(pieceLabel({ kind: 'chapter', number: 2, title: 'Le pèlerinage' }, en)).toBe(
			'Chapter 2 · Le pèlerinage'
		);
		expect(pieceLabel({ kind: 'chapter', number: 2, title: 'Le pèlerinage', part: 1 }, en)).toBe(
			'Chapter 2 · Le pèlerinage (part 1)'
		);
		expect(pieceLabel({ kind: 'chapter', number: 2, title: 'Le pèlerinage' }, fr)).toBe(
			'Chapitre 2 · Le pèlerinage'
		);
		expect(pieceLabel({ kind: 'whole' }, en)).toBe('Whole document');
		expect(pieceLabel({ kind: 'whole' }, en, true)).toBe('Whole video');
	});

	it('names a piece of a recording by where it starts', () => {
		const piece = { kind: 'segment', index: 1, start_ms: 3_723_400, end_ms: 4_000_000 } as const;
		expect(pieceLabel(piece, en)).toBe('From 01:02:03');
		expect(clock(0)).toBe('00:00:00');
	});

	it('gives the strip a page’s or a passage’s own number, and other pieces their place', () => {
		expect(pieceNumber({ kind: 'page', number: 12 }, 0, en)).toBe('12');
		expect(pieceNumber({ kind: 'page', number: 12, half: 'right' }, 0, en)).toBe('12r');
		expect(pieceNumber({ kind: 'passage', number: 7 }, 2, en)).toBe('7');
		expect(pieceNumber({ kind: 'segment', index: 2, start_ms: 0, end_ms: 9 }, 2, en)).toBe('3');
	});
});

describe('the halves in a list of pages', () => {
	it('names them in the interface language, and back as the engine reads them', () => {
		expect(typedPages('1, 3-5, 8 (left), 9 (right)', fr)).toBe('1, 3-5, 8 (gauche), 9 (droite)');
		expect(enginePages('1, 8 (Gauche), 9 droite', fr)).toBe('1, 8 (left), 9 right');
		expect(typedPages('8 (left)', en)).toBe('8 (left)');
		expect(enginePages('8 (left)', en)).toBe('8 (left)');
	});
});

describe('what a piece cost', () => {
	it('says a piece answered from the cache was not paid for again', () => {
		const view = (over: Partial<PieceView>) =>
			({ status: 'done', cost_usd: 0.003, ...over }) as PieceView;
		expect(pieceCost(view({}), en)).toBe(' · $0.003');
		expect(pieceCost(view({ status: 'cached' }), en)).toBe(' · From cache');
		expect(pieceCost(view({ cost_usd: null }), en)).toBe('');
		expect(pieceCost(undefined, en)).toBe('');
	});
});

describe('an answer stopped before its end', () => {
	const view = (setup_id: string, over: Partial<PieceView>) =>
		({ setup_id, truncated: true, ...over }) as PieceView;

	it('says why each set-up stopped, the limit apart from a filter', () => {
		const notes = cutOffNotes(
			['a', 'b', 'c', 'd'],
			[
				view('a', {}),
				view('b', { cut_reason: 'filter' }),
				view('c', { truncated: false }),
				view('d', { cut_reason: 'limit' })
			],
			en
		);
		expect(notes).toEqual([
			{ text: en.review.truncated, setups: [0, 3] },
			{ text: en.review.truncatedFilter, setups: [1] }
		]);
		expect(en.review.truncatedFilter).not.toContain('length limit');
		expect(cutOffNotes(['a'], [view('a', { truncated: false })], en)).toEqual([]);
	});

	it('has a sentence for each reason in French too', () => {
		expect(cutOffText('filter', fr)).toContain('filtre');
		expect(cutOffText('other', fr)).not.toContain('longueur maximale');
		expect(cutOffText('repetition', fr)).toContain('mêmes mots');
		expect(cutOffText('repetition', en)).toContain('same words over and over');
		expect(cutOffText(undefined, fr)).toBe(fr.review.truncated);
	});
});

describe('quality warnings on an answer', () => {
	const view = (setup_id: string, over: Partial<PieceView>) => ({ setup_id, ...over }) as PieceView;

	it('groups warnings across set-ups in order, in both languages', () => {
		const notes = resultWarningNotes(
			['a', 'b', 'c'],
			[
				view('a', { warnings: ['no_speakers', 'bad_timestamps'] }),
				view('b', { warnings: ['untranslated', 'empty_transcript'] }),
				view('c', { warnings: ['no_speakers'] })
			],
			en
		);
		expect(notes).toEqual([
			{ text: en.review.warningNoSpeakers, setups: [0, 2] },
			{ text: en.review.warningEmptyTranscript, setups: [1] },
			{ text: en.review.warningBadTimestamps, setups: [0] },
			{ text: en.review.warningUntranslated, setups: [1] }
		]);
		expect(resultWarningNotes(['a'], [view('a', {})], en)).toEqual([]);
		expect(resultWarningText('no_speakers', fr)).toContain('locuteur');
		expect(resultWarningText('empty_transcript', fr)).toContain('aucun texte');
		expect(resultWarningText('bad_timestamps', fr)).toContain('repères temporels');
		expect(resultWarningText('untranslated', fr)).toContain('mot pour mot');
	});

	it('says when a transcript has no words, in the recording, by set-up, in both languages', () => {
		const piece = { kind: 'segment' as const, index: 3, start_ms: 2_400_000, end_ms: 3_120_000 };
		const silent = [{ from_ms: 62_000, to_ms: 250_000 }];
		const minutes = (n: number) =>
			Array.from({ length: n }, (_, i) => ({ from_ms: i * 120_000, to_ms: i * 120_000 + 60_000 }));
		const views = [
			view('a', { piece, wordless: silent }),
			view('b', { piece, wordless: [...silent, { from_ms: 600_000, to_ms: 720_000 }] }),
			view('c', { piece, wordless: silent }),
			view('d', { piece }),
			view('e', { piece: { kind: 'whole' }, wordless: minutes(8) })
		];
		const said = (m: typeof en) => wordlessNotes(['a', 'b', 'c', 'd', 'e'], views, m);
		expect(said(en)).toEqual([
			{
				text: 'No words from 00:41:02 to 00:44:10. The recording may be silent there, or the model left out what is said: listen to check.',
				setups: [0, 2]
			},
			{
				text: 'No words from 00:41:02 to 00:44:10 and from 00:50:00 to 00:52:00. The recording may be silent there, or the model left out what is said: listen to check.',
				setups: [1]
			},
			{
				text: 'No words from 00:00:00 to 00:01:00, from 00:02:00 to 00:03:00, from 00:04:00 to 00:05:00, from 00:06:00 to 00:07:00, from 00:08:00 to 00:09:00, and 3 more times. The recording may be silent there, or the model left out what is said: listen to check.',
				setups: [4]
			}
		]);
		expect(said(fr)[1].text).toBe(
			'Aucun mot de 00:41:02 à 00:44:10 et de 00:50:00 à 00:52:00. L’enregistrement est peut-être silencieux à cet endroit, ou le modèle a laissé de côté ce qui s’y dit : écoutez pour vérifier.'
		);
	});

	it('names the words in letters of another alphabet, by set-up, in both languages', () => {
		const views = [
			view('a', {
				other_letters: [
					{ alphabet: 'cyrillic', words: ['dáлары'], more: 0 },
					{ alphabet: 'arabic', words: ['ت', '۲'], more: 0 }
				]
			}),
			view('b', { other_letters: [{ alphabet: 'other', words: ['ⲁⲃ', 'ⲅ'], more: 3 }] }),
			view('c', { other_letters: [{ alphabet: 'other', words: ['ⲁⲃ', 'ⲅ'], more: 3 }] }),
			view('d', {})
		];
		const said = (m: typeof en) =>
			otherLettersNotes(['a', 'b', 'c', 'd'], views, m).map(({ text, setups }) => ({
				// Each word is kept apart from the sentence by two marks that are not seen.
				text: text.replace(/\u2068(.*?)\u2069/g, '$1'),
				setups
			}));
		expect(said(en)).toEqual([
			{
				text: 'Letters from another alphabet: Cyrillic in “dáлары” and Arabic in “ت” and “۲”. Check these words against the source.',
				setups: [0]
			},
			{
				text: 'Letters from another alphabet: “ⲁⲃ”, “ⲅ”, and 3 more. Check these words against the source.',
				setups: [1, 2]
			}
		]);
		expect(said(fr).map((note) => note.text)).toEqual([
			'Lettres d’un autre alphabet\u00a0: cyrillique dans «\u00a0dáлары\u00a0» et arabe dans «\u00a0ت\u00a0» et «\u00a0۲\u00a0». Vérifiez ces mots sur la source.',
			'Lettres d’un autre alphabet\u00a0: «\u00a0ⲁⲃ\u00a0», «\u00a0ⲅ\u00a0» et 3 autres. Vérifiez ces mots sur la source.'
		]);
	});
});

describe('the lines of an imported transcript', () => {
	const line = (start_ms: number, end_ms: number) => ({
		start_ms,
		end_ms,
		speaker: null,
		text: ''
	});

	it('finds the line of a moment: the one that begins then, else the last begun', () => {
		// The third begins before the second ends, as two speakers do.
		const lines = [line(400, 4_200), line(4_600, 9_800), line(9_000, 14_900)];
		expect(lineAt(lines, 4_600)).toBe(1);
		expect(lineAt(lines, 9_000)).toBe(2);
		expect(lineAt(lines, 9_500)).toBe(2);
		expect(lineAt(lines, 4_400)).toBe(0);
		expect(lineAt(lines, 100)).toBe(-1);
		expect(lineAt([], 100)).toBe(-1);
	});

	it('says of which reading the times were lost, and with how many paragraphs', () => {
		const line = { start_ms: 0, end_ms: 900, speaker: null, text: 'Bonjour.' };
		const paragraphs = { kind: 'paragraphs', paragraphs: 9, lines: 10 } as const;
		const said = (times_lost: TimesLost, segments: Segment[]) => {
			const pieces = [{ setup_id: 'a' }, { setup_id: 'b', times_lost, segments }] as PieceView[];
			const [note, ...others] = timesLostNotes(['a', 'b'], pieces, en);
			expect(others).toEqual([]);
			expect(note.setups).toEqual([1]);
			return note.text;
		};
		const cue = { number: 1 };
		expect(said(paragraphs, [{ ...line, cue }])).toContain('9 paragraphs for 10 subtitles');
		expect(said(paragraphs, [line])).toContain('9 paragraphs for 10 lines of the transcript');
		expect(said({ kind: 'rewritten' }, [line])).toBe(en.transcripts.writtenAnew);
	});
});
