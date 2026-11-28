//! How Kalamu is cited (#291). `CITATION.cff` at the repository's root is the record a researcher
//! and GitHub read; the DOI here is the one it names, for the pipeline's and the workflow's
//! Markdown records to quote. The interface keeps the same value in `src/lib/citation.ts`, and a
//! test on each side holds it to `CITATION.cff`.

/// Kalamu's concept DOI on Zenodo: the one that stands for every version and resolves to the
/// latest, since a version's own DOI is minted only once its release is out, after the build.
/// `None` until the maintainer links the repository to Zenodo and a first release is archived
/// (docs/development.md#citing-kalamu); nothing is shown in its place until then. Set it here,
/// in `src/lib/citation.ts` and as `doi:` in `CITATION.cff`, together.
pub const KALAMU_DOI: Option<&str> = None;

/// A DOI as the link a reader follows: `10.5281/zenodo.123` becomes
/// `https://doi.org/10.5281/zenodo.123`.
pub fn doi_url(doi: &str) -> String {
    format!("https://doi.org/{doi}")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// The top-level `doi:` of `CITATION.cff`, its quotes removed.
    fn citation_doi() -> Option<String> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../CITATION.cff");
        let text = std::fs::read_to_string(path).unwrap();
        text.lines().find_map(|line| {
            let value = line.strip_prefix("doi:")?;
            Some(value.trim().trim_matches(['"', '\'']).to_string())
        })
    }

    #[test]
    fn the_doi_is_the_one_citation_cff_names() {
        assert_eq!(KALAMU_DOI.map(str::to_string), citation_doi());
    }

    #[test]
    fn a_doi_becomes_its_link() {
        assert_eq!(
            doi_url("10.5281/zenodo.123"),
            "https://doi.org/10.5281/zenodo.123"
        );
    }
}
