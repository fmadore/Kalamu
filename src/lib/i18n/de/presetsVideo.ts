// The German interface: the default prompts made for a YouTube video (#476), by id, part of
// `presets` in `presets.ts`.

import type { PresetText } from '../en/index.js';
// The default prompts' instructions in German, for reading only (#435): one file each, as the
// prompts crate keeps the English.
import visualNotes from '../prompts/de/video-transcription-visual-notes.md?raw';
import videoDescription from '../prompts/de/analysis-video-description.md?raw';
import videoSummary from '../prompts/de/analysis-video-summary.md?raw';

/** The requests these prompts send with the video, translated for reading. */
const REQUEST = {
	VISUAL_NOTES:
		'Transkribieren Sie dieses Video mit Hinweisen auf das Sichtbare nach den angegebenen Anweisungen.',
	VIDEO:
		'Sehen Sie sich das obige Video an und füllen Sie jedes Feld nach den angegebenen Anweisungen aus.'
};

/** A YouTube video's transcript with visual notes, description and summary. */
export const videoPresets: Record<string, PresetText> = {
	'audio_transcription.video_visual_notes': {
		name: 'Transkription mit visuellen Hinweisen',
		description:
			'Für ein YouTube-Video: das Gesagte mit Zeitstempeln und Sprechenden sowie Hinweise mit Zeitstempel auf das Sichtbare, wo es darauf ankommt (eingeblendeter Text, Folien, Szenenwechsel, Gezeigtes). Untertitel lassen diese Hinweise weg.',
		prompt: {
			from: '7ca2262da52a',
			instructions: visualNotes,
			request: REQUEST.VISUAL_NOTES
		}
	},
	'analysis.video_description': {
		name: 'Visuelle Beschreibung, Szene für Szene',
		description:
			'Für ein YouTube-Video, bei dem das Bild die Quelle ist: ein Überblick, dann Szene für Szene mit Zeitstempeln, eingeblendetem Text, Schlagwörtern und den im Video genannten Namen.',
		fields: {
			overview: {
				label: 'Überblick',
				help: 'Was das Video ist und was es insgesamt zeigt, auf {languages}; der erste Satz steht als Zusammenfassung für sich allein.'
			},
			scenes: {
				label: 'Szenen',
				help: 'Das Video Szene für Szene in chronologischer Reihenfolge, auf {languages}: jede Szene in einer neuen Zeile, beginnend mit dem Startzeitpunkt im Format [hh:mm:ss], gefolgt von dem, was zu sehen ist.'
			},
			text_on_screen: {
				label: 'Eingeblendeter Text',
				help: 'Titel, Bildunterschriften, Namen unter Sprechenden, Schilder und Folientitel genau wie geschrieben, eine Zeile pro Text, jeweils mit dem Zeitpunkt des ersten Erscheinens im Format [hh:mm:ss]; leer, wenn keiner vorhanden ist.'
			},
			keywords: {
				label: 'Schlagwörter',
				help: 'Sichtbar vorhandene oder genannte Themen auf {languages}, Spezifisches vor Allgemeinem, ohne zwei bedeutungsgleiche Schlagwörter.'
			},
			people: {
				label: 'Personen',
				help: 'Personen, die das Video im Bild oder im Gesprochenen nennt.'
			},
			places: {
				label: 'Orte',
				help: 'Orte, die das Video im Bild oder im Gesprochenen nennt.'
			},
			organisations: {
				label: 'Organisationen',
				help: 'Organisationen, die das Video im Bild oder im Gesprochenen nennt.'
			}
		},
		prompt: {
			from: 'd147c7744fc6',
			instructions: videoDescription,
			request: REQUEST.VIDEO
		}
	},
	'analysis.video_summary': {
		name: 'Videozusammenfassung mit Hauptabschnitten',
		description:
			'Für ein YouTube-Video: eine Zusammenfassung des Gesagten und Gezeigten, seine Hauptabschnitte mit Zeitstempeln zur Überprüfung jedes Punktes am Video sowie Schlagwörter.',
		fields: {
			summary: {
				label: 'Zusammenfassung',
				help: 'Was genau dieses Video sagt und zeigt, nach den obigen Anweisungen.'
			},
			main_parts: {
				label: 'Hauptabschnitte',
				help: 'Die Abschnitte des Videos in chronologischer Reihenfolge: jeder in einer neuen Zeile, beginnend mit dem Startzeitpunkt im Format [hh:mm:ss], gefolgt von ein bis zwei Sätzen zu dem, was dort gesagt und gezeigt wird.'
			},
			keywords: {
				label: 'Schlagwörter',
				help: 'Personen, Organisationen, Orte, Ereignisse und spezifische Themen, nach denen man suchen würde, auf {languages}; Eigennamen wie im Video angegeben.'
			}
		},
		prompt: {
			from: 'f019f7d1770e',
			instructions: videoSummary,
			request: REQUEST.VIDEO
		}
	}
};
