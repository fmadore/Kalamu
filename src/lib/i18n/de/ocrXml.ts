// The German interface: placed extractions imported from PAGE XML and ALTO XML (#699), and
// the scans or PDFs optionally paired with them. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

const pages = (n: number) => (n === 1 ? '1 Seite' : `${n} Seiten`);
const regions = (n: number) => (n === 1 ? '1 Bereich' : `${n} Bereiche`);
const lines = (n: number) => (n === 1 ? '1 Zeile' : `${n} Zeilen`);

export const ocrXml: Messages['ocrXml'] = {
	open: 'PAGE / ALTO XML importieren…',
	openHint:
		'PAGE XML oder ALTO XML aus eScriptorium, Transkribus oder einer digitalen Bibliothek, mitsamt Text und Bereichen importiert. Kein Modell liest es und nichts wird gesendet.',
	title: 'PAGE / ALTO XML importieren',
	lede: 'PAGE-XML- und ALTO-XML-Dateien werden zu einem fertigen Extraktionsauftrag mit erhaltenen Bereichen und Lesereihenfolge – zum Prüfen, Korrigieren, Übersetzen, Analysieren und Exportieren wie jeder andere. Kein Modell liest sie, nichts wird gesendet und Ihre Dateien werden nicht verändert.',
	choose: 'XML-Dateien wählen…',
	more: 'Dateien hinzufügen…',
	drop: 'Oder ziehen Sie sie auf dieses Fenster.',
	dropHere: 'Zum Importieren hier ablegen',
	noneFound: 'Keine dieser Dateien ist eine PAGE-XML- oder ALTO-XML-Datei.',
	looking: 'XML-Dateien werden gelesen…',
	takeOut: (file: string) => `${file} entfernen`,
	formats: { page_xml: 'PAGE XML', alto_xml: 'ALTO XML' },
	holds: (p: number, r: number, l: number) => `${pages(p)} · ${regions(r)} · ${lines(l)}`,
	schema: (version: string) => `Schema ${version}`,
	creator: (name: string) => `Erstellt von ${name}`,
	readingOrder: {
		explicit: 'Explizite Lesereihenfolge',
		document: 'Dokumentreihenfolge'
	},
	rtl: 'Rechts nach links',
	first: 'Erste Zeile',
	last: 'Letzte Zeile',

	combine: 'Einseitige XML-Dateien zu einem geordneten Dokument zusammenführen',
	combineHint: (n: number) =>
		`${n} einseitige Dateien werden in der aufgeführten Reihenfolge als Seiten eines Dokuments importiert.`,
	moveUp: (file: string) => `${file} nach oben`,
	moveDown: (file: string) => `${file} nach unten`,
	documentName: 'Dokumentname',

	scan: 'Scan oder PDF',
	noScan:
		'Keiner. Ordnen Sie ein PDF oder Seitenbilder zu, um Textbereiche auf dem Scan zu sehen und durchsuchbare PDFs zu exportieren. Der Scan bleibt an seinem Ort, wird nicht gesendet und kann auch später zugeordnet werden.',
	beside: 'Neben der Datei gefunden.',
	liesBeside: (scan: string) => `${scan} liegt neben der Datei.`,
	pair: 'Scan oder PDF zuordnen…',
	pairThis: 'Trotzdem zuordnen',
	pairOther: 'Anderen wählen…',
	unpair: 'Entfernen',
	pairFor: (file: string) => `Scan oder PDF zu ${file} zuordnen…`,
	pairOtherFor: (file: string) => `Anderen Scan oder anderes PDF für ${file} wählen…`,
	unpairFor: (scan: string, file: string) => `${scan} von ${file} trennen`,
	paired: (scan: string) => `Mit ${scan} verknüpft.`,
	unpaired: 'Der Scan ist nicht mehr verknüpft. Seine Datei bleibt unverändert.',
	scanPages: (n: number) => pages(n),
	doubts: {
		page_count: (xml: number, scan: number) =>
			`Das XML enthält ${pages(xml)}, der Scan hingegen ${pages(scan)}: Prüfen Sie vor dem Zuordnen, ob sie zusammenpassen.`,
		dimensions: (page: number, xw: number, xh: number, sw: number, sh: number) =>
			`Seite ${page} hat im XML (${xw} × ${xh}) andere Seitenverhältnisse als im Scan (${sw} × ${sh}): Bereiche sitzen möglicherweise neben dem Text.`,
		unmeasured:
			'Kalamu konnte die Seiten des Scans nicht vermessen; ihre Seitenverhältnisse wurden daher nicht mit dem XML verglichen.'
	},

	notes: {
		polygons_simplified: (n: number) =>
			n === 1
				? '1 Polygon wurde zu einem rechteckigen Rahmen vereinfacht.'
				: `${n} Polygone wurden zu rechteckigen Rahmen vereinfacht.`,
		baselines_omitted: (n: number) =>
			n === 1
				? '1 gebogene Grundlinie wird nicht behalten: Kalamu speichert rechteckige Rahmen.'
				: `${n} Grundlinien werden nicht behalten: Kalamu speichert rechteckige Rahmen.`,
		words_estimated: (n: number) =>
			n === 1
				? '1 Zeile hatte keine Wortrahmen; ihre Wörter wurden entlang der Zeile verteilt.'
				: `${n} Zeilen hatten keine Wortrahmen; ihre Wörter wurden entlang jeder Zeile verteilt.`,
		region_only_text: (n: number) =>
			n === 1
				? '1 Bereich enthielt Blocktext ohne Zeilen.'
				: `${n} Bereiche enthielten Blocktext ohne Zeilen.`,
		non_pixel_units: (n: number) =>
			n === 1
				? '1 Seite verwendete pixelunabhängige ALTO-Einheiten (mm10 oder inch1200), umgerechnet in Seitenanteile.'
				: `${n} Seiten verwendeten pixelunabhängige ALTO-Einheiten (mm10 oder inch1200), umgerechnet in Seitenanteile.`,
		empty_pages: (n: number) =>
			n === 1 ? '1 Seite enthält keinen Text.' : `${n} Seiten enthalten keinen Text.`
	},
	notePages: (list: number[]) =>
		list.length === 1 ? `Seite ${list[0]}.` : `Seiten ${list.join(', ')}.`,

	cannot: 'Diese Datei kann nicht importiert werden',
	refusedAt: (line: number, element: string | null) =>
		element ? `Zeile ${line}, <${element}>` : `Zeile ${line}`,
	mend: 'Prüfen Sie, ob die Datei wohlgeformtes PAGE XML (2013 oder 2019) oder ALTO XML (v2–v4) ist, und fügen Sie sie erneut hinzu.',

	languages: 'Sprachen (optional)',
	languagesHint:
		'Werden mit der Textextraktion gespeichert und einem Modell mitgeteilt, wenn Sie es später um Korrektur oder Übersetzung bitten.',
	jobName: 'Name des Auftrags',
	import: (n: number) => (n > 1 ? `${n} Dokumente importieren` : 'Textextraktion importieren'),
	importing: 'Wird importiert…',
	leftOut: (n: number) =>
		n === 1
			? 'Die nicht lesbare Datei wird ausgelassen.'
			: `Die ${n} nicht lesbaren Dateien werden ausgelassen.`,
	imported: (n: number) =>
		n === 1 ? 'Textextraktion importiert.' : `${n} Textextraktionen importiert.`,

	setAside: (n: number) =>
		n === 1
			? '1 PAGE- oder ALTO-XML-Datei wurde nicht hinzugefügt: Sie enthält bereits extrahierten Text.'
			: `${n} PAGE- oder ALTO-XML-Dateien wurden nicht hinzugefügt: Sie enthalten bereits extrahierten Text.`,
	setAsideHint:
		'Importieren Sie sie zuerst. Der Text lässt sich anschließend über „Diesen Text in einem neuen Auftrag verwenden“ korrigieren, übersetzen oder analysieren.',
	importThem: (n: number): string => (n === 1 ? 'XML importieren…' : 'XML-Dateien importieren…'),
	see: 'Öffnen',

	format: 'Originalformat',
	madeBy: 'Erstellt mit',
	byNoModel: 'Aus PAGE oder ALTO XML importiert; kein Modell hat es gelesen.',
	export: 'Textextraktion exportieren',
	useItsText:
		'Eine PAGE- oder ALTO-XML-Datei enthält bereits ihren Text. Öffnen Sie das Dokument und wählen Sie Diesen Text in einem neuen Auftrag verwenden.',
	noneHere: 'Kein Scan oder PDF zugeordnet.',
	pageMeta: (width: number, height: number, r: number, l: number) =>
		`${width} × ${height} · ${regions(r)} · ${lines(l)}`,
	pageFile: (name: string) => `Aus ${name}`,
	expectedScan: (name: string) => `Nennt ${name}`,
	regionsHint:
		'Wählen Sie einen Bereich, um seine Wörter im Text zu finden. Ordnen Sie oben einen Scan oder ein PDF zu, um diese Bereiche direkt auf der Seite zu sehen.',
	regionImported: 'Aus dem importierten XML.',
	backToImported: 'Zurück zum importierten Text'
};
