import { describe, expect, it } from 'vitest';
import { apparatus, lines, type Line } from './apparatus.js';
import type { DiffSpan } from './bindings/DiffSpan.js';
import { decoded } from './entities.js';
import cases from './tableCases.json';
import { blocksOf, piecesOf, textOf, type Piece, type ShownCell } from './tables.js';

/** `text` with no difference marked in it. */
const plain = (text: string): Line['parts'] => [{ text, entry: null }];

/** What the page holds of a piece, shown or not: the text, character for character. */
function kept(piece: Piece): string {
	if (piece.words) return textOf(piece.words);
	const { caption, rows } = piece.table;
	const cells = [...(caption ? [caption] : []), ...rows.flat()];
	return cells
		.flatMap((cell) => cell.runs)
		.map((run) => (run.kind === 'words' ? run.part.text : run.text))
		.join('');
}

/** What a reader sees of a cell, as HTML shows spaces. */
function seen(cell: ShownCell): string {
	return cell.runs
		.map((run) =>
			run.kind === 'hidden'
				? ''
				: (run.newLine ? '\u2028' : '') + decoded(run.part.text.replace(/[ \t\r\n]+/g, ' '))
		)
		.join('')
		.split('\u2028')
		.map((line) => line.replace(/ +/g, ' ').trim())
		.filter((line) => line !== '')
		.join('\n');
}

describe('a table a model wrote in HTML', () => {
	it('is read as the exported files read it, and the text is kept whole', () => {
		expect(cases.length).toBeGreaterThan(15);
		for (const { text, tables } of cases) {
			const pieces = piecesOf(plain(text)) ?? [{ words: plain(text) }];
			const read = pieces.flatMap((piece) => piece.table ?? []);
			expect(
				read.map(({ caption, rows }) => ({
					caption: caption ? seen(caption) : '',
					rows: rows.map((row) =>
						row.map((cell) => ({
							words: seen(cell),
							heading: cell.heading,
							columns: cell.columns,
							rows: cell.rows
						}))
					)
				})),
				text
			).toEqual(tables.map(({ caption, rows }) => ({ caption, rows })));
			expect(pieces.map(kept).join(''), text).toBe(text);
			const shown = blocksOf(lines(text, []));
			const held = shown.map(({ lines, pieces }) =>
				pieces ? pieces.map(kept).join('') : textOf(lines[0].parts)
			);
			expect(held.join('\n'), text).toBe(text);
		}
	});

	it('is left as written when its caption stands under a row', () => {
		const text = '<table><tr><td>12</td></tr><caption>Écoles</caption></table>';
		expect(piecesOf(plain(text))).toBeNull();
	});

	it('starts on the right when its words do, and a number goes the way of its table', () => {
		const text = '<table><tr><td>المدينة&nbsp;</td><td>1957</td><td>AOF</td></tr></table>';
		const [{ table }] = piecesOf(plain(text)) ?? [];
		expect(table?.fromTheRight).toBe(true);
		expect(table?.rows[0].map((cell) => cell.direction)).toEqual(['rtl', undefined, 'ltr']);
	});
});

describe('the lines of a page that holds a table', () => {
	const page =
		'Rapport\n\nÉcoles : <table>\n<tr><td>Kayes</td><td>12</td></tr>\n<tr><td>Ségou</td><td></td></tr>\n</table>\nBamako';

	it('are one where the table runs over several', () => {
		const blocks = blocksOf(lines(page, []));
		expect(blocks.map((b) => [b.lines.length, b.lines[0].number, b.pieces !== null])).toEqual([
			[1, 1, false],
			[1, 0, false],
			[4, 2, true],
			[1, 6, false]
		]);
		expect(blocks[2].pieces?.map((piece) => (piece.words ? textOf(piece.words) : 'table'))).toEqual(
			['Écoles : ', 'table']
		);
	});

	it('mark a difference in the cell it stands in', () => {
		const same = (text: string): DiffSpan => ({ kind: 'same', text });
		const removed = (text: string): DiffSpan => ({ kind: 'removed', text });
		const added = (text: string): DiffSpan => ({ kind: 'added', text });
		const cut = (text: string) => page.indexOf(text);
		const spans = [
			same(page.slice(0, cut('12'))),
			removed('12'),
			added('14'),
			same(page.slice(cut('12') + 2, cut('Ségou'))),
			removed('Ségou'),
			added('Sikasso'),
			same('</td><td>'),
			added('7'),
			same(page.slice(cut('</td></tr>\n</table>'), cut('\nBamako'))),
			added('<table><tr><td>9</td></tr></table>'),
			same('\nBamako')
		];
		const entries = apparatus(page, [{ siglum: 'b', spans }]);
		const table = blocksOf(lines(page, entries))[2].pieces?.[1].table;
		const marked = table?.rows.map((row) =>
			row.map((cell) =>
				cell.runs.flatMap((run) => {
					const part = run.kind === 'words' ? run.part : run;
					return part.entry === null ? [] : [[part.entry, run.kind, part.text]];
				})
			)
		);
		expect(marked).toEqual([
			[[], [[1, 'words', '12']]],
			[
				[[2, 'words', 'Ségou']],
				[
					[3, 'words', ''],
					[4, 'words', '']
				]
			]
		]);
	});

	it('show a row the other text lacks in each of its cells, and its tags in none', () => {
		const row = '<tr><td>Ségou</td><td></td></tr>';
		const [before, after] = page.split(row);
		const spans: DiffSpan[] = [
			{ kind: 'same', text: before },
			{ kind: 'removed', text: row },
			{ kind: 'same', text: after }
		];
		const entries = apparatus(page, [{ siglum: 'b', spans }]);
		const cells = blocksOf(lines(page, entries))[2].pieces?.[1].table?.rows.flat() ?? [];
		const marks = cells.map((cell) =>
			cell.runs.filter((run) => (run.kind === 'words' ? run.part.entry : run.entry) !== null)
		);
		expect(marks.map((runs) => runs.length)).toEqual([0, 0, 1, 0]);
	});

	it('mark once a difference that holds a table’s tags alone', () => {
		const start = page.indexOf('</td><td></td></tr>');
		const only = { id: 1, line: 3, start, end: start + 19, lemma: '', readings: [] };
		const cells = blocksOf(lines(page, [only]))[2].pieces?.[1].table?.rows.flat() ?? [];
		const marks = cells.map((cell) =>
			cell.runs.filter((run) => run.kind === 'hidden' && run.entry === 1)
		);
		expect(marks.map((runs) => runs.length)).toEqual([0, 0, 0, 1]);
	});
});
