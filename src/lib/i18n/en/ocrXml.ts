// The English interface: placed extractions imported from PAGE XML and ALTO XML (#699), and
// the scans or PDFs optionally paired with them. Assembled with the other parts in `index.ts`.

const pages = (n: number) => (n === 1 ? '1 page' : `${n} pages`);
const regions = (n: number) => (n === 1 ? '1 region' : `${n} regions`);
const lines = (n: number) => (n === 1 ? '1 line' : `${n} lines`);

export const ocrXml = {
	/** In New job and in a project: what opens the dialog. */
	open: 'Import PAGE / ALTO XML…',
	openHint:
		'PAGE XML or ALTO XML from eScriptorium, Transkribus or a digital library, imported with its text and regions. No model reads it and nothing is sent.',
	title: 'Import PAGE / ALTO XML',
	lede: 'PAGE XML and ALTO XML files become a finished extraction job, with their regions and reading order kept, to check, correct, translate, analyse and export like any other. No model reads them, nothing is sent, and your files are not changed.',
	choose: 'Choose XML files…',
	more: 'Add files…',
	drop: 'Or drop them on this window.',
	dropHere: 'Drop here to import them',
	noneFound: 'None of these files is a PAGE XML or ALTO XML file.',
	looking: 'Reading the XML files…',
	takeOut: (file: string) => `Take out ${file}`,
	formats: { page_xml: 'PAGE XML', alto_xml: 'ALTO XML' },
	holds: (p: number, r: number, l: number) => `${pages(p)} · ${regions(r)} · ${lines(l)}`,
	schema: (version: string) => `Schema ${version}`,
	creator: (name: string) => `Made by ${name}`,
	readingOrder: {
		explicit: 'Explicit reading order',
		document: 'Document order'
	},
	rtl: 'Right-to-left',
	first: 'First line',
	last: 'Last line',

	/** Combining multiple single-page XML files into one ordered document. */
	combine: 'Combine single-page XML files into one ordered document',
	combineHint: (n: number) =>
		`${n} single-page files will be imported as the pages of one document, in the order listed.`,
	moveUp: (file: string) => `Move ${file} up`,
	moveDown: (file: string) => `Move ${file} down`,
	documentName: 'Document name',

	scan: 'Scan or PDF',
	noScan:
		'None. Pair a PDF or page images to see text regions over the scan and export searchable PDFs. The scan stays where it is, is not sent, and can be paired later.',
	beside: 'Found beside the file.',
	liesBeside: (scan: string) => `${scan} lies beside the file.`,
	pair: 'Pair with a scan or PDF…',
	pairThis: 'Pair with it all the same',
	pairOther: 'Choose another…',
	unpair: 'Take away',
	pairFor: (file: string) => `Pair ${file} with a scan or PDF…`,
	pairOtherFor: (file: string) => `Choose another scan or PDF for ${file}…`,
	unpairFor: (scan: string, file: string) => `Take ${scan} away from ${file}`,
	paired: (scan: string) => `Paired with ${scan}.`,
	unpaired: 'The scan is no longer paired. Its file is untouched.',
	scanPages: (n: number) => pages(n),
	/** Warnings checked against the XML's pages; pairing stays allowed. */
	doubts: {
		page_count: (xml: number, scan: number) =>
			`The XML has ${pages(xml)}, while the scan has ${pages(scan)}: check that it matches before pairing.`,
		dimensions: (page: number, xw: number, xh: number, sw: number, sh: number) =>
			`Page ${page} has different proportions in the XML (${xw} × ${xh}) and the scan (${sw} × ${sh}): regions may sit off the text.`,
		unmeasured:
			'Kalamu could not measure the scan’s pages, so their proportions were not checked against the XML.'
	},

	/** Format-loss notes reported before importing; none blocks the import. */
	notes: {
		polygons_simplified: (n: number) =>
			n === 1
				? '1 polygon was simplified to a rectangular box.'
				: `${n} polygons were simplified to rectangular boxes.`,
		baselines_omitted: (n: number) =>
			n === 1
				? '1 curved baseline is not kept: Kalamu stores rectangular boxes.'
				: `${n} baselines are not kept: Kalamu stores rectangular boxes.`,
		words_estimated: (n: number) =>
			n === 1
				? '1 line had no word boxes, so its words were spaced along the line.'
				: `${n} lines had no word boxes, so their words were spaced along each line.`,
		region_only_text: (n: number) =>
			n === 1
				? '1 region held block text without lines.'
				: `${n} regions held block text without lines.`,
		non_pixel_units: (n: number) =>
			n === 1
				? '1 page used non-pixel ALTO units (mm10 or inch1200), converted to page fractions.'
				: `${n} pages used non-pixel ALTO units (mm10 or inch1200), converted to page fractions.`,
		empty_pages: (n: number) => (n === 1 ? '1 page holds no text.' : `${n} pages hold no text.`)
	},
	notePages: (list: number[]) =>
		list.length === 1 ? `Page ${list[0]}.` : `Pages ${list.join(', ')}.`,

	cannot: 'This file cannot be imported',
	refusedAt: (line: number, element: string | null) =>
		element ? `Line ${line}, <${element}>` : `Line ${line}`,
	mend: 'Check that the file is well-formed PAGE XML (2013 or 2019) or ALTO XML (v2–v4), then add it again.',

	languages: 'Languages (optional)',
	languagesHint:
		'Noted with the extraction, and told to a model you later ask to correct or translate it.',
	jobName: 'Name of the job',
	import: (n: number) => (n > 1 ? `Import ${n} documents` : 'Import the extraction'),
	importing: 'Importing…',
	leftOut: (n: number) =>
		n === 1
			? 'The file that cannot be read is left out.'
			: `The ${n} files that cannot be read are left out.`,
	imported: (n: number) => (n === 1 ? 'Extraction imported.' : `${n} extractions imported.`),

	/** In New job or a project, when XML files were dropped alongside other files. */
	setAside: (n: number) =>
		n === 1
			? '1 PAGE or ALTO XML file was not added: it already holds extracted text.'
			: `${n} PAGE or ALTO XML files were not added: they already hold extracted text.`,
	setAsideHint:
		'Import it first. Its text can then be corrected, translated or analysed, from its page, with Use this text in a new job.',
	importThem: (n: number): string => (n === 1 ? 'Import the XML…' : 'Import the XML files…'),
	see: 'Open it',

	/** On the job's page and in the review. */
	format: 'Original format',
	madeBy: 'Created with',
	byNoModel: 'Imported from PAGE or ALTO XML; no model read it.',
	export: 'Export the extraction',
	useItsText:
		'A PAGE or ALTO XML file holds its text already. Open the document, then choose Use this text in a new job.',
	noneHere: 'No scan or PDF is paired with it.',
	pageMeta: (width: number, height: number, r: number, l: number) =>
		`${width} × ${height} · ${regions(r)} · ${lines(l)}`,
	pageFile: (name: string) => `From ${name}`,
	expectedScan: (name: string) => `Names ${name}`,
	regionsHint:
		'Select a region to find its words in the text. Pair a scan or PDF above to see these regions directly on the page.',
	regionImported: 'From the imported XML.',
	backToImported: 'Back to the imported text'
};
