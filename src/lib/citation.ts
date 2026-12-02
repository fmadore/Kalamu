// How Kalamu is cited (#291), shown in Settings → About. `CITATION.cff` at the repository's root
// is the record; `kalamu_core::citation::KALAMU_DOI` holds the same DOI for the pipeline's
// Markdown record, and a test on each side holds both to `CITATION.cff`.

/**
 * Kalamu's concept DOI on Zenodo, the one that stands for every version, minted with 1.12.0
 * (docs/development.md#citing-kalamu). `null` would show nothing in its place in About.
 */
export const KALAMU_DOI: string | null = '10.5281/zenodo.24730622';

/** The link a reader follows for a DOI, or `null` when there is none. */
export function doiUrl(doi: string | null = KALAMU_DOI): string | null {
	return doi ? `https://doi.org/${doi}` : null;
}
