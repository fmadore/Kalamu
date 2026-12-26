// `?merged`: the bulletin's document took in the document of its second sheet, a file of the same
// job read by the same two set-ups, so that only the file's name tells their results apart: a
// search, the search by meaning and the document's page name it, and each result opens its own.

/** Whether the preview's bulletin is a document of two files. */
export const withSequel =
	typeof location !== 'undefined' && new URLSearchParams(location.search).has('merged');

/** The second sheet's file name. */
export const SEQUEL = 'bulletin-1957-05-suite.pdf';

/** Its one page, which names the mosque of Bamako as the first sheet's does. */
export const SEQUEL_PAGE =
	"Suite de la première feuille\n\nLes travaux de la mosquée de Bamako ont repris le 12 mai. Les cotisations recueillies par la commission couvrent la réfection du minaret, et l'imam a remercié les fidèles.";
