import { describe, expect, it } from 'vitest';
import type { CitedEvidence } from './bindings/CitedEvidence.js';
import type { CitedValue } from './bindings/CitedValue.js';
import type { Field } from './bindings/Field.js';
import {
	asText,
	cardsOf,
	citedOf,
	draftChanges,
	entryDraft,
	leftOutOf,
	quoteStart,
	saidBy,
	utf16At,
	utf16Span,
	wordsNotShown
} from './cited.js';
import { pageOf, recordingOf } from './citedAnswers.svelte.js';
import { pieceAt } from './pieces.js';
import { editCited } from './dev/mockCited.js';
import { interviewPieces, interviewText, interviewTurns } from './dev/mockInterview.js';

/** A quotation's place in characters, as the engine counts them, of `words` in `text`. */
function anchorOf(text: string, words: string) {
	const at = text.indexOf(words);
	const start = Array.from(text.slice(0, at)).length;
	return { part: 0, start, end: start + Array.from(words).length };
}

describe('a quotation’s place in the text', () => {
	it('is the same in characters and units for plain Latin text', () => {
		const text = 'Bonjour, merci de me recevoir.';
		const span = utf16Span(text, anchorOf(text, 'merci'));
		expect(text.slice(span.start, span.end)).toBe('merci');
	});

	it('moves past an emoji, two units but one character', () => {
		const text = 'On rit 😄 puis on parle du tissu et des prix.';
		const anchor = anchorOf(text, 'du tissu');
		// The engine's count is one less than JavaScript's after the emoji.
		expect(anchor.start).toBe(text.indexOf('du tissu') - 1);
		const span = utf16Span(text, anchor);
		expect(text.slice(span.start, span.end)).toBe('du tissu');
	});

	it('holds Arabic and a quotation that itself holds an emoji', () => {
		const text = 'الحمد لله, mon tour est venu 😄 au bon moment.';
		for (const words of ['الحمد لله', 'mon tour est venu 😄 au bon']) {
			const span = utf16Span(text, anchorOf(text, words));
			expect(text.slice(span.start, span.end)).toBe(words);
		}
	});

	it('stops at the end of the text', () => {
		expect(utf16At('ab', 10)).toBe(2);
	});

	it('finds every quotation of the sample interview, after its emoji and Arabic', () => {
		const quotes = interviewPieces[0].ai_fields.flatMap(
			(a) => citedOf([a], a.key)?.entries.flatMap((e) => e.evidence) ?? []
		);
		expect(quotes.length).toBeGreaterThan(4);
		for (const q of quotes) {
			const span = utf16Span(interviewText, q.anchor);
			expect(interviewText.slice(span.start, span.end)).toBe(q.quote);
		}
		const last = interviewTurns.at(-1)!;
		const span = utf16Span(interviewText, { part: 0, start: last.start, end: last.end });
		expect(interviewText.slice(span.start, span.end)).toBe('Merci beaucoup, Mariam.');
	});
});

const fields: Field[] = [
	{ key: 'name', label: 'Name', instructions: '', kind: { type: 'text' }, reason: false },
	{
		key: 'description',
		label: 'Description',
		instructions: '',
		kind: { type: 'text' },
		reason: false
	}
];
const themes = (own: Field[], answer = false): Field => ({
	key: 'themes',
	label: 'Themes',
	instructions: '',
	kind: { type: 'cited', fields: own, max: null, answer },
	reason: false
});
const evidence = (quote: string, speaker: string | null, ms: number | null): CitedEvidence => ({
	anchor: { part: 0, start: 0, end: quote.length },
	quote,
	turn: 1,
	speaker,
	start_ms: ms,
	end_ms: null
});
const value: CitedValue = {
	entries: [
		{
			answers: [
				{ key: 'name', value: 'La tontine' },
				{ key: 'description', value: 'Elle paie la machine.' }
			],
			evidence: [evidence('chaque semaine', 'Mariam', 158_000), evidence('mon tour', null, null)]
		}
	],
	left_out: 1,
	dropped: 0
};

