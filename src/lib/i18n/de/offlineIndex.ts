// The German interface: Settings › Offline models: task index, filters, active and interrupted
// downloads summary, and authoritative per-task suggestion metadata. Assembled in `index.ts`.

import type { Messages } from '../en/index.js';

export const offlineIndex: Messages['offlineIndex'] = {
	downloadsLabel: 'Aktive und unterbrochene Downloads',
	downloadsTitle: 'Downloads',
	bytesOf: (received: string, total: string) => `${received} von ${total}`,
	showInList: 'Anzeigen',
	showInListLabel: (name: string) => `${name} in der Liste anzeigen`,
	interruptedCount: (n: number) =>
		n === 1 ? '1 unterbrochener Download' : `${n} unterbrochene Downloads`,
	navLabel: 'Zu einer Aufgabe springen',
	filterLabel: 'Offline-Modelle filtern',
	filters: {
		all: 'Alle',
		installed: 'Installiert',
		available: 'Verfügbar',
		interrupted: 'Unterbrochen'
	},
	indexTitle: 'Nach Aufgabe',
	suggested: 'Empfohlen',
	installedCount: (n: number) => `${n} installiert`,
	interruptedShort: (n: number) => `${n} unterbrochen`,
	tasks: {
		audio_transcription: 'Audio transkribieren',
		text_extraction: 'Text extrahieren',
		analysis: 'Texte analysieren',
		quick_decision: 'Schnellentscheidung',
		meaning: 'Bedeutungssuche'
	},
	hardwareLink: 'Grafikprozessor',
	ollamaLink: 'Ollama',
	sizeRange: (min: string, max: string) => `${min}–${max} pro Sprache`,
	speedTimed: (seconds: number, graphics: boolean) =>
		`ca. ${seconds}\u00A0s/Seite (${graphics ? 'Grafikprozessor' : 'Prozessor'})`,
	speedUntimed: (graphics: boolean) =>
		`Noch nicht gemessen (${graphics ? 'Grafikprozessor' : 'Prozessor'})`,
	device: {
		cpu: 'Prozessor',
		graphics: 'Grafikprozessor'
	},
	limits: {
		languages: (n: number) => (n === 1 ? '1 Sprache' : `${n} Sprachen`),
		multilingual: 'Mehrsprachig',
		maxWords: (words: string) => `Bis zu ca. ${words} Wörter`,
		maxChars: (chars: string) => `Bis zu ${chars} Zeichen`,
		maxQuestions: (n: number) => (n === 1 ? 'Bis zu 1 Frage' : `Bis zu ${n} Fragen`),
		maxAudioMinutes: (n: number) => `Bis zu ${n}\u00A0min`,
		maxPages: (n: number) => (n === 1 ? 'Bis zu 1 Seite' : `Bis zu ${n} Seiten`),
		noPdf: 'Text und Bilder (PDFs zuerst extrahieren)',
		noLanguageDetect: 'Sprache manuell wählen',
		licence: (name: string) => `Lizenz: ${name}`,
		blockedCpu: (missing: string) => `Prozessor ohne ${missing}`,
		blockedEngine: 'Engine nicht enthalten'
	},
	emptyInstalled: 'Noch keine Offline-Modelle oder Sprachen heruntergeladen.',
	emptyAvailable: 'Alle Offline-Modelle auf dieser Seite sind bereits heruntergeladen.',
	emptyInterrupted: 'Keine unterbrochenen Downloads.',
	showAll: 'Alle anzeigen'
};
