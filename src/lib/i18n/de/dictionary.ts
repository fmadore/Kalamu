// Die deutsche Oberfläche: Projektwörterbuch und Pseudonyme. Wird mit den übrigen Teilen in
// `index.ts` zusammengeführt.

import type { Messages } from '../en/index.js';

export const dictionary: Messages['dictionary'] = {
	title: 'Wörterbuch',
	lede: 'Die Namen und Begriffe, die Ihre Analysen Feld für Feld erfasst haben. Fassen Sie die Schreibweisen einer Person, eines Orts oder eines Begriffs unter Ihrer bevorzugten Bezeichnung zusammen. Die Antworten der Analysen bleiben so, wie die Modelle sie geliefert haben.',
	coverage: (read: number, total: number) =>
		`Zusammengestellt aus den Analysen von ${read} von ${total === 1 ? '1 Dokument' : `${total} Dokumenten`}.`,
	empty:
		'Noch erfasst keine Analyse dieser Dokumente Namen. Führen Sie auf den Projektdokumenten eine Analyse mit einem Listenfeld aus, etwa „Personen, Orte und Organisationen“.',
	field: 'Feld',
	fieldCount: (label: string, rows: number, toReview: number) =>
		`${label} (${rows}${toReview > 0 ? `, ${toReview} zu prüfen` : ''})`,
	scope: 'Dokumente',
	wholeProject: 'Gesamtes Projekt',
	search: 'Namen suchen',
	show: 'Anzeigen',
	filter: {
		all: 'Alle',
		to_review: 'Zu prüfen',
		similar: 'Mögliche Varianten',
		reviewed: 'Geprüft',
		unseen: 'Nicht mehr gefunden'
	},
	noMatch: 'Keine Treffer.',
	columnLabel: 'Eintrag',
	columnDocuments: 'Dokumente',
	columnAgreement: 'Erfasst von',
	columnStatus: 'Status',
	agreement: (listed: number, read: number) =>
		`${listed} von ${read === 1 ? '1 Ergebnis' : `${read} Ergebnissen`}`,
	agreementHint:
		'Wie viele der Ergebnisse, die diese Dokumente gelesen haben, den Eintrag aufgeführt haben. Wenn zwei Modelle einen Namen nennen, ist das Übereinstimmung, keine zweite Erwähnung.',
	reviewed: 'Geprüft',
	toReview: 'Zu prüfen',
	unseen: 'Nicht mehr gefunden',
	unseenHint:
		'Keine seiner Formen wird mehr von den Analysen aufgeführt: Ein Auftrag wurde gelöscht oder seine Antworten korrigiert. Der Eintrag bleibt erhalten.',
	similar: 'Möglicherweise identisch mit',
	similarHint:
		'Ähnliche Schreibweise ohne Groß-/Kleinschreibung, Akzente, Zeichensetzung und Wortfolge – oder bei mehrteiligen Namen ähnlicher Klang. Nur Sie entscheiden, ob sie zusammengehören.',
	selectSimilar: 'Zusammen auswählen',
	apart: 'Getrennt gehalten von',
	withdraw: (label: string) => `Nicht mehr getrennt halten von ${label}`,
	selected: (n: number) => `${n} ausgewählt`,
	clearSelection: 'Aufheben',
	selectAll: 'Alle angezeigten auswählen',
	select: (label: string) => `${label} auswählen`,
	merge: 'Zu einem Eintrag zusammenführen',
	mergeLabel: 'Bezeichnung des Eintrags',
	mergeConfirm: 'Zusammenführen',
	markReviewed: 'Als geprüft markieren',
	markToReview: 'Als zu prüfen markieren',
	keepApart: 'Getrennt halten',
	keepApartHint: 'Zwei verschiedene Personen, Orte oder Begriffe, wie ähnlich sie auch wirken.',
	details: (label: string) => `Details zu ${label}`,
	forms: 'Vorgefundene Schreibweisen',
	formDocuments: (n: number) => (n === 1 ? '1 Dokument' : `${n} Dokumente`),
	takeOut: (form: string) => `„${form}“ aus diesem Eintrag herausnehmen`,
	rename: 'Umbenennen',
	label: 'Bezeichnung',
	save: 'Speichern',
	cancel: 'Abbrechen',
	translations: {
		title: 'Übersetzungen',
		language: 'Sprache',
		field: 'Übersetzung',
		save: 'Übersetzung speichern',
		hint: 'Für das Glossar einer Übersetzung, die aus diesem Projekt gestartet wird.',
		remove: (language: string) => `Übersetzung für ${language} entfernen`
	},
	evidence: 'Wo gefunden',
	byHand: 'von Ihnen hinzugefügt oder umbenannt',
	noEvidence: 'Kein Ergebnis führt ihn mehr auf.',
	openReview: 'Prüfung öffnen',
	export: 'Exportieren',
	exported:
		'Das Wörterbuch wurde als JSON gespeichert, zusammen mit allen vorgefundenen Formen als Excel-Tabelle und CSV.',
	fileName: (project: string) => `${project} Wörterbuch`,
	proposals: {
		title: 'Zusammenführungsvorschläge',
		ask: 'Vorschläge vom Modell anfordern',
		plan: (field: string, rows: number, groups: number) =>
			groups === 1
				? `Alle ${rows} Einträge aus „${field}“ werden in einer einzigen Anfrage gesendet, mit ihren Schreibweisen, den Titeln von bis zu drei Dokumenten je Eintrag und den getrennt gehaltenen Paaren.`
				: `Die ${rows} Einträge aus „${field}“ sind zu viele für eine einzige Anfrage an dieses Modell: Sie werden in ${groups} Anfragen gesendet. Zuerst alphabetisch ohne Berücksichtigung von Akzenten, jeweils so viele, wie das Modell zuverlässig liest, wobei jede Anfrage ein Zehntel ihrer Zeilen mit der nächsten teilt. Danach – damit auch alphabetisch weit entfernte Namen verglichen werden – Zeilen, die ein Wort oder Initialen teilen oder ähnlich klingen, wie „Ouédraogo, Moussa“ und „Moussa Ouédraogo“. Jeder Eintrag wird mit seinen Schreibweisen, den Titeln von bis zu drei Dokumenten und den getrennt gehaltenen Paaren gesendet.`,
		prompt: 'Prompt ansehen oder bearbeiten',
		sends: (provider: string) =>
			`Wird mit Ihrem Schlüssel als eigener Analyseauftrag an ${provider} gesendet: Kosten und Antworten erscheinen unter Aufträge. Nichts wird zusammengeführt, bevor Sie zustimmen.`,
		sendsHere: (provider: string) =>
			`Wird auf diesem Computer als eigener Analyseauftrag von ${provider} gelesen: Die Antworten erscheinen unter Aufträge. Nichts wird gesendet und nichts zusammengeführt, bevor Sie zustimmen.`,
		economy: 'Sparmodus: halber Preis, Antwort innerhalb eines Tages',
		cost: (usd: string) => `Etwa ${usd}.`,
		costHere: 'Kostenlos auf diesem Computer.',
		costUnknown: 'Die Kosten konnten nicht geschätzt werden.',
		start: 'Senden',
		jobName: (field: string) => `Wörterbuch: Zusammenführungen in ${field}`,
		request: (status: string, answered: number, groups: number, open: number, date: string) =>
			`Angefragt am ${date}: ${status.toLowerCase()}, ${answered} von ${groups === 1 ? '1 Gruppe' : `${groups} Gruppen`} beantwortet, ${open === 1 ? '1 Vorschlag' : `${open} Vorschläge`} offen.`,
		unknown: (n: number) =>
			n === 1
				? '1 Verweis auf einen unbekannten Eintrag, ausgelassen'
				: `${n} Verweise auf unbekannte Einträge, ausgelassen`,
		openJob: 'Auftrag öffnen',
		forget: 'Vergessen',
		forgetHint: 'Diese Anfrage und ihre Vorschläge vergessen. Der Auftrag bleibt unter Aufträge.',
		none: 'Keine Vorschläge mehr übrig: Alle wurden zusammengeführt, abgelehnt oder getrennt gehalten, oder das Modell fand keine.',
		certainty: {
			certain: 'Sicher',
			likely: 'Wahrscheinlich',
			possible: 'Möglich'
		},
		certaintyHint:
			'Wie sicher sich das Modell nach eigener Einschätzung ist. Es handelt sich nicht um eine Wahrscheinlichkeit.',
		dismiss: 'Ablehnen',
		dismissedCount: (n: number) => `${n} abgelehnt`,
		takeBack: 'Zurücknehmen'
	}
};

