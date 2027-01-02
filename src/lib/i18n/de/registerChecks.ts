// The German interface: pre-export register checks (#678). Assembled with the other parts in
// `index.ts`.

import type { Messages } from '../en/index.js';

export const registerChecks: Messages['registerChecks'] = {
	title: 'Registerprüfungen',
	hint: 'Optionale Prüfungen laufen lokal auf wörtlichen korrigierten Werten – nichts wird an ein Modell gesendet, erschlossene Werte werden niemals eingesetzt und historische Unregelmäßigkeiten werden niemals automatisch geändert.',
	chooseSet: 'Prüfsatz',
	noSet: 'Keiner (aus)',
	newSet: 'Neuer Prüfsatz',
	editSet: 'Prüfsatz bearbeiten',
	preview: 'Zuordnung prüfen',
	runAndAttach: 'Prüfen und anhängen',
	detach: 'Prüfungen ausschalten',
	recheck: 'Erneut prüfen',
	exportExceptions: 'Auffälligkeiten exportieren…',
	fileName: (job: string) => `${job} — Registerauffälligkeiten.json`,
	saved: (path: string) => `Auffälligkeiten gespeichert unter ${path}`,
	openFirst: 'Erste markierte Seite öffnen',
	summary: {
		broken: (n: number) => (n === 1 ? '1 Regelverstoß' : `${n} Regelverstöße`),
		incomplete: (n: number) =>
			n === 1 ? '1 unvollständige Angabe' : `${n} unvollständige Angaben`,
		acknowledged: (n: number) => `${n} bestätigt`,
		deferred: (n: number) => `${n} zurückgestellt`,
		none: 'Keine offenen Auffälligkeiten im aktuellen Register.',
		version: (name: string, v: number) => `${name} (v${v})`
	},
	view: {
		label: 'Geprüfte Zeilen',
		original_rows: 'Ursprüngliche Zeilen (Seite für Seite)',
		joined_entries: 'Verbundene Einträge (über Seitenumbrüche hinweg)'
	},
	previewBox: {
		title: 'Vorschau der Spaltenzuordnung',
		counts: (orig: number, joined: number, continued: number) =>
			`${orig} ursprüngliche Zeilen · ${joined} logische Einträge (${continued} über einen Seitenumbruch fortgesetzt)`,
		unread: (n: number) =>
			n === 1
				? '1 ungelesene Seite (getrennt als unvollständige Angabe gemeldet)'
				: `${n} ungelesene Seiten (getrennt als unvollständige Angaben gemeldet)`,
		inferred: (n: number) =>
			n === 1
				? '1 Zelle trägt einen erschlossenen Wert – Prüfungen lesen nur wörtliche korrigierte Werte.'
				: `${n} Zellen tragen erschlossene Werte – Prüfungen lesen nur wörtliche korrigierte Werte.`,
		unmatched: (cols: string) => `In diesem Schema nicht gefundene Spalten: ${cols}`,
		mapped: (col: string, label: string) => `${col} → ${label}`,
		unmatchedCol: (col: string) => `${col} → nicht im Schema`
	},
	editor: {
		name: 'Name',
		description: 'Beschreibung',
		addRule: 'Regel hinzufügen',
		save: 'Prüfsatz speichern',
		cancel: 'Abbrechen',
		removeRule: 'Regel entfernen',
		ruleKind: 'Regeltyp',
		ruleLabel: 'Bezeichnung',
		column: 'Spalte',
		keyColumns: 'Schlüsselspalten (kommagetrennt)',
		groupBy: 'Gruppieren nach (optional, kommagetrennt)',
		resetOn: 'Zurücksetzen bei Wechsel von (optional, kommagetrennt)',
		allowedValues: 'Zulässige Werte (kommagetrennt)',
		caseSensitive: 'Groß-/Kleinschreibung beachten',
		step: 'Schrittweite',
		flagGaps: 'Lücken melden',
		flagRepeats: 'Wiederholungen melden',
		amountColumn: 'Betragsspalte',
		totalColumn: 'Summenspalte',
		rowKindColumn: 'Zeilenart-Spalte (optional)',
		totalMarker: 'Kennzeichnung für Summenzeile (optional)',
		unit: 'Einheit (erforderlich)',
		decimalPlaces: 'Dezimalstellen',
		rounding: 'Rundungsregel',
		tolerance: 'Maximale Abweichung',
		kinds: {
			required: 'Pflichtzelle',
			allowed_values: 'Zulässige Werte',
			unique_key: 'Eindeutiger Schlüssel in Gruppe',
			sequence: 'Nummernfolge (Lücken & Wiederholungen)',
			subtotal: 'Zwischensumme (optional)'
		},
		roundings: {
			exact: 'Exakt',
			half_up: 'Kaufmännisch (ab 5 aufrunden)',
			half_even: 'Auf gerade Ziffer runden',
			truncate: 'Abschneiden',
			tolerance: 'Toleranz'
		}
	},
	finding: {
		pageHeading: (n: number) =>
			n === 1
				? '1 Registerauffälligkeit auf dieser Seite'
				: `${n} Registerauffälligkeiten auf dieser Seite`,
		brokenBadge: 'Regelverstoß',
		incompleteBadge: 'Unvollständige Angabe',
		open: 'Offen',
		acknowledged: 'Wie geschrieben bestätigt',
		deferred: 'Zurückgestellt',
		observed: 'Beobachtet',
		expected: 'Erwartet',
		group: 'Bereich',
		pages: 'Seiten',
		related: 'Zugehörige Zeilen',
		blank: '(leer)',
		rowAt: (file: string, page: string, row: number | null) =>
			row === null ? `${file}, S.\u00A0${page}` : `${file}, S.\u00A0${page}, Zeile\u00A0${row}`,
		acknowledge: 'Wie geschrieben bestätigen',
		defer: 'Zurückstellen',
		reopen: 'Wieder öffnen',
		noteLabel: 'Notiz, warum der Eintrag unverändert bleibt',
		notePlaceholder: 'z.\u00A0B. Nummer 11 im Originalregister ausgelassen',
		deferPlaceholder: 'Optionale Notiz zur späteren Prüfung',
		confirm: 'Entscheidung speichern',
		cancel: 'Abbrechen',
		filterAll: 'Alle',
		filterOpen: 'Offen',
		filterBroken: 'Regelverstöße',
		filterIncomplete: 'Unvollständige Angaben'
	}
};
