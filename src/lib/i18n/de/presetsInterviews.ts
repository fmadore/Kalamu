// The German interface: the interviews' and the screening's default prompts, by id, part of
// `presets` in `presets.ts`.

import type { PresetText } from '../en/index.js';
// The default prompts' instructions in German, for reading only (#435): one file each, as the
// prompts crate keeps the English.
import analysisInterview from '../prompts/de/analysis-interview.md?raw';
import analysisInterviewEmic from '../prompts/de/analysis-interview-emic.md?raw';
import analysisInterviewInteractional from '../prompts/de/analysis-interview-interactional.md?raw';
import analysisInterviewLifeHistory from '../prompts/de/analysis-interview-life-history.md?raw';
import analysisInterviewFocusGroup from '../prompts/de/analysis-interview-focus-group.md?raw';
import analysisQuasiIdentifiers from '../prompts/de/analysis-quasi-identifiers.md?raw';
import analysisScreening from '../prompts/de/analysis-screening.md?raw';
import { REQUEST } from './requests.js';

/** The interviews' and the screening's default prompts, first in `presets`. */
export const interviewPresets: Record<string, PresetText> = {
	'analysis.interview': {
		name: 'Interview: Themen und Zitate',
		description:
			'Eine Transkription, gelesen für Ihre Forschung: kurze Zusammenfassung, Themen, Schlagwörter, Personen, Orte, Organisationen und zitierwürdige Textstellen – jedes Zitat Wort für Wort in der Transkription mit Sprecher und Zeitpunkt verankert.',
		fields: {
			summary: {
				label: 'Zusammenfassung',
				help: 'Wer spricht und worum es im Interview geht, nach den obigen Anweisungen.'
			},
			themes: {
				label: 'Themen',
				help: 'Die Themen, auf die die befragte Person oder die befragten Personen zurückkommen oder die sie ausführen, das wichtigste zuerst, jeweils belegt durch ein bis drei Zitate.',
				fields: {
					name: {
						label: 'Name',
						help: 'Das Thema in wenigen Worten, auf {languages}.'
					},
					description: {
						label: 'Beschreibung',
						help: 'Was dazu gesagt wird, in ein bis zwei Sätzen, auf {languages}.'
					},
					origin: {
						label: 'Herkunft',
						help: 'Woher das Thema stammt: aus dem in der Anfrage genannten eigenen Leitfaden oder aus dem Interview selbst. Ohne Leitfaden immer aus dem Interview.',
						values: {
							"The researcher's guide": 'Aus dem Leitfaden',
							'The interview': 'Aus dem Interview'
						}
					}
				}
			},
			guide_themes_not_found: {
				label: 'Nicht behandelte Leitfadenthemen',
				help: 'Die Themen aus dem eigenen Leitfaden, die im Interview nicht aufgegriffen werden, im Wortlaut des Leitfadens. Leer, wenn die Anfrage keinen Leitfaden enthält.'
			},
			keywords: {
				label: 'Schlagwörter',
				help: 'Schlagwörter und kurze Suchbegriffe auf {languages}, nach denen man suchen würde: Personen, Organisationen, Orte, Ereignisse und spezifische Themen. Spezifisches („Hajj 1957“) Allgemeinem („Religion“) vorziehen und Eigennamen wie in der Quelle beibehalten.'
			},
			people: {
				label: 'Personen',
				help: 'In der Transkription genannte Personen, in genau der dortigen Schreibweise.'
			},
			places: {
				label: 'Orte',
				help: 'In der Transkription genannte Orte, in genau der dortigen Schreibweise.'
			},
			organisations: {
				label: 'Organisationen',
				help: 'In der Transkription genannte Vereine, Parteien, Behörden, Unternehmen und religiöse Einrichtungen, in genau der dortigen Schreibweise.'
			},
			quotations: {
				label: 'Zitate',
				help: 'Die zitierwürdigsten Textstellen, die aussagekräftigste zuerst, vorzugsweise in den Worten der befragten Personen.',
				fields: {
					why_it_matters: {
						label: 'Warum es wichtig ist',
						help: 'In einem Satz, auf {languages}.'
					}
				}
			}
		},
		prompt: {
			from: '1cef920d7283',
			instructions: analysisInterview,
			request: REQUEST.INTERVIEW
		}
	},
	'analysis.interview_emic': {
		name: 'Interview: Lokale Begriffe und Sprachwechsel',
		description:
			'Emische Kategorien, unübersetzte lokale Ausdrücke, Sprachwechsel, Metaphern und Sprichwörter, jeweils Wort für Wort in der Transkription verankert.',
		fields: {
			summary: {
				label: 'Zusammenfassung',
				help: 'Verwendete Sprachen, Register und auffällige terminologische Besonderheiten, auf {languages}.'
			},
			local_terms_and_idioms: {
				label: 'Lokale Begriffe und Wendungen',
				help: 'Emische Kategorien, lokale Ausdrücke, Titel oder kulturspezifische Begriffe, die in der Transkription unübersetzt geblieben oder erläutert sind.',
				fields: {
					term: {
						label: 'Begriff',
						help: 'Der Begriff oder die Wendung genau wie in der Transkription geschrieben.'
					},
					language: {
						label: 'Sprache',
						help: 'Die Sprache oder das Register, sofern genannt oder offensichtlich.'
					},
					use_and_nuance: {
						label: 'Verwendung und Nuance',
						help: 'Wie die sprechende Person den Begriff in diesem Kontext verwendet, auf {languages}.'
					}
				}
			},
			code_switching_moments: {
				label: 'Sprachwechsel',
				help: 'Textstellen, an denen eine sprechende Person die Sprache oder das Register wechselt.',
				fields: {
					languages: {
						label: 'Sprachen',
						help: 'Zwischen welchen Sprachen gewechselt wird (z. B. Hausa zu Französisch).'
					},
					what_prompts_the_switch: {
						label: 'Auslöser des Wechsels',
						help: 'Was den Wechsel auslöst oder damit bewirkt wird, auf {languages}.'
					}
				}
			},
			metaphors_and_proverbs: {
				label: 'Metaphern und Sprichwörter',
				help: 'Bildhafte Ausdrücke, Sprichwörter oder wiederkehrende Sprachbilder der Sprechenden.',
				fields: {
					expression: {
						label: 'Ausdruck',
						help: 'Die Metapher, das Sprichwort oder Sprachbild, kurz benannt auf {languages}.'
					},
					meaning_in_context: {
						label: 'Bedeutung im Kontext',
						help: 'Welchen Gedanken die sprechende Person damit an dieser Stelle ausdrückt, auf {languages}.'
					}
				}
			}
		},
		prompt: {
			from: '8d8e979d9907',
			instructions: analysisInterviewEmic,
			request: REQUEST.INTERVIEW
		}
	},
	'analysis.interview_interactional': {
		name: 'Interview: Interaktionale und reflexive Notizen',
		description:
			'Zögern, Ausweichen, Einwände, Widersprüche, Gesprächsführung der interviewenden Person und offene Spuren, jeweils Wort für Wort in den Redebeiträgen verankert.',
		fields: {
			interactional_summary: {
				label: 'Zusammenfassung der Interaktion',
				help: 'Wie sich das Gespräch entwickelt hat: Verhältnis, Tonfall- oder Rollenwechsel, auf {languages}.'
			},
			tensions_hesitations_and_pushback: {
				label: 'Spannungen, Zögern und Widerspruch',
				help: 'Momente, in denen eine befragte Person ausweicht, einschränkt, widerspricht oder an einer heiklen Stelle lacht.',
				fields: {
					moment: {
						label: 'Moment',
						help: 'Kurze Bezeichnung des Moments, auf {languages}.'
					},
					kind: {
						label: 'Art',
						help: 'Welche Art von interaktionalem Moment vorliegt.',
						values: {
							'Hesitation or evasion': 'Zögern oder Ausweichen',
							'Pushback or reframing': 'Widerspruch oder Umdeutung',
							Contradiction: 'Widerspruch in der Aussage',
							'Laughter or emotional shift': 'Lachen oder emotionaler Wechsel',
							'Topic shift': 'Themenwechsel'
						}
					},
					observation: {
						label: 'Beobachtung',
						help: 'Was in der Abfolge der Redebeiträge geschieht, auf {languages}.'
					}
				}
			},
			interviewer_framing_and_reflexivity: {
				label: 'Gesprächsführung und Reflexivität',
				help: 'Fragen, Unterbrechungen oder Rahmungen durch die interviewende Person, die die Antwort sichtbar prägen.',
				fields: {
					question_or_intervention: {
						label: 'Frage oder Einwurf',
						help: 'Kurze Bezeichnung, auf {languages}.'
					},
					effect_on_the_exchange: {
						label: 'Wirkung auf das Gespräch',
						help: 'Wie dies die Antwort lenkt, einengt oder provoziert, auf {languages}.'
					}
				}
			},
			silences_and_unexplored_leads: {
				label: 'Auslassungen und offene Spuren',
				help: 'Anspielungen, Hinweise auf Dritte oder beiläufig erwähnte Themen ohne Nachfrage.',
				fields: {
					lead: {
						label: 'Spur',
						help: 'Die Anspielung oder das Thema in wenigen Worten, auf {languages}.'
					},
					what_was_left_unsaid_or_unprobed: {
						label: 'Was unausgesprochen oder ungefragt blieb',
						help: 'Was implizit blieb oder nicht nachgefragt wurde, auf {languages}.'
					}
				}
			}
		},
		prompt: {
			from: '6480a364f1ef',
			instructions: analysisInterviewInteractional,
			request: REQUEST.INTERVIEW
		}
	},
	'analysis.interview_life_history': {
		name: 'Interview: Lebensgeschichte und soziale Beziehungen',
		description:
			'Chronologischer Lebensweg, Wendepunkte, soziale Netzwerke sowie genannte Personen, Orte und Organisationen, jeweils Wort für Wort verankert.',
		fields: {
			biographical_summary: {
				label: 'Biografische Zusammenfassung',
				help: 'Wer aus dem eigenen Leben erzählt und welcher Lebensweg insgesamt geschildert wird, auf {languages}.'
			},
			chronology_and_turning_points: {
				label: 'Chronologie und Wendepunkte',
				help: 'Datierte oder zeitlich eingeordnete Ereignisse, Migrationen, Lehrzeiten oder Meilensteine in chronologischer Reihenfolge.',
				fields: {
					period_or_date: {
						label: 'Zeitraum oder Datum',
						help: 'Jahr, Jahrzehnt oder Zeitraum, wie von der sprechenden Person angegeben.'
					},
					event_or_turning_point: {
						label: 'Ereignis oder Wendepunkt',
						help: 'Was geschah, in wenigen Worten, auf {languages}.'
					},
					place: {
						label: 'Ort',
						help: 'Im Zusammenhang mit diesem Ereignis genannter Ort, oder leer.'
					},
					significance: {
						label: 'Bedeutung',
						help: 'Warum dieser Moment für den Lebensweg der erzählenden Person wichtig war, auf {languages}.'
					}
				}
			},
			social_ties_and_networks: {
				label: 'Soziale Beziehungen und Netzwerke',
				help: 'Namentlich genannte Mentoren, Verwandte, Förderer, Weggefährten oder Institutionen, die den Weg der erzählenden Person geprägt haben.',
				fields: {
					person_or_group: {
						label: 'Person oder Gruppe',
						help: 'Name oder Rolle wie in der Transkription angegeben.'
					},
					relationship: {
						label: 'Beziehung',
						help: 'Verwandtschaft, Lehre, Förderung, Freundschaft oder Rivalität, auf {languages}.'
					},
					context: {
						label: 'Kontext',
						help: 'Was die Transkription über diese Beziehung aussagt, auf {languages}.'
					}
				}
			},
			people: {
				label: 'Personen',
				help: 'In der Transkription genannte Personen, in genau der dortigen Schreibweise.'
			},
			places: {
				label: 'Orte',
				help: 'In der Transkription genannte Orte, in genau der dortigen Schreibweise.'
			},
			organisations: {
				label: 'Organisationen',
				help: 'In der Transkription genannte Organisationen und Institutionen, in genau der dortigen Schreibweise.'
			}
		},
		prompt: {
			from: 'd3d35d6d4141',
			instructions: analysisInterviewLifeHistory,
			request: REQUEST.INTERVIEW
		}
	},
	'analysis.interview_focus_group': {
		name: 'Gruppendiskussion: Konsens, Divergenzen und Dynamik',
		description:
			'Konsens, Meinungsverschiedenheiten, Gesprächsdynamik und Themen zwischen mehreren Sprechenden, mit Wort für Wort zitierten mehrstimmigen Wortwechseln.',
		fields: {
			discussion_summary: {
				label: 'Zusammenfassung der Diskussion',
				help: 'Anwesende Teilnehmende und der Gesamtverlauf der Diskussion, auf {languages}.'
			},
			points_of_consensus: {
				label: 'Konsenspunkte',
				help: 'Themen, bei denen Sprechende einander ausdrücklich zustimmen oder aufeinander aufbauen.',
				fields: {
					subject: {
						label: 'Thema',
						help: 'Der Konsenspunkt in wenigen Worten, auf {languages}.'
					},
					shared_view: {
						label: 'Gemeinsame Sicht',
						help: 'Worüber sich die Teilnehmenden einig sind und wer dies ausspricht, auf {languages}.'
					}
				}
			},
			points_of_disagreement: {
				label: 'Meinungsverschiedenheiten',
				help: 'Themen, bei denen Sprechende voneinander abweichen, einander einschränken oder widersprechen.',
				fields: {
					subject: {
						label: 'Thema',
						help: 'Der Streitpunkt in wenigen Worten, auf {languages}.'
					},
					positions_and_speakers: {
						label: 'Positionen und Sprecher',
						help: 'Die gegensätzlichen Standpunkte und welche Sprechenden sie vertreten, auf {languages}.'
					}
				}
			},
			group_dynamics: {
				label: 'Gruppendynamik',
				help: 'Redeanteile, zurückhaltende Stimmen, Positionswechsel oder Allianzen.',
				fields: {
					observation: {
						label: 'Beobachtung',
						help: 'Was in der Gruppeninteraktion geschieht, auf {languages}.'
					},
					kind: {
						label: 'Art',
						help: 'Die Art der beobachteten Gruppendynamik.',
						values: {
							'Dominant voice': 'Dominante Stimme',
							'Quiet or marginalised voice': 'Leise oder marginalisierte Stimme',
							'Shift in position': 'Positionswechsel',
							'Interruption or alliance': 'Unterbrechung oder Allianz'
						}
					}
				}
			},
			themes: {
				label: 'Themen',
				help: 'Die von den Teilnehmenden ausgeführten Themen, jeweils belegt durch ein bis drei Zitate.',
				fields: {
					name: {
						label: 'Name',
						help: 'Das Thema in wenigen Worten, auf {languages}.'
					},
					description: {
						label: 'Beschreibung',
						help: 'Was die Gruppe dazu sagt, in ein bis zwei Sätzen, auf {languages}.'
					},
					origin: {
						label: 'Herkunft',
						help: 'Woher das Thema stammt: aus dem in der Anfrage genannten eigenen Leitfaden oder aus dem Interview selbst. Ohne Leitfaden immer aus dem Interview.',
						values: {
							"The researcher's guide": 'Aus dem Leitfaden',
							'The interview': 'Aus dem Interview'
						}
					}
				}
			},
			guide_themes_not_found: {
				label: 'Nicht behandelte Leitfadenthemen',
				help: 'Die Themen aus dem eigenen Leitfaden, die in der Diskussion nicht aufgegriffen werden, im Wortlaut des Leitfadens. Leer, wenn die Anfrage keinen Leitfaden enthält.'
			}
		},
		prompt: {
			from: '661c24e201e0',
			instructions: analysisInterviewFocusGroup,
			request: REQUEST.INTERVIEW
		}
	},
	'analysis.quasi_identifiers': {
		name: 'Prüfung auf indirekte und kontextuelle Identifikatoren',
		description:
			'Markiert vor dem Teilen übersehene Namen, Verwandtschafts- oder Funktionshinweise, kleine Orte, genaue Daten oder markante Ereignisse, durch die Sprechende indirekt identifizierbar sein könnten.',
		fields: {
			overview: {
				label: 'Überblick',
				help: 'Zusammenfassung der in diesem Text verbliebenen Re-Identifizierungsrisiken, auf {languages}.'
			},
			indirect_identifiers: {
				label: 'Indirekte Identifikatoren',
				help: 'Textstellen mit übersehenen Namen, Verwandtschafts- oder Funktionshinweisen, kleinen Orten, genauen Daten oder markanten Ereignissen, die jemanden identifizieren könnten.',
				fields: {
					identifier: {
						label: 'Merkmal',
						help: 'Kurze Bezeichnung des identifizierenden Details, auf {languages}.'
					},
					kind: {
						label: 'Art',
						help: 'Kategorie des identifizierenden Details.',
						values: {
							'Direct name missed': 'Übersehener direkter Name',
							'Kinship or role': 'Verwandtschaft oder Funktion',
							'Place or institution': 'Ort oder Institution',
							'Date or rare event': 'Datum oder seltenes Ereignis',
							Other: 'Sonstiges'
						}
					},
					why_it_could_identify_someone: {
						label: 'Warum dies jemanden identifizieren könnte',
						help: 'Kurze Erläuterung des Re-Identifizierungsrisikos, auf {languages}.'
					}
				}
			}
		},
		prompt: {
			from: '51e4a51bc8bd',
			instructions: analysisQuasiIdentifiers,
			request: REQUEST.INTERVIEW
		}
	},
	'analysis.screening': {
		name: 'Betrifft es meine Frage?',
		description:
			'Für jedes Dokument: ob es Ihre Forschungsfrage betrifft (relevant, teilweise relevant, nicht relevant oder unsicher), warum und welche Textstellen dies zeigen – jeweils Wort für Wort im Text mit Seitenzahl verankert.',
		fields: {
			relevance: {
				label: 'Relevanz',
				help: 'Ob das Dokument die Forschungsfrage betrifft, nach den obigen Anweisungen.',
				values: {
					Relevant: 'Relevant',
					'Partly relevant': 'Teilweise relevant',
					'Not relevant': 'Nicht relevant',
					Unsure: 'Unsicher'
				}
			},
			reason: {
				label: 'Begründung',
				help: 'Warum, in ein bis zwei Sätzen, auf {languages}.'
			},
			passages: {
				label: 'Textstellen',
				help: 'Die Textstellen, die die Frage betreffen, die aussagekräftigste zuerst; keine, wenn das Dokument sie nicht betrifft.'
			}
		},
		prompt: {
			from: 'dfd46912b09b',
			instructions: analysisScreening,
			request: REQUEST.SCREENING
		}
	}
};
