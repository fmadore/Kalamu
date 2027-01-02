// The German interface: a quick decision in New job (its question set and level of detail)
// and its answers on the job's page. Assembled with the other parts in `index.ts`.

import type { Messages } from '../en/index.js';

export const decisions: Messages['decisions'] = {
	setTitle: 'Fragensatz',
	setHint:
		'Die Fragen, die an jede Datei gestellt werden. Das Modell beantwortet jede Frage und gibt an, wie sicher es sich ist.',
	setOption: (name: string, count: string) => `${name} (${count})`,
	noSet:
		'Ein Fragensatz ist eine kurze Liste geschlossener Fragen, etwa „Ist diese Seite handgeschrieben?“, gespeichert unter einem Namen. Erstellen Sie einen unter Prompts › Fragensätze und kehren Sie dann hierher zurück.',
	makeSet: 'Fragensatz erstellen',
	changeSets: 'Fragensätze erstellen oder bearbeiten',
	modelOne: (name: string) => `Beantwortet von ${name}.`,
	moreOptions: 'Weitere Optionen',
	detailTitle: 'Detailgrad',
	detailHint: {
		pages:
			'Wie fein jedes Bild oder jede PDF-Seite gelesen wird. Ein höherer Detailgrad erfasst feinere Details und kostet mehr.',
		videos:
			'Wie fein das Videobild einmal pro Sekunde gelesen wird. Niedrig und Mittel sind bei Videos identisch. Hoch erkennt kleine Schrift im Bild und kostet etwa dreimal so viel.',
		both: 'Wie fein jedes Bild, jede PDF-Seite und jede Videosekunde gelesen wird. Ein höherer Detailgrad erfasst feinere Details und kostet mehr; bei Videos sind Niedrig und Mittel identisch.'
	},
	details: {
		low: 'Niedrig',
		medium: 'Mittel (Standard)',
		high: 'Hoch'
	},
	chooseSet: 'Wählen Sie vor dem Start einen Fragensatz.',

	title: 'Antworten',
	about:
		'Jede Antwort gibt an, wie sicher sich das Modell ist – von 0 bis 1. Dies ist die eigene Einschätzung des Modells, keine Gewissheit. Bei einer mehrseitigen Datei zeigt ein Ja oder Nein die Seite mit der höchsten Wahrscheinlichkeit für Ja: Es ist keine Wahrscheinlichkeit für die gesamte Datei.',
	file: 'Datei',
	sortBy: (column: string) => `Nach ${column} sortieren`,
	yes: 'Ja',
	no: 'Nein',
	meanLevel: (mean: string) => `mittlere Stufe ${mean}`,
	notAnswered: 'Noch nicht beantwortet',
	page: (n: number) => `Seite ${n}`,
	pageHalf: (n: number, half: string) => `Seite ${n} (${half})`,
	halves: { left: 'links', right: 'rechts' },
	passage: (n: number) => `Textstelle ${n}`,
	chapter: (n: number, title: string | null) =>
		title ? `Kapitel ${n} (${title})` : `Kapitel ${n}`,
	whole: 'gesamte Datei',
	standing: {
		read: 'Beantwortet',
		waiting: 'Noch nicht gelesen',
		failed: 'Fehlgeschlagen',
		blocked: 'Vom Anbieter abgelehnt'
	},
	blockedCount: (n: number) =>
		n === 1 ? '1 Seite vom Anbieter abgelehnt' : `${n} Seiten vom Anbieter abgelehnt`,
	failedCount: (n: number) => (n === 1 ? '1 Seite fehlgeschlagen' : `${n} Seiten fehlgeschlagen`),
	show: (file: string) => `Alle Seiten von ${file} anzeigen`,
	hide: (file: string) => `Seiten von ${file} ausblenden`,
	pieces: (file: string) => `Einzelne Seiten von ${file}`,
	piece: 'Seite',
	setupOf: (label: string) => `Antworten von ${label}`,
	none: 'Noch keine Antwort.',
	exportTitle: 'Antworten exportieren',

	lookTitle: 'Antworten anzeigen',
	looks: {
		table: {
			label: 'Tabelle',
			hint: 'Eine Zeile pro Datei, jede Antwort in einer eigenen Spalte.'
		},
		sort: {
			label: 'Sortieren & entscheiden',
			hint: 'Sortieren Sie die Dateien nach einer oder mehreren Fragen und behalten oder stellen Sie viele zugleich zurück.'
		}
	},
	sortTitle: 'Sortieren und entscheiden',
	sortSetup: 'Antworten von',
	sortQuestion: 'Sortieren nach',
	sortOption: 'Auswahl',
	sortAnswer: 'Antwort',
	sortHelp:
		'Dateien ab dem oberen Schwellenwert werden behalten, Dateien unter dem unteren zurückgestellt, und die dazwischen bleiben für Sie zur Prüfung. Das Verschieben eines Schwellenwerts ändert nur diese Zahlen, bis Sie die Entscheidung anwenden. Jede Wahrscheinlichkeit ist die eigene Einschätzung des Modells, keine Gewissheit.',
	sortHelpScale:
		'Bei einer Skala sind die Schwellenwerte mittlere Stufen ab 1 (der ersten Stufe). Dateien ab dem oberen Schwellenwert werden behalten, Dateien unter dem unteren zurückgestellt, und die dazwischen bleiben für Sie zur Prüfung. Jede Wahrscheinlichkeit ist die eigene Einschätzung des Modells, keine Gewissheit.',
	sortHelpSeveral:
		'Jede Frage hat eigene Schwellenwerte. Sie behält Dateien ab dem oberen Wert, stellt Dateien unter dem unteren zurück und lässt die dazwischen zur Prüfung stehen. Das Verschieben eines Schwellenwerts ändert nur diese Zahlen, bis Sie anwenden. Jede Wahrscheinlichkeit ist die eigene Einschätzung des Modells, keine Gewissheit.',
	scaleNote: 'Bei einer Skala sind die Schwellenwerte mittlere Stufen ab 1 (der ersten Stufe).',
	anotherQuestion: 'Zusätzlich nach weiterer Frage sortieren',
	questionNumber: (n: number) => `Frage ${n}`,
	remove: 'Entfernen',
	removeQuestion: (n: number) => `Frage ${n} entfernen`,
	alone: 'Nur diese Frage',
	togetherTitle: 'Datei behalten, wenn',
	together: {
		every: 'alle Fragen sie behalten',
		any: 'mindestens eine Frage sie behält'
	},
	togetherHelp: {
		every:
			'Eine Datei wird zurückgestellt, sobald eine Frage sie zurückstellt. Der Rest bleibt für Sie zur Prüfung.',
		any: 'Eine Datei wird erst zurückgestellt, wenn alle Fragen sie zurückstellen. Der Rest bleibt für Sie zur Prüfung.'
	},
	keepAt: 'Behalten ab',
	setAsideBelow: 'Zurückstellen unter',
	thresholds: 'Schwellenwerte',
	counts: (kept: string, check: string, aside: string) =>
		`Behalten: ${kept} · Zu prüfen: ${check} · Zurückgestellt: ${aside}`,
	groups: { kept: 'Behalten', check: 'Zu prüfen', set_aside: 'Zurückgestellt' },
	why: {
		uncertain: 'Zwischen den Schwellenwerten',
		no_answer: 'Keine Antwort',
		unread: 'Einige Seiten nicht gelesen'
	},
	filterTitle: 'Anzeigen',
	filters: {
		all: 'Alle Dateien',
		check: 'Nur zu prüfen',
		kept: 'Nur behalten',
		set_aside: 'Nur zurückgestellt'
	},
	files: 'Dateien, höchste Werte zuerst',
	none_in_group: 'Keine Datei in dieser Gruppe bei diesen Schwellenwerten.',
	valueYes: (p: string) => `Ja: ${p}`,
	valueNo: (p: string) => `Nein: ${p}`,
	valueOption: (option: string, p: string) => `${option}: ${p}`,
	valueLevel: (mean: string) => `Mittlere Stufe ${mean}`,
	valueNone: 'Keine Antwort',
	valueNumbered: (n: number, value: string) => `${n}. ${value}`,
	decisionNow: {
		keep: 'Behalten',
		set_aside: 'Zurückgestellt',
		both: 'Behalten und zurückgestellt: bitte wählen'
	},
	byHand: 'manuell',
	keep: 'Behalten',
	setAside: 'Zurückstellen',
	keepThis: (file: string) => `${file} behalten`,
	setAsideThis: (file: string) => `${file} zurückstellen`,
	showPages: (file: string) => `Seiten und Wahrscheinlichkeiten von ${file}`,
	pagesButton: 'Seiten',
	textFile: 'Textdatei',
	noProject:
		'Zum Behalten und Zurückstellen müssen die Dateien zu einem Projekt gehören. Fügen Sie diesen Auftrag auf der Projektseite hinzu („Bestehenden Auftrag hinzufügen“); die Zahlen hier bleiben Ihnen solange erhalten.',
	inProjects: (names: string) => `Die Entscheidungen gelten für die Dokumente in ${names}.`,
	continueIn: (name: string) => `Mit den behaltenen Dokumenten in „${name}“ fortfahren`,
	modelsMixed: (models: string) =>
		`Diese Antworten stammen von mehr als einem exakten Modell (${models}). Ein für das eine Modell gesetzter Schwellenwert gilt nicht für das andere.`,
	check: {
		open: 'Schwellenwerte an einer Stichprobe prüfen…',
		close: 'Zurück zu allen Dateien',
		title: 'Schwellenwerte an einer Stichprobe prüfen',
		help: 'Entscheiden Sie einige Dateien selbst und sehen Sie, wie viele die Schwellenwerte richtig einordnen. Die Dateien werden gleichmäßig vom niedrigsten bis zum höchsten Wert gezogen und ohne die Modellantwort gezeigt, damit sie Sie nicht beeinflusst. Nichts wird gesendet.',
		together: {
			every: 'Behalten Sie eine Datei nur, wenn jede Frage sie behalten sollte.',
			any: 'Behalten Sie eine Datei, wenn mindestens eine Frage sie behalten sollte.'
		},
		size: 'Zu entscheidende Dateien',
		files: (n: number) => (n === 1 ? '1 Datei' : `${n} Dateien`),
		mostWrong: 'Höchstens akzeptierter Fehleranteil',
		decided: (decided: string, sampled: string, from: string) =>
			`${decided} von ${sampled} entschieden, gezogen aus ${from}.`,
		keptAt: (at: string) => `Behalten, ab ${at}`,
		setAsideAt: (at: string) => `Zurückgestellt, unter ${at}`,
		between: 'Zu prüfen',
		side: (of: string, wrong: number, most: string) =>
			`${wrong === 0 ? 'Keine' : wrong} von ${of} falsch; bezogen auf alle Dateien dürften es höchstens ${most} sein (95\u00A0% Konfidenz)`,
		sideNone: 'Keine Datei aus der Stichprobe',
		suggested: (keepAt: string, below: string, wrong: number, check: number) =>
			`Ab ${keepAt} behalten und unter ${below} zurückstellen: in dieser Stichprobe ${wrong} falsch und ${check} zu prüfen – so wenig wie möglich für den akzeptierten Fehleranteil.`,
		suggestedSeveral: (thresholds: string, wrong: number, check: number) =>
			`Gemeinsam vorgeschlagen (${thresholds}): in dieser Stichprobe ${wrong} falsch und ${check} zu prüfen – so wenig wie möglich für den akzeptierten Fehleranteil.`,
		suggestedOne: (n: number, label: string, keepAt: string, below: string) =>
			`${n}. ${label}: ab ${keepAt} behalten, unter ${below} zurückstellen`,
		use: 'Diese Schwellenwerte übernehmen',
		noneSuggested:
			'Noch kein Vorschlag möglich: Entscheiden Sie Dateien beider Kategorien oder akzeptieren Sie einen höheren Fehleranteil.',
		table: 'Alle Schwellenwerte',
		threshold: 'Schwellenwert',
		aboveRight: 'Ab Schwellenwert, richtig',
		aboveWrong: 'Ab Schwellenwert, falsch',
		belowRight: 'Darunter, richtig',
		belowWrong: 'Darunter, falsch',
		list: 'Dateien der Stichprobe',
		colleague: {
			title: 'Mit einer Kollegin oder einem Kollegen vergleichen',
			help: 'Exportieren Sie die Stichprobe als leere CSV-Datei, damit eine zweite Person ohne Modellantworten und ohne Ihre Entscheidungen urteilt, oder exportieren Sie Ihre eigenen Entscheidungen. Laden Sie deren Datei hier, um die Übereinstimmung (Cohens κ) und Abweichungen zu sehen. Nichts wird gesendet.',
			exportBlank: 'Leere Stichprobe exportieren…',
			exportMine: 'Meine Entscheidungen exportieren…',
			compare: 'Mit Datei vergleichen…',
			clear: 'Zurücksetzen',
			exportedBlank: (n: number, file: string) =>
				`${n === 1 ? '1 Stichprobendatei' : `${n} Stichprobendateien`} (leer) in ${file} geschrieben.`,
			exportedMine: (n: number, file: string) =>
				`${n === 1 ? '1 Stichprobendatei' : `${n} Stichprobendateien`} mit Ihren Entscheidungen in ${file} geschrieben.`,
			loaded: (file: string) => `Verglichen mit ${file}`,
			noneBoth: (onlyFirst: number, onlySecond: number) =>
				`Keine Stichprobendatei wurde von beiden Personen entschieden (${onlyFirst} nur von Ihnen, ${onlySecond} nur in der Datei).`,
			summary: (both: string, sampled: string, pct: string, same: string, kappa: string | null) =>
				kappa
					? `${both} von ${sampled} von beiden entschieden: ${pct} Übereinstimmung (${same} von ${both}), Cohens κ = ${kappa}.`
					: `${both} von ${sampled} von beiden entschieden: ${pct} Übereinstimmung (${same} von ${both}).`,
			breakdown: (kept: string, aside: string, disagreed: string) =>
				`Beide behalten: ${kept} · Beide zurückgestellt: ${aside} · Abweichungen: ${disagreed}`,
			oneOnly: (onlyFirst: number, onlySecond: number) =>
				`Nur von einer Person entschieden: ${onlyFirst} von Ihnen, ${onlySecond} in der geladenen Datei.`,
			unmatched: (n: number) =>
				n === 1
					? '1 Zeile in der Datei passte zu keiner Datei dieser Stichprobe.'
					: `${n} Zeilen in der Datei passten zu keiner Datei dieser Stichprobe.`,
			disagreementsTitle: 'Abweichungen',
			disagreement: (you: string, colleague: string) => `Sie: ${you} · Vergleich: ${colleague}`,
			onlyDisagreements: 'Nur Abweichungen anzeigen'
		}
	},
	apply: 'Anwenden…',
	applyTitle: 'Diese Dokumente behalten und zurückstellen?',
	applyBody: (kept: number, aside: number, names: string, count: (n: number) => string) =>
		`In ${names} ${kept === 1 ? 'erhält 1 Dokument' : `erhalten ${count(kept)} Dokumente`} das Etikett „Behalten“ und ${aside === 1 ? '1 Dokument erhält' : `${count(aside)} erhalten`} das Etikett „Zurückgestellt“. Die zu prüfenden Dateien behalten ihre bisherige Entscheidung.`,
	applyAfter:
		'Sie können jedes dieser Etiketten anschließend auf der Projektseite ändern. Nichts wird gesendet: Die Antworten liegen bereits auf diesem Computer. Ihre Entscheidung wird als Notiz zu diesem Auftrag im Projekt festgehalten.',
	overwriteByHand: 'Auch meine manuellen Entscheidungen ersetzen',
	clearCheck: 'Behalten oder Zurückgestellt von zu prüfenden Dateien entfernen',
	applyConfirm: 'Anwenden',
	cancel: 'Abbrechen',
	applied: (kept: number, aside: number, left: number) =>
		`${kept} behalten und ${aside} zurückgestellt.` +
		(left === 1
			? ' Eine manuelle Entscheidung blieb unverändert.'
			: left > 1
				? ` ${left} manuelle Entscheidungen blieben unverändert.`
				: ''),

	review: {
		paneLabel: 'Antworten der Schnellentscheidung',
		pieceAnswers: (piece: string) => `Antworten für ${piece}`,
		wholeDocument: 'Gesamtes Dokument',
		goToPiece: (piece: string) => `Zu ${piece} springen`,
		comparing: (n: number) => `${n} Modelle verglichen`,
		openTable: 'Antworttabelle',
		inProject: (names: string) => `Entscheidung in ${names}`,
		detail: (level: string) => `Detailgrad: ${level}`,
		estimateNote: 'Die Wahrscheinlichkeiten sind Einschätzungen des Modells, keine Gewissheit.',
		noAnswers: 'Für dieses Dokument liegen noch keine Antworten der Schnellentscheidung vor.'
	}
};
