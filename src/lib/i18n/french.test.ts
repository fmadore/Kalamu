// French sets a space before `: ; ? ! % $ €` and inside « » that never breaks, or the mark goes alone to the
// next line. The catalogs hold it as it is written: U+202F before `; ? !`, U+00A0 elsewhere.

import { readdirSync, readFileSync } from 'node:fs';
import ts from 'typescript';
import { describe, expect, it } from 'vitest';

const FOLDER = 'src/lib/i18n/fr';
/** An ordinary space where a line must not break. `https://` and a template's `${` are neither. */
const BREAKS = / (?=[;?!:%»](?:[^\w/=]|$))| (?=[$€](?!\{)(?:\W|$))|« /;

/** The words a catalog shows: its strings, and a template's text without what it is filled with. */
function words(file: string): string[] {
	const source = ts.createSourceFile(file, readFileSync(file, 'utf8'), ts.ScriptTarget.Latest);
	const found: string[] = [];
	const read = (node: ts.Node) => {
		if (ts.isStringLiteral(node) || ts.isTemplateLiteralToken(node)) found.push(node.text);
		ts.forEachChild(node, read);
	};
	read(source);
	return found;
}

describe('the French catalogs', () => {
	it('never let a line break before a mark, nor inside quotation marks', () => {
		const files = readdirSync(FOLDER).filter((name) => name.endsWith('.ts'));
		expect(files.length).toBeGreaterThan(20);
		const breaking = files.flatMap((name) =>
			words(`${FOLDER}/${name}`)
				.filter((text) => BREAKS.test(text))
				.map((text) => `${name}: ${text}`)
		);
		expect(breaking).toEqual([]);
	});
});