describe('the cards', () => {
	it('title an entry of two fields by its first, the others before its quotations', () => {
		const [card] = cardsOf(value, themes(fields));
		expect(card.title).toBe('La tontine');
		expect(card.notes.map((n) => n.value)).toEqual(['Elle paie la machine.']);
		expect(card.notesFirst).toBe(true);
		expect(card.quotes.map((q) => q.quote)).toEqual(['chaque semaine', 'mon tour']);
	});

	it('lead with the quotations of an entry of one field, untitled', () => {
		const one = [fields[1]];
		const [card] = cardsOf(value, themes(one));
		expect(card.title).toBeNull();
		expect(card.notesFirst).toBe(false);
		expect(card.notes[0].value).toBe('Elle paie la machine.');
		// An answer with its passages leads, its one field its title.
		const [answer] = cardsOf(value, themes(one, true));
		expect(answer.title).toBe('Elle paie la machine.');
		expect(answer.notes).toEqual([]);
		expect(answer.notesFirst).toBe(true);
	});

	it('keep what the model wrote under a field corrected since, by the entry’s number', () => {
		const model: CitedValue = {
			entries: [
				{ ...value.entries[0], id: 1 },
				{ id: 2, answers: [{ key: 'name', value: 'Le téléphone' }], evidence: [] }
			],
			left_out: 0,
			dropped: 0
		};
		const left: CitedValue = {
			...model,
			// The first removed, the second renamed and described.
			entries: [
				{
					id: 2,
					answers: [
						{ key: 'name', value: 'Les photos' },
						{ key: 'description', value: 'Envoyées par les clientes.' }
					],
					evidence: []
				}
			]
		};
		const [card] = cardsOf(left, themes(fields), model);
		expect(card.theirs).toEqual([{ key: 'name', label: 'Name', value: 'Le téléphone' }]);
		expect(cardsOf(model, themes(fields), model).every((c) => c.theirs.length === 0)).toBe(true);
		// An answer kept before entries had numbers says nothing of the model's.
		const older = cardsOf(value, themes(fields), {
			...value,
			entries: [{ ...value.entries[0], answers: [] }]
		});
		expect(older[0].theirs).toEqual([]);
	});

	it('tell the answers left out, their words not in the text, and where they go back', () => {
		const left: CitedValue = {
			entries: [
				{ id: 1, answers: [], evidence: [], rejected: ['mots inventés'] },
				{ id: 3, answers: [], evidence: [] }
			],
			left_out: 3,
			dropped: 2,
			unsupported: [
				{ id: 2, answers: [{ key: 'name', value: 'La banque' }], rejected: ['le prêt'] },
				{ id: 4, answers: [{ key: 'description', value: 'Rien de cité.' }] }
			]
		};
		expect(leftOutOf(left, themes(fields))).toEqual([
			{ title: 'La banque', notes: [], rejected: ['le prêt'], place: 1 },
			{ title: 'Rien de cité.', notes: [], rejected: [], place: 2 }
		]);
		// Three quotations were not in the text: two are shown where they were given.
		expect(wordsNotShown(left)).toBe(1);
		expect(wordsNotShown(value)).toBe(1);
		expect(wordsNotShown(null)).toBe(0);
	});

	it('say who speaks and when, or only what is known', () => {
		expect(saidBy(value.entries[0].evidence[0])).toBe('Mariam · 00:02:38');
		expect(saidBy(value.entries[0].evidence[1])).toBe('');
		expect(saidBy(evidence('x', null, 3_723_000))).toBe('01:02:03');
	});

	it('name a long quotation by its first words', () => {
		expect(quoteStart('une couture droite, c’est une cliente qui revient.')).toBe(
			'une couture droite, c’est une cliente…'
		);
		expect(quoteStart('mon tour')).toBe('mon tour');
	});

	it('read a cited value out of the answers, and nothing out of another field', () => {
		const answers = [
			{ key: 'themes', value },
			{ key: 'summary', value: 'Un résumé' }
		];
		expect(citedOf(answers, 'themes')).toBe(value);
		expect(citedOf(answers, 'summary')).toBeNull();
		expect(asText(['a', 'b'])).toBe('a; b');
	});

	it('type an entry anew and tell only what changed', () => {
		const draft = entryDraft(value.entries[0], fields);
		expect(draft).toEqual({ name: 'La tontine', description: 'Elle paie la machine.' });
		expect(draftChanges({ ...draft, name: ' La tontine ' }, draft)).toEqual([]);
		expect(draftChanges({ ...draft, name: 'La tontine du quartier' }, draft)).toEqual([
			{ key: 'name', value: 'La tontine du quartier' }
		]);
	});
});

