// The German interface: the ready-made reading of a publication's bibliography, whose columns are
// the parts of a reference.

import recordsReferences from '../prompts/de/records-references.md?raw';
import type { PresetText } from '../en/index.js';
import { REQUEST } from './requests.js';

/** The bibliography's default prompt, part of `presets` in `presets.ts`. */
export const referencePresets: Record<string, PresetText> = {
	'analysis.references': {
		name: 'Literaturangaben, eine Zeile pro zitiertem Werk',
		description:
			'Das Literaturverzeichnis eines Artikels, Buches oder einer Abschlussarbeit: jedes zitierte Werk in gedruckter Reihenfolge, wie gedruckt und Teil für Teil (Autoren, Datum, Titel, Erscheinungsort, Seiten, DOI), zum Prüfen an der Seite und zum Übernehmen in Zotero.',
		fields: {
			references: {
				label: 'Literaturangaben',
				help: 'Jedes im Literaturverzeichnis dieser Seite zitierte Werk, jeweils eine Zeile, in gedruckter Reihenfolge.',
				fields: {
					reference_as_printed: {
						label: 'Literaturangabe wie gedruckt',
						help: 'Der gesamte Eintrag Wort für Wort, mit Nummer, Akzenten und Zeichensetzung.'
					},
					kind_of_work: {
						label: 'Art des Werks',
						help: 'Was der Eintrag beschreibt; Sonstiges, wenn nichts davon zutrifft oder es nicht erkennbar ist.',
						values: {
							'Journal article': 'Zeitschriftenartikel',
							Book: 'Buch',
							'Book chapter': 'Buchbeitrag',
							Thesis: 'Abschlussarbeit',
							Report: 'Bericht',
							'Conference paper': 'Konferenzbeitrag',
							'Newspaper article': 'Zeitungsartikel',
							'Magazine article': 'Magazinartikel',
							'Web page': 'Webseite',
							'Manuscript or archive': 'Manuskript oder Archivalie',
							Other: 'Sonstiges'
						}
					},
					authors: {
						label: 'Autoren',
						help: 'Jeder Autor in gedruckter Reihenfolge: Familienname, Komma, Vornamen oder Initialen wie gedruckt; eine Körperschaft wie genannt; ein Strich wie gedruckt, wenn er für die Autoren steht.'
					},
					date: {
						label: 'Datum',
						help: 'Das Datum wie gedruckt; leer, wenn keines angegeben ist.'
					},
					title: {
						label: 'Titel',
						help: 'Der eigene Titel des Werks einschließlich Untertitel.'
					},
					published_in: {
						label: 'Erschienen in',
						help: 'Die Zeitschrift, Zeitung, das Buch oder die Website, worin es enthalten ist; leer bei einem Buch.'
					},
					editors: {
						label: 'Herausgeber',
						help: 'Jeder Herausgeber, geschrieben wie die Autoren; leer, wenn der Eintrag keinen nennt.'
					},
					translators: {
						label: 'Übersetzer',
						help: 'Jeder Übersetzer, geschrieben wie die Autoren; leer, wenn der Eintrag keinen nennt.'
					},
					volume: {
						label: 'Band',
						help: 'Nur die Bandnummer; leer, wenn keine angegeben ist.'
					},
					issue: {
						label: 'Heft',
						help: 'Nur die Heftnummer; leer, wenn keine angegeben ist.'
					},
					pages: {
						label: 'Seiten',
						help: 'Die Seiten des Artikels oder Kapitels; leer, wenn keine angegeben sind.'
					},
					edition: {
						label: 'Auflage',
						help: 'Die Auflage wie gedruckt; leer, wenn keine angegeben ist.'
					},
					series: {
						label: 'Reihe',
						help: 'Die Reihe, zu der das Werk gehört; leer, wenn keine angegeben ist.'
					},
					place: {
						label: 'Ort',
						help: 'Der Erscheinungsort wie gedruckt; leer, wenn keiner angegeben ist.'
					},
					publisher_or_institution: {
						label: 'Verlag oder Institution',
						help: 'Der Verlag, die Universität einer Abschlussarbeit oder die Institution eines Berichts; leer, wenn nichts angegeben ist.'
					},
					doi: {
						label: 'DOI',
						help: 'Die im Eintrag gedruckte DOI; leer, wenn keine vorhanden ist.'
					},
					isbn: {
						label: 'ISBN',
						help: 'Die im Eintrag gedruckte ISBN; leer, wenn keine vorhanden ist.'
					},
					issn: {
						label: 'ISSN',
						help: 'Die im Eintrag gedruckte ISSN; leer, wenn keine vorhanden ist.'
					},
					web_address: {
						label: 'Webadresse',
						help: 'Die im Eintrag gedruckte Adresse; leer, wenn keine vorhanden ist.'
					},
					consulted_on: {
						label: 'Abgerufen am',
						help: 'Das Abrufdatum der Adresse wie gedruckt; leer, wenn keines angegeben ist.'
					},
					language: {
						label: 'Sprache',
						help: 'Die Sprache des Werks, nur wenn der Eintrag sie selbst angibt („auf Arabisch“), wie gedruckt; sonst leer.'
					},
					to_check: {
						label: 'Zu prüfen',
						help: 'Wobei Sie unsicher sind, in wenigen Worten; leer, wenn nichts fraglich ist.'
					}
				}
			}
		},
		prompt: {
			from: '7485e80796bc',
			instructions: recordsReferences,
			request: REQUEST.REFERENCES
		}
	}
};
