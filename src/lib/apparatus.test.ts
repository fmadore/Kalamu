import { describe, expect, it } from 'vitest';
import type { DiffSpan } from './bindings/DiffSpan.js';
import {
	apparatus,
	headingOf,
	lines,
	numbered,
	siglum,
	speakerOf,
	directionOf,
	emphasised,
	variants,
	witnessParts
} from './apparatus.js';

const same = (text: string): DiffSpan => ({ kind: 'same', text });
const removed = (text: string): DiffSpan => ({ kind: 'removed', text });
const added = (text: string): DiffSpan => ({ kind: 'added', text });

const base = 'Dakar, le 3 mai 1957\nplus de deux cents fidèles';

describe('apparatus', () => {
	it('turns a word diff into places of variation', () => {
		const spans = [same('Dakar, le '), removed('3'), added('5'), same(' mai 1957')];
		expect(variants(spans)).toEqual([{ start: 10, end: 11, text: '5' }]);
		// Two changed words separated by a space are one variant.
		const two = [
			same('plus de '),
			removed('deux'),
			added('trois'),
			same(' '),
			removed('cents'),
			added('cent')
		];
		expect(variants(two)).toEqual([{ start: 8, end: 18, text: 'trois cent' }]);
	});

	it('numbers entries by line and merges witnesses that vary at the same place', () => {
		const b = [
			same('Dakar, le '),
			removed('3'),
			added('5'),
			same(' mai 1957\nplus de '),
			removed('deux'),
			added('trois'),
			same(' cents fidèles')
		];
		const corr = [
			same('Dakar, le '),
			removed('3'),
			added('8'),
			same(' mai 1957\nplus de deux cents fidèles')
		];
		const entries = apparatus(base, [
			{ siglum: 'b', spans: b },
			{ siglum: 'a', spans: corr }
		]);
		expect(entries.map((e) => [e.id, e.line, e.lemma])).toEqual([
			[1, 1, '3'],
			[2, 2, 'deux']
		]);
		expect(entries[0].readings).toEqual([
			{ siglum: 'b', text: '5' },
			{ siglum: 'a', text: '8' }
		]);
	});

	it('finds a Markdown heading’s marks to hide, and leaves other lines alone', () => {
		const text =
			'# The Daily Nebraskan\nPrice 5 Cents.\n## AGRICULTURAL STUDENTS\n#5 on the list\n# ';
		const [title, plain, sub, number, bare] = lines(text, []);
		expect(headingOf(title)).toEqual({
			mark: '# ',
			parts: [{ text: 'The Daily Nebraskan', entry: null }]
		});
		expect(headingOf(sub)?.mark).toBe('## ');
		expect(headingOf(plain)).toBeNull();
		expect(headingOf(number)).toBeNull();
		expect(headingOf(bare)).toBeNull();
		// A difference running into the marks leaves the line as it is.
		const marked = lines('# Title', [
			{ id: 1, line: 1, start: 0, end: 3, lemma: '# T', readings: [] }
		]);
		expect(headingOf(marked[0])).toBeNull();
		// A difference after them stays where it is.
		const after = lines('# Daily Nebraskan', [
			{ id: 1, line: 1, start: 2, end: 7, lemma: 'Daily', readings: [] }
		]);
		expect(headingOf(after[0])?.parts).toEqual([
			{ text: 'Daily', entry: 1 },
			{ text: ' Nebraskan', entry: null }
		]);
	});

	it('sets apart the speaker a transcript’s line opens with', () => {
		const text = 'Speaker 1: Bonjour.\nSpeaker 10: نعم\nAmadou:\nSpeaker 3 parle.\nSpeaker 2: ';
		const [one, ten, alone, other, empty] = lines(text, []);
		const speakers = ['Speaker 1', 'Speaker 10', 'Amadou', 'Speaker 2', ''];
		expect(speakerOf(one, speakers)).toEqual({
			label: 'Speaker 1:',
			parts: [{ text: ' Bonjour.', entry: null }]
		});
		expect(speakerOf(ten, speakers)?.label).toBe('Speaker 10:');
		expect(speakerOf(alone, speakers)).toEqual({ label: 'Amadou:', parts: [] });
		expect(speakerOf(other, speakers)).toBeNull();
		expect(speakerOf(empty, speakers)?.parts).toEqual([{ text: ' ', entry: null }]);
		expect(speakerOf(one, [])).toBeNull();
		// A difference running into the label leaves the line as it is.
		const marked = lines('Speaker 1: Bonjour', [
			{ id: 1, line: 1, start: 0, end: 9, lemma: 'Speaker 1', readings: [] }
		]);
		expect(speakerOf(marked[0], speakers)).toBeNull();
	});

	it('counts no difference where both texts differ only in space', () => {
		// A blank line read as a single line break, and two spaces read as one: "(no text)"
		// against "(no text)" is no difference.
		const text = 'UNIVERSITY OF NEBRASKA\n\nPrice 5 Cents.';
		const spans = [
			same('UNIVERSITY OF NEBRASKA'),
			removed('\n\n'),
			added('\n'),
			same('Price 5'),
			removed(' '),
			added('  '),
			same('Cents.')
		];
		expect(apparatus(text, [{ siglum: 'b', spans }])).toEqual([]);
		// A word added where the other text has only space is still a difference.
		const withWord = [same('UNIVERSITY OF NEBRASKA'), removed('\n\n'), added('\nDaily\n')];
		expect(
			apparatus(text, [{ siglum: 'b', spans: [...withWord, same('Price 5 Cents.')] }]).map(
				(e) => e.readings
			)
		).toEqual([[{ siglum: 'b', text: 'Daily', spaces: ['\n', '\n'] }]]);
	});

	it('counts no difference where a table is only written otherwise', () => {
		const table = '<table>\n<tr><td>Kayes</td><td>12</td></tr>\n</table>';
		// Its bars and its rule as a model that answers in Markdown draws them.
		const drawn = [
			removed('<table>\n<tr><td>'),
			added('| '),
			same('Kayes'),
			removed('</td><td>'),
			added(' | '),
			same('12'),
			removed('</td></tr>\n</table>'),
			added(' |\n|---|:--:|')
		];
		expect(apparatus(table, [{ siglum: 'b', spans: drawn }])).toEqual([]);
		const text = drawn.filter((s) => s.kind !== 'removed').map((s) => s.text);
		const back = drawn.map(({ kind, text }) => (kind === 'same' ? same(text) : { kind, text }));
		const swapped = back.map((s) =>
			s.kind === 'removed' ? added(s.text) : s.kind === 'added' ? removed(s.text) : s
		);
		expect(apparatus(text.join(''), [{ siglum: 'b', spans: swapped }])).toEqual([]);
		// A cell the other text lacks is a difference, and so is any mark but those.
		const without = [same('<table>\n<tr><td>Kayes</td>'), removed('<td>12</td>')];
		const [entry] = apparatus(table, [
			{ siglum: 'b', spans: [...without, same('</tr>\n</table>')] }
		]);
		expect(entry).toMatchObject({ lemma: '<td>12</td>', readings: [{ text: '' }] });
		// Outside a table, a tag is what the page says.
		const prose = [same('a '), removed('<b>'), same(' c')];
		expect(apparatus('a <b> c', [{ siglum: 'b', spans: prose }])).toHaveLength(1);
	});

	it('cuts lines at lemmata and numbers every fifth line and every line with a variant', () => {
		const entries = apparatus(base, [
			{
				siglum: 'b',
				spans: [
					same('Dakar, le '),
					removed('3'),
					added('5'),
					same(' mai 1957\nplus de deux cents fidèles')
				]
			}
		]);
		const [first, second] = lines(base, entries);
		expect(first.parts).toEqual([
			{ text: 'Dakar, le ', entry: null },
			{ text: '3', entry: 1 },
			{ text: ' mai 1957', entry: null }
		]);
		expect(second.parts).toEqual([{ text: 'plus de deux cents fidèles', entry: null }]);
		expect(numbered(1, entries)).toBe(true);
		expect(numbered(2, entries)).toBe(false);
		expect(numbered(5, entries)).toBe(true);
	});

	it('does not count blank lines between paragraphs', () => {
		const text = 'Titre\n\nPremier paragraphe\nsuite 3 mai';
		const entries = apparatus(text, [
			{
				siglum: 'b',
				spans: [same('Titre\n\nPremier paragraphe\nsuite '), removed('3'), added('5'), same(' mai')]
			}
		]);
		expect(entries[0].line).toBe(3);
		expect(lines(text, entries).map((l) => l.number)).toEqual([1, 0, 2, 3]);
		expect(numbered(0, entries)).toBe(false);
	});

	it('leaves out punctuation that the lemma and every reading share', () => {
		const [entry] = apparatus('du minaret.', [
			{ siglum: 'b', spans: [same('du '), removed('minaret.'), added('marché.')] }
		]);
		expect(entry).toMatchObject({ lemma: 'minaret', readings: [{ siglum: 'b', text: 'marché' }] });
		const [kept] = apparatus('fin.', [{ siglum: 'b', spans: [removed('fin.'), added('fin!')] }]);
		expect(kept.lemma).toBe('fin.');
	});

	it('names set-ups a, b, c', () => {
		expect([0, 1, 2].map(siglum)).toEqual(['a', 'b', 'c']);
	});

	it('records additions and omissions', () => {
		const omitted = apparatus('a b c', [
			{ siglum: 'b', spans: [same('a '), removed('b'), same(' c')] }
		]);
		expect(omitted[0]).toMatchObject({ lemma: 'b', readings: [{ siglum: 'b', text: '' }] });
		const addition = apparatus('a c', [
			{ siglum: 'b', spans: [same('a '), added('b '), same('c')] }
		]);
		expect(addition[0]).toMatchObject({ lemma: '', readings: [{ siglum: 'b', text: 'b' }] });
	});

	it('shows words another witness adds as an empty part where they go', () => {
		const entries = apparatus('a c', [
			{ siglum: 'b', spans: [same('a '), added('b '), same('c')] }
		]);
		expect(lines('a c', entries)[0].parts).toEqual([
			{ text: 'a ', entry: null },
			{ text: '', entry: 1 },
			{ text: 'c', entry: null }
		]);
	});

	it("cuts a witness's own text where it differs, tied to the base's entries", () => {
		const spans = [
			same('plus de '),
			removed('deux'),
			added('trois'),
			same(' '),
			removed('cents'),
			added('cent'),
			same(' fidèles '),
			removed('du')
		];
		const text = 'plus de deux cents fidèles du';
		const entries = apparatus(text, [{ siglum: 'b', spans }]);
		const parts = witnessParts(text, spans, entries);
		expect(parts).toEqual([
			{ text: 'plus de ', entry: null },
			{ text: 'trois cent', entry: 1 },
			{ text: ' fidèles ', entry: null },
			{ text: '', entry: 2 }
		]);
		// Read in order, the parts are the witness's text.
		expect(parts.map((p) => p.text).join('')).toBe('plus de trois cent fidèles ');
	});
});

