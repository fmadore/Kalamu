// How Kalamu is cited (#291), shown in Settings → About. `CITATION.cff` at the repository's root
// is the record; `kalamu_core::citation::KALAMU_DOI` holds the same DOI for the pipeline's
// Markdown record, and a test on each side holds both to `CITATION.cff`.

/**
 * Kalamu's concept DOI on Zenodo, the one that stands for every version. `null` until the
 * maintainer links the repository to Zenodo (docs/development.md#citing-kalamu): About then shows
 * nothing in its place.
 */
export const KALAMU_DOI: string | null = null;

/** The link a reader follows for a DOI, or `null` when there is none. */
export function doiUrl(doi: string | null = KALAMU_DOI): string | null {
	return doi ? `https://doi.org/${doi}` : null;
}
