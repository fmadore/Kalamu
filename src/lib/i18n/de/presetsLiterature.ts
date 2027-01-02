// The German interface: the literature review's default prompts, by id, part of `presets` in
// `presets.ts`.

import type { PresetText } from '../en/index.js';
// The default prompts' instructions in German, for reading only (#435): one file each, as the
// prompts crate keeps the English.
import literatureEvidence from '../prompts/de/analysis-literature-evidence.md?raw';
import { REQUEST } from './requests.js';

/** The literature review's default prompts, among `presets`. */
export const literaturePresets: Record<string, PresetText> = {
	'analysis.literature_evidence': {
		name: 'Belege für einen Literaturüberblick',
		description:
			'Zentrales Argument, verwendete Quellen, Ergebnisse und selbst benannte Einschränkungen eines Artikels, Kapitels oder Buches – jeweils mit den belegenden Textstellen, Wort für Wort im Text mit Seitenzahl verankert.',
		fields: {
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
			central_argument: {
				label: 'Zentrales Argument',
				help: 'Das Argument, das die Autorinnen und Autoren selbst vertreten – nicht eines, das sie nur wiedergeben oder beantworten; leer, wenn der Text keines nennt.',
				fields: {
					argument: {
						label: 'Argument',
						help: 'Welche These die Autorinnen und Autoren vertreten, in ein bis zwei Sätzen, auf {languages}.'
					}
				}
			},
			sources_and_data: {
				label: 'Quellen und Daten',
				help: 'Worauf sich die Publikation stützt, eine Antwort pro Materialart; nur diskutiertes Material, wenn es für das Argument wichtig ist, entsprechend gekennzeichnet.',
				fields: {
					source: {
						label: 'Quelle',
						help: 'Das Material, mit wem oder worüber, wo, wann und in welchem Umfang, soweit der Text es nennt, auf {languages}.'
					},
					kind: {
						label: 'Art',
						help: 'Welche Art von Material es ist.',
						values: {
							Interviews: 'Interviews',
							'Fieldwork or observation': 'Feldforschung oder Beobachtung',
							Archives: 'Archive',
							'Press or media': 'Presse oder Medien',
							'Survey or statistics': 'Umfrage oder Statistik',
							'Published works': 'Veröffentlichte Werke',
							Other: 'Sonstiges'
						}
					},
					role: {
						label: 'Rolle',
						help: 'Ob die Autorinnen und Autoren für diese Publikation damit gearbeitet haben oder nur darüber sprechen.',
						values: {
							'Used by the authors': 'Von den Autoren verwendet',
							'Only discussed': 'Nur diskutiert'
						}
					}
				}
			},
			findings: {
				label: 'Ergebnisse',
				help: 'Was die Publikation nachweist oder als Ergebnis anderer berichtet, das wichtigste zuerst; keine Fragestellungen, Ziele oder Hypothesen.',
				fields: {
					finding: {
						label: 'Ergebnis',
						help: 'Das Ergebnis, in ein bis zwei Sätzen, auf {languages}.'
					},
					whose: {
						label: 'Urheberschaft',
						help: 'Ob die Autorinnen und Autoren es selbst gefunden haben oder aus den Arbeiten anderer berichten.',
						values: {
							"The authors' own": 'Eigenes Ergebnis der Autoren',
							'Reported from others': 'Aus anderen Arbeiten berichtet'
						}
					},
					reported_from: {
						label: 'Berichtet nach',
						help: 'Bei einem aus anderen Arbeiten berichteten Ergebnis: Autor und Jahr wie im Text angegeben; sonst leer.'
					}
				}
			},
			limitations: {
				label: 'Einschränkungen',
				help: 'Die Grenzen, die die Autorinnen und Autoren an ihrer eigenen Arbeit einräumen; leer, wenn sie keine nennen.',
				fields: {
					limitation: {
						label: 'Einschränkung',
						help: 'Die Einschränkung, in ein bis zwei Sätzen, auf {languages}.'
					}
				}
			}
		},
		prompt: {
			from: '1af4a77c2ba9',
			instructions: literatureEvidence,
			request: REQUEST.EVIDENCE
		}
	}
};