describe('directionOf', () => {
	const line = (...texts: string[]) => texts.map((text) => ({ text, entry: null }));
	it('reads the direction from the first letter, past figures and marks', () => {
		expect(directionOf(line('12. ', 'كتب القاضي إلى الوالي'))).toBe('rtl');
		expect(directionOf(line('« Le commandant de cercle »'))).toBe('ltr');
		expect(directionOf(line('ߒߞߏ'))).toBe('rtl');
		expect(directionOf(line('Paris, كتب'))).toBe('ltr');
	});
	it('says nothing of a line with no letter', () => {
		expect(directionOf(line('1915 — 1916'))).toBeUndefined();
		expect(directionOf([])).toBeUndefined();
	});
});

describe('emphasis (#388)', () => {
	/** The text as the review shows it, italics in /…/ and bold in [[…]]. */
	const shown = (text: string) =>
		emphasised(text)
			.map(({ text, kind }) =>
				kind === 'mark'
					? ''
					: kind === 'em'
						? `/${text}/`
						: kind === 'strong'
							? `[[${text}]]`
							: text
			)
			.join('');

	it('sets the words a model wrote in italics or bold, its marks kept but not shown', () => {
		// LightOnOCR-3's line on the Mac test day.
		expect(shown('*Dakar, le 3 mai 1957*')).toBe('/Dakar, le 3 mai 1957/');
		expect(emphasised('*Dakar, le 3 mai 1957*')).toEqual([
			{ text: '*', kind: 'mark' },
			{ text: 'Dakar, le 3 mai 1957', kind: 'em' },
			{ text: '*', kind: 'mark' }
		]);
		expect(shown('La **réunion** s’est tenue à Porto-Novo.')).toBe(
			'La [[réunion]] s’est tenue à Porto-Novo.'
		);
		expect(shown('**Art. 3.** — Le présent arrêté sera publié au _Journal officiel_.')).toBe(
			'[[Art. 3.]] — Le présent arrêté sera publié au /Journal officiel/.'
		);
		expect(shown('***Avis***')).toBe('[[Avis]]');
		// Every character is kept, so the text and its places stay as stored.
		const line = 'Lu dans *Paris-Dakar*, le **4 mai**.';
		expect(
			emphasised(line)
				.map((r) => r.text)
				.join('')
		).toBe(line);
	});

	it('leaves as written an asterisk or underscore that is part of the page', () => {
		for (const text of [
			'Voir la note* en bas de page.',
			'* Rapport du commandant de cercle.',
			'le décret* du 4 mai et l’arrêté* du 5',
			'M*** Dupont, instituteur',
			'2 * 3 * 4 = 24',
			'3*4*5',
			'fichier_des_cercles_1957',
			'la variable cercle_id et nom_du_chef',
			'<tr><td>*</td><td>*</td></tr>',
			'**',
			'Une page sans marques.'
		]) {
			expect(shown(text)).toBe(text);
		}
	});
});
