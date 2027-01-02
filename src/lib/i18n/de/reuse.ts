// Die deutsche Oberfläche: Textstellen, die Dokumente eines Projekts gemeinsam haben (#672).
// Wird mit den übrigen Teilen in `index.ts` zusammengeführt.

import type { Messages } from '../en/index.js';

const documentsDat = (n: number) => (n === 1 ? '1 anderen Dokument' : `${n} anderen Dokumenten`);

export const reuse: Messages['reuse'] = {
	lede: 'Die Textstellen, die ein Dokument Wort für Wort oder fast wörtlich mit anderen teilt: ein Nachdruck, eine Kürzung, eine Meldung, die mehrere Zeitungen abdruckten. Kalamu stellt sie nebeneinander und überlässt das Urteil Ihnen: Es behauptet nie, welcher Text zuerst entstand oder wer von wem übernahm. Es wird nichts gesendet.',
	document: 'Dokument, dessen Textstellen gesucht werden',
	placeholder: 'Titel eines Dokuments…',
	noDocument: 'Kein Dokument mit diesen Wörtern.',
	first: (shown, of) =>
		`Die ersten ${shown} von ${of} Dokumenten: Tippen Sie einen Teil des Titels, um ein anderes zu finden.`,
	noText: 'Noch kein Text gelesen',
	another: 'Anderes Dokument wählen',
	backToReview: 'Zurück zur Prüfung',
	onlyThis: 'Gesucht wird nur diese Textstelle',
	whole: 'Gesamtes Dokument suchen',
	least: 'Mindestens gemeinsame Wörter',
	automatic: 'Automatisch',
	leastHint:
		'Automatisch sind 25 Wörter oder die Hälfte einer kurzen Textstelle. Darunter findet man vor allem Titel, Formeln und Institutionsnamen.',
	total: (found, of) =>
		found === 1
			? `1 Textstelle geteilt mit ${documentsDat(of)}`
			: `${found} Textstellen geteilt mit ${documentsDat(of)}`,
	none: 'Keine Textstelle mit den gelesenen Dokumenten geteilt.',
	noneHint:
		'Eine kürzere lässt sich unter „Optionen“ mit weniger gemeinsamen Wörtern finden. Einer der beiden Texte wurde möglicherweise auch fehlerhaft gelesen.',
	tolerances: (least, gap) =>
		`Jede hat mindestens ${least} gemeinsame Wörter, mit höchstens ${gap} anderen Wörtern zwischen zwei gleichen Teilen. Akzente, Groß-/Kleinschreibung und Zeichensetzung werden nicht verglichen; ein Wort mit ein bis zwei abweichenden Buchstaben zählt als fast identisch und wird markiert.`,
	more: (n) => (n === 1 ? '1 weitere anzeigen' : `${n} weitere anzeigen`),
	unlisted: (n) =>
		n === 1
			? '1 weitere Textstelle ist nicht aufgeführt: Verlangen Sie mehr gemeinsame Wörter.'
			: `${n} weitere Textstellen sind nicht aufgeführt: Verlangen Sie mehr gemeinsame Wörter.`,
	words: (same, nearly) =>
		`${same === 1 ? '1 identisches Wort' : `${same} identische Wörter`}${nearly > 0 ? `, ${nearly} fast identisch` : ''}`,
	pages: (from, to) => `Seiten ${from}–${to}`,
	share: (percent) => `${percent}\u00A0% des Dokuments`,
	shareOfPassage: (percent) => `${percent}\u00A0% der Textstelle`,
	alsoIn: (n) => `auch in ${documentsDat(n)}`,
	quoted: 'in Anführungszeichen',
	begins: 'Das Dokument beginnt hier',
	ends: 'Das Dokument endet hier',
	lacking: 'Wörter, die das andere Dokument hier hat',
	open: 'In Prüfung öffnen',
	wholePassage: 'Ganze Textstelle anzeigen',
	less: 'Weniger anzeigen',
	decide: 'Ihre Entscheidung',
	verdicts: {
		likely_reuse: 'Vermutete Übernahme',
		boilerplate: 'Standardtext',
		unrelated: 'Kein Zusammenhang',
		undecided: 'Unentschieden'
	},
	verdictHints: {
		likely_reuse:
			'Einer wurde wahrscheinlich vom anderen übernommen, oder beide aus einem dritten Text.',
		boilerplate:
			'Ein Zeitungsname, eine Formel, ein Hinweis: Worte, die in vielen Texten stehen. Künftige Suchen listen sie zuletzt auf.',
		unrelated: 'Zufällig ähnlich oder wegen desselben Themas.',
		undecided: 'Angesehen, noch nicht entschieden.'
	},
	known: 'Anderswo Standardtext',
	knownHint:
		'Sie haben bei einer anderen Textstelle mit fast demselben Wortlaut angegeben, dass es sich um Standardtext handelt.',
	note: 'Ihre Notiz zu dieser Textstelle',
	notePlaceholder: 'Notiz…',
	changed: 'Einer der beiden Texte hat sich geändert, seit Sie dies angegeben haben.',
	confirm: 'Gilt weiterhin',
	export: 'Liste exportieren…',
	file: (title) => `Übernommene Textstellen - ${title}`,
	exported: 'Exportiert.',
	decided: 'Ihre Bewertungen von Textstellen',
	noneDecided:
		'Wählen Sie ein Dokument, um zu sehen, was es mit anderen teilt. Ihre Bewertungen zu jeder Textstelle erscheinen anschließend hier.',
	show: 'Anzeigen',
	all: 'Alle',
	with: (own, other) => `${own} und ${other}`,
	changedShort: 'Text seitdem geändert',
	exportDecisions: 'Entscheidungen exportieren…',
	decisionsFile: 'Übernommene Textstellen - Entscheidungen',
	ofDocument: 'Übernommene Textstellen suchen',
	elsewhere: 'Anderswo suchen',
	elsewhereHint: 'Die markierten Wörter in den anderen Dokumenten des Projekts suchen',
	inOthers: 'In den anderen Dokumenten suchen',
	inProject: (project) => `In den anderen Dokumenten von „${project}“ suchen`
};
