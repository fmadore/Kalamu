// The French interface: the interviews' and the screening's default prompts, by id, part of
// `presets` in `presets.ts`.

import type { PresetText } from '../en/index.js';
// The default prompts' instructions in French, for reading only (#435): one file each, as the
// prompts crate keeps the English.
import analysisInterview from '../prompts/fr/analysis-interview.md?raw';
import analysisInterviewEmic from '../prompts/fr/analysis-interview-emic.md?raw';
import analysisInterviewInteractional from '../prompts/fr/analysis-interview-interactional.md?raw';
import analysisInterviewLifeHistory from '../prompts/fr/analysis-interview-life-history.md?raw';
import analysisInterviewFocusGroup from '../prompts/fr/analysis-interview-focus-group.md?raw';
import analysisQuasiIdentifiers from '../prompts/fr/analysis-quasi-identifiers.md?raw';
import analysisScreening from '../prompts/fr/analysis-screening.md?raw';
import { REQUEST } from './requests.js';

/** The interviews' and the screening's default prompts, first in `presets`. */
export const interviewPresets: Record<string, PresetText> = {
	'analysis.interview': {
		name: 'Entretien : thèmes et citations',
		description:
			'Une transcription lue pour votre recherche : un court résumé, les thèmes, des mots-clés, les entités nommées et les passages à citer, chaque citation retrouvée mot pour mot dans la transcription, avec la personne qui parle et le moment.',
		fields: {
			summary: {
				label: 'Résumé',
				help: 'Qui parle et de quoi traite l’entretien, selon les consignes ci-dessus.'
			},
			themes: {
				label: 'Thèmes',
				help: 'Les sujets auxquels la personne interrogée revient ou qu’elle développe, le plus important d’abord, chacun appuyé par une à trois citations.',
				fields: {
					name: {
						label: 'Nom',
						help: 'Le thème en quelques mots, en {languages}.'
					},
					description: {
						label: 'Description',
						help: 'Ce que la personne interrogée en dit, en une ou deux phrases, en {languages}.'
					},
					origin: {
						label: 'D’où vient le thème',
						help: 'Du guide d’entretien donné avec la demande, ou de l’entretien lui-même. Sans guide, toujours de l’entretien.',
						values: {
							"The researcher's guide": 'Votre guide d’entretien',
							'The interview': 'Apparu dans l’entretien'
						}
					}
				}
			},
			guide_themes_not_found: {
				label: 'Thèmes du guide absents de l’entretien',
				help: 'Les thèmes du guide d’entretien que l’entretien n’aborde pas, tels que le guide les formule. Vide quand la demande ne donne pas de guide.'
			},
			keywords: {
				label: 'Mots-clés',
				help: 'Mots-clés et courtes expressions en {languages} qu’on chercherait : personnes, organisations, lieux, événements et thèmes précis. Préférer le précis (« Hajj 1957 ») au général (« religion »), et garder les noms propres tels qu’écrits dans la source.'
			},
			people: {
				label: 'Personnes',
				help: 'Les personnes nommées dans l’entretien, orthographiées comme dans la transcription.'
			},
			places: {
				label: 'Lieux',
				help: 'Les lieux nommés dans l’entretien, orthographiés comme dans la transcription.'
			},
			organisations: {
				label: 'Organisations',
				help: 'Associations, partis, administrations, entreprises, institutions religieuses nommées.'
			},
			quotations: {
				label: 'Citations',
				help: 'Les passages qui méritent le plus d’être cités, les plus parlants d’abord, de préférence les mots de la personne interrogée.',
				fields: {
					why_it_matters: {
						label: 'Pourquoi c’est important',
						help: 'En une phrase, en {languages}.'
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
		name: 'Entretien : termes locaux et alternance codique',
		description:
			'Notions émiques, termes vernaculaires non traduits, passages d’une langue à une autre, métaphores et proverbes, chacun ancré mot pour mot dans la transcription.',
		fields: {
			summary: {
				label: 'Résumé',
				help: 'Vue d’ensemble des usages linguistiques et des notions locales de l’entretien, en {languages}.'
			},
			local_terms_and_idioms: {
				label: 'Termes locaux et expressions',
				help: 'Catégories émiques, titres, termes rituels, juridiques ou de parenté laissés dans la langue d’origine ou glosés.',
				fields: {
					term: {
						label: 'Terme',
						help: 'Le mot ou l’expression exactement tel qu’écrit dans la transcription.'
					},
					language: {
						label: 'Langue',
						help: 'La langue du terme, en {languages}.'
					},
					use_and_nuance: {
						label: 'Usage et nuance',
						help: 'Comment le locuteur emploie ce terme et ce qu’il recouvre ici, en {languages}.'
					}
				}
			},
			code_switching_moments: {
				label: 'Alternances codiques',
				help: 'Passages où un locuteur change de langue ou de registre, et ce qui déclenche ce passage.',
				fields: {
					languages: {
						label: 'Langues',
						help: 'De quelle langue vers quelle langue se fait le passage, en {languages}.'
					},
					what_prompts_the_switch: {
						label: 'Déclencheur du passage',
						help: 'Pourquoi le passage se produit à cet endroit (citation, autorité, intimité, humour, terme intraduisible), en {languages}.'
					}
				}
			},
			metaphors_and_proverbs: {
				label: 'Métaphores et proverbes',
				help: 'Expressions figurées, proverbes ou paraboles utilisés dans l’entretien.',
				fields: {
					expression: {
						label: 'Expression',
						help: 'Libellé court de la métaphore ou du proverbe.'
					},
					meaning_in_context: {
						label: 'Sens en contexte',
						help: 'Ce que cette formule exprime à ce moment de l’entretien, en {languages}.'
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
		name: 'Entretien : notes interactionnelles et réflexives',
		description:
			'Hésitations, esquives, mises au point, contradictions, cadrage de l’enquêteur et pistes inexplorées, chacun ancré mot pour mot dans les tours de parole.',
		fields: {
			interactional_summary: {
				label: 'Résumé interactionnel',
				help: 'Comment l’entretien s’est déroulé sur le plan relationnel et dans la dynamique de l’échange, en {languages}.'
			},
			tensions_hesitations_and_pushback: {
				label: 'Tensions, hésitations et réserves',
				help: 'Moments d’esquive, de nuance marquée, de contradiction, de rire ou de changement brusque de sujet.',
				fields: {
					moment: {
						label: 'Moment',
						help: 'Ce qui se passe dans l’échange, en quelques mots, en {languages}.'
					},
					kind: {
						label: 'Nature',
						help: 'Type de moment interactionnel observé.',
						values: {
							'Hesitation or evasion': 'Hésitation ou esquive',
							'Pushback or reframing': 'Réserve ou recadrage',
							Contradiction: 'Contradiction',
							'Laughter or emotional shift': 'Rire ou inflexion émotionnelle',
							'Topic shift': 'Changement de sujet'
						}
					},
					observation: {
						label: 'Observation',
						help: 'Ce que montre l’enchaînement des tours, en {languages}.'
					}
				}
			},
			interviewer_framing_and_reflexivity: {
				label: 'Cadrage de l’enquêteur et réflexivité',
				help: 'Tours où une question, une relance ou une interruption de l’enquêteur oriente la réponse.',
				fields: {
					question_or_intervention: {
						label: 'Question ou intervention',
						help: 'En quelques mots, ce que fait ou demande l’enquêteur, en {languages}.'
					},
					effect_on_the_exchange: {
						label: 'Effet sur l’échange',
						help: 'Comment la personne interrogée réagit ou ajuste son propos, en {languages}.'
					}
				}
			},
			silences_and_unexplored_leads: {
				label: 'Silences et pistes inexplorées',
				help: 'Allusions, mentions de tiers ou sujets évoqués en passant et laissés sans relance.',
				fields: {
					lead: {
						label: 'Piste',
						help: 'La piste évoquée, en quelques mots, en {languages}.'
					},
					what_was_left_unsaid_or_unprobed: {
						label: 'Ce qui est resté non dit ou non approfondi',
						help: 'Ce qui aurait pu être creusé ou clarifié, en {languages}.'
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
		name: 'Entretien : récit de vie et liens sociaux',
		description:
			'Trajectoire chronologique, tournants, réseaux sociaux et personnes, lieux et organisations nommés, chacun ancré mot pour mot.',
		fields: {
			biographical_summary: {
				label: 'Résumé biographique',
				help: 'La trajectoire de vie racontée, dans l’ordre chronologique, en {languages}.'
			},
			chronology_and_turning_points: {
				label: 'Chronologie et tournants',
				help: 'Événements datés ou situés dans le temps, migrations, formations et étapes marquantes, chacun appuyé sur une citation.',
				fields: {
					period_or_date: {
						label: 'Période ou date',
						help: 'La date ou l’époque telle qu’énoncée dans la transcription.'
					},
					event_or_turning_point: {
						label: 'Événement ou tournant',
						help: 'Ce qui s’est passé, en quelques mots, en {languages}.'
					},
					place: {
						label: 'Lieu',
						help: 'Où cela s’est déroulé, s’il est nommé.'
					},
					significance: {
						label: 'Portée',
						help: 'Ce que ce moment change dans le parcours raconté, en {languages}.'
					}
				}
			},
			social_ties_and_networks: {
				label: 'Liens sociaux et réseaux',
				help: 'Mentors, parents, patrons, pairs ou institutions mentionnés dans le parcours.',
				fields: {
					person_or_group: {
						label: 'Personne ou groupe',
						help: 'Nommé tel que dans la transcription.'
					},
					relationship: {
						label: 'Relation',
						help: 'Lien de parenté, de travail, religieux, politique ou d’amitié, en {languages}.'
					},
					context: {
						label: 'Contexte',
						help: 'Comment ce lien intervient dans le récit, en {languages}.'
					}
				}
			},
			people: {
				label: 'Personnes',
				help: 'Les personnes nommées dans l’entretien, orthographiées comme dans la transcription.'
			},
			places: {
				label: 'Lieux',
				help: 'Les lieux nommés dans l’entretien, orthographiés comme dans la transcription.'
			},
			organisations: {
				label: 'Organisations',
				help: 'Institutions, écoles, associations ou entreprises nommées dans l’entretien.'
			}
		},
		prompt: {
			from: 'd3d35d6d4141',
			instructions: analysisInterviewLifeHistory,
			request: REQUEST.INTERVIEW
		}
	},
	'analysis.interview_focus_group': {
		name: 'Entretien collectif : consensus, divergences et dynamiques',
		description:
			'Consensus, désaccords, dynamiques de prise de parole et thèmes entre plusieurs locuteurs, avec échanges cités mot pour mot sur plusieurs tours.',
		fields: {
			discussion_summary: {
				label: 'Résumé de la discussion',
				help: 'Qui participe et comment se déroule l’échange, en {languages}.'
			},
			points_of_consensus: {
				label: 'Points de consensus',
				help: 'Sujets sur lesquels les participants s’accordent explicitement ou s’appuient les uns sur les autres.',
				fields: {
					subject: {
						label: 'Sujet',
						help: 'Le sujet d’accord en quelques mots, en {languages}.'
					},
					shared_view: {
						label: 'Position partagée',
						help: 'Ce sur quoi les locuteurs convergent, en {languages}.'
					}
				}
			},
			points_of_disagreement: {
				label: 'Points de désaccord',
				help: 'Sujets sur lesquels les locuteurs divergent, se nuancent ou se contredisent.',
				fields: {
					subject: {
						label: 'Sujet',
						help: 'Le point de divergence en quelques mots, en {languages}.'
					},
					positions_and_speakers: {
						label: 'Positions et locuteurs',
						help: 'Les positions en présence et qui les porte, en {languages}.'
					}
				}
			},
			group_dynamics: {
				label: 'Dynamiques de groupe',
				help: 'Prises de parole dominantes, voix en retrait, déplacements de position ou alliances.',
				fields: {
					observation: {
						label: 'Observation',
						help: 'Ce qui se passe dans l’interaction du groupe, en {languages}.'
					},
					kind: {
						label: 'Nature',
						help: 'Type de dynamique de groupe observée.',
						values: {
							'Dominant voice': 'Voix dominante',
							'Quiet or marginalised voice': 'Voix discrète ou marginalisée',
							'Shift in position': 'Évolution de position',
							'Interruption or alliance': 'Interruption ou alliance'
						}
					}
				}
			},
			themes: {
				label: 'Thèmes',
				help: 'Les sujets développés par les participants, chacun appuyé par une à trois citations.',
				fields: {
					name: {
						label: 'Nom',
						help: 'Le thème en quelques mots, en {languages}.'
					},
					description: {
						label: 'Description',
						help: 'Ce qu’en dit le groupe, en une ou deux phrases, en {languages}.'
					},
					origin: {
						label: 'D’où vient le thème',
						help: 'Du guide d’entretien donné avec la demande, ou de l’entretien lui-même. Sans guide, toujours de l’entretien.',
						values: {
							"The researcher's guide": 'Votre guide d’entretien',
							'The interview': 'Apparu dans l’entretien'
						}
					}
				}
			},
			guide_themes_not_found: {
				label: 'Thèmes du guide absents de l’entretien',
				help: 'Les thèmes du guide d’entretien que la discussion n’aborde pas, tels que le guide les formule. Vide quand la demande ne donne pas de guide.'
			}
		},
		prompt: {
			from: '661c24e201e0',
			instructions: analysisInterviewFocusGroup,
			request: REQUEST.INTERVIEW
		}
	},
	'analysis.quasi_identifiers': {
		name: 'Repérer les identifiants indirects et contextuels',
		description:
			'Signaler les noms oubliés, indices de parenté ou de fonction, petits lieux, dates exactes ou événements distinctifs susceptibles d’identifier indirectement un locuteur avant partage.',
		fields: {
			overview: {
				label: 'Vue d’ensemble',
				help: 'Synthèse des risques de réidentification encore présents dans ce texte, en {languages}.'
			},
			indirect_identifiers: {
				label: 'Identifiants indirects',
				help: 'Passages contenant des noms oubliés, indices de parenté ou de fonction, petits lieux, dates précises ou événements rares pouvant identifier quelqu’un.',
				fields: {
					identifier: {
						label: 'Identifiant',
						help: 'Libellé court de l’élément identifiant, en {languages}.'
					},
					kind: {
						label: 'Nature',
						help: 'Catégorie d’élément identifiant.',
						values: {
							'Direct name missed': 'Nom direct manqué',
							'Kinship or role': 'Parenté ou fonction',
							'Place or institution': 'Lieu ou institution',
							'Date or rare event': 'Date ou événement rare',
							Other: 'Autre'
						}
					},
					why_it_could_identify_someone: {
						label: 'Pourquoi cela peut identifier quelqu’un',
						help: 'Brève explication du risque de réidentification, en {languages}.'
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
		name: 'Parle-t-il de ma question ?',
		description:
			'Pour chaque document, s’il parle de votre question de recherche (pertinent, en partie, non pertinent ou incertain), pourquoi, et les passages qui le montrent, chacun retrouvé mot pour mot dans le texte avec sa page.',
		fields: {
			relevance: {
				label: 'Pertinence',
				help: 'Si le document parle de la question de recherche, selon les consignes ci-dessus.',
				values: {
					Relevant: 'Pertinent',
					'Partly relevant': 'En partie',
					'Not relevant': 'Non pertinent',
					Unsure: 'Incertain'
				}
			},
			reason: {
				label: 'Pourquoi',
				help: 'Pourquoi, en une ou deux phrases, en {languages}.'
			},
			passages: {
				label: 'Passages',
				help: 'Les passages qui parlent de la question, les plus parlants d’abord ; aucun quand le document n’en parle pas.'
			}
		},
		prompt: {
			from: 'dfd46912b09b',
			instructions: analysisScreening,
			request: REQUEST.SCREENING
		}
	}
};