export const pseudonyms: Messages['pseudonyms'] = {
	toggle: 'Pseudonyme',
	toggleHint: 'Pseudonyme für Namen festlegen, um Textkopien ohne Klarnamen zu erstellen',
	notice:
		'Kalamu ersetzt nur Namen, für die Sie hier ein Pseudonym festlegen – überall dort, wo ein Text sie wie im Wörterbuch schreibt (ohne Groß-/Kleinschreibung und Akzente). Anders geschriebene Namen, fehlende Wörterbucheinträge sowie indirekte Hinweise (Beruf, Dorf, Verwandte, Datum) werden nicht erkannt. Eine pseudonymisierte Kopie ist nicht anonym: Lesen Sie sie vollständig durch, bevor Sie sie weitergeben.',
	column: 'Ersetzen durch',
	none: 'Nicht ersetzt',
	label: 'Ersatz',
	suggest: 'Vorschlagen',
	suggestHint: 'Die Art des Namens und die nächste freie Nummer. Es wird nichts gesendet.',
	save: 'Speichern',
	remove: 'Ersatz entfernen',
	kind: {
		people: 'Person',
		places: 'Ort',
		organisations: 'Organisation'
	} as Record<string, string>,
	exportTable: 'Ersetzungstabelle speichern…',
	tableFileName: (project: string) => `${project} Ersetzungstabelle`,
	tableSaved:
		'Ersetzungstabelle gespeichert. Sie verknüpft jedes Pseudonym mit dem echten Namen: Bewahren Sie sie getrennt von weitergegebenen Kopien auf.',
	copyTitle: 'Pseudonymisierte Kopie',
	copyLede:
		'Eine Kopie des Texts dieses Dokuments, in der alle im Wörterbuch pseudonymisierten Namen ersetzt sind. Das Dokument, sein Text und Ihre Korrekturen bleiben unverändert.',
	show: 'Pseudonymisierte Kopie anzeigen',
	hide: 'Kopie ausblenden',
	undecided:
		'Dieses Dokument wurde mehrfach gelesen. Wählen Sie zuerst die maßgebliche Fassung („Bevorzugen“).',
	noText: 'Aus diesem Dokument wurde noch kein Text gelesen.',
	foundTitle: 'Was ersetzt wurde',
	nothingFound: 'Keiner der im Wörterbuch pseudonymisierten Namen kommt in diesem Text vor.',
	quoted: (written: string) => `„${written}“`,
	times: (n: number) => (n === 1 ? 'einmal' : `${n}-mal`),
	left: (n: number) => `${n} unverändert belassen`,
	remainsTitle: 'Teile eines ersetzten Namens, die noch in der Kopie stehen',
	remainsHint:
		'Ein einzelner Nach- oder Vorname oder ein mit einem anderen Wort verbundener Name. Kalamu belässt sie – da jemand anderes genauso heißen könnte – und unterstreicht sie in der Kopie. Ersetzen Sie jene, die dieselbe Person oder denselben Ort meinen: Jeder wird als Schreibweise dieses Namens im Wörterbuch für alle Projektdokumente gespeichert.',
	partOf: (name: string) => `Teil von „${name}“`,
	replaceToo: (replacement: string) => `Durch ${replacement} ersetzen`,
	replaceTooLabel: (written: string, replacement: string) =>
		`Durch ${replacement} ersetzen: „${written}“`,
	textTitle: 'Die Kopie',
	textHint:
		'Klicken Sie auf einen ersetzten Namen, um ihn an dieser Stelle unverändert zu belassen; klicken Sie erneut, um ihn wieder zu ersetzen. Kalamu speichert Ihre Auswahl für diesen Text nur in der Auftragsdatenbank dieses Computers.',
	setAside: (n: number) =>
		n === 1
			? 'Ein Name, den Sie unverändert belassen hatten, wird wieder ersetzt: Der Text oder das Wörterbuch hat sich seitdem geändert. Prüfen Sie die Kopie erneut.'
			: `${n} Namen, die Sie unverändert belassen hatten, werden wieder ersetzt: Der Text oder das Wörterbuch hat sich seitdem geändert. Prüfen Sie die Kopie erneut.`,
	leaveAsWritten: (written: string, replacement: string) =>
		`${replacement}, statt „${written}“: unverändert belassen`,
	replaceAgain: (written: string, replacement: string) =>
		`„${written}“, unverändert belassen: durch ${replacement} ersetzen`,
	voice:
		'Eine Aufnahme enthält weiterhin die Stimmen: Wird sie neben dieser Kopie weitergegeben, bleibt erkennbar, wer spricht.',
	export: 'Pseudonymisierte Kopie exportieren…',
	fileName: (title: string) => `${title} (pseudonymisiert)`,
	textFile: 'Text',
	exported: 'Pseudonymisierte Kopie gespeichert.',
	analyseCopy: 'Diese pseudonymisierte Kopie analysieren…',
	checkIdentifiers: 'Auf indirekte Identifikatoren prüfen…'
};
