import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { KALAMU_DOI, doiUrl } from './citation.js';

/** The top-level `doi:` of CITATION.cff, its quotes removed, or `null` when it names none. */
function citationDoi(): string | null {
	const text = readFileSync('CITATION.cff', 'utf8');
	const line = text.split(/\r?\n/).find((l) => l.startsWith('doi:'));
	return line
		? line
				.slice('doi:'.length)
				.trim()
				.replace(/^["']|["']$/g, '')
		: null;
}

describe('citation', () => {
	it('names the DOI CITATION.cff names, or none while it names none', () => {
		expect(KALAMU_DOI).toBe(citationDoi());
	});

	it('links a DOI, and gives nothing to show without one', () => {
		expect(doiUrl('10.5281/zenodo.123')).toBe('https://doi.org/10.5281/zenodo.123');
		expect(doiUrl(null)).toBeNull();
	});
});
