// The opening figure's document and its two readings. The page is Kalamu’s sample letter
// (samples/dodington-1755.jpg: Bibliothèque nationale de France, btv1b53168804x, public domain).
// Both readings are what one model gave in Kalamu on two days, as the stores’ screenshots of
// version 1.12 (docs/store/screenshots/windows) and 1.13 (macos) show them, unchanged. Where they
// differ is marked by hand here on a crop of the scan of 2832 by 2330 pixels.

export interface Difference {
	/** What reading A has, the text shown. */
	a: string;
	/** What reading B has there. */
	b: string;
	/** Where the words stand on the crop, in pixels: left, top, right, bottom. */
	box: [number, number, number, number];
	/** The one the figure opens on: neither reading is what the page says. */
	opens?: true;
}

/** The size of the crop the boxes are measured on. */
export const SCAN = { width: 2832, height: 2330 };

/** The words both readings leave wrong, as the page has them. */
export const ON_THE_PAGE = 'g. 44 m.';

/** The paragraph, line by line as on the page. */
export const LINES: (string | Difference)[][] = [
	[
		'Carte Des Rochers Sur lesquelles a ',
		{ a: 'Peri', b: 'foré', box: [1707, 295, 1900, 388] },
		' le Vaisseau le'
	],
	[
		'Dodington le 17. Juillet 1755. ',
		{ a: 'Par', b: 'Sur', box: [1655, 400, 1795, 495] },
		' la ',
		{ a: 'lattitude', b: 'tattitude', box: [1930, 380, 2325, 480] },
		' estimée'
	],
	[
		'Sud 33. ',
		{ a: 'g. 20 m.', b: 'q. teHm.', box: [670, 565, 995, 695], opens: true },
		' 250. ',
		{ a: 'Lieues', b: 'Lieües', box: [1245, 530, 1550, 660] },
		" al'Est. Du Cap de bonne"
	],
	[
		'Esperance. de 270. hommes ',
		{ a: 'quil', b: "qu'il", box: [1445, 665, 1645, 790] },
		' y avoit dans ',
		{ a: 'Ce', b: 'ce', box: [2245, 625, 2345, 705] },
		' Vaisseau'
	],
	["Il s'en est Sauvé 23."]
];

export const DIFFERENCES: Difference[] = LINES.flat().filter(
	(part): part is Difference => typeof part !== 'string'
);