describe('a change to the entries, as the preview makes it', () => {
	const answers = [{ key: 'themes', value }];

	it('removes one quotation and keeps the entry', () => {
		const out = editCited(answers, 'themes', { kind: 'remove_quotation', entry: 0, quotation: 0 });
		expect(citedOf(out, 'themes')?.entries[0].evidence.map((e) => e.quote)).toEqual(['mon tour']);
		// The answers given are not changed: the model's stay as they are.
		expect(value.entries[0].evidence).toHaveLength(2);
	});

	it('removes an entry, and types an entry’s field anew', () => {
		expect(
			citedOf(editCited(answers, 'themes', { kind: 'remove_entry', entry: 0 }), 'themes')?.entries
		).toEqual([]);
		const typed = editCited(answers, 'themes', {
			kind: 'answer',
			entry: 0,
			key: 'name',
			value: 'Entraide'
		});
		expect(citedOf(typed, 'themes')?.entries[0].answers[0].value).toBe('Entraide');
	});

	it('confirms an entry until it changes, and refuses one with no passage', () => {
		const confirm = { kind: 'confirm', entry: 0, confirmed: true } as const;
		const confirmed = editCited(answers, 'themes', confirm);
		expect(citedOf(confirmed, 'themes')?.entries[0].confirmed).toBe(true);
		const typed = { kind: 'answer', entry: 0, key: 'name', value: 'Entraide' } as const;
		const changed = editCited(confirmed, 'themes', typed);
		expect(citedOf(changed, 'themes')?.entries[0].confirmed).toBe(false);
		const bare = [{ key: 'themes', value: { ...value, entries: [{ answers: [], evidence: [] }] } }];
		expect(() => editCited(bare, 'themes', confirm)).toThrow();
	});

	it('puts an answer left out back where the model had it', () => {
		const left: CitedValue = {
			entries: [
				{ id: 1, answers: [], evidence: [] },
				{ id: 3, answers: [], evidence: [] }
			],
			left_out: 0,
			dropped: 1,
			unsupported: [{ id: 2, answers: [{ key: 'name', value: 'La banque' }] }]
		};
		const put = editCited([{ key: 'themes', value: left }], 'themes', {
			kind: 'put_back',
			left_out: 0
		});
		const now = citedOf(put, 'themes');
		expect(now?.entries.map((e) => e.id)).toEqual([1, 2, 3]);
		expect([now?.dropped, now?.unsupported]).toEqual([0, []]);
	});

	it('refuses an entry or a quotation that is not there', () => {
		expect(() => editCited(answers, 'themes', { kind: 'remove_entry', entry: 3 })).toThrow();
		expect(() =>
			editCited(answers, 'themes', { kind: 'remove_quotation', entry: 0, quotation: 5 })
		).toThrow();
	});
});

describe('where a quotation plays', () => {
	const from = {
		snapshot_id: 's',
		job_id: 'transcript',
		setup_id: 'a',
		source_id: 'recording',
		original_path: ''
	};
	const review = { source: { id: 'text', derived_from: from } } as never;
	const transcription = () => 'audio_transcription';

	it('is the transcript’s review at the turn’s time', () => {
		expect(recordingOf(evidence('x', 'Mariam', 158_000), review, [], transcription)).toEqual({
			name: 'review',
			jobId: 'transcript',
			sourceId: 'recording',
			at: 158_000
		});
	});

	it('is nowhere without a time, a transcript, or once the transcript is gone', () => {
		expect(recordingOf(evidence('x', null, null), review, [], transcription)).toBeNull();
		expect(recordingOf(evidence('x', null, 5), review, [], () => 'text_extraction')).toBeNull();
		const gone = [{ source_id: 'text', from, freshness: 'gone' as const }];
		expect(recordingOf(evidence('x', null, 5), review, gone, transcription)).toBeNull();
		const plain = { source: { id: 'text' } } as never;
		expect(recordingOf(evidence('x', null, 5), plain, [], transcription)).toBeNull();
	});

	it('is in the piece of the recording that holds the moment', () => {
		const piece = (index: number, start: number) =>
			({
				index,
				piece: { kind: 'segment', index, start_ms: start, end_ms: start + 360_000 }
			}) as never;
		expect(pieceAt([piece(1, 360_000), piece(0, 0)], 527_000)).toEqual({ index: 1, ms: 167_000 });
		expect(pieceAt([piece(0, 0)], 4_000)).toEqual({ index: 0, ms: 4_000 });
		expect(pieceAt([], 4_000)).toBeNull();
	});
});

