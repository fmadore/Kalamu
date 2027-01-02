// The German interface: the default prompts in the interface language. Assembled with the other
// parts in `index.ts`.

import type { Messages, PresetText } from '../en/index.js';
// The default prompts' instructions in German, for reading only (#435): one file each, as the
// prompts crate keeps the English.
import printed from '../prompts/de/printed.md?raw';
import newspaper from '../prompts/de/newspaper.md?raw';
import handwritten from '../prompts/de/handwritten.md?raw';
import interviewTranscription from '../prompts/de/interview-transcription.md?raw';
import interviewTranslation from '../prompts/de/interview-translation-english.md?raw';
import summaryResearch from '../prompts/de/summary-research.md?raw';
import summaryPublication from '../prompts/de/summary-publication.md?raw';
import analysisEntities from '../prompts/de/analysis-entities.md?raw';
import analysisTone from '../prompts/de/analysis-tone.md?raw';
import imageDescription from '../prompts/de/analysis-image-description.md?raw';
import recordsDirectory from '../prompts/de/records-directory.md?raw';
import recordsRegister from '../prompts/de/records-register.md?raw';
import periodicalPage from '../prompts/de/contents-periodical-page.md?raw';
import periodicalMerge from '../prompts/de/contents-periodical-merge.md?raw';
import archivalPage from '../prompts/de/contents-archival-page.md?raw';
import archivalMerge from '../prompts/de/contents-archival-merge.md?raw';
import bookPage from '../prompts/de/contents-book-page.md?raw';
import bookMerge from '../prompts/de/contents-book-merge.md?raw';
import correctionGeneral from '../prompts/de/correction-general.md?raw';
import correctionHandwritten from '../prompts/de/correction-handwritten.md?raw';
import correctionKeepLayout from '../prompts/de/correction-keep-layout.md?raw';
import translationResearch from '../prompts/de/translation-research.md?raw';
import dictionaryMerges from '../prompts/de/dictionary-merges.md?raw';
import { interviewPresets } from './presetsInterviews.js';
import { literaturePresets } from './presetsLiterature.js';
import { referencePresets } from './presetsReferences.js';
import { videoPresets } from './presetsVideo.js';
import { REQUEST } from './requests.js';

/**
 * The default prompts, by id: the core writes them in English. Their fields' labels, help
 * and choices are shown, never stored: the model still answers with the English choice.
 */
