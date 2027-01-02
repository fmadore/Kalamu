// The German interface: transcripts imported from subtitle files (SRT, WebVTT), and the
// recordings they were made of. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

const subtitles = (n: number) => (n === 1 ? '1 Untertitel' : `${n} Untertitel`);
/** What is true of one subtitle, or of several. */
const of = (one: string, many: string) => (n: number) => `${subtitles(n)} ${n === 1 ? one : many}`;

export const transcripts: Messages['transcripts'] = {
	open: 'Transkription importieren…',
	openHint:
		'Eine Untertiteldatei (SRT, WebVTT), die eine Transkription mit Zeitangaben enthält. Kein Modell liest sie und nichts wird gesendet.',
	title: 'Transkriptionen importieren',
	lede: 'Eine Untertiteldatei (SRT oder WebVTT) wird zu einem fertigen Auftrag – zum Korrigieren, Übersetzen, Analysieren und Exportieren wie jeder andere. Kein Modell liest sie, nichts wird gesendet und Ihre Datei wird nicht verändert.',
	choose: 'Untertiteldateien wählen…',
	more: 'Dateien hinzufügen…',
	drop: 'Oder ziehen Sie sie auf dieses Fenster.',
	dropHere: 'Zum Importieren hier ablegen',
	noneFound: 'Keine dieser Dateien ist eine Untertiteldatei (SRT oder WebVTT).',
	looking: 'Dateien werden gelesen…',
	takeOut: (file: string) => `${file} entfernen`,
	formats: { srt: 'SRT', vtt: 'WebVTT' },
	holds: (cues: number, from: string, to: string) => `${subtitles(cues)}, von ${from} bis ${to}`,
	first: 'Die ersten Untertitel',
	last: 'Die letzten',

	speakers: 'Sprecher',
	voices: (names: string) => `In der Datei genannt: ${names}.`,
	name: (name: string, n: number) => `${name} (${n})`,
	namesHint:
		'Namen vor dem gesprochenen Text. Entfernen Sie das Häkchen, wenn etwas kein Sprecher ist: Es bleibt dann im Text stehen.',

	recording: 'Aufnahme',
	noRecording:
		'Keine. Mit einer Aufnahme lässt sich jede Zeile beim Prüfen anhören. Sie bleibt an ihrem Ort, wird nicht gesendet und kann auch später zugeordnet werden.',
	beside: 'Neben der Datei gefunden.',
	liesBeside: (recording: string) => `${recording} liegt neben der Datei.`,
	pair: 'Aufnahme zuordnen…',
	pairThis: 'Trotzdem zuordnen',
	pairOther: 'Andere wählen…',
	unpair: 'Entfernen',
	pairFor: (file: string) => `Aufnahme zu ${file} zuordnen…`,
	pairOtherFor: (file: string) => `Andere Aufnahme für ${file} wählen…`,
	unpairFor: (recording: string, file: string) => `${recording} von ${file} trennen`,
	paired: (recording: string) => `Mit ${recording} verknüpft.`,
	unpaired: 'Die Aufnahme ist nicht mehr verknüpft. Die Datei bleibt unverändert.',
	doubts: {
		ends_before: (recording: string, subtitles: string) =>
			`Sie endet bei ${recording}, vor dem letzten Untertitel (${subtitles}): Möglicherweise gehört sie zu einer anderen Transkription.`,
		goes_on: (recording: string, subtitles: string) =>
			`Sie läuft bis ${recording}, weit nach dem letzten Untertitel (${subtitles}): Möglicherweise gehört sie zu einer anderen Transkription.`,
		unmeasured:
			'Kalamu konnte ihre Dauer nicht bestimmen; sie wurde daher nicht mit den Untertiteln verglichen.'
	},

	notes: {
		overlap: of(
			'beginnt, bevor ein anderer endet. Er behält seine Zeitangaben.',
			'beginnen, bevor ein anderer endet. Jeder behält seine Zeitangaben.'
		),
		out_of_order: of(
			'beginnt vor dem darüber stehenden. Die Reihenfolge der Datei wird beibehalten.',
			'beginnen vor dem darüber stehenden. Die Reihenfolge der Datei wird beibehalten.'
		),
		no_length: of(
			'endet zum selben Zeitpunkt, zu dem er beginnt.',
			'enden zum selben Zeitpunkt, zu dem sie beginnen.'
		),
		no_words: of(
			'enthält keine Wörter und wird ausgelassen.',
			'enthalten keine Wörter und werden ausgelassen.'
		),
		empty_line: of(
			'enthält Wörter nach einer Leerzeile. Sie werden dabei behalten.',
			'enthalten Wörter nach einer Leerzeile. Sie werden dabei behalten.'
		),
		several_voices: of(
			'enthält mehrere Sprecher. Die Namen bleiben im Text stehen.',
			'enthalten mehrere Sprecher. Die Namen bleiben im Text stehen.'
		),
		formatting: of(
			'enthält Kursivschrift, Farben oder Zeitangaben pro Wort, die nicht übernommen werden.',
			'enthalten Kursivschrift, Farben oder Zeitangaben pro Wort, die nicht übernommen werden.'
		),
		position: of(
			'gibt seine Bildschirmposition an, die nicht übernommen wird.',
			'geben ihre Bildschirmposition an, die nicht übernommen wird.'
		),
		comments: (n: number) =>
			n === 1
				? '1 Kommentar oder eine Zeile außerhalb eines Untertitels wird nicht übernommen.'
				: `${n} Kommentare oder Zeilen außerhalb von Untertiteln werden nicht übernommen.`,
		styles: (n: number) =>
			n === 1
				? '1 Stil oder Bereich wird nicht übernommen.'
				: `${n} Stile oder Bereiche werden nicht übernommen.`,
		short_fraction: of(
			'hat eine Zeitangabe mit ein oder zwei Nachkommastellen, die als Zehntel- oder Hundertstelsekunden gelesen wird.',
			'haben eine Zeitangabe mit ein oder zwei Nachkommastellen, die als Zehntel- oder Hundertstelsekunden gelesen wird.'
		),
		rolling: of(
			'beginnt mit den Wörtern, mit denen der vorherige endete. Diese Wörter stehen doppelt darin.',
			'beginnen mit den Wörtern, mit denen der vorherige endete, wie bei laufend erzeugten Untertiteln. Diese Wörter kommen mehrfach vor.'
		)
	},
	place: (number: number, at: string) => `Nr.\u00A0${number} (${at})`,
	places: (named: string[], more: number) =>
		more > 0
			? `Siehe ${named.join(', ')} und ${more} ${more === 1 ? 'weiteren' : 'weitere'}.`
			: `Siehe ${named.join(', ')}.`,

	cannot: 'Diese Datei kann nicht importiert werden',
	faults: {
		no_cues:
			'Keine Zeile enthält Zeitangaben eines Untertitels im Format 00:00:01,000 --> 00:00:04,000. Möglicherweise handelt es sich um einen anderen Dateityp.',
		times: 'die Zeitangaben sind nicht lesbar',
		ends_before: 'er endet, bevor er beginnt',
		no_times: 'unter seiner Nummer stehen keine Zeitangaben'
	},
	faultAt: (number: number, line: number) => `Untertitel ${number}, Zeile ${line} der Datei`,
	moreFaults: (n: number) => (n === 1 ? 'Und 1 weiterer.' : `Und ${n} weitere.`),
	mend: 'Korrigieren Sie die Datei in einem Texteditor und fügen Sie sie erneut hinzu.',

	languages: 'Gesprochene Sprachen (optional)',
	languagesHint:
		'Werden mit der Transkription gespeichert und einem Modell mitgeteilt, wenn Sie es später eine Textstelle korrigieren lassen.',
	jobName: 'Name des Auftrags',
	import: (n: number) => (n > 1 ? `${n} Transkriptionen importieren` : 'Transkription importieren'),
	importing: 'Wird importiert…',
	leftOut: (n: number) =>
		n === 1
			? 'Die nicht lesbare Datei wird ausgelassen.'
			: `Die ${n} nicht lesbaren Dateien werden ausgelassen.`,
	imported: (n: number) =>
		n === 1 ? 'Transkription importiert.' : `${n} Transkriptionen importiert.`,

	setAside: (n: number) =>
		n === 1
			? '1 Untertiteldatei wurde nicht hinzugefügt: Sie enthält bereits eine Transkription.'
			: `${n} Untertiteldateien wurden nicht hinzugefügt: Sie enthalten bereits Transkriptionen.`,
	setAsideHint:
		'Importieren Sie sie zuerst. Der Text lässt sich anschließend über „Diesen Text in einem neuen Auftrag verwenden“ korrigieren, übersetzen oder analysieren.',
	importThem: (n: number): string =>
		n === 1 ? 'Transkription importieren…' : 'Transkriptionen importieren…',
	see: 'Öffnen',

	format: 'Originalformat',
	noModel: 'kein Modell',
	byNoModel: 'Aus einer Untertiteldatei importiert; kein Modell hat sie gelesen.',
	export: 'Transkription exportieren',
	useItsText:
		'Eine Untertiteldatei enthält bereits ihren Text. Öffnen Sie das Dokument und wählen Sie Diesen Text in einem neuen Auftrag verwenden.',

	noneHere: 'Keine Aufnahme zugeordnet.',
	linesHint: 'Wählen Sie eine Zeile, um ihre Wörter im Text zu finden.',
	asImported: 'Wie importiert',
	backToImported: 'Zurück zum importierten Text',
	editHint:
		'Jeder Absatz ist ein Untertitel und behält seine Zeitangaben. Lassen Sie zwischen ihnen eine Leerzeile und keine innerhalb eines Untertitels.',
	speakersHint:
		'Geben Sie den Sprechern die gewünschten Namen. Sie ersetzen die Angaben der Datei hier und in jeder geschriebenen Datei; Ihre Untertiteldatei bleibt unverändert.',
	saved: 'Gespeichert.',
	namesSaved: 'Namen gespeichert.',
	editLinesHint:
		'Jeder Absatz ist eine Zeile der Transkription und behält seine Zeitangaben. Lassen Sie zwischen ihnen eine Leerzeile und keine innerhalb einer Zeile.',
	timesJustLost:
		'Gespeichert, doch die Zeitangaben der Zeilen gingen verloren. Der Hinweis über dem Text erklärt, warum.',
	timesLost: (paragraphs: number, subtitles: number) =>
		`Dieser Teil hat ${paragraphs === 1 ? '1 Absatz' : `${paragraphs} Absätze`} für ${subtitles === 1 ? '1 Untertitel' : `${subtitles} Untertitel`}, daher gehen die Zeitangaben seiner Wörter verloren: Er kann nicht als Untertitel geschrieben werden. Lassen Sie zwischen den Untertiteln eine Leerzeile und keine innerhalb eines Untertitels.`,
	linesLost: (paragraphs: number, lines: number) =>
		`Dieser Teil hat ${paragraphs === 1 ? '1 Absatz' : `${paragraphs} Absätze`} für ${lines === 1 ? '1 Zeile' : `${lines} Zeilen`} der Transkription, daher gehen die Zeitangaben seiner Wörter verloren: Er kann nicht als Untertitel geschrieben werden. Lassen Sie zwischen den Zeilen eine Leerzeile und keine innerhalb einer Zeile.`,
	writtenAnew:
		'In diesem Teil blieben zu wenige Wörter des Modells übrig, um die Zeiten der übrigen zu bestimmen; die Zeitangaben gingen daher verloren und er kann nicht als Untertitel geschrieben werden. Beginnen Sie jeden Absatz mit seiner Zeit ab Anfang des Teils, wie in [00:01:30].'
};
