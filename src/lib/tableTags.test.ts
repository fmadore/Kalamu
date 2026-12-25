import { describe, expect, it } from 'vitest';
import cases from './tagCases.json';
import { blanked, inLines, inTableAt, onOneLine } from './tableTags.js';

describe('the tags of a table a model wrote', () => {
	it('are found as the engine and the project’s search find them', () => {
		expect(cases.length).toBeGreaterThan(5);
		for (const { text, blanked: want } of cases) {
			// A character written in two units is one there and two here.
			expect(blanked(text), text).toBe(want);
			expect(blanked(text)).toHaveLength(text.length);
		}
	});
});

const TABLE =
	'<table>\n<tr><th>Cercle</th><th>1956 </th></tr>\n<tr><td>Kayes et\nSégou</td><td>12<br>13</td></tr>\n</table>';

describe('a stretch of a text that runs over a table', () => {
	it('is copied with a line for each row and a tab between two cells', () => {
		expect(inLines(TABLE)).toBe('Cercle\t1956\nKayes et Ségou\t12 13');
		expect(inLines(`Rapport :\n\n${TABLE}\n\nBamako`)).toBe(
			'Rapport :\n\nCercle\t1956\nKayes et Ségou\t12 13\n\nBamako'
		);
		expect(inLines(`Rapport :${TABLE}Bamako`)).toBe(
			'Rapport :\nCercle\t1956\nKayes et Ségou\t12 13\nBamako'
		);
		expect(inLines('<table><caption>Écoles</caption><tr><td>A</td></tr></table>')).toBe(
			'Écoles\nA'
		);
	});

	it('may start and end within the table', () => {
		expect(inLines('Kayes</td><td>12</td></tr>\n<tr><td>Sé')).toBe('Kayes\t12\nSé');
		expect(inLines('</td><td>12')).toBe('\t12');
		expect(inLines('<tr><td></td><td>12</td>')).toBe('\t12');
		expect(inLines('M. <b>Dupont</b> fils</td><td>')).toBe('M. Dupont fils');
	});

	it('shows on one line with a bar between two cells', () => {
		expect(onOneLine('<tr><td>Ségou</td><td>3</td></tr>')).toBe('Ségou | 3');
		expect(onOneLine('</td><td>14')).toBe('14');
		expect(onOneLine('</td><td>')).toBe('');
	});

	it('gives a cell’s entities as the characters they name, once it is known to be one', () => {
		expect(inLines('Gao &amp; Ansongo</td><td>l&#39;an')).toBe("Gao & Ansongo\tl'an");
		expect(inLines('D&amp;S')).toBe('D&amp;S');
		expect(inLines(' D&amp;S <b>fils</b>', true)).toBe('D&S fils');
		expect(onOneLine('<b>Total</b>', true)).toBe('Total');
		const text = `D&amp;S ${TABLE} D&amp;S`;
		expect(['D&', 'Kayes', ' D&amp;S'].map((w) => inTableAt(text, text.lastIndexOf(w)))).toEqual([
			false,
			true,
			false
		]);
	});

	it('is left as written where there is no table', () => {
		for (const text of ['', 'Dakar,\nle 3 mai', 'a < b, <i>annuel</i><br>', '| A | 12 |']) {
			expect(inLines(text)).toBe(text);
			expect(onOneLine(text)).toBe(text);
		}
	});
});
