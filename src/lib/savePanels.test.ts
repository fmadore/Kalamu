// The files the researcher names in a Save panel. In the Mac App Store's build, macOS grants that
// file and not its folder, while Kalamu writes a file whole through a temporary one beside it: each
// place that saves one asks for the folder first (`askForFolders`). One that does not works
// everywhere else, so nothing but this says so before a researcher does.

import { readdirSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

/** Written straight to the file chosen, by `diagnostics::save` in `crates/shell`. */
const IN_PLACE = 'pickDiagnosticsSave';

/** Each Save panel opened, and the code from there to the call that writes the file. */
function savePanels(): { place: string; code: string }[] {
	const files = readdirSync('src/lib', { recursive: true, encoding: 'utf8' });
	return files
		.filter((file) => /\.(svelte|ts)$/.test(file) && !file.endsWith('.test.ts'))
		.flatMap((file) => {
			const source = readFileSync(`src/lib/${file}`, 'utf8');
			return [...source.matchAll(/await (pick\w*Save)\(/g)].map((panel) => {
				const after = source.slice(panel.index);
				const written = after.search(/\b\w*[aA]pi\.\w+\(/);
				return { place: `${file}: ${panel[1]}`, code: after.slice(0, written) };
			});
		});
}

describe('Save panels', () => {
	it('have the folder asked for before the file is written', () => {
		const panels = savePanels();
		expect(panels.length).toBeGreaterThan(20);
		const unasked = panels.filter(({ code }) => !code.includes('await askForFolders([path])'));
		expect(unasked.map(({ place }) => place)).toEqual([
			expect.stringMatching(new RegExp(`DiagnosticsDialog\\.svelte: ${IN_PLACE}$`))
		]);
	});
});