describe('where a quotation’s page opens', () => {
	const from = {
		snapshot_id: 's',
		job_id: 'extraction',
		setup_id: 'a',
		source_id: 'pdf',
		original_path: ''
	};
	const review = { source: { id: 'text', derived_from: from } } as never;
	/** Two pages, the same sentence on both and twice on the second. */
	const text = 'Il pleut 😄.\n\nIl pleut. On sème. Il pleut.';
	const turn = (start: number, end: number) => ({
		start,
		end,
		speaker: null,
		start_ms: null,
		end_ms: null
	});
	const read = {
		snapshot_id: 's',
		sha256: '',
		text,
		turns: [turn(0, 11), turn(13, 41)],
		pages: [6, 7],
		opens: [5, 6],
		changed: []
	};
	const on = (n: number, start: number, page: number): CitedEvidence => ({
		...evidence('Il pleut', null, null),
		anchor: { part: n - 1, start, end: start + 8 },
		turn: n,
		page: { kind: 'page', number: page }
	});

	it('is the extraction’s review, on that page, at that one of its matches', () => {
		const find = { query: 'Il pleut', setupId: 'a', field: null, entry: null };
		const to = { name: 'review', jobId: 'extraction', sourceId: 'pdf' };
		expect(pageOf(on(1, 0, 6), review, read)).toEqual({
			...to,
			find: { ...find, index: 5, nth: 0 }
		});
		expect(pageOf(on(2, 13, 7), review, read)).toEqual({
			...to,
			find: { ...find, index: 6, nth: 0 }
		});
		expect(pageOf(on(2, 32, 7), review, read)).toEqual({
			...to,
			find: { ...find, index: 6, nth: 1 }
		});
	});

	it('is the page alone for a pseudonymised copy, whose words the page does not have', () => {
		const copy = {
			source: { id: 'text', derived_from: { ...from, pseudonymised: true } }
		} as never;
		expect(pageOf(on(2, 13, 7), copy, read)).toEqual({
			name: 'review',
			jobId: 'extraction',
			sourceId: 'pdf',
			setupId: 'a',
			index: 6
		});
	});

	it('is nowhere without a page, a result to open, or once that result is gone', () => {
		expect(pageOf(evidence('Il pleut', null, null), review, read)).toBeNull();
		expect(pageOf(on(1, 0, 6), review, { ...read, opens: [] })).toBeNull();
		expect(pageOf(on(1, 0, 6), review, null)).toBeNull();
		expect(pageOf(on(1, 0, 6), { source: { id: 'text' } } as never, read)).toBeNull();
	});
});

describe('multi-turn, multi-speaker and researcher-added citations', () => {
	it('formats distinct speakers and turn ranges in saidBy', () => {
		const multi: CitedEvidence = {
			anchor: { part: 0, start: 0, end: 12 },
			quote: 'Dialogue',
			turn: 3,
			end_turn: 5,
			speaker: 'Claire',
			speakers: ['Claire', 'Mariam'],
			start_ms: 62_000,
			end_ms: 150_000
		};
		expect(saidBy(multi)).toBe('Claire, Mariam · turns 3–5 · 00:01:02');
	});

	it('tracks added flag on cards built by cardOf', () => {
		const addedValue: CitedValue = {
			entries: [
				{
					answers: [{ key: 'name', value: 'Solidarité' }],
					evidence: [evidence('chaque semaine', 'Mariam', 158_000)],
					added: true
				}
			],
			left_out: 0,
			dropped: 0
		};
		const cards = cardsOf(addedValue, themes(fields));
		expect(cards).toHaveLength(1);
		expect(cards[0].added).toBe(true);
		expect(cards[0].title).toBe('Solidarité');
	});
});