export const presets: Messages['presets'] = {
	...interviewPresets,
	...literaturePresets,
	...referencePresets,
	...videoPresets,
	'text_extraction.printed': {
		name: 'Gedrucktes oder maschinengeschriebenes Dokument',
		description:
			'Bücher, Berichte, maschinengeschriebene Briefe und Formulare in jeder Sprache, von links nach rechts oder von rechts nach links; Schreibweise genau wie gedruckt.',
		prompt: {
			from: '5fa3e171ac16',
			instructions: printed,
			request: REQUEST.PAGE
		}
	},
	'text_extraction.newspaper': {
		name: 'Zeitung oder Zeitschrift',
		description:
			'Artikel für Artikel spaltenübergreifend, wobei an Zeilenumbrüchen getrennte Wörter wieder zusammengesetzt werden.',
		prompt: {
			from: 'b394d888bdc1',
			instructions: newspaper,
			request: REQUEST.PAGE
		}
	},
	'text_extraction.handwritten': {
		name: 'Handschriftliches Dokument oder Manuskript',
		description:
			'Briefe, Register und Manuskripte in jeder Schrift einschließlich Lateinisch, Arabisch und Ajami; Schreibweise, Diakritika und Leserichtung genau wie geschrieben.',
		prompt: {
			from: '65ab07e546de',
			instructions: handwritten,
			request: REQUEST.HANDWRITING
		}
	},
	'audio_transcription.interview': {
		name: 'Interview oder Aufnahme, transkribiert',
		description:
			'Wortgetreu in den gesprochenen Sprachen, mit Sprecherkennung und Zeitstempel bei jedem Redebeitrag.',
		prompt: {
			from: '22ee5fb2b427',
			instructions: interviewTranscription,
			request: REQUEST.RECORDING
		}
	},
	'audio_transcription.translate_english': {
		name: 'Interview oder Aufnahme, ins Englische übersetzt',
		description:
			'Alles Gesagte auf Englisch, mit Sprechenden und Zeitstempeln. Für eine andere Sprache duplizieren Sie den Prompt und ändern die Zielsprache.',
		prompt: {
			from: '6b274ec62b0d',
			instructions: interviewTranslation,
			request: REQUEST.RECORDING
		}
	},
	'analysis.summary_research': {
		name: 'Zusammenfassung und Schlagwörter',
		description:
			'Was jedes einzelne Dokument enthält, mit Namen, Zahlen und Daten, so ausführlich, wie es das Dokument erfordert, samt Schlagwörtern für die Suche.',
		fields: {
			summary: {
				label: 'Zusammenfassung',
				help: 'Was genau dieses Dokument aussagt, nach den obigen Anweisungen.'
			},
			keywords: {
				label: 'Schlagwörter',
				help: 'Schlagwörter und kurze Suchbegriffe auf {languages}, nach denen man suchen würde: Personen, Organisationen, Orte, Ereignisse und spezifische Themen. Spezifisches („Hajj 1957“) Allgemeinem („Religion“) vorziehen und Eigennamen wie in der Quelle beibehalten.'
			}
		},
		prompt: {
			from: 'c4d3f4cc2692',
			instructions: summaryResearch,
			request: REQUEST.ANALYSIS
		}
	},
	'analysis.summary_publication': {
		name: 'Wissenschaftliche Publikation, Sozialwissenschaften',
		description:
			'Fragestellung, Argument, theoretischer Rahmen, Methoden, Daten, Untersuchungsgebiet und Ergebnisse eines Artikels, Kapitels oder Buches, Feld für Feld für einen Literaturüberblick.',
		fields: {
			reference: {
				label: 'Literaturangabe',
				help: 'Autoren, Jahr, Titel sowie Zeitschrift, Buch oder Institution, in der die Publikation erschienen ist, wie angegeben. Weglassen, was nicht genannt wird.'
			},
			type: {
				label: 'Publikationsart',
				help: 'Um welche Art von Publikation es sich handelt.',
				values: {
					'Journal article': 'Zeitschriftenartikel',
					'Book chapter': 'Buchbeitrag',
					Book: 'Buch',
					Thesis: 'Abschlussarbeit',
					'Working paper or report': 'Arbeitspapier oder Bericht',
					Review: 'Rezension',
					Other: 'Sonstiges'
				}
			},
			abstract: {
				label: 'Kurzfassung',
				help: 'Eine Zusammenfassung von 150 bis 250 Wörtern in eigenen Worten: Fragestellung, Fall, Ansatz, Argument und wichtigste Ergebnisse.'
			},
			research_question: {
				label: 'Forschungsfrage',
				help: 'Die Frage oder das Problem, dem die Publikation nachgeht, in ein bis zwei Sätzen.'
			},
			argument: {
				label: 'Argument',
				help: 'Das zentrale Argument oder die These sowie die Debatte oder herrschende Meinung, auf die sie sich bezieht oder der sie widerspricht.'
			},
			theoretical_framework: {
				label: 'Theoretischer Rahmen',
				help: 'Die Theorien und Konzepte, auf denen die Analyse beruht, sowie die Forschenden, auf die sie sich ausdrücklich stützt oder die sie diskutiert.'
			},
			methods: {
				label: 'Methoden',
				help: 'Die Methoden, die die Publikation selbst anwendet, nicht jene, die sie nur diskutiert.',
				values: {
					'Ethnography and participant observation': 'Ethnografie und teilnehmende Beobachtung',
					Interviews: 'Interviews',
					'Oral history': 'Oral History',
					'Archival research': 'Archivforschung',
					'Press or media analysis': 'Presse- oder Medienanalyse',
					'Discourse or content analysis': 'Diskurs- oder Inhaltsanalyse',
					Survey: 'Befragung',
					'Statistical analysis': 'Statistische Analyse',
					'Comparative case study': 'Vergleichende Fallstudie',
					'Literature review or theoretical essay': 'Literaturüberblick oder theoretischer Essay'
				}
			},
			data_and_sources: {
				label: 'Daten und Quellen',
				help: 'Worauf sich die Studie stützt: Feldforschung (wo, wann, wie lange), Interviews (wie viele, mit wem), Archive, Presse, Umfragen oder Korpora, wie die Publikation sie beschreibt.'
			},
			places_studied: {
				label: 'Untersuchte Orte',
				help: 'Länder, Regionen, Städte oder Orte, von denen die Studie handelt – nicht jeder beiläufig erwähnte Ort.'
			},
			period_studied: {
				label: 'Untersuchter Zeitraum',
				help: 'Der Zeitraum, den die Studie abdeckt, so genau wie angegeben („1960 bis 1990“, „die 2010er-Jahre“).'
			},
			main_findings: {
				label: 'Wichtigste Ergebnisse',
				help: 'Die wichtigsten Ergebnisse oder Thesen, jeweils in einem Satz, das Wichtigste zuerst, als schlichter Fließtext.'
			},
			contribution_and_limits: {
				label: 'Beitrag und Grenzen',
				help: 'Was die Publikation laut den Autorinnen und Autoren zum Forschungsfeld beiträgt und welche Grenzen sie selbst einräumen.'
			},
			key_concepts: {
				label: 'Schlüsselbegriffe',
				help: 'Die analytischen Begriffe, die die Publikation verwendet oder vorschlägt, in deren eigener Terminologie.'
			},
			keywords: {
				label: 'Schlagwörter',
				help: 'Schlagwörter auf {languages}, nach denen man suchen würde: Thema, Gruppen, Institutionen, Orte und Themenfelder. Spezifisches („islamischer Reformismus in Niger“) Allgemeinem („Religion“) vorziehen.'
			}
		},
		prompt: {
			from: '7b9840f7e297',
			instructions: summaryPublication,
			request: REQUEST.ANALYSIS
		}
	},
	'analysis.entities': {
		name: 'Personen, Orte und Organisationen',
		description:
			'Personen, Organisationen, Orte und Themenbereiche, die in jedem Dokument genannt werden, in der Schreibweise des Textes.',
		fields: {
			people: {
				label: 'Personen',
				help: 'Im Dokument genannte Personen.'
			},
			organisations: {
				label: 'Organisationen',
				help: 'Vereine, Parteien, Behörden, Unternehmen, religiöse Einrichtungen.'
			},
			places: {
				label: 'Orte',
				help: 'Im Dokument genannte Orte.'
			},
			subjects: {
				label: 'Themenbereiche',
				help: 'Die spezifischen Themen des Dokuments.'
			}
		},
		prompt: {
			from: 'ff798b0856a2',
			instructions: analysisEntities,
			request: REQUEST.ANALYSIS
		}
	},
	'analysis.tone': {
		name: 'Tonalität des Dokuments',
		description:
			'Ob ein Dokument sein Thema positiv oder negativ darstellt und in welchem Maß es Meinungen äußert, jeweils mit kurzer Begründung.',
		fields: {
			main_subject: {
				label: 'Hauptthema',
				help: 'Worum es im Dokument hauptsächlich geht, in wenigen Worten, auf {languages}.'
			},
			tone: {
				label: 'Tonalität',
				help: 'Wie das Dokument sein Hauptthema darstellt.',
				values: {
					Positive: 'Positiv',
					Neutral: 'Neutral',
					Negative: 'Negativ',
					Mixed: 'Gemischt'
				}
			},
			register: {
				label: 'Fakten oder Meinungen',
				help: 'In welchem Maß das Dokument Fakten berichtet und in welchem Maß es Meinungen wiedergibt.',
				values: {
					Factual: 'Faktisch',
					'Mostly factual': 'Überwiegend faktisch',
					Mixed: 'Gemischt',
					'Mostly opinion': 'Überwiegend meinungsbetont',
					Opinion: 'Meinungsbetont'
				}
			}
		},
		prompt: {
			from: '80c244d8ebcd',
			instructions: analysisTone,
			request: REQUEST.ANALYSIS
		}
	},
	'analysis.image_description': {
		name: 'Bildbeschreibung und Schlagwörter',
		description:
			'Was jede Fotografie, jedes Plakat, jede Karte oder andere Abbildung zeigt – beschrieben wie für einen Katalog, samt Schlagwörtern, Text im Bild und den darin genannten Namen.',
		fields: {
			description: {
				label: 'Beschreibung',
				help: 'Was sichtbar dargestellt ist, nach den obigen Anweisungen, auf {languages}; der erste Satz steht als Zusammenfassung für sich allein.'
			},
			kind_of_image: {
				label: 'Bildart',
				help: 'Was das Bild als Objekt ist, nicht was es zeigt.',
				values: {
					Photograph: 'Fotografie',
					'Poster or advertisement': 'Plakat oder Anzeige',
					'Map or plan': 'Karte oder Plan',
					'Drawing or painting': 'Zeichnung oder Gemälde',
					'Printed page': 'Gedruckte Seite',
					'Manuscript page': 'Handschriftliche Seite',
					Object: 'Objekt',
					Other: 'Sonstiges'
				}
			},
			keywords: {
				label: 'Schlagwörter',
				help: 'Sichtbar vorhandene Themen auf {languages}, Spezifisches vor Allgemeinem, ohne zwei bedeutungsgleiche Schlagwörter.'
			},
			text_in_the_image: {
				label: 'Text im Bild',
				help: 'Bildunterschriften, Schilder, Inschriften und Stempel genau wie geschrieben, eine Zeile pro Text; leer, wenn keiner vorhanden ist.'
			},
			people: {
				label: 'Personen',
				help: 'Im Text des Bildes selbst genannte Personen.'
			},
			places: {
				label: 'Orte',
				help: 'Im Text des Bildes selbst genannte Orte.'
			},
			organisations: {
				label: 'Organisationen',
				help: 'Im Text des Bildes selbst genannte Organisationen.'
			}
		},
		prompt: {
			from: 'c75f91795b1a',
			instructions: imageDescription,
			request: REQUEST.IMAGE
		}
	},
	'analysis.directory': {
		name: 'Adressbuch oder Liste, eine Zeile pro Eintrag',
		description:
			'Jeder Eintrag jeder Seite in Lesereihenfolge: Name, Beruf, Adresse und Bemerkungen wie gedruckt – für ein Adressbuch, eine Mitgliederliste oder eine gedruckte Tabelle.',
		fields: {
			entries: {
				label: 'Einträge',
				help: 'Jeder Eintrag auf dieser Seite, jeweils eine Zeile, in Lesereihenfolge, Spalte für Spalte.',
				fields: {
					name: {
						label: 'Name',
						help: 'Der Name wie gedruckt, Familien- und Vornamen in der angegebenen Reihenfolge.'
					},
					occupation: {
						label: 'Beruf',
						help: 'Beruf, Gewerbe oder Titel wie gedruckt; leer, wenn keiner angegeben ist.'
					},
					address: {
						label: 'Adresse',
						help: 'Straße und Hausnummer oder Ort wie gedruckt; leer, wenn keine angegeben ist.'
					},
					remarks: {
						label: 'Bemerkungen',
						help: 'Alles Weitere im Eintrag (Telefonnummer, Datum, Abkürzung) wie gedruckt; leer, wenn nichts vorhanden ist.'
					}
				}
			}
		},
		prompt: {
			from: '0f38748671ac',
			instructions: recordsDirectory,
			request: REQUEST.RECORDS
		}
	},
	'analysis.register': {
		name: 'Register, eine Zeile pro Eintrag',
		description:
			'Jeder Eintrag jeder Seite eines Kirchenbuchs, Standesamtsregisters oder Rechnungsbuchs: Nummer, Datum, Art des Eintrags, Name, Ort, genannte Personen und Bemerkungen wie geschrieben, einschließlich Wiederholungszeichen.',
		fields: {
			entries: {
				label: 'Einträge',
				help: 'Jeder Eintrag auf dieser Seite, jeweils eine Zeile, in der geschriebenen Reihenfolge.',
				fields: {
					number: {
						label: 'Nummer',
						help: 'Die Nummer des Eintrags wie geschrieben; leer, wenn keine vorhanden ist.'
					},
					date: {
						label: 'Datum',
						help: 'Das Datum des Eintrags wie geschrieben.'
					},
					kind_of_entry: {
						label: 'Art des Eintrags',
						help: 'Was der Eintrag verzeichnet.',
						values: {
							'Birth or baptism': 'Geburt oder Taufe',
							Marriage: 'Eheschließung',
							'Death or burial': 'Sterbefall oder Bestattung',
							Other: 'Sonstiges'
						}
					},
					name: {
						label: 'Name',
						help: 'Die Person, um die es im Eintrag geht, wie geschrieben.'
					},
					place: {
						label: 'Ort',
						help: 'Der für diese Person angegebene Ort wie geschrieben; leer, wenn keiner genannt wird.'
					},
					people_named: {
						label: 'Genannte Personen',
						help: 'Die weiteren im Eintrag genannten Personen (Eltern, Ehepartner, Zeugen, Schreiber), jeweils wie geschrieben.'
					},
					remarks: {
						label: 'Bemerkungen',
						help: 'Randnotizen und alles Weitere, was der Eintrag verzeichnet, wie geschrieben; leer, wenn nichts vorhanden ist.'
					}
				}
			}
		},
		prompt: {
			from: 'f2615b719a06',
			instructions: recordsRegister,
			request: REQUEST.RECORDS
		}
	},
	'contents.periodical': {
		name: 'Zeitungs- oder Zeitschriftenausgabe',
		description: 'Ein Eintrag pro Artikel mit Rubrik, Autoren, Seiten und Zusammenfassung.',
		fields: {
			authors: {
				label: 'Autoren',
				help: 'Die Autoren, wie der Artikel sie nennt („Von …“, eine Unterschrift am Ende), einschließlich kollektiver Angaben („Die Redaktion“); leer, wenn niemand genannt wird.'
			},
			summary: {
				label: 'Zusammenfassung',
				help: 'Was der Artikel aussagt, mit seinen Namen, Zahlen und Daten: zwei bis drei Sätze für eine Seite, vier bis sechs für den gesamten Artikel.'
			}
		},
		prompt: {
			from: 'd76fd4515fdf',
			instructions: periodicalPage,
			request: REQUEST.CONTENTS,
			merge: periodicalMerge
		}
	},
	'contents.archival_file': {
		name: 'Archivakte, Stück für Stück',
		description:
			'Das Verzeichnis einer zusammenhängend gescannten Archivakte: jeder Brief, Bericht oder Zeitungsausschnitt mit Datum, Absender, Empfänger und Zusammenfassung.',
		fields: {
			kind_of_document: {
				label: 'Dokumentart',
				help: 'Worum es sich bei dem Einzelstück handelt, in wenigen Worten: Brief, Bericht, Protokoll, Telegramm, Rundschreiben, Eingabe, Formular, Zeitungsausschnitt, Fotografie, Karte, Umschlag …'
			},
			date: {
				label: 'Datum',
				help: 'Das Datum des Einzelstücks wie geschrieben, anschließend in der Form JJJJ-MM-TT in Klammern, wenn es vollständig ist; leer, wenn das Einzelstück kein Datum trägt.'
			},
			from: {
				label: 'Absender',
				help: 'Wer es verfasst, unterzeichnet oder ausgestellt hat, mit Titel oder Funktion, wie geschrieben.'
			},
			to: {
				label: 'Empfänger',
				help: 'An wen es gerichtet ist oder in Kopie geht, mit Titel oder Funktion, wie geschrieben.'
			},
			summary: {
				label: 'Zusammenfassung',
				help: 'Was das Einzelstück aussagt oder festhält, in zwei bis vier Sätzen, mit Namen, Orten, Zahlen und Daten sowie Vermerken oder Stempeln.'
			},
			names: {
				label: 'Namen',
				help: 'Personen, Organisationen und Orte, die das Einzelstück nennt, wie geschrieben.'
			}
		},
		prompt: {
			from: '1f52122145b8',
			instructions: archivalPage,
			request: REQUEST.CONTENTS,
			merge: archivalMerge
		}
	},
	'contents.book': {
		name: 'Buch, Bericht oder Abschlussarbeit',
		description:
			'Teile, Kapitel und Abschnitte mit ihren Seiten und jeweils einer Zusammenfassung.',
		fields: {
			level: {
				label: 'Ebene',
				help: 'Ob der Eintrag ein Teil, ein Kapitel (oder ein Beitrag in einem Sammelband) oder ein Abschnitt innerhalb eines Kapitels ist.',
				values: {
					Part: 'Teil',
					Chapter: 'Kapitel',
					Section: 'Abschnitt',
					'Front or back matter': 'Vorspann oder Anhang'
				}
			},
			authors: {
				label: 'Autoren',
				help: 'Die Autoren, sofern der Eintrag eigene Autoren nennt (in einem Sammelband); sonst leer.'
			},
			summary: {
				label: 'Zusammenfassung',
				help: 'Was der Abschnitt darlegt oder beschreibt, mit Namen, Fällen, Zahlen und Daten: ein bis zwei Sätze für eine Seite, drei bis fünf für ein ganzes Kapitel oder einen ganzen Abschnitt.'
			}
		},
		prompt: {
			from: '7a7439ea9dca',
			instructions: bookPage,
			request: REQUEST.CONTENTS,
			merge: bookMerge
		}
	},
	'translation.research': {
		name: 'Übersetzung für die Forschung',
		description:
			'Alles wird in der vorgegebenen Reihenfolge übersetzt, nichts wird zusammengefasst; Namen bleiben wie geschrieben, kulturspezifische Begriffe führen das Originalwort mit, Layout sowie Sprechende und Zeitstempel einer Transkription bleiben erhalten.',
		prompt: {
			from: '85c0819a0dd7',
			instructions: translationResearch,
			request: REQUEST.TRANSLATION
		}
	},
	'text_correction.general': {
		name: 'Gedrucktes Dokument oder Zeitung',
		description:
			'Korrigiert ausschließlich Fehler der maschinellen Texterkennung und stellt die Spaltenreihenfolge wieder her; zeitgenössische Schreibweise, Wortlaut und Stil bleiben erhalten.',
		prompt: {
			from: '9d4dfbdf3c45',
			instructions: correctionGeneral,
			request: REQUEST.CORRECTION
		}
	},
	'text_correction.handwritten': {
		name: 'Handschriftliches Dokument oder Manuskript',
		description:
			'Korrigiert ausschließlich verlesene Wörter in jeder Schrift; Schreibweise und Abkürzungen der schreibenden Person sowie Markierungen der Transkription bleiben erhalten.',
		prompt: {
			from: 'cf777a6ee4ea',
			instructions: correctionHandwritten,
			request: REQUEST.CORRECTION
		}
	},
	'text_correction.keep_layout': {
		name: 'OCR-Korrektur mit Layout-Erhalt',
		description:
			'Korrigiert verkannte Zeichen und Wörter Zeile für Zeile, ohne Wörter über Zeilen hinweg zu verschieben, damit ALTO-XML-, PAGE-XML- und durchsuchbare PDF-Dateien ihre Positionen behalten.',
		prompt: {
			from: '2aca010db4bd',
			instructions: correctionKeepLayout,
			request: REQUEST.CORRECTION
		}
	},
	'dictionary.merges': {
		name: 'Wörterbuch: vorgeschlagene Zusammenführungen',
		description:
			'Wird gesendet, wenn das Projektwörterbuch ein Modell um Vorschläge für Zusammenführungen bittet. Die Antwortfelder sind fest vorgegeben: Das Wörterbuch liest sie direkt aus.',
		prompt: {
			from: 'b19565744add',
			instructions: dictionaryMerges,
			request: REQUEST.DICTIONARY
		}
	}
} as Record<string, PresetText>;
