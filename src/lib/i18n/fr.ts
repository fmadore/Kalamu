// The French interface, typed `Messages` so that a key missing or added here fails the type
// check. Written as a French-speaking researcher reads it: the terms of archival practice and
// the digital humanities (pièce, vérité terrain, couche texte), not calques of the English.
// Product, provider and model names stay as they are. French typography: « » with no-break
// spaces, and a no-break space before : ; ? and !.

import type { Messages, PresetText } from './en.js';
// The default prompts' instructions in French, for reading only (#435): one file each, as the
// prompts crate keeps the English.
import printed from './prompts/fr/printed.md?raw';
import newspaper from './prompts/fr/newspaper.md?raw';
import handwritten from './prompts/fr/handwritten.md?raw';
import interviewTranscription from './prompts/fr/interview-transcription.md?raw';
import interviewTranslation from './prompts/fr/interview-translation-english.md?raw';
import summaryResearch from './prompts/fr/summary-research.md?raw';
import summaryPublication from './prompts/fr/summary-publication.md?raw';
import analysisEntities from './prompts/fr/analysis-entities.md?raw';
import analysisTone from './prompts/fr/analysis-tone.md?raw';
import imageDescription from './prompts/fr/analysis-image-description.md?raw';
import recordsDirectory from './prompts/fr/records-directory.md?raw';
import recordsRegister from './prompts/fr/records-register.md?raw';
import analysisInterview from './prompts/fr/analysis-interview.md?raw';
import analysisInterviewEmic from './prompts/fr/analysis-interview-emic.md?raw';
import analysisInterviewInteractional from './prompts/fr/analysis-interview-interactional.md?raw';
import analysisInterviewLifeHistory from './prompts/fr/analysis-interview-life-history.md?raw';
import analysisInterviewFocusGroup from './prompts/fr/analysis-interview-focus-group.md?raw';
import analysisQuasiIdentifiers from './prompts/fr/analysis-quasi-identifiers.md?raw';
import analysisScreening from './prompts/fr/analysis-screening.md?raw';
import periodicalPage from './prompts/fr/contents-periodical-page.md?raw';
import periodicalMerge from './prompts/fr/contents-periodical-merge.md?raw';
import archivalPage from './prompts/fr/contents-archival-page.md?raw';
import archivalMerge from './prompts/fr/contents-archival-merge.md?raw';
import bookPage from './prompts/fr/contents-book-page.md?raw';
import bookMerge from './prompts/fr/contents-book-merge.md?raw';
import correctionGeneral from './prompts/fr/correction-general.md?raw';
import correctionHandwritten from './prompts/fr/correction-handwritten.md?raw';
import translationResearch from './prompts/fr/translation-research.md?raw';
import dictionaryMerges from './prompts/fr/dictionary-merges.md?raw';

/**
 * The requests the default prompts send with each page or document, translated for reading
 * (#435): the model is sent the English.
 */
const REQUEST = {
	PAGE: 'Transcrivez cette page en entier, en suivant les instructions données.',
	HANDWRITING:
		'Ceci est une demande légitime de transcription d’un document manuscrit, pour la recherche universitaire et la conservation d’archives. Transcrivez toute l’écriture de cette page avec sa formulation, son orthographe et ses diacritiques exacts, sans résumer ni omettre aucune partie, en suivant les instructions données.',
	RECORDING: 'Transcrivez cet enregistrement, en suivant les instructions données.',
	ANALYSIS:
		'Lisez le document ci-dessus et remplissez chaque champ, en suivant les instructions données.',
	INTERVIEW:
		'Lisez l’entretien ci-dessus et remplissez chaque champ, en suivant les instructions données. Ne citez que des mots qui figurent dans la transcription, exactement tels qu’ils sont écrits, chacun avec le numéro de son tour de parole.',
	SCREENING:
		'Lisez le document ci-dessus et dites s’il parle de la question du chercheur, en suivant les instructions données. Ne citez que des mots qui figurent dans le document, exactement tels qu’ils sont écrits, chacun avec le numéro de son passage.',
	IMAGE:
		'Regardez l’image ci-dessus et remplissez chaque champ, en suivant les instructions données.',
	RECORDS:
		'Énumérez chaque entrée de cette page, dans l’ordre de lecture, et remplissez ses champs, en suivant les instructions données.',
	CONTENTS:
		'Énumérez les articles ou les pièces de cette page et remplissez leurs champs, en suivant les instructions données.',
	CORRECTION:
		'Corrigez le texte lu par une machine ci-dessus, en suivant les instructions données.',
	TRANSLATION:
		'Traduisez le texte ci-dessus en entier, sans résumer ni omettre aucune partie, en suivant les instructions données.',
	DICTIONARY:
		'Proposez des groupes parmi les lignes ci-dessus, en suivant les instructions données.'
};

/** Une taille en octets, envoyée en texte par les valeurs d’une erreur, écrite comme dans les Paramètres. */
function diskSize(bytes: string): string {
	const n = Number(bytes);
	return n >= 1e9
		? `${new Intl.NumberFormat('fr', { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(n / 1e9)} Go`
		: `${Math.round(n / 1e6)} Mo`;
}

export const fr: Messages = {
	locale: { name: 'Français', tag: 'fr' },
	/** Languages a model lists that the system has no name for. */
	languageNames: { kea: 'capverdien', rup: 'aroumain' } as Record<string, string>,
	/**
	 * The default prompts, by id: the core writes them in English. Their fields' labels, help
	 * and choices are shown, never stored: the model still answers with the English choice.
	 */
	presets: {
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
		},
		'text_extraction.printed': {
			name: 'Document imprimé ou dactylographié',
			description:
				'Livres, rapports, lettres dactylographiées et formulaires, en toute langue, de gauche à droite ou de droite à gauche ; orthographe conservée telle qu’imprimée.',
			prompt: {
				from: '5fa3e171ac16',
				instructions: printed,
				request: REQUEST.PAGE
			}
		},
		'text_extraction.newspaper': {
			name: 'Journal ou magazine',
			description:
				'Article par article à travers les colonnes, les mots coupés par les colonnes recomposés.',
			prompt: {
				from: 'b394d888bdc1',
				instructions: newspaper,
				request: REQUEST.PAGE
			}
		},
		'text_extraction.handwritten': {
			name: 'Document manuscrit',
			description:
				'Lettres, registres et manuscrits en toute écriture, latine, arabe et ajami comprises ; orthographe, signes diacritiques et sens de lecture tels qu’écrits.',
			prompt: {
				from: '65ab07e546de',
				instructions: handwritten,
				request: REQUEST.HANDWRITING
			}
		},
		'audio_transcription.interview': {
			name: 'Entretien ou enregistrement, transcrit',
			description:
				'Mot à mot dans les langues parlées, avec l’identification des locuteurs et un horodatage à chaque prise de parole.',
			prompt: {
				from: '22ee5fb2b427',
				instructions: interviewTranscription,
				request: REQUEST.RECORDING
			}
		},
		'audio_transcription.translate_english': {
			name: 'Entretien ou enregistrement, traduit en anglais',
			description:
				'Tout ce qui est dit, en anglais, avec locuteurs et horodatage. Pour une autre langue, dupliquez-le et changez la langue cible.',
			prompt: {
				from: '6b274ec62b0d',
				instructions: interviewTranslation,
				request: REQUEST.RECORDING
			}
		},
		'analysis.summary_research': {
			name: 'Résumé et mots-clés',
			description:
				'Ce que dit chaque document en particulier, avec les noms, chiffres et dates, aussi long que le document l’exige, et des mots-clés pour la recherche.',
			fields: {
				summary: {
					label: 'Résumé',
					help: 'Ce que dit ce document en particulier, selon les consignes ci-dessus.'
				},
				keywords: {
					label: 'Mots-clés',
					help: 'Mots-clés et courtes expressions en {languages} qu’on chercherait : personnes, organisations, lieux, événements et thèmes précis. Préférer le précis (« Hajj 1957 ») au général (« religion »), et garder les noms propres tels qu’écrits dans la source.'
				}
			},
			prompt: {
				from: 'c4d3f4cc2692',
				instructions: summaryResearch,
				request: REQUEST.ANALYSIS
			}
		},
		'analysis.summary_publication': {
			name: 'Publication scientifique, sciences sociales',
			description:
				'Question, argument, cadre théorique, méthodes, données, terrain et résultats d’un article, d’un chapitre ou d’un livre, champ par champ, pour un état de l’art.',
			fields: {
				reference: {
					label: 'Référence',
					help: 'Les auteurs, l’année, le titre, et la revue, le livre ou l’institution où elle a paru, tels que la publication les donne. Laisser de côté ce qu’elle n’indique pas.'
				},
				type: {
					label: 'Type de publication',
					help: 'Le genre de publication dont il s’agit.',
					values: {
						'Journal article': 'Article de revue',
						'Book chapter': 'Chapitre d’ouvrage',
						Book: 'Livre',
						Thesis: 'Thèse',
						'Working paper or report': 'Document de travail ou rapport',
						Review: 'Compte rendu',
						Other: 'Autre'
					}
				},
				abstract: {
					label: 'Résumé',
					help: 'Un résumé de 150 à 250 mots, dans vos propres mots : la question, le terrain, l’approche, l’argument et les principaux résultats.'
				},
				research_question: {
					label: 'Question de recherche',
					help: 'La question ou l’énigme à laquelle la publication cherche à répondre, en une ou deux phrases.'
				},
				argument: {
					label: 'Argument',
					help: 'L’argument central ou la thèse, et le débat ou l’idée reçue auquel il répond ou qu’il conteste.'
				},
				theoretical_framework: {
					label: 'Cadre théorique',
					help: 'Les théories et les notions sur lesquelles repose l’analyse, et les auteurs sur lesquels elle s’appuie ou qu’elle discute ouvertement.'
				},
				methods: {
					label: 'Méthodes',
					help: 'Les méthodes que la publication emploie elle-même, pas celles dont elle parle seulement.',
					values: {
						'Ethnography and participant observation': 'Ethnographie et observation participante',
						Interviews: 'Entretiens',
						'Oral history': 'Histoire orale',
						'Archival research': 'Recherche en archives',
						'Press or media analysis': 'Analyse de la presse ou des médias',
						'Discourse or content analysis': 'Analyse de discours ou de contenu',
						Survey: 'Enquête par questionnaire',
						'Statistical analysis': 'Analyse statistique',
						'Comparative case study': 'Étude de cas comparative',
						'Literature review or theoretical essay': 'État de l’art ou essai théorique'
					}
				},
				data_and_sources: {
					label: 'Données et sources',
					help: 'Ce sur quoi repose l’étude : le terrain (où, quand, combien de temps), les entretiens (combien, avec qui), les archives, la presse, les questionnaires ou les corpus, tels que la publication les décrit.'
				},
				places_studied: {
					label: 'Lieux étudiés',
					help: 'Les pays, régions, villes ou sites sur lesquels porte l’étude, pas tous les lieux cités.'
				},
				period_studied: {
					label: 'Période étudiée',
					help: 'La période que couvre l’étude, aussi précisément que la publication l’indique (« de 1960 à 1990 », « les années 2010 »).'
				},
				main_findings: {
					label: 'Principaux résultats',
					help: 'Les principaux résultats ou affirmations, chacun en une phrase, le plus important d’abord, en texte suivi.'
				},
				contribution_and_limits: {
					label: 'Apport et limites',
					help: 'Ce que la publication apporte au domaine selon ses auteurs, et les limites qu’ils reconnaissent eux-mêmes.'
				},
				key_concepts: {
					label: 'Notions clés',
					help: 'Les notions d’analyse que la publication emploie ou propose, dans ses propres termes.'
				},
				keywords: {
					label: 'Mots-clés',
					help: 'Mots-clés en {languages} qu’on chercherait : le sujet, les groupes, les institutions, les lieux et les thèmes. Préférer le précis (« réformisme islamique au Niger ») au général (« religion »).'
				}
			},
			prompt: {
				from: '7b9840f7e297',
				instructions: summaryPublication,
				request: REQUEST.ANALYSIS
			}
		},
		'analysis.entities': {
			name: 'Personnes, lieux et organisations',
			description:
				'Les personnes, organisations, lieux et sujets que nomme chaque document, orthographiés comme dans le texte.',
			fields: {
				people: {
					label: 'Personnes',
					help: 'Les personnes nommées dans le document.'
				},
				organisations: {
					label: 'Organisations',
					help: 'Associations, partis, administrations, entreprises, institutions religieuses.'
				},
				places: {
					label: 'Lieux',
					help: 'Les lieux nommés dans le document.'
				},
				subjects: {
					label: 'Sujets',
					help: 'Les sujets précis du document.'
				}
			},
			prompt: {
				from: 'ff798b0856a2',
				instructions: analysisEntities,
				request: REQUEST.ANALYSIS
			}
		},
		'analysis.tone': {
			name: 'Tonalité du document',
			description:
				'Si chaque document présente son sujet de façon positive ou négative, et à quel point il exprime des opinions, avec une justification pour chaque réponse.',
			fields: {
				main_subject: {
					label: 'Sujet principal',
					help: 'Ce dont parle surtout le document, en quelques mots, en {languages}.'
				},
				tone: {
					label: 'Tonalité',
					help: 'La façon dont le document présente son sujet principal.',
					values: {
						Positive: 'Positive',
						Neutral: 'Neutre',
						Negative: 'Négative',
						Mixed: 'Mitigée'
					}
				},
				register: {
					label: 'Faits ou opinions',
					help: 'Dans quelle mesure le document rapporte des faits, et dans quelle mesure il donne des opinions.',
					values: {
						Factual: 'Des faits',
						'Mostly factual': 'Surtout des faits',
						Mixed: 'Les deux',
						'Mostly opinion': 'Surtout des opinions',
						Opinion: 'Des opinions'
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
			name: 'Description d’image et mots-clés',
			description:
				'Ce que montre chaque photographie, affiche, carte ou autre image, décrit comme dans un catalogue, avec des mots-clés, le texte écrit sur l’image et les noms que ce texte donne.',
			fields: {
				description: {
					label: 'Description',
					help: 'Ce qui se voit, selon les consignes ci-dessus, en {languages} ; la première phrase est un résumé à elle seule.'
				},
				kind_of_image: {
					label: 'Type d’image',
					help: 'Ce qu’est l’image en tant qu’objet, pas ce qu’elle montre.',
					values: {
						Photograph: 'Photographie',
						'Poster or advertisement': 'Affiche ou publicité',
						'Map or plan': 'Carte ou plan',
						'Drawing or painting': 'Dessin ou peinture',
						'Printed page': 'Page imprimée',
						'Manuscript page': 'Page manuscrite',
						Object: 'Objet',
						Other: 'Autre'
					}
				},
				keywords: {
					label: 'Mots-clés',
					help: 'Les sujets que l’on voit, en {languages}, du plus précis au plus général, sans deux mots-clés qui disent la même chose.'
				},
				text_in_the_image: {
					label: 'Texte dans l’image',
					help: 'Légendes, panneaux, inscriptions et tampons, tels qu’écrits, un par ligne ; vide s’il n’y en a pas.'
				},
				people: {
					label: 'Personnes',
					help: 'Les personnes nommées dans le texte de l’image.'
				},
				places: {
					label: 'Lieux',
					help: 'Les lieux nommés dans le texte de l’image.'
				},
				organisations: {
					label: 'Organisations',
					help: 'Les organisations nommées dans le texte de l’image.'
				}
			},
			prompt: {
				from: 'c75f91795b1a',
				instructions: imageDescription,
				request: REQUEST.IMAGE
			}
		},
		'analysis.directory': {
			name: 'Annuaire ou liste, une ligne par entrée',
			description:
				'Chaque entrée de chaque page, dans l’ordre de lecture : le nom, la profession, l’adresse et les remarques tels qu’imprimés, pour un annuaire, une liste de membres ou un tableau imprimé.',
			fields: {
				entries: {
					label: 'Entrées',
					help: 'Chaque entrée de cette page, une ligne chacune, dans l’ordre de lecture, colonne par colonne.',
					fields: {
						name: {
							label: 'Nom',
							help: 'Le nom tel qu’imprimé, nom de famille et prénoms dans l’ordre donné.'
						},
						occupation: {
							label: 'Profession',
							help: 'La profession, le métier ou le titre tel qu’imprimé ; vide s’il n’y en a pas.'
						},
						address: {
							label: 'Adresse',
							help: 'La rue et le numéro, ou le lieu, tels qu’imprimés ; vide s’il n’y en a pas.'
						},
						remarks: {
							label: 'Remarques',
							help: 'Tout ce que l’entrée donne d’autre (un numéro de téléphone, une date, une abréviation), tel qu’imprimé ; vide s’il n’y a rien.'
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
			name: 'Registre, une ligne par entrée',
			description:
				'Chaque acte de chaque page d’un registre paroissial ou d’état civil, ou d’un livre de comptes : numéro, date, nature de l’acte, nom, lieu, personnes citées et remarques, tels qu’écrits, signes de répétition compris.',
			fields: {
				entries: {
					label: 'Entrées',
					help: 'Chaque acte de cette page, une ligne chacun, dans l’ordre où ils sont écrits.',
					fields: {
						number: {
							label: 'Numéro',
							help: 'Le numéro de l’acte tel qu’écrit ; vide s’il n’y en a pas.'
						},
						date: {
							label: 'Date',
							help: 'La date de l’acte telle qu’écrite.'
						},
						kind_of_entry: {
							label: 'Nature de l’acte',
							help: 'Ce que l’acte enregistre.',
							values: {
								'Birth or baptism': 'Naissance ou baptême',
								Marriage: 'Mariage',
								'Death or burial': 'Décès ou inhumation',
								Other: 'Autre'
							}
						},
						name: {
							label: 'Nom',
							help: 'La personne dont parle l’acte, telle qu’écrite.'
						},
						place: {
							label: 'Lieu',
							help: 'Le lieu que l’acte indique pour cette personne, tel qu’écrit ; vide s’il n’y en a pas.'
						},
						people_named: {
							label: 'Personnes citées',
							help: 'Les autres personnes que l’acte nomme (parents, conjoint, témoins, la personne qui l’a rédigé), chacune telle qu’écrite.'
						},
						remarks: {
							label: 'Remarques',
							help: 'Les notes en marge et tout ce que l’acte enregistre d’autre, tels qu’écrits ; vide s’il n’y a rien.'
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
			name: 'Numéro de journal ou de magazine',
			description: 'Une entrée par article, avec sa rubrique, ses auteurs, ses pages et un résumé.',
			fields: {
				authors: {
					label: 'Auteurs',
					help: 'Les auteurs tels que l’article les nomme (« Par … », une signature à la fin), y compris collectifs (« La rédaction ») ; vide si aucun n’est nommé.'
				},
				summary: {
					label: 'Résumé',
					help: 'Ce que dit l’article, avec ses noms, ses chiffres et ses dates : deux ou trois phrases pour une page, quatre à six pour l’article entier.'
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
			name: 'Dossier d’archives, pièce à pièce',
			description:
				'L’inventaire d’un dossier numérisé d’un seul tenant : chaque lettre, rapport ou coupure de presse avec sa date, son expéditeur, son destinataire et un résumé.',
			fields: {
				kind_of_document: {
					label: 'Type de document',
					help: 'Ce qu’est la pièce, en quelques mots : lettre, rapport, procès-verbal, télégramme, circulaire, pétition, formulaire, coupure de presse, photographie, carte, enveloppe…'
				},
				date: {
					label: 'Date',
					help: 'La date de la pièce telle qu’écrite, puis sous la forme AAAA-MM-JJ entre parenthèses quand elle est complète ; vide si la pièce n’en a pas.'
				},
				from: {
					label: 'Expéditeur',
					help: 'Qui l’a écrite, signée ou émise, avec son titre ou sa fonction, tel qu’écrit.'
				},
				to: {
					label: 'Destinataire',
					help: 'À qui elle est adressée ou envoyée en copie, avec son titre ou sa fonction, tel qu’écrit.'
				},
				summary: {
					label: 'Résumé',
					help: 'Ce que la pièce dit ou consigne, en deux à quatre phrases, avec ses noms, ses lieux, ses chiffres et ses dates, et les annotations ou tampons qu’elle porte.'
				},
				names: {
					label: 'Noms',
					help: 'Les personnes, organisations et lieux que la pièce nomme, tels qu’écrits.'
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
			name: 'Livre, rapport ou thèse',
			description: 'Parties, chapitres et sections avec leurs pages et un résumé de chacun.',
			fields: {
				level: {
					label: 'Niveau',
					help: 'Si l’entrée est une partie, un chapitre (ou une contribution à un ouvrage collectif) ou une section d’un chapitre.',
					values: {
						Part: 'Partie',
						Chapter: 'Chapitre',
						Section: 'Section',
						'Front or back matter': 'Pages liminaires ou annexes'
					}
				},
				authors: {
					label: 'Auteurs',
					help: 'Ses auteurs, quand l’entrée nomme les siens (dans un ouvrage collectif) ; vide sinon.'
				},
				summary: {
					label: 'Résumé',
					help: 'Ce qu’elle soutient ou décrit, avec ses noms, ses cas, ses chiffres et ses dates : une ou deux phrases pour une page, trois à cinq pour un chapitre ou une section entière.'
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
			name: 'Traduction pour la recherche',
			description:
				'Tout est traduit dans l’ordre, rien n’est résumé ; les noms restent tels qu’écrits, le mot d’origine accompagne les termes propres à une culture, la mise en page ainsi que les intervenants et les horodatages d’une transcription sont conservés.',
			prompt: {
				from: '85c0819a0dd7',
				instructions: translationResearch,
				request: REQUEST.TRANSLATION
			}
		},
		'text_correction.general': {
			name: 'Document imprimé ou journal',
			description:
				'Corrige seulement les erreurs de lecture automatique et remet les colonnes dans l’ordre ; l’orthographe, la formulation et le style de l’époque sont conservés.',
			prompt: {
				from: '9d4dfbdf3c45',
				instructions: correctionGeneral,
				request: REQUEST.CORRECTION
			}
		},
		'text_correction.handwritten': {
			name: 'Document manuscrit',
			description:
				'Corrige seulement les mots mal lus, en toute écriture ; l’orthographe et les abréviations de l’auteur, ainsi que les marques de la transcription, sont conservées.',
			prompt: {
				from: 'cf777a6ee4ea',
				instructions: correctionHandwritten,
				request: REQUEST.CORRECTION
			}
		},
		'dictionary.merges': {
			name: 'Dictionnaire : regroupements proposés',
			description:
				'Envoyé quand le dictionnaire d’un projet demande à un modèle de proposer des regroupements. Les champs de la réponse sont fixes : le dictionnaire les lit.',
			prompt: {
				from: 'b19565744add',
				instructions: dictionaryMerges,
				request: REQUEST.DICTIONARY
			}
		}
	} as Record<string, PresetText>,
	app: {
		name: 'Kalamu'
	},
	shell: {
		jobs: 'Traitements',
		running: 'En cours',
		unfinished: 'Inachevés',
		toCheck: 'À vérifier',
		finished: 'Terminés',
		noJobs: 'Les traitements que vous lancez apparaissent ici.',
		newJobShortcut: 'N',
		offlineReady: 'Modèles prêts sur cet ordinateur, sans internet',
		guideLink: 'Lire le guide',
		guidePage: 'fr/',
		collapse: 'Masquer la liste des traitements',
		expand: 'Afficher la liste des traitements',
		skipToContent: 'Aller au contenu principal',
		sidebarShortcut: 'B',
		settingsShortcut: ',',
		jobMenu: (name: string) => `Actions pour « ${name} »`,
		addToProject: 'Ajouter à un projet',
		noProjects: 'Aucun projet pour l’instant. Créez-en un dans Projets.',
		addedTo: (project: string) => `Ajouté au projet « ${project} ».`,
		pauseFirst: 'Mettez le traitement en pause ou annulez-le avant de le supprimer.',
		showProjects: 'Afficher les projets',
		hideProjects: 'Masquer les projets',
		dropOnProject: 'Déposez-le sur un projet pour l’y ajouter',
		dragHint: 'Faites-le glisser sur un projet de la liste pour l’y ajouter',
		toResume: 'À reprendre',
		resumeJob: (name: string) => `Reprendre « ${name} »`,
		resumeOthers: (n: number) => (n === 1 ? '1 autre' : `${n} autres`),
		resumed: (name: string) => `« ${name} » a repris.`
	},
	nav: {
		newJob: 'Nouveau traitement',
		projects: 'Projets',
		workflows: 'Chaînes de traitement',
		jobs: 'Traitements',
		prompts: 'Prompts',
		settings: 'Paramètres',
		glossary: 'Glossaire',
		/** Back to the screen left, in a masthead. */
		back: 'Retour'
	},
	task: {
		text_extraction: 'Extraire le texte',
		text_extractionHint: 'Documents imprimés et manuscrits : PDF, JPEG, PNG, TIFF',
		audio_transcription: 'Transcrire un enregistrement',
		audio_transcriptionHint:
			'Enregistrements et fichiers vidéo sur cet ordinateur : MP3, M4A, WAV, MP4',
		youtube: 'Transcrire une vidéo YouTube',
		youtubeHint: 'Vidéos YouTube publiques, à partir de leur lien. Rien n’est téléchargé',
		analysis: 'Analyser des textes',
		analysisHint:
			'Résumés, personnes et lieux, tonalité : vous choisissez ce qu’il faut relever. Textes, fichiers Word, PDF et résultats antérieurs',
		contents: 'Table des matières détaillée',
		contentsHint:
			'Numéros de journaux et de magazines, dossiers d’archives, livres : une entrée par article ou par pièce, avec ses pages',
		text_correction: 'Corriger un texte existant',
		text_correctionHint:
			'Texte issu d’une lecture automatique, d’une bibliothèque numérique ou d’un PDF, corrigé page par page : TXT, Word, PDF',
		translation: 'Traduire un texte',
		translationHint:
			'Un texte que vous avez déjà, dans un fichier, un PDF ou un résultat antérieur, traduit dans une autre langue page par page : TXT, Word, PDF'
	},
	useText: {
		button: 'Utiliser ce texte dans un nouveau traitement',
		short: 'Utiliser ce texte',
		hint: 'Transmet le texte, tel que vous l’avez corrigé, à un nouveau traitement, sans relire les fichiers. Les corrections faites ensuite ne parviennent pas au nouveau traitement.',
		analyse: 'L’analyser',
		analyseHint: 'Personnes et lieux, un résumé, sa tonalité, ou vos propres champs.',
		correct: 'Le corriger',
		correctHint:
			'Un modèle corrige les erreurs de lecture en conservant l’orthographe et la formulation ; chaque modification est signalée.',
		translate: 'Le traduire',
		translateHint:
			'Dans la langue de votre choix, sans rien omettre ; la relecture montre la traduction à côté du texte.',
		workflow: 'Lui appliquer une chaîne de traitement',
		workflowHint: 'Plusieurs étapes successives, parmi vos chaînes ou à partir d’un exemple.',
		interview: 'Analyser cet entretien',
		interviewHint:
			'Ses thèmes, des mots-clés et les passages à citer, avec qui parle et à quel moment.'
	},
	interview: {
		title: 'Analyser cet entretien',
		lede: 'Kalamu envoie la transcription, telle que vous l’avez corrigée, à un modèle qui en dégage les thèmes, des mots-clés et les passages à citer. Un passage n’est gardé que si ses mots se trouvent dans la transcription.',
		question: 'Sur quoi porte votre recherche ?',
		questionHint:
			'Une phrase ou deux aident le modèle à retenir ce qui compte pour votre travail. Vous pouvez laisser vide.',
		questionPlaceholder:
			'Par exemple : comment les jeunes commerçants trouvent leurs premiers clients, et l’aide que leur apporte leur famille.',
		model: (name: string, provider: string) => `Modèle : ${name} (${provider})`,
		cost: (usd: string) => `Coût estimé : ${usd}`,
		tooLong: (model: string, words: string, most: string) =>
			`Cette transcription est trop longue pour ${model} : environ ${words} mots, alors qu’il en lit environ ${most} à la fois. Choisissez un autre modèle sous Plus de choix.`,
		more: 'Plus de choix',
		start: 'Analyser',
		preparing: 'Préparation de la transcription…',
		jobName: (file: string) => `Analyse d’entretien : ${file}`,
		research: 'Votre recherche',
		researchNew: 'Une nouvelle description',
		keep: 'Garder ce texte pour mes prochains entretiens',
		keptName: 'Nom',
		keptHint: 'Vous pouvez le modifier ou le supprimer dans Prompts.',
		openPrompts: 'Ouvrir Prompts',
		inParts: (n: number) =>
			`Cet entretien est long : il sera lu en ${n} morceaux, puis le tout sera rassemblé.`,
		themes: 'Vos propres thèmes ou votre guide d’entretien',
		themesHint:
			'Facultatif. Un thème par ligne. Ajoutez une définition après un tiret ou deux-points (par ex. Foncier — manière dont les parcelles sont transmises ou disputées). Chaque thème trouvé dit s’il vient de votre liste ou de l’entretien, et les thèmes absents sont listés à part.',
		themesPlaceholder:
			'Par exemple :\nPremiers clients — comment les jeunes commerçants trouvent leurs premiers acheteurs\nL’aide de la famille\nLes tontines',
		presetLabel: 'Approche d’analyse',
		presetNames: {
			'analysis.interview': 'Thèmes et citations',
			'analysis.interview_emic': 'Termes locaux et alternance de codes',
			'analysis.interview_interactional': 'Notes interactionnelles et réflexives',
			'analysis.interview_life_history': 'Récit de vie et liens sociaux',
			'analysis.interview_focus_group': 'Discussion de groupe et consensus',
			'analysis.quasi_identifiers': 'Vérifier les identifiants indirects'
		} as Record<string, string>,
		presetHints: {
			'analysis.interview':
				'Résumé, thèmes (issus du guide ou émergents), mots-clés, personnes/lieux/organisations et citations exactes.',
			'analysis.interview_emic':
				'Termes vernaculaires, expressions et catégories gardés dans leur langue d’origine avec leur contexte et l’alternance de codes.',
			'analysis.interview_interactional':
				'Hésitations, esquives, contradictions, cadrage de l’enquêteur et pistes non approfondies.',
			'analysis.interview_life_history':
				'Tournants biographiques chronologiques, trajectoires et liens familiaux ou institutionnels.',
			'analysis.interview_focus_group':
				'Consensus, désaccords ouverts, voix minoritaires et prises de parole qui orientent le groupe.',
			'analysis.quasi_identifiers':
				'Repère les identifiants indirects qui subsistent après le remplacement des noms : professions, fonctions, liens de parenté, dates ou événements.'
		} as Record<string, string>,
		counterReading:
			'Inclure une contre-lecture (repère les tensions, contre-exemples et silences pour chaque thème)',
		pseudonymisedTitle: 'Analyser cette copie pseudonymisée',
		quasiIdentifiersTitle: 'Vérifier les identifiants indirects de cette copie',
		pseudonymisedLede:
			'Kalamu n’envoie que le texte pseudonymisé affiché ici (sans le nom du fichier d’origine ni les noms remplacés). Les remplacements restent sous la forme [Person 1], [Place 1], etc.'
	},
	screening: {
		action: 'Lesquels parlent de ma question ?',
		title: 'Lesquels de ces documents parlent de ma question ?',
		lede: 'Kalamu envoie le texte de chaque document, tel que vous l’avez corrigé, à un modèle qui dit s’il parle de votre question, pourquoi, et avec quels passages. Un passage n’est gardé que si ses mots se trouvent dans le document. « Incertain » est une réponse honnête que le modèle peut donner.',
		question: 'Votre question de recherche',
		questionHint: 'En une phrase ou deux, comme vous la poseriez à un collègue.',
		questionPlaceholder:
			'Par exemple : ce que les commerçantes du marché ont demandé au conseil municipal, et ce qu’il a répondu, de 1950 à 1960.',
		documents: (n: number) => (n === 1 ? '1 document sera lu.' : `${n} documents seront lus.`),
		noText: (titles: string, n: number) =>
			n === 1
				? `Laissé de côté, pas encore lu en texte : ${titles}. Lisez-le d’abord avec Nouveau traitement.`
				: `Laissés de côté, pas encore lus en texte : ${titles}. Lisez-les d’abord avec Nouveau traitement.`,
		undecided: (titles: string) =>
			`Laissés de côté, lus plusieurs fois sans lecture préférée : ${titles}. Choisissez-en une dans le document d’abord.`,
		nothing:
			'Aucun de ces documents n’a encore été lu en texte. Lisez-les d’abord avec Nouveau traitement, puis revenez ici.',
		model: (name: string, provider: string) => `Modèle : ${name} (${provider})`,
		cost: (usd: string) => `Coût estimé : ${usd}`,
		tooLong: (files: string, model: string, n: number) =>
			n === 1
				? `Laissé de côté, trop long pour ${model} même lu en morceaux : ${files}. Un autre modèle, sous Plus de choix, pourra peut-être le lire.`
				: `Laissés de côté, trop longs pour ${model} même lus en morceaux : ${files}. Un autre modèle, sous Plus de choix, pourra peut-être les lire.`,
		more: 'Plus de choix',
		start: 'Lancer',
		preparing: 'Préparation des textes…',
		filter: 'Filtrer selon une réponse',
		anyAnswer: 'Toutes les réponses',
		answerCount: (answer: string, n: number) => `${answer} (${n})`,
		group: (field: string, job: string) => `${field} · ${job}`,
		exportTable: 'Exporter tout le tableau',
		exportTableHint:
			'Tous les documents à qui la question a été posée, quelle que soit leur réponse, en tableur et en CSV.',
		exported: 'Tableau exporté, en tableur et en CSV.',
		keep: 'Garder',
		setAside: 'Écarter',
		keptTag: 'Gardé',
		setAsideTag: 'Écarté',
		decided: (tag: string, n: number) =>
			n === 1 ? `1 document étiqueté « ${tag} »` : `${n} documents étiquetés « ${tag} »`,
		docReadInParts: (n: number) =>
			`Ce document était long : il a été lu en ${n} morceaux, puis le tout a été rassemblé.`,
		docPagesNotRead: (first: number, last: number) =>
			first === last
				? `La page ${first} n’a pas pu être lue : la réponse la laisse de côté.`
				: `Les pages ${first} à ${last} n’ont pas pu être lues : la réponse les laisse de côté.`,
		docPassagesNotRead: (first: number, last: number) =>
			`Les passages ${first} à ${last} n’ont pas pu être lus : la réponse les laisse de côté.`,
		passagesOf: (title: string) => `Passages cités de « ${title} »`,
		keepThis: (title: string) => `Garder « ${title} »`,
		setAsideThis: (title: string) => `Écarter « ${title} »`,
		decisionTakenOff: (tag: string) => `Étiquette « ${tag} » retirée`,
		decisionConflict: 'Gardé et écarté : à trancher',
		notReadAgainst: (n: number, question: string) =>
			n === 1
				? `1 document n’a pas encore été lu avec la question « ${question} ».`
				: `${n} documents n’ont pas encore été lus avec la question « ${question} ».`,
		askAgain: 'Poser cette question aux nouveaux documents',
		readAgainSince: (n: number, question: string) =>
			n === 1
				? `1 document a été relu depuis qu’il a été lu avec la question « ${question} » : sa réponse porte sur le texte d’avant.`
				: `${n} documents ont été relus depuis qu’ils ont été lus avec la question « ${question} » : leurs réponses portent sur les textes d’avant.`,
		askAgainAll: 'Leur poser cette question',
		askedSince: (when: string) => `posée la première fois le ${when}`,
		promptChanged:
			'Le prompt a changé depuis que cette question a été posée. Les nouvelles réponses seront rangées à part des précédentes, dans le filtre comme dans le tableau exporté.'
	},
	cited: {
		listen: 'Écouter',
		listenTo: (said: string) => `Écouter : ${said}`,
		showInText: 'Voir dans le texte',
		showInTextOf: (said: string) => `Voir dans le texte : ${said}`,
		quotes: 'Citations',
		noQuote: 'Plus aucune citation.',
		edit: 'Modifier',
		editEntry: (title: string) => `Modifier « ${title} »`,
		editThis: 'Modifier cette entrée',
		remove: 'Retirer',
		removeEntry: (title: string) => `Retirer « ${title} »`,
		removeThis: 'Retirer cette entrée',
		removeQuote: (start: string) => `Retirer la citation « ${start} »`,
		quoteRemoved: 'Citation retirée des réponses',
		entryRemoved: (title: string) => `« ${title} » retiré des réponses`,
		thisRemoved: 'Entrée retirée des réponses',
		leftOut: (n: number) =>
			n === 1
				? '1 citation n’a pas été retrouvée dans le texte et a été laissée de côté.'
				: `${n} citations n’ont pas été retrouvées dans le texte et ont été laissées de côté.`,
		dropped: (n: number) =>
			n === 1
				? '1 entrée a été laissée de côté : aucune de ses citations n’a été retrouvée dans le texte.'
				: `${n} entrées ont été laissées de côté : aucune de leurs citations n’a été retrouvée dans le texte.`,
		inCards:
			'Les thèmes et les citations se modifient dans leurs cartes, en dehors de cet éditeur.',
		readInParts: (n: number) =>
			`Cet entretien était long : il a été lu en ${n} morceaux, puis le tout a été rassemblé.`,
		partNotRead: (from: string | null, to: string | null, first: number, last: number) =>
			from && to
				? `Le passage de ${from} à ${to} n’a pas pu être lu : ses thèmes et ses citations manquent.`
				: from
					? `Le passage de ${from} jusqu’à la fin n’a pas pu être lu : ses thèmes et ses citations manquent.`
					: `Les prises de parole ${first} à ${last} n’ont pas pu être lues : leurs thèmes et leurs citations manquent.`,
		readAgain: 'Le relire',
		readingAgain: 'Le passage est relu.',
		addQuotation: 'Ajouter comme citation',
		quoteAdded: (title: string) => `Citation ajoutée à « ${title} »`,
		addedByYou: 'Ajoutée par vous',
		turnsRange: (from: number, to: number) => `prises ${from}–${to}`,
		addEntry: 'Ajouter une entrée',
		addEntryTo: (field: string) => `Ajouter une entrée dans « ${field} »`,
		newEntryWithSelection: 'Nouvelle entrée avec ce passage…',
		addEntryPlaceholder: 'Thème ou intitulé',
		addEntryDescription: 'Description ou intérêt du passage (facultatif)',
		entryAdded: (title: string) => `« ${title} » ajoutée aux réponses`
	},
	units: {
		tab: 'Pièces',
		lede: 'Chaque article, lettre ou pièce, sous la forme de pages de ce document, à lire, analyser ou exporter séparément. La table des matières reste telle quelle.',
		make: 'Créer les pièces à partir des entrées',
		makeHint:
			'Une pièce par entrée, avec son titre, ses pages et ses champs. Les pièces sont ensuite à vous de corriger : corriger les entrées par la suite ne les modifie pas.',
		made: (n: number) => (n === 1 ? '1 pièce créée.' : `${n} pièces créées.`),
		unknownPages: (entry: number, pages: string) =>
			`L’entrée ${entry} indique ${pages}, que ce document ne comporte pas.`,
		unreadPages: (entry: number, pages: string) =>
			`Les pages de l’entrée ${entry} (« ${pages} ») n’ont pas pu être lues : indiquez les pages de la pièce.`,
		count: (n: number) => (n === 1 ? '1 pièce' : `${n} pièces`),
		selected: (n: number, total: number) =>
			n <= 1 ? `${n} sur ${total} sélectionnée` : `${n} sur ${total} sélectionnées`,
		select: (title: string) => `Sélectionner « ${title} »`,
		selectAll: 'Sélectionner toutes les pièces',
		untitled: 'Sans titre',
		noPages: 'Pas encore de pages',
		shares: (page: string, titles: string) => `${page} contient aussi ${titles}.`,
		precision:
			'Une pièce se compose de pages entières : quand deux pièces partagent une page, chacune la prend en entier, et un modèle qui lit l’une voit aussi l’autre.',
		title: 'Titre',
		pages: 'Pages',
		pagesHint:
			'Dans l’ordre de lecture, selon la numérotation de ce document : 1, 3-5, 8 (gauche).',
		halves: { left: 'gauche', right: 'droite' },
		edit: 'Corriger',
		editItem: (title: string) => `Corriger « ${title} »`,
		save: 'Enregistrer',
		cancel: 'Annuler',
		add: 'Ajouter une pièce',
		remove: 'Retirer',
		removeItem: (title: string) => `Retirer « ${title} »`,
		joinNext: 'Joindre à la suivante',
		joinHint:
			'Les pages de la pièce suivante sont ajoutées après celles-ci : un article et sa suite.',
		split: 'Scinder',
		splitHint:
			'Deux pièces qu’une entrée a prises pour une seule : la seconde commence à la page choisie.',
		splitAt: (page: string) => `${page} et suivantes`,
		extract: 'Extraire le texte',
		extractHint:
			'Un nouveau traitement lit seulement les pages des pièces sélectionnées, chaque pièce comme un fichier distinct.',
		analyse: 'Analyser',
		analyseHint:
			'Une nouvelle analyse lit les pages de chaque pièce sélectionnée comme un seul document.',
		export: 'Exporter',
		exportHint:
			'Les pages de chaque pièce sélectionnée en PDF, dans un dossier de votre choix, avec la liste des pièces en tableur Excel, en CSV et en JSON.',
		exported: (n: number) => (n === 1 ? '1 fichier écrit.' : `${n} fichiers écrits.`),
		pdfOnly:
			'Pour l’instant, seules les pièces d’un PDF peuvent être lues ou exportées séparément.',
		notCombined:
			'Les pièces sont créées à partir des entrées regroupées : menez d’abord le traitement à son terme.'
	},
	workflows: {
		title: 'Chaînes de traitement',
		lede: 'Des configurations exécutées l’une après l’autre sur les mêmes fichiers : extraire le texte, le vérifier, puis l’analyser.',
		newWorkflow: 'Nouvelle chaîne',
		import: 'Importer une chaîne',
		imported: (name: string) => `« ${name} » importée avec ses prompts.`,
		saved: 'Chaînes enregistrées',
		empty:
			'Aucune chaîne enregistrée pour l’instant. Partez d’un exemple ci-dessous, ou composez-en une à partir de vos configurations.',
		steps: (n: number) => (n === 1 ? '1 étape' : `${n} étapes`),
		version: (n: number) => `version ${n}`,
		runs: 'Exécutions',
		noRuns: 'Les chaînes que vous exécutez apparaissent ici, avec le traitement de chaque étape.',
		started: (when: string) => `Lancée le ${when}`,
		back: 'Toutes les chaînes',
		name: 'Nom de la chaîne',
		stepsTitle: 'Étapes',
		noSteps:
			'Ajoutez une première étape : un prompt, tel que Kalamu le fournit ou tel que vous l’avez écrit, ou l’une de vos configurations enregistrées.',
		addStep: 'Ajouter une étape',
		addStepHint: 'Choisir un prompt ou une configuration',
		fromPipelines: 'Vos configurations',
		fromPrompts: (task: string) => `Prompts · ${task}`,
		prompt: 'Prompt',
		promptMissing: 'Un prompt qui n’est plus proposé',
		language: 'Traduire en',
		languageNone: 'Choisissez une langue',
		saveNeedsStep: 'Ajoutez une étape pour enregistrer la chaîne',
		stepNumber: (n: number) => `Étape ${n}`,
		reads: 'Porte sur',
		readsFiles: 'Les fichiers ou le texte sur lesquels vous l’exécutez',
		readsStep: (n: number, name: string) =>
			`Le texte de l’étape ${n} (${name}), tel que vous l’avez corrigé`,
		review: 'Me laisser vérifier les résultats avant de continuer',
		reviewHint:
			'Kalamu attend que vous les ayez vérifiés et corrigés en relecture, et reprend quand vous cliquez sur Continuer.',
		moveUp: (n: number) => `Monter l’étape ${n}`,
		moveDown: (n: number) => `Descendre l’étape ${n}`,
		remove: (n: number) => `Retirer l’étape ${n}`,
		save: 'Enregistrer',
		savedAs: (name: string, version: number) => `« ${name} » enregistrée, version ${version}.`,
		savedNote:
			'Enregistrer crée une nouvelle version. Les exécutions déjà lancées gardent les étapes et les prompts de leur départ.',
		duplicate: 'Dupliquer',
		copyName: (name: string) => `${name} (copie)`,
		export: 'Exporter',
		exported: (file: string) =>
			`Écrit dans ${file}, avec une notice Markdown à côté. Aucune clé, aucun fichier ni dossier n’y figure.`,
		delete: 'Supprimer',
		deleteConfirm: (name: string) =>
			`Supprimer la chaîne « ${name} » ? Ses exécutions et leurs traitements sont conservés.`,
		run: 'Exécuter sur des fichiers',
		runTitle: 'Exécuter cette chaîne',
		chooseFiles: 'Choisir des fichiers',
		files: (n: number) => (n === 1 ? '1 fichier' : `${n} fichiers`),
		runName: 'Nom de l’exécution',
		unsaved: 'Enregistrez la chaîne avant de l’exécuter.',
		sends: 'Ce que chaque étape envoie',
		sendsFiles: (provider: string) => `les fichiers, à ${provider}`,
		sendsText: (n: number, provider: string) => `le texte de l’étape ${n}, à ${provider}`,
		offline: 'reste sur cet ordinateur',
		costKnown: (usd: string) => `environ ${usd}`,
		costLater: (n: number) => `connu une fois les fichiers lus par l’étape ${n}`,
		costUnknown: 'coût inconnu',
		cloudAfterOffline:
			'Une étape lit sur cet ordinateur, et une étape suivante envoie son texte ailleurs, à un fournisseur en ligne ou à un serveur sur le réseau. Retirez cette dernière si les documents doivent rester sur cet ordinateur.',
		start: 'Lancer',
		fromProject: (name: string) => `Ses traitements rejoignent le projet « ${name} ».`,
		onText: (files: string) =>
			`S’exécute sur le texte déjà lu, tel que vous l’avez corrigé : ${files}. Choisissez une chaîne qui commence par une correction ou une analyse.`,
		notOnText: 'part de numérisations ou d’enregistrements',
		runOf: (name: string, version: number) => (version > 0 ? `${name}, version ${version}` : name),
		diagram: {
			title: 'Comment les étapes s’enchaînent',
			replay: 'Rejouer',
			files: 'Vos fichiers',
			check: 'Vous vérifiez',
			checkNote: 'puis cliquez sur Continuer',
			written: 'Résultats enregistrés'
		},
		examplesTitle: 'Partir d’un exemple',
		useExample: 'Utiliser cet exemple',
		examplesHint:
			'Chaque exemple utilise les modèles pour lesquels vous avez une clé. Ouvrez-en un, ajustez-le si vous le souhaitez, enregistrez-le, puis exécutez-le sur vos fichiers.',
		examples: {
			letters: {
				name: 'Lettres : lire, vérifier, puis personnes et lieux',
				about: 'Lettres ou rapports numérisés, dont le texte est vérifié avant le relevé des noms.',
				steps: ['Lire le texte', 'Personnes, lieux et organisations']
			},
			interviews: {
				name: 'Entretiens : transcrire, vérifier, puis résumer',
				about:
					'Enregistrements transcrits, transcription corrigée, puis résumée pour la recherche.',
				steps: ['Transcrire l’entretien', 'Résumé et mots-clés']
			},
			library: {
				name: 'Texte de bibliothèque numérique : corriger, puis résumer',
				about:
					'Texte issu de la lecture automatique d’une bibliothèque numérique, corrigé, puis résumé.',
				steps: ['Corriger le texte', 'Résumé et mots-clés']
			},
			translated: {
				name: 'Documents dans une autre langue : lire, vérifier, traduire, puis résumer',
				about:
					'Documents numérisés lus et vérifiés, traduits dans la langue de votre choix, puis résumés à partir de la traduction.',
				steps: ['Lire le texte', 'Traduire le texte', 'Résumé et mots-clés']
			}
		},
		stepState: {
			waiting: 'En attente',
			running: 'En cours',
			paused: 'Non lancée',
			review: 'Prête à vérifier',
			attention: 'Pages non lues',
			done: 'Terminée',
			done_with_errors: 'Terminée avec des erreurs',
			cancelled: 'Annulée',
			blocked: 'Ne peut pas démarrer',
			failed: 'N’a pas pu démarrer'
		},
		runStatus: {
			running: 'En cours',
			needs_you: 'Vous attend',
			finished: 'Terminée',
			stopped: 'Arrêtée'
		},
		waitingFor: (n: number) => `Démarre quand l’étape ${n} est terminée.`,
		reviewNotice:
			'Relisez et corrigez ses résultats, puis continuez : les étapes suivantes lisent le texte tel que vous le laissez.',
		attentionNotice:
			'Certains segments n’ont pas pu être lus. Relancez-les depuis la page du traitement, ou continuez avec ce qui a été lu : les segments laissés de côté sont indiqués dans la provenance.',
		pausedNotice: 'Son traitement n’est pas en cours. Ouvrez-le pour le lancer ou le reprendre.',
		blockedNotice: 'L’étape qu’elle lit a été annulée, supprimée ou n’a pas pu démarrer.',
		failedNotice: (reason: string) => `Elle n’a pas pu démarrer : ${reason}`,
		continue: 'Continuer',
		continueAnyway: 'Continuer avec ce qui a été lu',
		openJob: 'Ouvrir le traitement',
		openReview: 'Relire',
		approved: (when: string) => `Poursuivie le ${when}`,
		approvedPartial: (when: string) => `Poursuivie le ${when} avec les segments lus`,
		cancel: 'Arrêter l’exécution',
		cancelConfirm:
			'Arrêter cette exécution ? Les étapes en cours sont annulées et aucune autre ne démarre. Ce qui a été lu est conservé.',
		forget: 'Retirer de cette liste',
		forgetConfirm:
			'Retirer cette exécution de la liste ? Ses traitements et leurs résultats sont conservés.',
		banner: {
			step: (n: number, of: number, run: string) => `Étape ${n} sur ${of} de « ${run} ».`,
			review: (next: string) =>
				`Quand vous aurez vérifié et corrigé le texte, cliquez sur Continuer : ${next} le lira alors tel que vous l’aurez laissé.`,
			attention: (next: string) =>
				`Certaines pages n’ont pas pu être lues. Relancez-les, ou continuez : ${next} lira les pages qui l’ont été.`,
			next: (next: string) => `Ensuite : ${next}, une fois ce traitement terminé.`,
			nextAfterCheck: (next: string) => `Ensuite : ${next}, une fois le texte vérifié.`,
			see: 'Voir la chaîne'
		},
		notify: {
			review: 'prêt à vérifier, puis cliquez sur Continuer',
			attention: 'certaines pages n’ont pas été lues ; relancez-les ou continuez'
		}
	},
	dictionary: {
		title: 'Dictionnaire',
		lede: 'Les noms et les termes relevés par vos analyses, champ par champ. Rassemblez les graphies d’une même personne, d’un même lieu ou d’un même terme en une entrée, sous le libellé que vous retenez. Les réponses des analyses restent telles que les modèles les ont données.',
		coverage: (read: number, total: number) =>
			`Relevés dans les analyses de ${read} ${read <= 1 ? 'document' : 'documents'} sur ${total}.`,
		empty:
			'Aucune analyse de ces documents ne relève encore de noms. Lancez sur les documents du projet une analyse comportant un champ de type liste, comme « Personnes, lieux et organisations ».',
		field: 'Champ',
		fieldCount: (label: string, rows: number, toReview: number) =>
			`${label} (${rows}${toReview > 0 ? `, ${toReview} à vérifier` : ''})`,
		scope: 'Documents',
		wholeProject: 'Tout le projet',
		search: 'Chercher un nom',
		show: 'Afficher',
		filter: {
			all: 'Tout',
			to_review: 'À vérifier',
			similar: 'Variantes possibles',
			reviewed: 'Vérifiés',
			unseen: 'Plus relevés'
		},
		noMatch: 'Aucun résultat.',
		columnLabel: 'Entrée',
		columnDocuments: 'Documents',
		columnAgreement: 'Relevé par',
		columnStatus: 'Statut',
		agreement: (listed: number, read: number) =>
			`${listed} ${listed <= 1 ? 'résultat' : 'résultats'} sur ${read}`,
		agreementHint:
			'Combien des résultats qui ont lu ces documents l’ont relevé. Deux modèles qui relèvent un nom, c’est un accord, pas une seconde mention.',
		reviewed: 'Vérifiée',
		toReview: 'À vérifier',
		unseen: 'Plus relevée',
		unseenHint:
			'Aucune de ses formes n’est plus relevée par les analyses : un traitement a été supprimé, ou ses réponses corrigées. L’entrée est conservée.',
		similar: 'Peut-être identique à',
		similarHint:
			'Graphies semblables une fois écartés les majuscules, les accents, la ponctuation et l’ordre des mots. Vous seul décidez s’il s’agit d’une même entrée.',
		selectSimilar: 'Les sélectionner ensemble',
		apart: 'Distincte de',
		withdraw: (label: string) => `Ne plus garder distincte de ${label}`,
		selected: (n: number) => (n <= 1 ? `${n} sélectionnée` : `${n} sélectionnées`),
		clearSelection: 'Désélectionner',
		selectAll: 'Sélectionner tout ce qui est affiché',
		select: (label: string) => `Sélectionner ${label}`,
		merge: 'Fusionner en une entrée',
		mergeLabel: 'Libellé de l’entrée',
		mergeConfirm: 'Fusionner',
		markReviewed: 'Marquer comme vérifiée',
		markToReview: 'Marquer à vérifier',
		keepApart: 'Garder distinctes',
		keepApartHint: 'Deux personnes, lieux ou termes différents, si semblables qu’ils paraissent.',
		details: (label: string) => `Détails de ${label}`,
		forms: 'Formes relevées',
		formDocuments: (n: number) => (n === 1 ? '1 document' : `${n} documents`),
		takeOut: (form: string) => `Retirer « ${form} » de cette entrée`,
		rename: 'Renommer',
		label: 'Libellé',
		save: 'Enregistrer',
		cancel: 'Annuler',
		evidence: 'Où elle a été relevée',
		/** A spelling the researcher wrote in a corrected answer, not the model. */
		byHand: 'ajoutée ou renommée par vous',
		noEvidence: 'Aucun résultat ne la relève plus.',
		openReview: 'Ouvrir la relecture',
		export: 'Exporter',
		exported:
			'Le dictionnaire a été enregistré en JSON, avec à côté toutes les formes relevées, en tableur Excel et en CSV.',
		fileName: (project: string) => `Dictionnaire ${project}`,
		proposals: {
			title: 'Regroupements proposés',
			ask: 'Demander à un modèle de proposer des regroupements',
			plan: (field: string, rows: number, groups: number) =>
				groups === 1
					? `Les ${rows} lignes de ${field} sont envoyées en une seule requête, avec leurs graphies, les titres de trois documents au plus qui nomment chacune, et les paires que vous avez gardées distinctes.`
					: `Les ${rows} lignes de ${field} sont trop nombreuses pour une seule requête : elles sont envoyées en ${groups} requêtes. D’abord par ordre alphabétique sans tenir compte des accents, environ 100 000 tokens à la fois, chaque requête partageant un dixième de ses lignes avec la suivante. Ensuite, pour que les noms éloignés dans l’alphabet soient aussi comparés, les lignes qui partagent un mot ou des initiales, ou qui se prononcent de la même façon, comme « Ouédraogo, Moussa » et « Moussa Ouédraogo ». Chaque ligne part avec ses graphies, les titres de trois documents au plus qui la nomment, et les paires que vous avez gardées distinctes.`,
			prompt: 'Voir ou modifier le prompt',
			sends: (provider: string) =>
				`Envoyé à ${provider} avec votre clé, sous la forme d’un traitement d’analyse à part : son coût et ses réponses figurent dans Traitements. Rien n’est fusionné avant que vous l’acceptiez.`,
			sendsHere: (provider: string) =>
				`Lu sur cet ordinateur par ${provider}, sous la forme d’un traitement d’analyse à part : ses réponses figurent dans Traitements. Rien n’est envoyé, et rien n’est fusionné avant que vous l’acceptiez.`,
			noKey: (provider: string) => `Ajoutez d’abord une clé pour ${provider} dans Paramètres.`,
			economy: 'Mode économique : moitié prix, réponse dans la journée',
			cost: (usd: string) => `Environ ${usd}.`,
			costUnknown: 'Le coût n’a pas pu être estimé.',
			start: 'Envoyer',
			jobName: (field: string) => `Dictionnaire : regroupements dans ${field}`,
			request: (status: string, answered: number, groups: number, open: number, date: string) =>
				`Demandé le ${date} : ${status.toLowerCase()}, ${answered} ${answered <= 1 ? 'groupe traité' : 'groupes traités'} sur ${groups}, ${open <= 1 ? `${open} proposition en attente` : `${open} propositions en attente`}.`,
			unknown: (n: number) =>
				n === 1
					? '1 renvoi à une ligne inconnue, écarté'
					: `${n} renvois à des lignes inconnues, écartés`,
			openJob: 'Ouvrir le traitement',
			forget: 'Oublier',
			forgetHint:
				'Oublier cette demande et ses propositions. Le traitement reste dans Traitements.',
			none: 'Plus aucune proposition : chacune a été fusionnée, écartée ou gardée distincte, ou le modèle n’en a trouvé aucune.',
			certainty: {
				certain: 'Certain',
				likely: 'Probable',
				possible: 'Possible'
			},
			certaintyHint:
				'Le degré de certitude que le modèle déclare, avec ses propres mots. Ce n’est pas une probabilité.',
			dismiss: 'Écarter',
			dismissedCount: (n: number) => (n <= 1 ? `${n} écartée` : `${n} écartées`),
			takeBack: 'Rétablir'
		}
	},
	pseudonyms: {
		toggle: 'Pseudonymes',
		toggleHint:
			'Donner un remplacement à des noms, pour une copie d’un texte qui ne les montre pas',
		notice:
			'Kalamu remplace seulement les noms auxquels vous donnez ici un remplacement, partout où un texte les écrit comme le dictionnaire (majuscules et accents mis à part). Il ne trouve ni un nom écrit autrement, ni un nom absent du dictionnaire, ni les détails qui désignent quelqu’un sans le nommer : un métier, un village, un parent, une date. Une copie pseudonymisée n’est pas anonyme : relisez-la en entier avant de la partager.',
		column: 'Remplacé par',
		none: 'Non remplacé',
		label: 'Remplacement',
		suggest: 'Proposer',
		suggestHint: 'Le type de nom et le prochain numéro libre. Rien n’est envoyé.',
		save: 'Enregistrer',
		remove: 'Retirer le remplacement',
		kind: {
			people: 'Personne',
			places: 'Lieu',
			organisations: 'Organisation'
		} as Record<string, string>,
		exportTable: 'Enregistrer la table des remplacements…',
		tableFileName: (project: string) => `${project} table des remplacements`,
		tableSaved:
			'Table des remplacements enregistrée. Elle relie chaque pseudonyme au vrai nom : gardez-la à part des copies que vous partagez.',
		copyTitle: 'Copie pseudonymisée',
		copyLede:
			'Une copie du texte de ce document où les noms auxquels vous avez donné un remplacement dans le dictionnaire sont remplacés. Le document, son texte et vos corrections restent tels quels.',
		show: 'Afficher la copie pseudonymisée',
		hide: 'Masquer la copie',
		undecided:
			'Ce document a été lu plusieurs fois. Choisissez d’abord la lecture sur laquelle vous vous appuyez (Retenir).',
		noText: 'Rien n’a encore été lu dans ce document.',
		foundTitle: 'Ce qui a été remplacé',
		nothingFound:
			'Aucun des noms auxquels vous avez donné un remplacement n’apparaît dans ce texte.',
		times: (n: number) => (n === 1 ? 'une fois' : `${n} fois`),
		left: (n: number) => (n === 1 ? '1 laissé tel quel' : `${n} laissés tels quels`),
		textTitle: 'La copie',
		textHint:
			'Cliquez sur un nom remplacé pour le laisser tel quel à cet endroit ; cliquez de nouveau pour le remplacer. Kalamu garde vos choix pour ce texte, dans la base de données des traitements de cet ordinateur seulement.',
		setAside: (n: number) =>
			n === 1
				? 'Un nom que vous aviez laissé tel quel est de nouveau remplacé : le texte ou le dictionnaire a changé depuis votre choix. Relisez la copie.'
				: `${n} noms que vous aviez laissés tels quels sont de nouveau remplacés : le texte ou le dictionnaire a changé depuis votre choix. Relisez la copie.`,
		leaveAsWritten: (written: string, replacement: string) =>
			`${replacement}, à la place de « ${written} » : le laisser tel quel`,
		replaceAgain: (written: string, replacement: string) =>
			`« ${written} », laissé tel quel : le remplacer par ${replacement}`,
		voice:
			'Un enregistrement garde les voix : partagé avec cette copie, il permet de reconnaître qui parle.',
		export: 'Exporter la copie pseudonymisée…',
		fileName: (title: string) => `${title} (pseudonymisé)`,
		textFile: 'Texte',
		exported: 'Copie pseudonymisée enregistrée.',
		analyseCopy: 'Analyser cette copie pseudonymisée…',
		checkIdentifiers: 'Vérifier les identifiants indirects…'
	},
	themes: {
		tab: 'Thèmes',
		title: 'Thèmes entre entretiens',
		lede: 'Comparez les thèmes rapprochés d’un entretien à l’autre, consultez chaque citation dans sa case, rédigez vos mémos analytiques et exportez vers un tableur ou REFI-QDA.',
		filter: 'Filtrer les thèmes',
		filterPlaceholder: 'Un thème, un locuteur, un lieu…',
		empty:
			'Aucune analyse d’entretien dans ce projet pour l’instant. Lancez une analyse d’entretien sur une transcription pour voir apparaître ici ses thèmes et citations.',
		themeColumn: 'Thème',
		casesColumn: (n: number) => (n <= 1 ? `${n} cas` : `${n} cas`),
		quotesColumn: (n: number) => (n <= 1 ? `${n} citation` : `${n} citations`),
		originGuide: 'Guide',
		originEmerged: 'Émergé',
		originMixed: 'Mixte',
		absentSection: 'Thèmes du guide absents de certains entretiens',
		absentIn: (n: number) => (n <= 1 ? `absent de ${n} entretien` : `absent de ${n} entretiens`),
		quotationsFor: (theme: string) => `Citations pour « ${theme} »`,
		closeDrawer: 'Fermer',
		openReview: 'Ouvrir dans la révision',
		exportMatrix: 'Exporter la matrice…',
		exportQuotations: 'Exporter les citations…',
		exportQda: 'Exporter le projet (.qdpx)…',
		matrixFileName: (project: string) => `Matrice thèmes ${project}`,
		quotationsFileName: (project: string, theme: string | null) =>
			theme ? `${project} - ${theme}` : `Citations thèmes ${project}`,
		qdaFileName: (project: string) => project,
		exported: 'Tableau enregistré en Excel et en CSV.',
		exportedQda: 'Paquet projet REFI-QDA enregistré.',
		synthesise: 'Synthétiser entre entretiens…',
		synthesising: 'Synthèse en cours…',
		counterReading: 'Comparer les tensions et contre-exemples (contre-lecture)',
		nextBrief: 'Préparer le prochain entretien…',
		preparingBrief: 'Préparation du guide…',
		keptNotice:
			'Ce projet est gardé sur cet ordinateur : choisissez un modèle local ou un serveur local pour lancer les synthèses IA entre entretiens.',
		estimateLine: (items: number, chars: string, usd: string | null, offline: boolean) =>
			offline
				? `${items} passages (${chars} car.) · Exécution locale sans coût`
				: usd
					? `${items} passages (${chars} car.) · Coût estimé : ${usd}`
					: `${items} passages (${chars} car.)`,
		sendSynthesis: 'Générer la synthèse vérifiée',
		sendBrief: 'Générer la note de préparation',
		uncheckedWarning: (n: number) =>
			n <= 1
				? `${n} phrase ne s’appuyait sur aucune citation vérifiée.`
				: `${n} phrases ne s’appuyaient sur aucune citation vérifiée.`,
		leftOut: (n: number) =>
			n <= 1
				? `${n} citation non vérifiée laissée de côté.`
				: `${n} citations non vérifiées laissées de côté.`,
		wellCovered: 'Bien couverts dans les entretiens',
		underExplored: 'Thèmes du guide peu ou pas explorés',
		followUpProbes: 'Pistes de relance suggérées',
		emergentLeads: 'Pistes émergentes',
		researchQuestion: 'Question de recherche (facultatif)',
		guideLabel: 'Guide d’entretien (un thème par ligne)',
		briefLeads: 'Pistes ou notes de terrain (une par ligne)',
		modelLabel: 'Modèle'
	},
	memos: {
		title: 'Mémos analytiques et notes de terrain',
		empty: 'Aucun mémo ici pour l’instant.',
		newMemo: 'Nouveau mémo',
		titleLabel: 'Titre',
		titlePlaceholder: 'Observation, hypothèse de travail, note réflexive…',
		bodyLabel: 'Note',
		bodyPlaceholder: 'Écrivez votre observation de terrain ou votre mémo analytique…',
		save: 'Enregistrer le mémo',
		edit: 'Modifier',
		delete: 'Supprimer',
		deleteConfirm: (title: string) => `Supprimer le mémo « ${title} » ?`,
		cancel: 'Annuler',
		exportAll: 'Exporter les mémos (.md)…',
		exportFileName: (project: string) => `Mémos ${project}`,
		exported: 'Mémos exportés en Markdown.',
		saved: 'Mémo enregistré.',
		deleted: 'Mémo supprimé.',
		noteQuotation: 'Mémo sur cette citation'
	},
	search: {
		title: 'Recherche',
		lede: 'Chaque passage des documents du projet qui contient vos mots, dans le texte tel que vous l’avez corrigé, chacun s’ouvrant là où il se trouve. Les majuscules, les accents et les signes vocaliques de l’arabe sont ignorés. Rien n’est envoyé : la recherche se fait sur cet ordinateur.',
		query: 'Mots à chercher',
		placeholder: 'Un nom, une organisation, une expression…',
		go: 'Chercher',
		tooShort: 'Tapez au moins deux lettres.',
		mode: 'Trouver',
		modes: {
			phrase: 'L’expression exacte',
			all_words: 'Tous ces mots',
			near: 'Ces mots proches les uns des autres'
		},
		near: 'Au plus',
		nearWords: 'mots d’écart',
		quotesHint:
			'Chaque mot est cherché dans la même page ou la même réponse. Mettez entre guillemets les mots qui vont ensemble, et OU en majuscules entre deux mots quand l’un ou l’autre suffit : « mission catholique » Koupéla OU Ouagadougou.',
		orHint:
			'Écrivez OU en majuscules entre deux expressions pour trouver l’une ou l’autre : mission catholique OU mission protestante.',
		ignored: (words: string) => `Laissés de côté, trop courts pour être cherchés : ${words}.`,
		preparing: (done: number, total: number) =>
			`Préparation du texte pour la recherche : ${done} sur ${total <= 1 ? `${total} page ou partie` : `${total} pages ou parties`}…`,
		scope: 'Documents',
		wholeProject: 'Tout le projet',
		tag: 'Étiquette',
		anyTag: 'Toute étiquette',
		task: 'Résultats de',
		anyTask: 'Tous les traitements',
		review: 'Pages',
		reviewFilter: { any: 'Toutes', reviewed: 'Relues', not_reviewed: 'Pas encore relues' },
		results: 'Résultats',
		resultChoice: { preferred: 'Le résultat retenu, s’il y en a un', all: 'Tous les résultats' },
		generated: 'Chercher aussi ce que les modèles en ont écrit : analyses et tables des matières',
		searching:
			'Recherche en cours… La première recherche d’un projet prépare son texte, ce qui peut prendre un moment.',
		matches: (matches: number, documents: number) =>
			`${matches <= 1 ? `${matches} occurrence` : `${matches} occurrences`} dans ${documents <= 1 ? `${documents} document` : `${documents} documents`}`,
		listedOnly: (listed: number, matches: number) =>
			`Seules les ${listed} premières occurrences sur ${matches} sont listées. Restreignez la recherche pour voir les autres.`,
		none: 'Introuvable dans le texte cherché.',
		coverage: (searched: number, documents: number) =>
			`Texte cherché dans ${searched} ${searched <= 1 ? 'document' : 'documents'} sur ${documents}.`,
		unread: (n: number) =>
			n === 1
				? 'Rien n’est encore lu dans 1 document pour les types cherchés : son contenu n’est pas cherché.'
				: `Rien n’est encore lu dans ${n} documents pour les types cherchés : leur contenu n’est pas cherché.`,
		piecesUnread: (n: number) =>
			n === 1
				? '1 page ou partie des résultats cherchés reste à lire, ou n’a pas pu être lue.'
				: `${n} pages ou parties des résultats cherchés restent à lire, ou n’ont pas pu être lues.`,
		withoutPreference: (n: number) =>
			n === 1
				? '1 document a plusieurs résultats sans résultat retenu : tous ont été cherchés.'
				: `${n} documents ont plusieurs résultats sans résultat retenu : tous ont été cherchés.`,
		absence:
			'Ne rien trouver ne signifie pas que les documents n’en parlent jamais : seul le texte lu et conservé est cherché, et un modèle peut avoir mal lu un nom.',
		preferred: 'Retenu',
		generatedResult: 'Écrit par un modèle',
		writtenByYou: 'Écrit par vous',
		writtenByYouHint:
			'Vous avez ajouté ce nom aux réponses, ou l’avez écrit sous votre propre forme.',
		stale: 'Périmée',
		staleHint: 'Le texte lu par cette analyse a été corrigé depuis.',
		reason: 'justification',
		open: (place: string) => `Ouvrir ${place} en relecture`,
		rebuild: 'Préparer à nouveau le texte',
		rebuildHint:
			'La recherche conserve une copie du texte de vos résultats, préparée pour la recherche, dans le dossier de données de Kalamu. La préparer à nouveau repart de vos résultats et de vos corrections ; rien n’est perdu.',
		rebuilt: 'Le texte sera préparé à nouveau à la prochaine recherche.',
		moved:
			'Les mots ne sont plus là où la recherche les a trouvés : le texte a été corrigé depuis. La recherche de la relecture montre où ils se trouvent maintenant.'
	},
	/** An answer written from the passages a search by meaning found (#323): one named control
	 * under the results, the model and what is sent, then the answer with its passages. */
	meaningAnswer: {
		open: 'Écrire une réponse à partir de ces passages',
		openHint:
			'Un modèle écrit quelques phrases à partir des passages trouvés, chacune reliée aux passages sur lesquels elle s’appuie. Rien n’est envoyé avant que vous appuyiez sur « Écrire la réponse ».',
		title: 'Une réponse à partir des passages trouvés',
		sentCloud: (provider: string, passages: number, documents: number, chars: string) =>
			`Envoyé à ${provider} : votre question et ${passages === 1 ? 'le passage le plus proche' : `les ${passages} passages les plus proches`}, pris dans ${documents === 1 ? '1 document' : `${documents} documents`}, numérotés (${chars} caractères). Aucun titre ni nom de fichier n’est envoyé.`,
		sentServer: (server: string, host: string, passages: number, chars: string) =>
			`Envoyé au serveur « ${server} » à l’adresse ${host} : votre question et ${passages === 1 ? 'le passage le plus proche' : `les ${passages} passages les plus proches`}, numérotés (${chars} caractères). Aucun titre ni nom de fichier n’est envoyé.`,
		sentOffline: (model: string) => `Écrite sur cet ordinateur par ${model} ; rien n’est envoyé.`,
		costAbout: (usd: string) => `Environ ${usd}`,
		costStored: 'Déjà demandé : la réponse gardée est montrée de nouveau, sans frais.',
		costOffline: 'Sur cet ordinateur, sans frais.',
		costUnknown: 'Ce modèle n’a pas de prix publié.',
		noKey: (provider: string) => `Ajoutez d’abord une clé pour ${provider} dans Paramètres.`,
		notInstalled: (model: string) => `Téléchargez d’abord ${model} dans Paramètres.`,
		write: 'Écrire la réponse',
		waiting: (model: string) => `En attente de ${model}…`,
		stop: 'Ne plus attendre',
		stopped:
			'Vous n’attendez plus. Si la réponse arrive quand même, elle est gardée, et redemander ne coûtera rien.',
		ready: 'La réponse est prête.',
		close: 'Fermer',
		heading: 'Réponse',
		note: (passages: number) =>
			`Écrite seulement à partir ${passages === 1 ? 'du passage' : `des ${passages} passages`} ci-dessous, pas de tous les documents du projet, ni de ce que le modèle sait par ailleurs. Kalamu a vérifié que chaque citation se trouve mot pour mot dans son passage.`,
		notAnswered: (model: string) =>
			`Selon ${model}, les passages trouvés ne répondent pas à cette question.`,
		notAnsweredHint:
			'Cela ne veut pas dire que les documents n’en parlent jamais : essayez d’autres mots, une recherche par mots, ou « Lesquels parlent de ma question ? » dans les documents du projet pour faire lire chaque document.',
		noneChecked: (model: string) =>
			`${model} a écrit une réponse, mais aucune de ses citations ne se trouve mot pour mot dans les passages : rien n’en est donc montré.`,
		noneCheckedHint:
			'Kalamu ne montre que ce qu’il a pu vérifier. Un autre modèle, ou la question posée autrement, peut donner une réponse vérifiable.',
		unchecked: 'Phrases qui n’ont pas pu être vérifiées',
		uncheckedNote:
			'Le modèle les a écrites sans mots que l’on retrouve dans les passages. Elles ne font pas partie de la réponse : ne vous y fiez pas.',
		leftOut: (n: number) =>
			n === 1
				? '1 citation est introuvable dans les passages et a été écartée.'
				: `${n} citations sont introuvables dans les passages et ont été écartées.`,
		passages: 'Passages envoyés',
		passage: (n: number) => `Passage ${n}`,
		openPassage: (n: number, place: string) => `Ouvrir le passage ${n}, ${place}, en relecture`,
		openQuote: (n: number) => `Ouvrir ces mots du passage ${n} en relecture`,
		cost: (usd: string) => `Coût : ${usd}`,
		cached: 'Déjà demandé : montré de nouveau sans frais.',
		copy: 'Copier la réponse',
		copied: 'La réponse et ses passages sont copiés.',
		copyQuestion: (question: string) => `Question : ${question}`,
		copyPassages: 'Passages',
		copyNote:
			'Écrite par un modèle à partir de ces seuls passages ; Kalamu a vérifié que chaque citation se trouve dans son passage.'
	},
	meaning: {
		/** The choice above the project's search between its two kinds. */
		kind: 'Chercher par',
		kinds: { words: 'Mots', meaning: 'Sens' },
		lede: 'Les passages proches par le sens d’une question ou d’une description, même écrits avec d’autres mots ou dans une autre langue, dans le texte lu dans les documents tel que vous l’avez corrigé. Un modèle transforme chaque passage en nombres une fois, quand vous préparez le projet, et chaque question que vous tapez avec lui. Vous obtenez des passages à lire ; une réponse n’en est écrite que si vous la demandez.',
		query: 'Question ou description',
		placeholder: 'Querelles sur qui dirige la prière du vendredi…',
		go: 'Chercher',
		searching: 'Recherche en cours…',
		similarity: 'Proximité',
		similarityHint:
			'À quel point un passage est proche de votre question pour ce modèle, de −1 à 1. Ce n’est ni une probabilité ni une note de pertinence : comparez les passages entre eux, pas à un seuil.',
		found: (listed: number, compared: number) =>
			`${listed === 1 ? 'Le document le plus proche' : `Les ${listed} documents les plus proches`} sur ${compared === 1 ? '1 comparé' : `${compared} comparés`}, du plus proche au moins proche`,
		none: 'Aucun passage n’a été comparé : préparez d’abord le texte du projet.',
		open: (place: string) => `Ouvrir ${place} dans la relecture`,
		likeThis: 'Documents semblables à celui-ci',
		coverage: {
			compared: (compared: number, documents: number) =>
				`Texte de ${compared} ${compared <= 1 ? 'document comparé' : 'documents comparés'} sur ${documents}.`,
			notPrepared: (n: number) =>
				n === 1
					? '1 document a du texte pas encore préparé pour ce modèle : il n’a pas été comparé.'
					: `${n} documents ont du texte pas encore préparé pour ce modèle : ils n’ont pas été comparés.`,
			missing: (n: number) =>
				n === 1
					? '1 page ou partie n’est pas encore préparée pour ce modèle.'
					: `${n} pages ou parties ne sont pas encore préparées pour ce modèle.`,
			changed: (n: number) =>
				n === 1
					? '1 page ou partie a été corrigée depuis sa préparation : elle est laissée de côté jusqu’à la mise à jour.'
					: `${n} pages ou parties ont été corrigées depuis leur préparation : elles sont laissées de côté jusqu’à la mise à jour.`,
			absence:
				'Un passage absent de la liste ne prouve pas que les documents n’en parlent jamais : seul le texte préparé est comparé, et le modèle peut manquer ce qu’une recherche par mots trouve.'
		},
		setup: {
			title: 'Réglages',
			show: 'Afficher les réglages',
			hide: 'Masquer les réglages',
			noModels:
				'Aucun modèle pour la recherche par le sens n’est encore disponible dans cette copie de Kalamu. La recherche par mots fonctionne comme avant.',
			model: 'Modèle',
			chooseModel: 'Choisir un modèle…',
			local: 'Sur cet ordinateur : rien n’est envoyé',
			cloud: (provider: string) => `Envoyé à ${provider}`,
			onServer: (model: string, server: string) => `${model} (${server})`,
			serverHere: (server: string) => `Sur cet ordinateur, par ${server} : rien n’en sort`,
			serverAway: (server: string, host: string) =>
				`Envoyé à ${server}, un serveur à l’adresse ${host}`,
			price: (usd: string) => `${usd} par million de jetons`,
			languages: { many: 'nombreuses langues', english: 'surtout l’anglais' },
			gone: 'Le modèle choisi pour ce projet n’est plus proposé. Choisissez-en un autre : ce que l’ancien a préparé est gardé jusqu’à ce que vous le supprimiez plus bas.',
			notInstalled:
				'Ce modèle n’est pas encore téléchargé. Téléchargez-le dans Réglages › Modèles hors ligne, puis revenez.',
			missingKey:
				'Aucune clé d’API n’est enregistrée pour ce fournisseur. Enregistrez-en une dans Réglages › Clés d’API.',
			openOffline: 'Ouvrir Modèles hors ligne',
			openKeys: 'Ouvrir Clés d’API',
			consentTitle: (provider: string) => `Envoyer le texte de ce projet à ${provider} ?`,
			consentBody: (provider: string) =>
				`Pour préparer la recherche par le sens, Kalamu envoie le texte corrigé des documents de ce projet à ${provider}, qui le transforme en nombres. Ensuite, chaque question que vous tapez dans la recherche par le sens est aussi envoyée à ${provider}. Ce que ${provider} conserve dépend de ses propres conditions. Rien n’est envoyé avant que vous lanciez la préparation.`,
			consentServerTitle: (server: string, host: string) =>
				`Envoyer le texte de ce projet à ${server} (${host}) ?`,
			consentServerBody: (server: string, host: string) =>
				`Pour préparer la recherche par le sens, Kalamu envoie le texte corrigé des documents de ce projet à ${server}, un serveur à l’adresse ${host}, qui le transforme en nombres. Ensuite, chaque question que vous tapez dans la recherche par le sens y est aussi envoyée. Le serveur est géré par qui l’a installé, selon ses propres règles, et non par une entreprise sous votre compte. Si son adresse change, la question vous est posée de nouveau. Rien n’est envoyé avant que vous lanciez la préparation.`,
			consentedServer: (server: string, host: string, when: string) =>
				`Le ${when}, vous avez accepté d’envoyer le texte et les questions de ce projet à ${server} (${host}).`,
			consent: 'J’accepte de l’envoyer',
			consented: (provider: string, when: string) =>
				`Le ${when}, vous avez accepté d’envoyer le texte et les questions de ce projet à ${provider}.`,
			estimate: 'Ce que la préparation va faire',
			pieces: (n: number) => (n === 1 ? '1 page ou partie lue' : `${n} pages ou parties lues`),
			prepared: (n: number) => (n <= 1 ? `${n} déjà préparée` : `${n} déjà préparées`),
			missing: (n: number) => (n <= 1 ? `${n} pas encore préparée` : `${n} pas encore préparées`),
			changed: (n: number) =>
				n <= 1 ? `${n} corrigée depuis sa préparation` : `${n} corrigées depuis leur préparation`,
			chunks: (n: number) => (n === 1 ? '1 passage à envoyer' : `${n} passages à envoyer`),
			chunksLocal: (n: number) => (n === 1 ? '1 passage à préparer' : `${n} passages à préparer`),
			chars: (n: string) => `${n} caractères`,
			tokens: (n: string) => `environ ${n} jetons`,
			cost: (usd: string) => `environ ${usd}`,
			under: (usd: string) => `moins de ${usd}`,
			noPrice: 'Le prix de ce modèle n’est pas connu.',
			estimateNote:
				'Une estimation : le fournisseur compte les jetons à sa façon. Ce qu’il facture est noté au fil de la préparation.',
			localNote:
				'Sur cet ordinateur : rien n’est envoyé et rien n’est facturé. Cela peut prendre un moment.',
			skipped: (n: number) =>
				n === 1
					? '1 passage presque sans lettres (un numéro de page, un tampon) est laissé de côté.'
					: `${n} passages presque sans lettres (un numéro de page, un tampon) sont laissés de côté.`,
			nothingRead: 'Rien n’a encore été lu dans ce projet à préparer.',
			prepare: 'Préparer le texte',
			update: 'Mettre à jour',
			resume: 'Reprendre',
			ready: (when: string) =>
				`Tout ce qui est lu est préparé. Dernière préparation terminée le ${when}.`,
			readyNever: 'Tout ce qui est lu est préparé.',
			running: (done: number, total: number) =>
				`Préparation : ${done} ${done <= 1 ? 'passage' : 'passages'} sur ${total}…`,
			pause: 'Pause',
			cancel: 'Annuler',
			runs: 'Préparations',
			state: {
				running: 'En cours',
				paused: 'En pause',
				cancelled: 'Annulée',
				interrupted: 'Interrompue',
				failed: 'Échouée',
				done: 'Terminée'
			},
			run: (chunks: number, tokens: string) =>
				`${chunks === 1 ? '1 passage' : `${chunks} passages`}, ${tokens} jetons facturés`,
			spent: (usd: string) => `Noté pour ce projet jusqu’ici, questions comprises : ${usd}.`,
			queries: (n: number) => (n === 1 ? '1 question posée' : `${n} questions posées`),
			kept: 'Gardé sur cet ordinateur',
			keptLine: (chunks: number, size: string) =>
				`${chunks === 1 ? '1 passage' : `${chunks} passages`}, ${size}`,
			inUse: 'Utilisé',
			remove: 'Supprimer',
			removed: 'Supprimé. Préparer à nouveau le texte avec ce modèle l’enverrait à nouveau.',
			lostNote:
				'Ces nombres sont gardés dans le dossier de données de Kalamu. Supprimés ou perdus, ils ne coûtent que ce que coûte une nouvelle préparation du texte : vos résultats et vos corrections ne sont pas touchés.',
			size: (bytes: number) =>
				bytes >= 1e9
					? `${(bytes / 1e9).toFixed(1).replace('.', ',')} Go`
					: bytes >= 1e6
						? `${(bytes / 1e6).toFixed(1).replace('.', ',')} Mo`
						: `${Math.max(1, Math.round(bytes / 1e3))} ko`
		},
		map: {
			title: 'Carte',
			lede: 'Chaque document en un point, placé selon son texte tel que le modèle le voit : des documents proches ont un vocabulaire et un sujet semblables. Les positions sont approximatives et les axes ne veulent rien dire. Le point d’un long document est la moyenne de tout ce qu’il contient.',
			made: (model: string, when: string) =>
				`Faite avec ${model}, à partir du texte préparé le ${when}.`,
			madeNever: (model: string) => `Faite avec ${model}.`,
			shown: (share: string) =>
				`Ses deux directions montrent environ ${share} des différences entre les documents ; la liste des documents proches, à côté, les prend toutes en compte.`,
			placed: (placed: number, documents: number) =>
				`${placed} ${documents === 1 ? 'document sur 1 placé' : `documents sur ${documents} placés`}.`,
			unread: (n: number) => `${n} sans rien de lu pour l’instant.`,
			notPrepared: (n: number) =>
				n <= 1
					? `${n} pas encore préparé pour ce modèle.`
					: `${n} pas encore préparés pour ce modèle.`,
			changed: (n: number) =>
				n <= 1 ? `${n} corrigé depuis sa préparation.` : `${n} corrigés depuis leur préparation.`,
			withoutPreference: (n: number) =>
				`${n} avec plusieurs lectures et aucune préférée : la première lecture est placée.`,
			tooFew: (placed: number) =>
				`Une carte demande au moins cinq documents placés, et ${placed === 0 ? 'aucun ne l’est' : placed === 1 ? 'un seul l’est' : `seulement ${placed} le sont`}. Préparez davantage le texte du projet, ou ajoutez des documents.`,
			noModel:
				'La carte se fait à partir du texte préparé pour la recherche par le sens. Choisissez un modèle et préparez le texte dans Recherche, sous Sens.',
			openSetup: 'Ouvrir la recherche par le sens',
			groupBy: 'Regrouper par',
			groups: { collection: 'Collection', tag: 'Étiquette' },
			inNone: 'Dans aucune',
			others: 'Autres',
			legend: 'Légende',
			zoomIn: 'Agrandir',
			zoomOut: 'Réduire',
			whole: 'Voir toute la carte',
			canvas:
				'Carte des documents. Les flèches passent d’un point à l’autre, Entrée ouvre le document, plus et moins agrandissent et réduisent.',
			point: (title: string, group: string) => (group ? `${title}, ${group}` : title),
			documents: 'Documents placés',
			selected: 'Sélectionné',
			nearest: 'Documents les plus proches',
			noneSelected:
				'Choisissez un point, ou un document dans la liste, pour voir les documents les plus proches.',
			noNeighbours: 'Aucun autre document n’est placé.',
			openDocument: 'Ouvrir le document',
			chunks: (n: number) => (n === 1 ? '1 passage moyenné' : `${n} passages moyennés`)
		}
	},
	queue: {
		title: 'À vérifier',
		lede: 'Les pages et les réponses de ces documents qui demandent votre attention, chacune avec son motif. La liste est tirée de ce que Kalamu conserve déjà : rien n’est envoyé à un modèle. Vous seul marquez une page comme relue ; l’accord des modèles ne vaut pas relecture.',
		scope: 'Documents',
		wholeProject: 'Tout le projet',
		selection: (n: number) =>
			n === 1 ? 'Le document sélectionné' : `Les ${n} documents sélectionnés`,
		checkSelection: 'Ce qu’il faut vérifier',
		loading: 'Recherche de ce qui est à vérifier…',
		coverage: {
			documents: (read: number, total: number) =>
				`${read} ${read <= 1 ? 'document lu' : 'documents lus'} sur ${total}`,
			pieces: (processed: number, pieces: number) =>
				`${processed} ${processed <= 1 ? 'page ou partie lue' : 'pages ou parties lues'} sur ${pieces}`,
			unprocessed: (n: number) =>
				n <= 1 ? `${n} en échec ou pas encore lue` : `${n} en échec ou pas encore lues`,
			reviewed: (reviewed: number, processed: number) =>
				`${reviewed} ${reviewed <= 1 ? 'relue' : 'relues'} sur ${processed}`,
			flagged: (flagged: number, unresolved: number) =>
				`${flagged} ${flagged <= 1 ? 'signalée' : 'signalées'}, ${unresolved} encore en suspens`
		},
		coverageHint:
			'Compté sur tous les résultats lus ci-dessous, quel que soit l’affichage. Seules les pages relues sont vérifiées ; les pages signalées ne sont pas un échantillon de l’ensemble.',
		results: 'Résultats lus',
		resultsHint:
			'Là où vous avez retenu un résultat pour un document, seul celui-ci est lu. Ailleurs, chaque résultat est lu et listé ici : écartez ceux que vous ne voulez pas vérifier. Le projet garde ce que vous écartez pour cette liste, et les pages sont tirées au hasard sans eux. Un document lu par plusieurs modèles reste un seul document.',
		preferred: (n: number) =>
			n === 1
				? '1 document lu à travers son résultat retenu'
				: `${n} documents lus à travers leur résultat retenu`,
		resultChoice: (label: string, job: string, documents: number) =>
			`${label}, ${job} (${documents === 1 ? '1 document' : `${documents} documents`})`,
		show: 'Afficher',
		reason: {
			failed: 'En échec',
			not_read: 'Non lu',
			truncated: 'Tronqué',
			disagrees: 'Les modèles divergent',
			stale: 'Source modifiée',
			not_reviewed: 'Non relu'
		},
		showResolved: 'Inclure les pages relues',
		processing: 'En échec ou non lu',
		processingHint:
			'Rien n’a été lu ici, il n’y a donc encore rien à vérifier : relancez les pages en échec sur la page du traitement, ou lancez le traitement.',
		answers: 'Réponses à vérifier',
		none: 'Rien ne demande votre attention pour les motifs affichés.',
		empty:
			'Rien n’a encore été lu ici. Une fois ces documents lus par un traitement, cette liste montre les pages en échec ou tronquées, celles que deux modèles lisent différemment, et celles qui ne sont pas encore relues.',
		detail: {
			failed: (error: string | null) => (error ? `En échec : ${error}` : 'En échec'),
			notRead: 'Pas encore lu',
			neverStarted: 'Pas encore lancé',
			truncated: 'Arrêté à la longueur maximale du modèle : la fin manque peut-être',
			truncatedFilter: 'Arrêté par le filtre du fournisseur : la fin manque peut-être',
			truncatedOther: 'Arrêté avant la fin par le fournisseur : la fin manque peut-être',
			truncatedRepetition: 'Arrêté parce qu’il se répétait : rien de la réponse n’a été gardé',
			disagreesWords: (labels: string, words: number) =>
				`Lit autrement que ${labels} : ${words <= 1 ? `${words} mot` : `${words} mots`}`,
			disagreesFields: (labels: string, fields: string) =>
				`Répond autrement que ${labels} : ${fields}`,
			stale: 'A lu un texte corrigé depuis',
			gone: 'A lu un texte dont le traitement a été supprimé depuis',
			unitChanged: 'A lu une pièce dont les pages ont changé depuis',
			unitGone: 'A lu une pièce supprimée depuis',
			notReviewed: 'Pas encore relu'
		},
		wholeResult: 'Le résultat entier',
		preferredBadge: 'Retenu',
		reviewedBadge: 'Relu',
		answered: (when: string) => `Réponse du ${when}`,
		answeredHint:
			'La date d’enregistrement de la réponse. Une nouvelle réponse est à relire de nouveau.',
		open: (document: string, place: string) => `Ouvrir ${document}, ${place}, en relecture`,
		more: (n: number) => `Afficher ${n} de plus`,
		export: 'Exporter la liste',
		exported: 'La liste a été enregistrée en JSON, avec un tableur Excel et un CSV à côté.',
		fileName: (project: string) => `${project} liste à vérifier`,
		sample: {
			title: 'Tirées au hasard',
			hint: 'Des pages tirées au hasard parmi celles que rien ne signale, pour voir comment se lit le reste de ces documents. Les pages signalées ont été retenues pour un problème : ce que vous y trouvez ne dit rien de l’ensemble.',
			size: 'Pages',
			draw: 'Tirer au hasard',
			drawAgain: 'Tirer de nouveau',
			drawAgainHint:
				'Un nouveau numéro de tirage, donc d’autres pages. Les pages tirées jusqu’ici ne seront plus marquées.',
			remove: 'Retirer le tirage',
			summary: (drawn: number, candidates: number) =>
				`${drawn} sur ${candidates === 1 ? '1 page' : `${candidates} pages`} que rien ne signale`,
			seed: (seed: number) => `Tirage n° ${seed}`,
			seedHint:
				'Le même numéro tire les mêmes pages dans les mêmes documents : notez-le pour citer ce tirage.',
			drawnOn: (when: string) => `tiré le ${when}`,
			reviewed: (reviewed: number, drawn: number) =>
				`${reviewed} ${reviewed <= 1 ? 'relue' : 'relues'} sur ${drawn}`,
			none: 'Aucune page ici n’est à la fois lue et sans signalement : il n’y a rien à tirer.',
			badge: 'Tirée au hasard',
			seedField: 'Numéro de tirage',
			seedFieldHint:
				'Laissez vide pour un nouveau tirage, ou tapez le numéro d’un tirage, lu dans une liste exportée ou un article, pour retrouver les mêmes pages.',
			seedInvalid: 'Un numéro de tirage a six chiffres au plus.'
		},
		keep: {
			action: 'Mettre de côté',
			label: (document: string, place: string) => `Mettre de côté ${document}, ${place}`,
			note: 'Note',
			notePlaceholder: 'Pourquoi, et quoi faire plus tard',
			save: 'Mettre de côté',
			cancel: 'Annuler',
			putBack: 'Remettre dans la liste',
			badge: 'Mis de côté',
			earlier: 'Mis de côté avec une réponse précédente',
			earlierHint: (note: string) =>
				`La réponse a changé depuis que vous l’avez mise de côté${note ? ` (« ${note} »)` : ''} : celle-ci est listée avec les autres.`,
			section: 'Mis de côté',
			sectionHint:
				'Ce que vous avez mis de côté pour plus tard, avec votre note. Ces éléments restent dans la liste et attendent toujours votre relecture : mettre de côté ne règle rien.'
		},
		banner: {
			position: (at: number, total: number) => `${at} sur ${total} à vérifier`,
			previous: 'Précédent à vérifier',
			next: 'Suivant à vérifier',
			back: 'Retour à la liste'
		}
	},
	projects: {
		title: 'Projets',
		lede: 'Vos documents, regroupés comme vous l’entendez, avec tout ce qui en a été lu.',
		newProject: 'Nouveau projet',
		name: 'Nom',
		description: 'Description',
		descriptionHint: 'L’objet du projet, pour vous et pour vos collègues.',
		create: 'Créer',
		cancel: 'Annuler',
		save: 'Enregistrer',
		empty:
			'Aucun projet pour l’instant. Un projet rassemble vos documents, en collections, avec chaque transcription, extraction et analyse qui en a été faite.',
		showArchived: 'Afficher les projets archivés',
		archived: 'Archivé',
		counts: (documents: number, collections: number, jobs: number) =>
			`${documents === 1 ? '1 document' : `${documents} documents`} · ${
				collections === 1 ? '1 collection' : `${collections} collections`
			} · ${jobs === 1 ? '1 traitement' : `${jobs} traitements`}`,
		updated: (date: string) => `Modifié le ${date}`,
		back: 'Projets',
		edit: 'Modifier',
		archive: 'Archiver',
		restore: 'Restaurer',
		archivedNotice:
			'Ce projet est archivé. Rien n’y a changé ; restaurez-le pour qu’il figure de nouveau dans la liste.',
		keep: 'Garder sur cet ordinateur',
		lift: 'Lever le verrou',
		keptBadge: 'Sur cet ordinateur seulement',
		keptNotice: (date: string) =>
			`Gardé sur cet ordinateur depuis le ${date}. Ses documents ne sont lus que par des moteurs sur cet ordinateur : Tesseract, Whisper, les modèles de vision et d’analyse que Kalamu télécharge, et un serveur à vous à une adresse de cet ordinateur. Nouveau traitement, les chaînes de traitement, les propositions du dictionnaire, la relecture et la recherche par le sens ne proposent rien d’autre, et Kalamu refuse tout autre moteur.`,
		liftConfirm: (name: string) =>
			`Lever le verrou de « ${name} » ? Ses documents pourraient alors être envoyés au service d’une entreprise ou à un serveur du réseau, par vous ou par quiconque utilise cet ordinateur, dès qu’un modèle y est choisi. Ce qui a été lu sur cet ordinateur reste tel quel. Vous pouvez le garder de nouveau sur cet ordinateur à tout moment.`,
		keptChoices:
			'Ce projet est gardé sur cet ordinateur : seuls les moteurs sur cet ordinateur sont proposés.',
		keptChoicesOf: (name: string) =>
			`Le projet « ${name} » est gardé sur cet ordinateur : seuls les moteurs sur cet ordinateur sont proposés.`,
		keptNone:
			'Aucun moteur sur cet ordinateur ne peut le faire, et les documents du projet ne sont envoyés nulle part ailleurs. Un serveur à vous à une adresse de cet ordinateur le pourra peut-être : ajoutez-le dans Paramètres › Autres serveurs.',
		keptRestNone:
			'Le modèle de l’échantillon n’est pas sur cet ordinateur : lire la suite avec lui n’est donc pas proposé.',
		keptSteps: (name: string) =>
			`Le projet « ${name} » est gardé sur cet ordinateur, et une étape de cette chaîne de traitement envoie à un modèle hors de cet ordinateur. Pour la lancer sur les documents de ce projet, modifiez la chaîne afin que chaque étape utilise un moteur sur cet ordinateur.`,
		delete: 'Supprimer le projet',
		deleteConfirm: (name: string, copied: number) =>
			copied === 0
				? `Supprimer le projet « ${name} » ? Ses collections et ses documents sont retirés de Kalamu. Les fichiers sur votre ordinateur sont conservés, et les traitements et leurs résultats restent dans Traitements.`
				: `Supprimer le projet « ${name} » ? Ses collections et ses documents sont retirés de Kalamu, avec ${copied === 1 ? 'le fichier original que Kalamu a copié' : `les ${copied} fichiers originaux que Kalamu a copiés`} dans son dossier de données à l’ouverture du fichier de projet. Vos propres fichiers ailleurs sont conservés, et les traitements et leurs résultats restent dans Traitements, où ${copied === 1 ? 'ce fichier apparaîtra comme manquant' : 'ces fichiers apparaîtront comme manquants'}.`,
		allDocuments: 'Tous les documents',
		collections: 'Collections',
		newCollection: 'Nouvelle collection',
		collectionName: 'Nom de la collection',
		renameCollection: 'Renommer',
		deleteCollection: 'Supprimer la collection',
		deleteCollectionConfirm: (name: string) =>
			`Supprimer la collection « ${name} » ? Ses documents restent dans le projet.`,
		activity: 'Activité',
		activityLede:
			'Les traitements qui ont lu les documents de ce projet, du plus récent au plus ancien.',
		noActivity:
			'Aucun traitement n’a encore lu ces documents. Sélectionnez des documents et choisissez « Nouveau traitement avec ceux-ci ».',
		activityFilters: 'Filtrer les traitements',
		filterBy: {
			task: 'Tâche',
			status: 'État',
			model: 'Modèle',
			workflow: 'Chaîne',
			period: 'Lancé'
		},
		anyTask: 'Toute tâche',
		anyStatus: 'Tout état',
		anyModel: 'Tout modèle',
		anyWorkflow: 'Dans une chaîne ou non',
		period: {
			any: 'Toute période',
			week: '7 derniers jours',
			month: '30 derniers jours',
			year: 'Dernière année'
		},
		clearFilters: 'Tout afficher',
		noActivityMatch: 'Aucun traitement ne correspond à ces filtres.',
		activityShown: (shown: number, total: number) =>
			shown === total
				? total === 1
					? '1 traitement'
					: `${total} traitements`
				: `${shown} ${shown <= 1 ? 'traitement' : 'traitements'} sur ${total}`,
		activityCost: (cost: string) => `${cost} dépensés`,
		activityUnpriced: (n: number) => `${n} sans prix (hors ligne ou pas encore de réponse)`,
		addFiles: 'Ajouter des fichiers',
		addFolder: 'Ajouter un dossier',
		addedFiles: (n: number) => (n === 1 ? '1 document ajouté' : `${n} documents ajoutés`),
		dropHere: 'Déposez-les ici pour les ajouter au projet',
		removedFromCollection: (n: number, collection: string) =>
			`${n === 1 ? '1 document retiré' : `${n} documents retirés`} de « ${collection} »`,
		notReadable: (n: number) =>
			n === 1
				? '1 fichier n’a pas pu être lu et a été laissé de côté.'
				: `${n} fichiers n’ont pas pu être lus et ont été laissés de côté.`,
		attachJob: 'Ajouter un traitement existant',
		noDocuments:
			'Pas encore de documents ici. Ajoutez des fichiers, ou un traitement lancé auparavant : ses résultats l’accompagnent, sans être payés une seconde fois.',
		/** In a project with no documents yet, in place of the table: what to do first. */
		start: {
			title: 'Commencez par ajouter vos documents',
			first: (files: string, folder: string, job: string) =>
				`Choisissez « ${files} » ou « ${folder} » pour les sources que vous voulez lire. Vous avez déjà lancé un traitement sur ces sources ? « ${job} » en reprend les résultats, sans rien payer une seconde fois.`,
			rest: 'Rien d’autre n’est à remplir. Les autres sections se remplissent d’elles-mêmes à mesure que des traitements lisent vos documents : la recherche, la carte, ce qui est à vérifier, le dictionnaire et l’activité.',
			/** Above a project's search while nothing in it has been read. */
			nothingToSearch:
				'Rien n’a encore été lu dans ce projet. Une fois ses documents lus par un traitement, leur texte pourra être cherché ici, par les mots ou par le sens.'
		},
		search: 'Chercher un document',
		noMatch: 'Aucun document ne correspond.',
		sortBy: 'Trier par',
		sortTitle: 'Titre',
		sortAdded: 'Date d’ajout',
		sortRun: 'Dernière lecture',
		columnTitle: 'Document',
		columnKind: 'Type',
		columnCollections: 'Collections et étiquettes',
		anyTag: 'Toute étiquette',
		tagFilter: 'Étiquette',
		tagCount: (tag: string, n: number) => `${tag} (${n})`,
		addTag: 'Ajouter une étiquette',
		addTagHint: 'Une nouvelle étiquette, ou une déjà utilisée',
		tagButton: 'Étiqueter',
		removeTag: 'Retirer une étiquette…',
		removeTagFrom: (tag: string) => `Retirer l’étiquette ${tag}`,
		renameTag: 'Renommer l’étiquette',
		renameTagTo: (tag: string) => `Nouveau nom pour « ${tag} »`,
		tagRenamed: (n: number) =>
			n <= 1 ? `Renommée sur ${n} document.` : `Renommée sur ${n} documents.`,
		describe: {
			title: 'Description archivistique et de terrain',
			lede: 'Provenance archivistique et contexte d’enquête, rédigés par vous et jamais modifiés par un modèle. Un champ laissé vide reprend celui du projet.',
			projectTitle: 'Commune à ses documents',
			projectLede:
				'Les éléments de description que partagent tous les documents, comme le dépôt, le fonds ou le lieu d’enquête. La valeur propre à un document les remplace.',
			archivalGroup: 'Description archivistique',
			fieldworkGroup: 'Contexte de terrain et d’entretien',
			fields: {
				repository: 'Dépôt',
				fonds: 'Fonds ou collection',
				series: 'Série',
				file: 'Carton ou dossier',
				shelfmark: 'Cote',
				creator: 'Auteur ou producteur',
				date: 'Date',
				url: 'Adresse web',
				citation: 'Référence à citer',
				rights: 'Droits',
				interlocutor: 'Interlocuteur (ou pseudonyme)',
				interlocutor_role: 'Position sociale ou rôle',
				site: 'Lieu d’enquête',
				setting: 'Cadre et conditions',
				interview_languages: 'Langues parlées',
				interpreter: 'Interprète',
				consent: 'Consentement et accès',
				interview_number: 'Numéro d’entretien'
			},
			fromProject: 'Repris du projet',
			save: 'Enregistrer la description',
			saved: 'Description enregistrée.',
			export: 'Exporter les descriptions',
			exported:
				'Les descriptions ont été enregistrées en JSON, avec un tableur Excel et un CSV à côté.'
		},
		profiles: {
			title: 'Exporter les descriptions',
			fileName: (project: string) => `Descriptions ${project}`,
			lede: 'L’export propre à Kalamu donne chaque élément de chaque description en indiquant d’où il vient. Un profil écrit les colonnes que vous choisissez, dans votre ordre et sous vos intitulés, pour un tableur ou l’import d’un autre outil. Il sert à tous les projets et ne garde aucune valeur de celui-ci.',
			columns: 'Colonnes',
			kalamu: 'Tous les éléments, en indiquant d’où ils viennent',
			newProfile: 'Nouveau profil',
			starters: {
				every: 'À partir de toutes les colonnes',
				dublin_core: 'À partir des termes Dublin Core'
			},
			import: 'Importer un profil…',
			imported: (name: string) => `Profil « ${name} » importé.`,
			edit: 'Modifier',
			duplicate: 'Dupliquer',
			copyName: (name: string) => `${name} (copie)`,
			share: 'Partager…',
			shareFixed:
				'Inclure les textes fixes ? Ils peuvent être propres à ce projet. Sans eux, les colonnes restent et leurs textes sont laissés vides.',
			shared: 'Le profil a été enregistré dans un fichier qu’un autre Kalamu peut importer.',
			delete: 'Supprimer',
			deleteConfirm: (name: string) =>
				`Supprimer le profil « ${name} » ? Les fichiers déjà exportés restent tels quels.`,
			name: 'Nom',
			heading: 'Intitulé',
			value: 'Valeur',
			fixedText: 'Texte de chaque ligne',
			groups: {
				document: 'Le document',
				parts: 'Sa description',
				from: 'D’où vient chaque élément',
				result: 'Son résultat pour une tâche',
				other: 'Autre'
			},
			tasks: {
				text_extraction: 'Extraction du texte',
				text_correction: 'Correction du texte',
				translation: 'Traduction',
				audio_transcription: 'Transcription',
				analysis: 'Analyse',
				contents: 'Table des matières'
			},
			resultValues: {
				status: (task: string) => `${task} : où en est la relecture`,
				model: (task: string) => `${task} : modèle`,
				text: (task: string) => `${task} : texte, avec les corrections`
			},
			answer: 'Analyse : une réponse',
			labelled: 'Analyse : une réponse, avec les libellés du dictionnaire',
			answerKey: 'Champ',
			resultHint:
				'Une colonne de résultat lit le résultat préféré du document pour la tâche, ou le seul qu’il a. S’il en a plusieurs et qu’aucun n’est préféré, la cellule reste vide : choisissez-en un sur la page du document. Avec les libellés du dictionnaire, chaque nom rassemblé dans une entrée est écrit sous son libellé, et un nom qu’aucune entrée ne rassemble tel que le modèle l’a donné.',
			values: {
				document_id: 'Identifiant du document',
				title: 'Titre',
				file_name: 'Nom du fichier',
				path: 'Chemin',
				project: 'Nom du projet',
				collections: 'Collections',
				tags: 'Étiquettes',
				fixed: 'Un texte fixe'
			},
			fromPart: (part: string) => `${part} : d’où il vient`,
			moveUp: (n: number) => `Monter la colonne ${n}`,
			moveDown: (n: number) => `Descendre la colonne ${n}`,
			remove: (n: number) => `Retirer la colonne ${n}`,
			addColumn: 'Ajouter une colonne',
			separator: 'Entre les éléments d’une liste',
			separatorHint: 'Dans une cellule CSV ; le JSON garde les listes telles quelles.',
			missing: 'Texte d’une cellule vide',
			missingHint: 'Rien si le champ reste vide ; le JSON écrit null.',
			joinLines: 'Remplacer les retours à la ligne d’une valeur par une espace',
			problems: {
				no_name: 'Donnez un nom au profil.',
				no_columns: 'Ajoutez au moins une colonne.',
				unnamed: (column: number) => `La colonne ${column} a besoin d’un intitulé.`,
				bad_heading: (column: number) =>
					`L’intitulé de la colonne ${column} doit tenir sur une ligne.`,
				duplicate: (column: number, first: number) =>
					`La colonne ${column} a le même intitulé que la colonne ${first} ; les majuscules ne les distinguent pas.`,
				bad_separator: 'Le séparateur de liste ne peut être vide ni contenir de retour à la ligne.',
				bad_value: (column: number) =>
					`La colonne ${column} demande ce que Kalamu ne peut pas donner : le texte d’une tâche qui en écrit un, ou une réponse désignée par son champ.`
			},
			save: 'Enregistrer le profil',
			saved: 'Profil enregistré.',
			cancel: 'Annuler',
			export: 'Exporter…',
			close: 'Fermer'
		},
		columnResults: 'Résultats',
		columnDate: 'Ajouté',
		selectAll: 'Sélectionner tous les documents affichés',
		select: (title: string) => `Sélectionner ${title}`,
		selected: (n: number) => (n <= 1 ? `${n} sélectionné` : `${n} sélectionnés`),
		clearSelection: 'Désélectionner',
		addTo: 'Ajouter à une collection…',
		removeFromCollection: 'Retirer de cette collection',
		newJobWith: 'Nouveau traitement avec ceux-ci',
		workflowWith: 'Exécuter une chaîne',
		removeDocuments: 'Retirer du projet',
		removeDocumentsConfirm: (n: number) =>
			`Retirer ${n === 1 ? 'ce document' : `ces ${n} documents`} du projet ? Les fichiers, les traitements qui les ont lus et leurs résultats sont conservés.`,
		missing: 'Fichier introuvable',
		missingHint:
			'Le fichier n’est pas là où il a été ajouté, ou ce projet vient d’un autre ordinateur sans ses fichiers. Ses résultats sont conservés ; remettez le fichier en place, ou retrouvez-le avec Retrouver les fichiers… sur la page du projet, pour le relire.',
		sameContent: (n: number) =>
			n === 1 ? 'Même contenu qu’un autre' : `Même contenu que ${n} autres`,
		noResults: 'Pas encore lu',
		kind: {
			pdf: 'PDF',
			image: 'Image',
			audio: 'Enregistrement',
			video: 'Vidéo',
			text: 'Texte',
			youtube: 'YouTube'
		},
		taskResults: (task: string, n: number, reviewed: number, preferred: boolean) =>
			`${task} : ${n === 1 ? '1 résultat' : `${n} résultats`}${reviewed > 0 ? `, ${reviewed} relu${reviewed > 1 ? 's' : ''}` : ''}${preferred ? (n === 1 ? ', retenu' : ', dont un retenu') : ''}`,
		resultCount: (n: number) => (n === 1 ? '1 résultat' : `${n} résultats`),
		reviewedMark: (n: number) => (n === 1 ? '1 relu' : `${n} relus`),
		preferredMark: 'Retenu : le résultat sur lequel s’appuyer pour ce document',
		fromProject: (name: string) =>
			`Lancé depuis le projet « ${name} » : les fichiers du traitement deviennent ses documents, et ses résultats les leurs.`,
		linkFailed: (name: string) =>
			`Le traitement a démarré, mais n’a pas pu être ajouté au projet « ${name} ». Ajoutez-le depuis le projet avec « Ajouter un traitement existant ».`,
		attach: {
			title: 'Ajouter un traitement existant',
			lede: 'Ses résultats rejoignent les documents dont ils ont été tirés. Rien n’est envoyé de nouveau.',
			job: 'Traitement',
			chooseJob: 'Choisir un traitement',
			file: 'Fichier',
			document: 'Document',
			newDocument: 'Un nouveau document',
			skip: 'Laisser de côté',
			proposed: (title: string) => `${title} (le même fichier)`,
			sameContent: (title: string) => `${title} (même contenu, autre fichier)`,
			already: (title: string) => `${title} (déjà ajouté)`,
			sameContentHint:
				'Des fichiers au contenu identique peuvent être des copies d’une même pièce, ou deux pièces qui se trouvent identiques. Choisissez pour chacun.',
			confirm: 'Ajouter',
			attached: (n: number) =>
				n === 1 ? '1 fichier ajouté au projet' : `${n} fichiers ajoutés au projet`
		},
		document: {
			back: (project: string) => project,
			source: 'Original',
			reveal: 'Afficher dans le dossier',
			collections: 'Collections',
			notInCollection: 'Dans aucune collection.',
			tags: 'Étiquettes',
			noTags:
				'Pas encore d’étiquette. Les étiquettes sont vos propres mots-clés, pour retrouver des documents d’une collection à l’autre.',
			rename: 'Renommer',
			title: 'Titre',
			results: 'Résultats',
			noResults: 'Rien n’a encore été lu dans ce document.',
			job: 'Traitement',
			setup: 'Modèle',
			progress: 'Lu',
			reviewed: 'Relu',
			cost: 'Coût',
			preferred: 'Retenu',
			prefer: 'Retenir',
			preferHint:
				'Le résultat sur lequel vous vous appuyez pour cette tâche. Un traitement plus récent ne le remplace jamais.',
			open: 'Relire',
			openJob: 'Page du traitement',
			detach: 'Détacher',
			detachConfirm:
				'Détacher ce résultat du document ? Le traitement et ses résultats sont conservés.',
			pieces: (finished: number, total: number, failed: number) =>
				`${finished} sur ${total}${failed > 0 ? `, ${failed} en échec` : ''}`,
			reviewedCount: (reviewed: number, total: number, corrected: number) =>
				`${reviewed} sur ${total}${corrected > 0 ? `, ${corrected} corrigé${corrected > 1 ? 's' : ''}` : ''}`,
			sameContentTitle: 'Même contenu',
			sameContentLede:
				'Ces documents ont exactement le même contenu. S’il s’agit d’une même pièce, fusionnez-les : leurs résultats et leurs collections sont réunis, et rien n’est relu.',
			merge: 'Fusionner dans celui-ci',
			mergeConfirm: (other: string) =>
				`Fusionner « ${other} » dans ce document ? Ses résultats et ses collections sont transférés ici, et il est retiré.`
		}
	},
	newJob: {
		startOver: 'Recommencer',
		startOverHint: 'Vider le formulaire : fichiers, modèles et réglages',
		then: {
			title: 'Ensuite (facultatif)',
			hint: 'Une fois le texte lu, Kalamu peut l’analyser pour vous : les personnes et les lieux qu’il nomme, un résumé, sa tonalité.',
			analyse: 'Analyser le texte',
			nothing: 'Rien de plus',
			check: 'Me laisser d’abord vérifier le texte',
			checkHint:
				'Recommandé. Corrigez ce que le modèle a mal lu ; l’analyse lit ensuite votre texte corrigé.',
			whatHappens: (analysis: string, model: string) =>
				`Une fois le texte lu, ${model} l’analyse (${analysis}) aussitôt. Son coût dépend du texte : il n’est connu qu’une fois le texte lu.`,
			whatHappensChecked: (analysis: string, model: string) =>
				`Une fois le texte lu, vérifiez-le en relecture, puis cliquez sur Continuer : ${model} l’analyse (${analysis}). Rien n’est envoyé pour l’analyse avant que vous le fassiez. Son coût dépend du texte.`,
			workflowName: (task: string, analysis: string) => `${task}, puis ${analysis}`
		},
		title: 'Nouveau traitement',
		lede: 'Choisissez les fichiers, un modèle et un prompt. Le coût est estimé avant tout envoi.',
		taskLabel: 'Que voulez-vous faire ?',
		filesTitle: 'Fichiers',
		addFiles: 'Ajouter des fichiers',
		addFolder: 'Ajouter un dossier',
		dropHint: 'Ou déposez des fichiers et des dossiers n’importe où dans cette fenêtre.',
		dropHere: 'Déposez-les ici pour les ajouter au traitement',
		setAside: {
			files: (names: string, task: string, n: number) =>
				n === 1
					? `Non ajouté : ${names}. ${task} ne lit pas ce type de fichier.`
					: `Non ajoutés : ${names}. ${task} ne lit pas ces types de fichiers.`,
			folders: (names: string, task: string) =>
				`Rien n’a été ajouté depuis ${names} : aucun fichier que ${task} sait lire.`,
			kinds:
				'Kalamu lit les PDF, les images (JPEG, PNG, TIFF, WebP, HEIC), les enregistrements, les fichiers vidéo et les textes (TXT, Markdown, Word, CSV).',
			youtube:
				'Ici, les vidéos s’ajoutent par leur lien YouTube. Les enregistrements et fichiers vidéo de cet ordinateur se lisent avec « Transcrire un enregistrement ».',
			instead: (task: string) => `Plutôt : ${task}`,
			insteadHint: 'Change de tâche et y ajoute ces fichiers',
			dismiss: 'Fermer ce message'
		},
		noFiles: 'Pas encore de fichiers.',
		remove: 'Retirer',
		pages: (n: number) => (n === 1 ? '1 page' : `${n} pages`),
		hoursMinutes: (h: number, min: string) => `${h} h ${min} min`,
		minutes: (min: number) => `${min} min`,
		seconds: (s: number) => `${s} s`,
		evenOut: 'Égaliser le volume',
		frozenText: 'texte corrigé, dans son état actuel',
		itemPages: 'les pages d’une pièce, dans leur état actuel',
		splitSpreads: 'Scinder les doubles pages',
		languageTitle: 'Langue',
		languageAuto: 'Détecter automatiquement',
		languagePick: 'Choisir les langues',
		analysisLanguageTitle: 'Langue des réponses',
		analysisLanguageAuto: 'Celle du document',
		analysisLanguageHint:
			'Choisissez une langue pour que les résumés, les sujets et les justifications y soient rédigés, quelle que soit la langue du document. Les noms restent écrits comme dans le document.',
		contentsLanguageHint:
			'Choisissez une langue pour que le résumé de chaque entrée y soit rédigé, quelle que soit la langue des pages. Les titres et les noms restent tels qu’imprimés.',
		translationLanguageTitle: 'Traduire en',
		translationLanguageHint:
			'Le texte est traduit dans cette langue, quelle que soit sa langue d’origine. Les noms de personnes, de lieux et d’organisations restent écrits comme dans le texte.',
		languageHint:
			'Préciser la langue aide pour les documents courts ou bruités. Choisissez-en plusieurs pour les documents ou enregistrements qui mêlent les langues.',
		addLanguage: 'Ajouter une langue…',
		findLanguage: 'Tapez pour chercher une langue',
		findModel: 'Tapez pour chercher un modèle',
		findModelPlaceholder: 'Chercher par nom ou fournisseur',
		noModelFound: 'Aucun modèle ne correspond à ce que vous avez tapé.',
		favouriteLanguages: 'Favorites',
		allLanguages: 'Toutes les langues',
		noLanguageFound: 'Aucune langue de ce nom.',
		addFavourite: (language: string) => `Ajouter « ${language} » aux favorites`,
		removeFavourite: (language: string) => `Retirer « ${language} » des favorites`,
		favouritesHint:
			'Marquez d’une étoile les langues que vous utilisez le plus pour les trouver en premier.',
		languagesNarrowed: (models: string) =>
			`Seules les langues que ${models} prend en charge sont proposées.`,
		languageUnsupported: (language: string, models: string) =>
			`${models} ne prend pas en charge la langue « ${language} » : retirez-la ou choisissez un autre modèle.`,
		languageOneOnly: (models: string) =>
			`Une seule langue est transmise à ${models} : si vous en choisissez plusieurs, la langue est détectée.`,
		languageNotWithTimes: (models: string) =>
			`La langue n’est transmise à ${models} que s’il n’identifie pas les locuteurs et n’horodate pas les lignes ; dans les deux cas, la langue est détectée.`,
		languageNeedsTwoLetters: (language: string, models: string) =>
			`On ne peut indiquer à ${models} que des langues ayant un code à deux lettres : « ${language} » ne lui est donc pas transmise, et le modèle la détecte.`,
		languageNotDetected: (models: string) =>
			`${models} ne détecte pas la langue : choisissez les langues des documents.`,
		languageDataMissing: (languages: string) =>
			`Données de langue pas encore sur cet ordinateur : ${languages}. Téléchargez-les une fois dans Paramètres, puis lancez le traitement.`,
		languageIgnoredAll: (models: string) =>
			`${models} reconnaît la langue de lui-même : il n’y a rien à choisir.`,
		languageIgnoredSome: (models: string) =>
			`${models} reconnaît la langue de lui-même ; votre choix s’applique aux autres modèles.`,
		setupsTitle: 'Quel modèle doit faire le travail ?',
		setupsHint: 'Ajoutez un second modèle pour comparer leurs résultats côte à côte.',
		provider: 'Fournisseur',
		model: 'Modèle',
		prompt: 'Prompt',
		promptStep: {
			title: {
				prompt: 'Quel prompt le modèle doit-il suivre ?',
				analysis: 'Quelle analyse le modèle doit-il faire ?',
				contents: 'De quel type de document s’agit-il ?'
			},
			none: (models: string, n: number) =>
				n === 1
					? `${models} ne prend pas de prompt : il travaille à sa façon, il n’y a donc rien à choisir ici.`
					: `${models} ne prennent pas de prompt : ils travaillent à leur façon, il n’y a donc rien à choisir ici.`,
			some: (models: string, n: number) =>
				n === 1
					? `${models} ne prend pas de prompt : ce choix vaut pour les autres modèles.`
					: `${models} ne prennent pas de prompt : ce choix vaut pour les autres modèles.`,
			shared: 'Tous les modèles comparés reçoivent les mêmes consignes.',
			separate: 'Choisir pour chaque modèle séparément',
			together: 'Choisir une seule fois pour tous les modèles',
			questionNeeded: 'Écrivez votre question de recherche sous l’analyse choisie.',
			forSetup: (siglum: string, model: string) => `${siglum} · ${model}`,
			open: 'Lire ou modifier ces consignes dans Prompts',
			kept: 'Ce formulaire reste tel que vous l’avez laissé, fichiers compris.'
		},
		tiers: {
			listBy: 'Classer les modèles par',
			by: { provider: 'Fournisseur', tier: 'Puissance' },
			group: { top: 'Les plus puissants', balanced: 'Équilibrés', light: 'Légers' },
			one: { top: 'Le plus puissant', balanced: 'Équilibré', light: 'Léger' },
			local: 'Sur cet ordinateur',
			servers: 'Autres serveurs',
			noKey: (provider: string) => `Pas encore de clé ${provider} : ajoutez-en une dans Paramètres.`
		},
		modelLanguages: (n: number) =>
			n === 1 ? 'La seule langue qu’il prend en charge' : `Les ${n} langues qu’il prend en charge`,
		reasoning: {
			title: 'Réflexion',
			suggested: (level: string) => `${level} (suggéré)`,
			level: (level: string) =>
				({
					none: 'Aucune',
					minimal: 'Minimale',
					low: 'Faible',
					medium: 'Moyenne',
					high: 'Élevée',
					xhigh: 'Très élevée',
					max: 'Maximale'
				})[level] ?? level,
			hint: 'Plus de réflexion coûte plus cher et prend plus de temps.',
			hintFree: 'Plus de réflexion prend plus de temps.'
		},
		label: 'Libellé',
		compareAdd: 'Comparer avec un autre modèle',
		finds: 'Remplit',
		entryHas: 'Chaque entrée comporte',
		mergeTitle: 'Regrouper les pages avec',
		mergeHint:
			'Lire chaque page est le plus difficile. Regrouper les pages en entrées est plus simple : un modèle plus petit et moins cher, de n’importe quel fournisseur, s’en acquitte généralement bien.',
		mergeRow: (model: string) => `${model}, pour regrouper les pages`,
		pipelinesTitle: 'Partir d’une configuration',
		pipelineSave: 'Enregistrer comme configuration',
		pipelineName: 'Nom de la configuration',
		pipelineSaved: (name: string) =>
			`Enregistrée sous « ${name} ». Elle apparaît en haut de Nouveau traitement.`,
		pipelineApplied: (name: string) => `Réglages de « ${name} » appliqués. Ajoutez les fichiers.`,
		pipelineDelete: (name: string) => `Supprimer la configuration « ${name} »`,
		pipelineDeleteConfirm: (name: string) =>
			`Supprimer la configuration « ${name} » ? Les traitements déjà effectués avec elle sont conservés.`,
		pipelineExport: (name: string) =>
			`Exporter « ${name} » : modèles, réglages et prompts complets, pour les citer ou les partager`,
		pipelineExported: (file: string, markdown: string) =>
			`${file}.json enregistré, à importer dans Kalamu, et ${markdown}, pour une section méthodologique.`,
		pipelineImport: 'Importer une configuration',
		pipelineImported: (name: string) => `« ${name} » importée avec ses prompts.`,
		linesTitle: 'Retours à la ligne',
		together: {
			title: 'Pages par appel',
			one: 'Une page à la fois',
			one_hint: 'Recommandé. Chaque page est lue séparément.',
			several: 'Plusieurs pages ensemble',
			several_hint:
				'Le modèle voit un article en entier quand il se poursuit sur la page suivante. Moins d’appels.',
			whole: 'Le document entier',
			whole_hint: 'Autant de pages que le modèle peut en écrire en une réponse.',
			pages: 'Pages par appel',
			safety:
				'Kalamu n’envoie jamais ensemble plus de pages que le modèle ne peut en écrire en une réponse, et redécoupe la réponse en pages pour la relecture. Une page que le modèle omet, ou que sa réponse tronque, est relue seule.',
			economy: 'En mode économique, les pages sont envoyées une à une.',
			alone:
				'Les images, et les PDF dont les doubles pages sont scindées, sont lus une page à la fois.',
			noPrompt: (models: string) => `${models} lit les pages une à une.`
		},
		grouping: {
			title: 'Comment lire les images',
			separate: 'Des documents séparés',
			separate_hint: 'Chaque image est un document à part, avec ses propres fichiers de résultat.',
			one: 'Les pages d’un seul document',
			one_hint:
				'Les images sont les pages d’un même document : lues dans l’ordre ci-dessous et enregistrées en un seul résultat.',
			name: 'Nom du document',
			nameHint: 'Les fichiers de résultat portent ce nom, dans le dossier de la première page.',
			order: 'Ordre des pages',
			orderHint:
				'Rangées selon les numéros des noms de fichiers, la page 2 avant la page 10. Déplacez une page avec ses boutons, ou faites-la glisser.',
			orderHintMoved:
				'Dans l’ordre que vous avez choisi. Déplacez une page avec ses boutons, ou faites-la glisser.',
			sorting: 'Mise en ordre des pages…',
			position: (n: number) => `Page ${n}`,
			moveUp: (name: string) => `Monter ${name}`,
			moveDown: (name: string) => `Descendre ${name}`,
			missing: (from: number, to: number) =>
				from === to
					? `Aucun fichier numéroté ${from} avant celui-ci`
					: `Aucun fichier numéroté de ${from} à ${to} avant celui-ci`,
			duplicate: (n: number) => `Un autre fichier porte aussi le numéro ${n}`,
			naturalOrder: 'Revenir à l’ordre des noms',
			label: (n: number, name: string) => `Libellé de la page ${n} (${name})`,
			labelPlaceholder: 'Libellé',
			labelsHint:
				'Un libellé désigne la page dans la relecture et les fichiers de résultat à la place de son numéro : f. 12v, p. iii, pl. 4. Laissez-le vide pour garder le numéro.',
			labelsHintLibrary:
				'Les libellés de la bibliothèque sont affichés en grisé ; ils désignent les pages une fois saisis ou repris.',
			labelsAfter: (name: string) => `Numéroter les pages après ${name} à partir de son libellé`,
			labelsAfterShort: 'Numéroter les pages suivantes',
			labelsCounted: (n: number) => (n === 1 ? '1 page libellée.' : `${n} pages libellées.`),
			labelsNotCounted: (label: string) =>
				`Kalamu ne peut pas poursuivre à partir de « ${label} » : terminez le libellé par un nombre, un folio comme 12v ou un chiffre romain comme iii.`,
			libraryLabels: 'Reprendre les libellés de la bibliothèque',
			clearLabels: 'Effacer les libellés',
			labelsCleared: 'Libellés effacés.',
			formats:
				'Un PDF interrogeable n’est produit qu’à partir d’un PDF. L’ALTO et le PAGE XML, quand le modèle donne les positions, placent chaque page dans sa propre image.',
			refused: 'Une analyse lit chaque image comme un document à part.'
		},
		lines: {
			running_text: 'Texte continu',
			running_text_hint:
				'Lignes réunies en paragraphes et mots coupés en fin de ligne recomposés. Idéal pour lire et pour chercher dans le texte.',
			as_on_page: 'Comme sur la page',
			as_on_page_hint:
				'Chaque ligne conservée là où elle finit sur la page, traits d’union de fin de ligne compris. Plus facile à confronter à la numérisation, mais un mot coupé sur deux lignes se trouve moins bien par la recherche.'
		},
		linesNoPromptAll: (models: string) =>
			`${models} ne prend pas d’instructions et dispose les lignes à sa façon : il n’y a rien à choisir.`,
		linesNoPromptSome: (models: string) =>
			`${models} ne prend pas d’instructions et dispose les lignes à sa façon ; ce choix s’applique aux autres modèles.`,
		removeSetup: 'Retirer',
		noKey: (provider: string) => `Ajoutez une clé ${provider} dans Paramètres pour l’utiliser.`,
		noProvider: 'Ajoutez une clé d’API dans Paramètres pour choisir un modèle.',
		diarize: 'Identifier les locuteurs',
		noSpeakers: 'Ce modèle ne sait pas identifier les locuteurs',
		noTimestamps: 'Ce modèle ne sait pas donner l’horodatage',
		costly:
			'Très coûteux, et très probablement plus que ce que demande cette tâche : les modèles recommandés lisent l’imprimé, l’écriture manuscrite et la parole presque aussi bien pour une fraction du prix. Faites d’abord un essai sur un échantillon.',
		modelReplaced: (model: string, next: string) =>
			`${next} remplace ${model}. Cette configuration garde ${model} tant que son fournisseur le sert, pour que ses résultats restent comparables aux précédents.`,
		modelRetired: (model: string) =>
			`Son fournisseur ne sert plus ${model} : choisissez un autre modèle pour lancer le traitement.`,
		useModel: (model: string) => `Utiliser ${model}`,
		notDownloaded: 'Ce modèle hors ligne n’a pas encore été téléchargé.',
		openSettings: 'Le télécharger dans Paramètres',
		notDownloadedStart: (model: string) =>
			`${model} n’est pas encore sur cet ordinateur : téléchargez-le dans Paramètres › Modèles hors ligne, ou choisissez un autre modèle.`,
		timestamps: 'Horodatage',
		translate: 'L’écrire en anglais',
		translateHint:
			'Whisper écrit en anglais ce qui est dit, quelle que soit la langue parlée. La transcription est alors une traduction, ce que la provenance consigne.',
		vocabulary: {
			title: 'Noms et mots à orthographier',
			placeholder: 'Samory Touré\nBobo-Dioulasso\nmadrasa',
			hint: 'Personnes, lieux et termes tels que vous les écrivez, un par ligne. Le modèle les reçoit avec chaque partie de l’enregistrement et les écrit ainsi quand il les entend. Whisper, sur cet ordinateur, en prend les soixante premiers environ ; GPT Transcribe les reçoit avec l’enregistrement, sur les serveurs d’OpenAI, et Voxtral sur ceux de Mistral, les 6 000 premiers caractères environ.',
			fromProject: 'Ajouter les noms du dictionnaire de ce projet',
			noProjectNames:
				'Le dictionnaire de ce projet n’a pas encore de noms : ils viennent de ses analyses.'
		},
		sampleTitle: 'Faire d’abord un essai',
		sample: (n: number) =>
			n === 1
				? 'Seulement la première page de chaque document'
				: `Seulement les ${n} premières pages de chaque document`,
		trySample: {
			title: 'Essayer d’abord sur quelques pages',
			offer: (pages: number, n: number) =>
				`${pages} pages, c’est beaucoup à lire d’un coup. Essayez d’abord le modèle sur ${n} pages : vous voyez s’il les lit bien et ce que cela coûte, puis vous lancez le reste depuis la page du traitement, sans payer ces pages une seconde fois.`,
			one: (n: number) => `Essayer sur ${n} pages`,
			two: (n: number) => `Essayer sur ${n} pages avec deux modèles`,
			chosen: (n: number) =>
				`Kalamu lira ${n} pages prises ici et là dans chaque document, et non les premières, qui sont souvent une couverture ou une page de titre. Une fois que vous les aurez regardées, lancez le reste depuis la page du traitement.`,
			chosenTwo: (n: number) =>
				`Kalamu lira ${n} pages prises ici et là dans chaque document avec les deux modèles, et non les premières, qui sont souvent une couverture ou une page de titre. Comparez-les à la relecture, puis lancez le reste avec celui que vous préférez depuis la page du traitement.`,
			every: 'Lire toutes les pages',
			spread: (n: number) =>
				n === 1
					? '1 page prise dans chaque document'
					: `${n} pages prises ici et là dans chaque document`
		},
		outputTitle: 'Résultats',
		formats: 'Formats',
		subtitlesNeedTimes:
			'Les sous-titres (SRT, WebVTT) sont proposés pour la traduction d’une transcription minutée, envoyée ici depuis son traitement avec Utiliser ce texte dans un nouveau traitement.',
		searchablePdfNone:
			'Un PDF interrogeable n’est produit qu’à partir d’un PDF, et aucun des fichiers choisis n’en est un.',
		searchablePdfSome:
			'Seuls les PDF reçoivent un PDF interrogeable ; les autres fichiers sont écrits dans les autres formats.',
		besideSources: 'À côté des fichiers originaux',
		inFolder: 'Dans un dossier',
		chooseFolder: 'Choisir…',
		estimate: 'Coût estimé',
		estimateUnknown: 'pas de prix publié',
		estimateNotPriced: 'sans prix',
		estimateHere: 'rien à payer, sur cet ordinateur',
		estimateNote:
			'Une estimation fondée sur le nombre de pages et les prix publiés ; le coût réel peut varier.',
		estimateLength: 'durée inconnue',
		estimateLengthNote:
			'Kalamu n’a pas pu lire la durée d’un enregistrement : son coût n’est connu qu’au fil du traitement, dans Traitements.',
		paceTitle: 'Rapidité et prix',
		pace: {
			fast: 'Plus rapide',
			fast_hint:
				'Chaque page est envoyée séparément, et les résultats arrivent au fil de la lecture.',
			economy: 'Moins cher',
			economy_hint:
				'Toutes les pages sont envoyées ensemble au service de traitement par lots du fournisseur, pour environ la moitié du prix. Les résultats peuvent prendre jusqu’à une journée ; Kalamu peut être fermé entre-temps et les récupère à sa prochaine ouverture.'
		},
		paceNotBatched: (names: string) =>
			`${names} n’a pas de service de traitement par lots dans Kalamu et s’exécute toujours page par page, à son prix habituel.`,
		paceNoDiscount: (names: string) =>
			`${names} passe par le service de traitement par lots du fournisseur à son prix habituel : le fournisseur n’annonce pas de remise pour lui. Les résultats peuvent tout de même prendre jusqu’à une journée.`,
		paceQuotes: (names: string) =>
			`Avec ${names}, une analyse qui cite le texte est envoyée tout de suite, au prix habituel, pour que Kalamu puisse retrouver chaque citation dans le texte.`,
		paceTimedLines: (names: string) =>
			`Avec ${names}, une transcription traduite ligne par ligne est envoyée tout de suite, au prix habituel, pour que Kalamu vérifie qu’aucune ligne ne manque.`,
		start: 'Lancer',
		startShortcut: '↵',
		starting: 'Lancement…',
		name: 'Nom du traitement',
		inspecting: 'Lecture des fichiers…',
		linksTitle: 'Vidéos',
		linkField: 'Liens YouTube',
		linkPlaceholder: 'https://www.youtube.com/watch?v=…',
		addLinks: 'Ajouter',
		linksHint:
			'Collez un ou plusieurs liens, un par ligne. Les liens watch, youtu.be, Shorts et en direct fonctionnent ; pas les playlists ni les chaînes.',
		openVideo: 'Ouvrir sur YouTube',
		openVideoNamed: (title: string) => `Ouvrir ${title} sur YouTube`,
		linksAdded: (added: number, refused: number) =>
			[
				added <= 1 ? `${added} vidéo ajoutée` : `${added} vidéos ajoutées`,
				refused > 0 ? (refused === 1 ? '1 lien non ajouté' : `${refused} liens non ajoutés`) : ''
			]
				.filter(Boolean)
				.join(', '),
		saveIn: 'Enregistrer les résultats dans',
		linkFolder:
			'Une vidéo n’a pas de dossier à elle : ses transcriptions et ses fichiers de provenance en demandent un.',
		needFolder: 'Choisissez un dossier pour les résultats avant de lancer le traitement.',
		keptStart:
			'Ce projet est gardé sur cet ordinateur : choisissez un moteur sur cet ordinateur pour lancer le traitement.',
		keptStartOf: (name: string) =>
			`Ces fichiers sont des documents de « ${name} », un projet gardé sur cet ordinateur : choisissez un moteur sur cet ordinateur pour lancer le traitement.`,
		keptFiles: (name: string) =>
			`Ces fichiers sont des documents de « ${name} », un projet gardé sur cet ordinateur, ou des textes lus à partir d’eux : seuls les moteurs sur cet ordinateur sont proposés.`,
		libraryFolder:
			'Les pages téléchargées d’une bibliothèque sont gardées dans le dossier de données de Kalamu : leurs résultats demandent un dossier de votre choix.',
		/** Said where Start is, which is off, when a text is too long for a model chosen. */
		tooLong: (file: string, model: string, words: string, most: string, others: number) =>
			`${file} est trop long pour ${model} : environ ${words} mots, alors qu’il en lit environ ${most} à la fois${others === 0 ? '' : others === 1 ? ', de même qu’un autre texte' : `, de même que ${others} autres textes`}. Choisissez un autre modèle, ou découpez le texte en documents plus courts.`,
		estimateVideo:
			'La durée d’une vidéo n’est connue qu’une fois que Gemini l’a lue : le coût s’affiche donc dans Traitements en cours d’exécution.'
	},
	library: {
		open: 'Ajouter depuis une bibliothèque numérique (IIIF)',
		openHint:
			'Lire un volume qu’une bibliothèque numérique sert par IIIF, depuis l’adresse de son manifeste, comme un seul document de pages.',
		title: 'Ajouter depuis une bibliothèque numérique (IIIF)',
		lede: 'Collez l’adresse d’un manifeste IIIF : le lien qu’une bibliothèque numérique donne pour un volume, souvent près d’un logo IIIF ou sous « IIIF ». Kalamu en liste les pages, puis télécharge celles que vous choisissez.',
		addressLabel: 'Adresse du manifeste',
		addressPlaceholder: 'https://…/manifest.json',
		read: 'Lire l’adresse',
		reading: 'Lecture du manifeste…',
		privacy:
			'Kalamu demande cette adresse au serveur de la bibliothèque, puis les vignettes et les pages que vous choisissez. La bibliothèque voit l’adresse de votre ordinateur et ce que vous lisez, comme lorsque vous visitez son site. Aucun de vos fichiers n’est envoyé, et rien ne va au développeur de Kalamu.',
		collection: (label: string) => `« ${label} » réunit plusieurs volumes. Choisissez-en un.`,
		collectionWithin: 'Une collection',
		back: 'Retour',
		rightsTitle: 'Droits',
		rightsNone:
			'Le manifeste ne donne aucune mention de droits. Consultez les conditions de la bibliothèque sur son site avant d’utiliser ces images.',
		licence: 'Licence ou mention de droits',
		attribution: 'Attribution',
		responsible:
			'Vous restez responsable de l’usage de ces images dans le respect des conditions de la bibliothèque.',
		descriptionTitle: 'Description tirée du manifeste',
		fromManifest: (from: string) => `Tiré du manifeste (${from})`,
		fromParts: {
			provider: 'son fournisseur',
			rights: 'ses droits',
			address: 'son adresse'
		},
		useDescription: 'Remplir la description du document avec les valeurs cochées',
		pagesTitle: (n: number) => (n === 1 ? '1 page' : `${n} pages`),
		all: 'Toutes les pages',
		range: 'Pages',
		rangeFrom: 'de',
		rangeTo: 'à',
		pieces: (n: number) => `${n} images : celle qui couvre la page est téléchargée`,
		noImage: 'Aucune image à télécharger',
		sizeNote:
			'Chaque page est téléchargée à environ 3 000 pixels sur son grand côté, dans ce que la bibliothèque permet, et gardée dans le dossier de données de Kalamu. Rien n’est téléchargé avant que vous appuyiez sur le bouton.',
		confirmMany: (n: number) =>
			`Oui, télécharger les ${n} pages : cela prend du temps et de la place dans le dossier de données de Kalamu.`,
		fetch: (n: number) => (n === 1 ? 'Télécharger 1 page' : `Télécharger ${n} pages`),
		fetching: (done: number, total: number) => `Téléchargement des pages : ${done} sur ${total}`,
		stop: 'Arrêter',
		stopping: 'Arrêt en cours : les pages déjà demandées se terminent.',
		stopped:
			'Arrêté. Les pages déjà téléchargées sont gardées : téléchargez à nouveau pour reprendre là où cela s’est arrêté.',
		failed: (n: number) =>
			n === 1
				? '1 page n’a pas pu être téléchargée :'
				: `${n} pages n’ont pas pu être téléchargées :`,
		failedPage: (label: string) => `Page « ${label} »`,
		retry: 'Télécharger à nouveau',
		addFetched: (n: number) =>
			n === 1 ? 'Ajouter la page téléchargée' : `Ajouter les ${n} pages téléchargées`,
		cancel: 'Annuler',
		added: (n: number) =>
			n === 1
				? '1 page ajoutée depuis la bibliothèque'
				: `${n} pages ajoutées depuis la bibliothèque`
	},
	/** New job's *Turn or crop…* (#53): a page of a photograph turned, cut to the part kept, its
	 * fold between two pages moved; kept for the photograph, which is never changed. */
	prepare: {
		open: 'Tourner ou recadrer…',
		openHint:
			'Tourner une page, couper ses bords ou déplacer la pliure entre deux pages. Votre photo elle-même n’est jamais modifiée.',
		title: (name: string) => `Tourner ou recadrer ${name}`,
		pageOf: (page: number, pages: number) => `Page ${page} sur ${pages}`,
		previous: 'Page précédente',
		next: 'Page suivante',
		turnLeft: 'Tourner à gauche',
		turnRight: 'Tourner à droite',
		crop: 'Couper les bords',
		cropBox: 'Partie gardée',
		cropHint: (shift: string) =>
			`Faites glisser le cadre ou ses coins. Une fois le cadre choisi, les flèches le déplacent, et ${shift} avec les flèches change sa taille.`,
		twoPages: 'Deux pages côte à côte',
		fold: 'Où les deux pages se rejoignent',
		foldValue: (percent: number) => `à ${percent} % du bord gauche`,
		photographed: 'Comme sur la photo',
		photographedHint: 'Remettre cette page comme sur la photo',
		keep: 'Garder',
		what: 'Ce qui sera lu est dessiné sur la photo : la partie gardée et la pliure entre deux pages. Ce qui est coupé reste visible ici, en grisé.',
		kept: 'Gardé pour cette photo : les prochains traitements la liront de la même façon, et seules les pages modifiées seront relues.',
		picture: (name: string) => `${name}, telle que photographiée`,
		prepared: (n: number) =>
			n === 1 ? '1 page tournée ou recadrée' : `${n} pages tournées ou recadrées`,
		saved: (name: string) => `Modifications gardées pour ${name}`,
		same: 'Faire de même pour les pages',
		sameFirst: 'Première page',
		sameLast: 'Dernière page',
		sameTo: 'à',
		sameHint: (page: number, from: number, to: number) =>
			`Les pages ${from} à ${to} seront tournées, recadrées et coupées comme la page ${page}. Les pages modifiées en dehors gardent leurs propres modifications.`,
		sameAsPhotographed: (from: number, to: number) =>
			`Les pages ${from} à ${to} seront lues comme sur la photo.`,
		sameOrder: 'La première page doit venir avant la dernière.',
		sameOthers: (n: number) =>
			n === 1 ? 'Faire de même pour l’autre photo' : `Faire de même pour les ${n} autres photos`,
		sameOthersHint: (n: number) =>
			n === 1
				? 'Elle sera tournée, recadrée et coupée comme la page affichée, et gardée pour sa propre photo.'
				: 'Elles seront tournées, recadrées et coupées comme la page affichée, chacune gardée pour sa propre photo.',
		sameOthersPhotographed: (n: number) =>
			n === 1 ? 'Elle sera lue comme sur la photo.' : 'Elles seront lues comme sur la photo.',
		savedOthers: (name: string, n: number) =>
			n === 1
				? `Modifications gardées pour ${name} et 1 autre photo`
				: `Modifications gardées pour ${name} et ${n} autres photos`
	},
	/** Références tirées d’un fichier exporté de Zotero (#217), qui remplissent les descriptions. */
	references: {
		open: 'Remplir les descriptions depuis Zotero',
		openHint:
			'Lit un fichier de références exporté de Zotero et remplit la description des documents qui y correspondent. Rien n’est envoyé.',
		title: 'Remplir les descriptions depuis Zotero',
		lede: {
			windows:
				'Dans Zotero, faites un clic droit sur la collection, choisissez Exporter la collection…, puis le format BibTeX, RIS ou CSL JSON. Prenez BibTeX si vous pouvez : il donne le nom du PDF de chaque référence, et Kalamu retrouve le document par son nom de fichier. RIS ne le donne que si vous cochez Exporter les fichiers ; avec CSL JSON, il ne se fie qu’au titre.',
			macos:
				'Dans Zotero, faites un Contrôle-clic sur la collection, choisissez Exporter la collection…, puis le format BibTeX, RIS ou CSL JSON. Prenez BibTeX si vous pouvez : il donne le nom du PDF de chaque référence, et Kalamu retrouve le document par son nom de fichier. RIS ne le donne que si vous cochez Exporter les fichiers ; avec CSL JSON, il ne se fie qu’au titre.',
			linux:
				'Dans Zotero, faites un clic droit sur la collection, choisissez Exporter la collection…, puis le format BibTeX, RIS ou CSL JSON. Prenez BibTeX si vous pouvez : il donne le nom du PDF de chaque référence, et Kalamu retrouve le document par son nom de fichier. RIS ne le donne que si vous cochez Exporter les fichiers ; avec CSL JSON, il ne se fie qu’au titre.'
		},
		privacy:
			'Kalamu lit le fichier sur cet ordinateur. Rien n’est envoyé, et rien n’est enregistré avant que vous confirmiez.',
		fileType: 'Références (BibTeX, RIS, CSL JSON)',
		choose: 'Choisir le fichier…',
		chooseAnother: 'Choisir un autre fichier…',
		reading: 'Lecture du fichier…',
		formats: { bibtex: 'BibTeX', csl_json: 'CSL JSON', ris: 'RIS' },
		summary: (matched: number, references: number, format: string) =>
			`Fichier ${format} : ${references === 1 ? '1 référence' : `${references} références`}, dont ${matched === 1 ? '1 correspond à un document' : `${matched} correspondent à un document`}.`,
		none: 'Aucune référence du fichier ne correspond à un document de ce projet. Voyez plus bas ce qui reste.',
		matchesTitle: 'Correspondances',
		matchesLede:
			'Décochez ce que vous ne voulez pas. Ce que vous avez déjà écrit est gardé ; rien d’autre ne change dans le projet.',
		byFileName: 'Même nom de fichier',
		byTitle: 'Même titre',
		untitled: 'Référence sans titre',
		reference: (title: string, creator: string | null, year: string | null) =>
			[title, [creator, year].filter(Boolean).join(', ')].filter(Boolean).join(' — '),
		key: (key: string) => `Clé de citation : ${key}`,
		kept: (value: string) => `Gardé, c’est le vôtre (« ${value} »)`,
		replacesShared: 'Remplace la valeur du projet pour ce document',
		titleLabel: 'Titre',
		nothingNew: 'Rien à remplir : tout est déjà écrit.',
		severalTitle: (n: number) =>
			n === 1
				? '1 document correspond à plusieurs références'
				: `${n} documents correspondent à plusieurs références`,
		severalLede: 'Kalamu ne choisit pas : décrivez-les sur la page de chaque document.',
		documentsAloneTitle: (n: number) =>
			n === 1 ? '1 document sans référence' : `${n} documents sans référence`,
		referencesAloneTitle: (n: number) =>
			n === 1 ? '1 référence sans document' : `${n} références sans document`,
		setAsideTitle: (n: number) =>
			n === 1 ? '1 entrée n’a pas pu être lue' : `${n} entrées n’ont pas pu être lues`,
		entry: (place: number, line: number | null, key: string | null, reason: string) =>
			`Entrée ${place}${line != null ? `, ligne ${line}` : ''}${key ? ` (${key})` : ''} : ${reason}`,
		reasons: {
			not_an_item: 'ce n’est pas une référence',
			empty: 'ni titre ni nom',
			field: (field: string) => `le champ « ${field} » est illisible`,
			unclosed: 'une accolade ou un guillemet n’est jamais fermé',
			unreadable: 'la suite est illisible'
		},
		fill: (n: number) => (n === 1 ? 'Remplir 1 description' : `Remplir ${n} descriptions`),
		filled: (n: number) => (n === 1 ? '1 description remplie.' : `${n} descriptions remplies.`),
		filledNone: 'Il ne restait rien à remplir.',
		undoLede:
			'« Revenir en arrière » retire ce qui vient d’être rempli, sauf ce que vous avez modifié depuis. Une fois cette fenêtre fermée, modifiez une description sur la page de son document.',
		undo: 'Revenir en arrière',
		undone: (n: number) =>
			n === 1 ? '1 description remise comme avant.' : `${n} descriptions remises comme avant.`,
		cancel: 'Annuler',
		close: 'Fermer'
	},
	warning: {
		double_page_spread: (pages: string) =>
			`Deux pages côte à côte (page ${pages}) : les modèles risquent de lire d’une page à l’autre. Scindez-les avant de lancer le traitement.`,
		low_resolution: (dpi: number, pages: string) =>
			`Résolution faible, environ ${dpi} ppp (page ${pages}) : les petits caractères et l’écriture manuscrite risquent d’être mal lus. Numérisez de nouveau à 300 ppp ou plus si possible.`,
		low_resolution_prepared: (dpi: number, pages: string) =>
			`Résolution faible une fois recadrée, environ ${dpi} dpi (page ${pages}) : les petits caractères et l’écriture manuscrite risquent d’être mal lus. Recadrez moins dans Tourner ou recadrer…, ou photographiez la page de plus près.`,
		double_page_spread_prepared: (pages: string) =>
			`Deux pages côte à côte une fois tournée ou recadrée (page ${pages}) : les modèles risquent de lire d’une page à l’autre. Dans Tourner ou recadrer…, cochez Deux pages côte à côte.`,
		has_text_layer: (n: number) =>
			`Ce PDF contient déjà du texte sur ${n} des premières pages. L’extraction n’est peut-être pas nécessaire, ou le texte existant peut servir de point de comparaison.`,
		unsupported_image: (detail: string) => detail,
		large_file: 'Ce fichier est volumineux ; il sera découpé avant l’envoi.',
		tool_missing:
			'La lecture de ce fichier nécessite FFmpeg, introuvable à côté de l’application. Réinstallez Kalamu, ou convertissez le fichier en MP3.',
		no_sound_track: 'Ce fichier n’a pas de piste audio : il n’y a rien à transcrire.',
		long_recording: (length: string, pieces: number) =>
			`Enregistrement long (${length}) : il sera envoyé en ${pieces} segments, coupés aux pauses. L’identification des locuteurs peut varier d’un segment à l’autre.`,
		quiet_recording: (db: number) =>
			`Enregistrement très faible (environ ${db} dB) : les paroles prononcées à voix basse risquent d’être manquées. Égaliser le volume aide généralement.`,
		same_page: (first: string, second: string) =>
			`${first} et ${second} semblent montrer la même page`,
		blurred: (name: string) => `${name} semble floue`,
		/** The check of photographs against each other: retakes of one page, blurred photos. */
		photos: {
			checking: 'Recherche des photos prises deux fois et des photos floues…',
			sharper: (name: string) =>
				`${name} est plus nette. Envoyer les deux ferait payer la page deux fois.`,
			asSharp: 'Les deux semblent aussi nettes. Envoyer les deux ferait payer la page deux fois.',
			blurredWhy: 'Les lettres floues sont souvent mal lues. Reprenez la photo si vous le pouvez.',
			stays:
				'Retirer une photo change seulement la liste de ce traitement : le fichier reste sur votre ordinateur.',
			keepSharper: 'Garder la plus nette',
			keepOnly: (name: string) => `Garder seulement ${name}`,
			keepBoth: 'Garder les deux',
			keepIt: 'La garder',
			leaveOut: 'La retirer',
			sharperMark: 'Plus nette',
			closeUp: (name: string) => `${name}, vue de près`,
			whole: (name: string) => `${name}, photo entière`,
			leftOut: (name: string) => `${name} retirée de ce traitement`
		}
	},
	tips: {
		title: 'Conseils pour de meilleurs résultats',
		scanning:
			'Une page par image ou par page de PDF, pas une double page ouverte ; à plat et entièrement dans le cadre ; un éclairage uniforme, sans ombre ni reflet de flash ; 300 à 400 ppp ; couleur ou niveaux de gris plutôt que noir et blanc pour les documents pâlis ou manuscrits.',
		recording:
			'Le micro près des locuteurs, une pièce calme, un enregistrement par entretien, et une brève présentation orale avec les noms et la date.',
		youtubePublic:
			'Seules les vidéos publiques peuvent être lues : les vidéos privées et non répertoriées sont refusées. Kalamu demande à YouTube le titre de chaque vidéo quand vous l’ajoutez ; Google lit ensuite la vidéo elle-même, et rien n’est téléchargé sur cet ordinateur.',
		youtubePreview:
			'La lecture de liens YouTube est une fonction en préversion de Gemini, et Google peut en modifier les limites. Une clé gratuite permet de lire jusqu’à 8 heures de vidéo par jour. Chaque vidéo est transcrite d’un seul tenant, ce qui convient aux vidéos de deux heures environ au plus.',
		results:
			'Faites un essai sur un échantillon avant tout un dossier, comparez deux modèles sur les documents difficiles, vérifiez noms, chiffres et dates sur la source, et conservez les originaux.',
		analysisUnit:
			'Un fichier par document : un PDF de plusieurs pages est lu en entier et reçoit un seul jeu de réponses. Placez chaque article, lettre ou rapport dans un fichier distinct. Plusieurs documents dans un même fichier reçoivent des réponses mêlées, et un document réparti sur plusieurs fichiers en reçoit plusieurs, partielles.',
		analysisInput:
			'Les numérisations comme le texte conviennent : le modèle lit lui-même les pages d’un PDF. Pour un imprimé pâli ou une écriture manuscrite, extraire et corriger d’abord le texte garantit que chaque réponse repose sur une lecture que vous avez vérifiée.',
		analysisFields:
			'Décrivez chaque champ comme vous le feriez pour un assistant de recherche, proposez des choix qui ne se recoupent pas, et demandez une justification. Faites d’abord un essai sur quelques documents, et comparez deux modèles lorsque la réponse relève du jugement, comme la tonalité.',
		contentsUnit:
			'Un fichier par numéro, dossier d’archives ou volume : il est lu page par page, puis les pages sont regroupées. Réunissez d’abord en un seul PDF les photographies d’un même dossier d’archives.',
		contentsCheck:
			'Faites un essai sur les premières pages, puis vérifiez les étendues de pages et les articles qui courent sur plusieurs pages : la relecture montre chaque entrée à côté de sa première page.',
		correctionInput:
			'Kalamu corrige le texte déjà présent dans le fichier : la couche texte d’un PDF, ou un fichier texte provenant d’une bibliothèque numérique (Gallica, Europeana, Internet Archive…). Une numérisation sans couche texte relève plutôt d’Extraire le texte.',
		correctionCheck:
			'La relecture met en évidence chaque modification par rapport au texte d’origine. Vérifiez les noms, les chiffres et les dates, que la lecture automatique se trompe le plus souvent à lire.',
		translationInput:
			'Kalamu traduit un texte qui existe déjà : un fichier texte ou Word, la couche texte d’un PDF, ou le texte d’une extraction, d’une transcription ou d’une correction, avec Utiliser ce texte dans un nouveau traitement. Corrigez d’abord un texte issu d’une lecture automatique : la traduction ne vaut que ce que vaut le texte qu’elle lit.',
		translationCheck:
			'La relecture montre chaque page du texte à côté de sa traduction. Vérifiez les noms, les chiffres et les dates, ainsi que les mots que le modèle a marqués comme incertains, par exemple [mot?].'
	},
	pipeline: {
		title: 'Comment ça marche',
		replay: 'Rejouer',
		moreFiles: (n: number) => (n === 1 ? 'et 1 autre fichier' : `et ${n} autres fichiers`),
		theModel: 'Le modèle',
		extractSource: 'Un PDF ou des images',
		extractSplit: 'Découpé en pages : un segment par page',
		extractSpreads: 'Les doubles pages sont d’abord scindées en deux',
		extractRead: (model: string) => `${model} lit chaque page séparément`,
		extractJoin: 'Réuni en un texte par fichier, numéros de page conservés',
		extractJoinDocument: 'Réuni en un seul texte pour le document, numéros de page conservés',
		extractPlace: 'Et note l’emplacement de son texte sur la page',
		extractPlaces: (models: string) => `${models} note aussi l’emplacement de son texte`,
		extractTextOnly:
			'Le texte seul, sans son emplacement sur la page : ni PDF interrogeable, ni ALTO, ni PAGE XML',
		extractSearchable:
			'Aussi des fichiers ALTO XML et PAGE XML et un PDF interrogeable, chaque mot à sa place',
		extractPdfOnly: 'Le PDF interrogeable pour les fichiers PDF seulement',
		analysisWhole: 'Lu en entier, d’un seul tenant, quel que soit le nombre de pages',
		analysisFill: (model: string) => `${model} remplit vos champs`,
		analysisTable: 'Une ligne de réponses par document, prête pour un tableur',
		recordsSource: 'Un registre, un annuaire ou une liste : un PDF ou des images',
		recordsRead: (model: string) =>
			`${model} relève les entrées de chaque page dans l’ordre de lecture, selon vos colonnes`,
		recordsTable:
			'Une ligne par entrée, avec son fichier, sa page et sa place sur la page, prête pour un tableur',
		recordsPage: 'Page',
		exampleFields: ['Résumé', 'Personnes', 'Lieux', 'Tonalité'],
		document: (n: number) => `Document ${n}`,
		audioSource: 'Un enregistrement',
		audioCut: (pieces: number, minutes: number) =>
			pieces === 1
				? 'Assez court pour être envoyé en entier : un segment'
				: `Coupé aux pauses en ${pieces} segments d’environ ${minutes} min`,
		audioCutExample: 'Coupé aux pauses en segments de 20 min au plus',
		audioRead: (model: string) => `${model} transcrit chaque segment`,
		audioJoin: 'Réuni en une transcription horodatée',
		audioJoinUntimed: 'Réuni en une transcription',
		audioJoinSome: (names: string) => `Réuni en une transcription horodatée, sauf pour ${names}`,
		audioSpeakers: 'L’identification des locuteurs peut varier d’un segment à l’autre',
		youtubeSource: 'Un lien YouTube public',
		youtubeSend: 'Seul le lien quitte cet ordinateur : rien n’est téléchargé',
		youtubeRead: (model: string) => `${model} regarde toute la vidéo d’un seul tenant`,
		youtubeJoin: 'Une transcription horodatée',
		thisPc: 'Cet ordinateur',
		google: 'Google',
		contentsSource: 'Un long document : un numéro, un dossier d’archives, un volume',
		contentsRead: (model: string) => `${model} relève les articles ou les pièces de chaque page`,
		contentsContinues: 'Les mentions telles que « suite page 5 » sont conservées',
		contentsMerge: (model: string) =>
			`${model} regroupe les pages : une entrée par article ou par pièce`,
		contentsTable: 'Une table des matières détaillée : chaque entrée avec ses pages et vos champs',
		exampleEntries: ['Éditorial', 'Entretien', 'Courrier des lecteurs'],
		correctionSource: 'Un texte qui existe déjà : la couche texte d’un PDF ou un fichier texte',
		correctionSplit: 'Un segment par page, ou par passage d’un texte long',
		correctionRead: (model: string) => `${model} corrige les erreurs de lecture automatique`,
		correctionCompare:
			'Chaque modification signalée par rapport au texte d’origine, à garder ou à annuler',
		translationSource:
			'Un texte qui existe déjà : un fichier, la couche texte d’un PDF ou un résultat antérieur',
		translationRead: (model: string) => `${model} traduit chaque page, sans rien omettre`,
		translationBeside: 'Chaque page du texte à côté de sa traduction, à vérifier et à corriger'
	},
	scores: {
		title: 'Erreurs relevées en relecture',
		rates: (characters: string, words: string) =>
			`${characters} des caractères et ${words} des mots erronés`,
		summary: (rates: string, plain: string, on: string) => `${rates} (${plain}), ${on}`,
		noErrors: (on: string) => `Aucune erreur, ${on}`,
		oneIn: (n: string) => `environ 1 caractère sur ${n}`,
		many: 'la moitié des caractères ou plus',
		over: 'plus de 100 %',
		pages: (n: number) => (n === 1 ? 'sur 1 page relue' : `sur ${n} pages relues`),
		parts: (n: number) => (n === 1 ? 'sur 1 partie relue' : `sur ${n} parties relues`),
		note: 'Calculé sur les pages que vous avez corrigées ou marquées comme relues : les erreurs qui vous ont échappé ne sont pas comptées.',
		against: (date: string, amount: string, documents: string, corrected: number) =>
			`Évalué par rapport au texte que vous avez corrigé ou marqué comme relu dans « {job} », tel qu’il était le ${date} : ${amount} de ${documents}, dont ${corrected} ${corrected <= 1 ? 'corrigée' : 'corrigées'}.`,
		againstDeleted: (date: string, amount: string, documents: string, corrected: number) =>
			`Évalué par rapport au texte que vous avez corrigé ou marqué comme relu dans un traitement supprimé depuis, tel qu’il était le ${date} : ${amount} de ${documents}, dont ${corrected} ${corrected <= 1 ? 'corrigée' : 'corrigées'}.`,
		againstShort: 'par rapport à vos corrections précédentes',
		unscored: (n: number, amount: string) =>
			n === 1
				? `${amount} de ce texte n’a pas pu être évaluée : non lue, ou découpée autrement dans un document corrigé en partie seulement.`
				: `${amount} de ce texte n’ont pas pu être évaluées : non lues, ou découpées autrement dans un document corrigé en partie seulement.`,
		whole: (n: number) =>
			n === 1
				? 'Ce modèle a découpé 1 document autrement : il a été évalué sur le document entier.'
				: `Ce modèle a découpé ${n} documents autrement : ils ont été évalués chacun sur le document entier.`
	},
	agreement: {
		title: 'Accord entre les modèles',
		intro:
			'La fréquence à laquelle les modèles ont donné les mêmes réponses, champ par champ, sur tous les documents que les deux ont traités. Ce sont leurs propres réponses qui sont comparées, avant vos corrections. Les champs de texte libre ne sont pas comptés.',
		field: 'Champ',
		pair: 'Modèles',
		measure: 'Mesure',
		measures: { choice: 'Même choix', overlap: 'Éléments en commun' },
		agreement: 'Accord',
		kappa: 'Kappa',
		compared: 'Réponses comparées',
		pairOf: (a: string, b: string) => `${a} et ${b}`,
		none: 'Pas encore',
		notApplicable: 'Sans objet',
		noKappa: 'Ne peut pas être calculé',
		kappaNote:
			'Le kappa met de côté l’accord que deux modèles atteindraient par hasard, vu la fréquence à laquelle chacun donne chaque réponse : 1 veut dire qu’ils sont toujours d’accord, 0 pas plus souvent que le hasard, moins de 0 moins souvent. Quand les deux ont donné la même réponse à tous les documents, le hasard suffit à expliquer leur accord et le kappa ne peut pas être calculé.',
		overlapNote:
			'Pour les listes : les éléments donnés par les deux, sur tous les éléments donnés par l’un ou l’autre, sans tenir compte des majuscules ni des accents, en moyenne sur les documents ; deux listes vides comptent comme un accord.'
	},
	jobs: {
		title: 'Traitements',
		empty: 'Pas encore de traitement. Lancez-en un depuis Nouveau traitement.',
		resume: 'Reprendre',
		pause: 'Mettre en pause',
		cancel: 'Annuler',
		cancelling:
			'Annulation en cours : les pages déjà envoyées se terminent d’abord, et sont payées.',
		pausing:
			'Mise en pause : les pages en cours se terminent d’abord, et sont gardées. Arrêter maintenant interrompt aussitôt le travail sur cet ordinateur ou sur l’un de vos serveurs ; il est refait à la reprise.',
		stopNow: 'Arrêter maintenant',
		save: 'Enregistrer',
		retry: 'Relancer les pages en échec',
		delete: 'Supprimer',
		deleteConfirm: 'Supprimer ce traitement ? Les fichiers déjà écrits restent sur le disque.',
		review: 'Relire',
		summarise: 'Analyser les résultats',
		analyseSetup: 'Texte de',
		derivedChanged:
			'Le texte lu par cette analyse a été corrigé depuis. Ses réponses restent telles quelles ; analysez de nouveau le texte pour tenir compte des corrections.',
		derivedAgain: 'Analyser le texte corrigé',
		derivedGone:
			'Le traitement dont provient ce texte a été supprimé. Le texte lu est conservé, et ses réponses restent telles quelles.',
		noTextOutputs:
			'Ce traitement n’a écrit aucun fichier texte à analyser. Ajoutez Texte (.txt) à ses formats et exportez de nouveau.',
		openFolder: 'Afficher dans le dossier',
		openFile: 'Ouvrir dans son application',
		rename: 'Renommer',
		nameLabel: 'Nom du traitement',
		progress: (done: number, total: number) =>
			`${done} ${done <= 1 ? 'segment' : 'segments'} sur ${total}`,
		failed: (n: number) => `${n} en échec`,
		truncated: (n: number) => (n <= 1 ? `${n} tronqué` : `${n} tronqués`),
		truncatedNote:
			'La réponse du modèle s’est arrêtée avant la fin, à sa longueur maximale ou par le filtre du fournisseur : la fin de ces segments manque peut-être. La relecture les signale et dit pourquoi ; vérifiez-les sur la source.',
		files: 'Fichiers',
		filesShown: 'Fichiers affichés',
		allFiles: (n: number) => `Tous les fichiers (${n})`,
		failedFiles: (n: number) => `Fichiers en échec (${n})`,
		failedListed: (n: number, total: number) =>
			n <= 1
				? `${n} fichier en échec affiché sur ${total}`
				: `${n} fichiers en échec affichés sur ${total}`,
		livePreview: 'Dernier résultat',
		livePreviewCorrected: 'Tel que corrigé dans la relecture',
		outputs: 'Écrits',
		created: 'Créé',
		task: 'Tâche',
		models: 'Modèles',
		pieces: 'Segments',
		cost: 'Dépensé',
		ceilingAhead: (limit: string) => `Se met en pause à ${limit}, son plafond`,
		interruptedNotice:
			'Ce traitement s’est arrêté avant la fin, à la fermeture de l’application ou parce qu’une clé a cessé de fonctionner. Les segments terminés sont enregistrés : la reprise continue là où il s’était arrêté, et rien n’est envoyé ni payé deux fois.',
		pausedNotice: 'En pause. Reprenez pour continuer là où il s’était arrêté.',
		/** Above the files a finished job could not write, each with its reason. */
		unwrittenNotice: 'Certains fichiers n’ont pas pu être écrits :',
		/** A job Kalamu paused itself, after calls failed in a row for want of a connection. */
		unreachableNotice: (provider: string) =>
			`Mis en pause par Kalamu : ${provider} n’a pas pu être joint, donc plus rien n’a été envoyé. Le traitement reprend de lui-même dès que ${provider} répond de nouveau ; Reprendre essaie tout de suite. Les segments terminés sont enregistrés, et rien n’est envoyé ni payé deux fois.`,
		notDownloadedNotice: (model: string) =>
			`Mis en pause par Kalamu : ${model} n’est pas téléchargé sur cet ordinateur, le traitement ne peut donc pas continuer. Téléchargez-le dans Paramètres › Modèles hors ligne, puis Reprendre. Les segments terminés sont enregistrés.`,
		languageDataNotice: (languages: string) =>
			`Mis en pause par Kalamu : les données de langue (${languages}) ne sont pas téléchargées sur cet ordinateur, le traitement ne peut donc pas continuer. Téléchargez-les dans Paramètres › Modèles hors ligne, puis Reprendre. Les segments terminés sont enregistrés.`,
		diskFullNotice: (folder: string | null, free: string | null) =>
			`Mis en pause par Kalamu : ${folder ? `le disque qui contient ${folder}` : 'le disque qui contient les données de Kalamu'} est ${free ? `trop plein pour travailler (${free} libres)` : 'plein'}. Libérez de la place, puis Reprendre. Les segments terminés sont enregistrés ; Paramètres › Général › Stockage montre ce que Kalamu garde.`,
		waitingNotice: (n: number, due: string) =>
			`${n === 1 ? '1 segment est' : `${n} segments sont`} au service de traitement par lots du fournisseur, avec une réponse au plus tard le ${due}. Kalamu peut être fermé entre-temps : il récupère les réponses à sa prochaine ouverture.`,
		heldNotice: (n: number) =>
			`${n === 1 ? '1 segment est' : `${n} segments sont`} encore au service de traitement par lots du fournisseur. Reprenez pour récupérer les réponses ; rien n’est envoyé ni payé deux fois.`,
		pace: 'Rapidité',
		paceName: { fast: 'Plus rapide', economy: 'Moins cher (par lots)' },
		sample: {
			first: (n: number) =>
				n === 1
					? 'Un essai : la première page de chaque document.'
					: `Un essai : les ${n} premières pages de chaque document.`,
			spread: (n: number) =>
				n === 1
					? 'Un essai : 1 page prise dans chaque document.'
					: `Un essai : ${n} pages prises ici et là dans chaque document.`,
			next: 'Une fois que vous les avez regardées, lancez le reste, ou essayez un autre modèle sur les mêmes pages.',
			runRest: (model: string) => `Lancer le reste avec ${model}`,
			left: (n: number) => (n <= 1 ? `${n} page restante` : `${n} pages restantes`),
			about: (cost: string) => `environ ${cost}`,
			free: (n: number) =>
				n === 1 ? 'La page déjà lue ne coûte rien.' : `Les ${n} pages déjà lues ne coûtent rien.`,
			restName: (name: string) => `${name} (toutes les pages)`,
			compareLede: (model: string) =>
				`Un autre modèle lit les mêmes pages, à côté de ${model}. Seul le nouveau modèle est payé : les pages déjà lues ne sont pas envoyées de nouveau.`,
			compareStart: 'Lancer',
			compareCost: (cost: string) => `Environ ${cost} pour le nouveau modèle.`,
			compareName: (name: string) => `${name} (comparaison)`
		},
		compare: {
			lede: (models: string) =>
				`Un autre modèle lit les mêmes documents, à côté de ${models}. Seul le nouveau modèle est payé : ce qui a déjà été lu vient de ce que Kalamu a conservé.`,
			other: 'Autres réglages',
			otherHint:
				'Pour comparer un modèle avec lui-même autrement réglé, choisissez le même modèle ci-dessus, puis un autre prompt ou un autre niveau de réflexion ici.',
			prompt: 'Prompt',
			sameModel:
				'Ce modèle a déjà lu ces documents. Pour le comparer avec lui-même, changez son prompt ou sa réflexion sous Autres réglages.',
			scope: 'Documents',
			scopeReviewed: (n: number) => `Seulement les documents corrigés ou relus (${n})`,
			scopeAll: (n: number) => `Tous les documents (${n})`,
			selected: (n: number) =>
				n === 1 ? 'Sur le document sélectionné.' : `Sur les ${n} documents sélectionnés.`,
			scoredOn: (n: number, amount: string, documents: string) =>
				n === 1
					? `Évalué par rapport à la ${amount.replace(/^1\s+/, '')} que vous avez corrigée ou marquée comme relue, dans ${documents}.`
					: `Évalué par rapport aux ${amount} que vous avez corrigées ou marquées comme relues, dans ${documents}.`,
			noReference:
				'Rien n’a été corrigé ni marqué comme relu dans ces documents : la comparaison montrera où les modèles diffèrent, mais pas de taux d’erreur.',
			cost: (cost: string, model: string) => `Environ ${cost} pour ${model}.`,
			costHere: (model: string) => `Rien à payer pour ${model} : il tourne sur cet ordinateur.`,
			costUnknown: (model: string) => `${model} n’a pas de prix publié.`,
			free: (models: string) =>
				`Les résultats de ${models} ne coûtent rien : ils viennent de ce que Kalamu a conservé.`,
			retired: (models: string, n: number) =>
				n === 1
					? `${models} n’est plus proposé par son fournisseur : ses résultats viennent seulement de ce que Kalamu a conservé.`
					: `${models} ne sont plus proposés par leurs fournisseurs : leurs résultats viennent seulement de ce que Kalamu a conservé.`,
			readAgain: (n: number, amount: string) =>
				n === 1
					? `${amount} déjà lue n’est plus conservée : elle sera lue de nouveau avec le modèle précédent et payée, en plus du prix ci-dessus.`
					: `${amount} déjà lues ne sont plus conservées : elles seront lues de nouveau avec le modèle précédent et payées, en plus du prix ci-dessus.`,
			readAgainRetired: (n: number, amount: string) =>
				n === 1
					? `${amount} déjà lue n’est plus conservée : un modèle encore proposé la lit de nouveau, payée en plus du prix ci-dessus, et un modèle qui ne l’est plus la laisse non lue.`
					: `${amount} déjà lues ne sont plus conservées : un modèle encore proposé les lit de nouveau, payées en plus du prix ci-dessus, et un modèle qui ne l’est plus les laisse non lues.`,
			pages: (n: number) => (n === 1 ? '1 page' : `${n} pages`),
			parts: (n: number) => (n === 1 ? '1 partie' : `${n} parties`),
			documents: (n: number) => (n === 1 ? '1 document' : `${n} documents`),
			whyNot: {
				several_jobs:
					'Les textes de ces documents ont été lus par des traitements différents. Choisissez des documents lus par un même traitement.',
				undecided: (titles: string, n: number) =>
					n === 1
						? `${titles} a été lu plusieurs fois, sans lecture préférée. Choisissez-en une dans le document d’abord.`
						: `${titles} ont été lus plusieurs fois, sans lecture préférée. Choisissez-en une dans chaque document d’abord.`,
				no_text: (titles: string) => `Aucun texte n’a encore été lu dans ${titles}.`
			}
		},
		empty_new: 'Lancer un traitement'
	},
	allJobs: {
		title: 'Tous les traitements',
		count: (n: number) => (n <= 1 ? `${n} traitement` : `${n} traitements`),
		link: (n: number) => `Tous les traitements (${n})`,
		search: 'Chercher dans les noms et les fichiers',
		anyTask: 'Toutes les tâches',
		anyStatus: 'Tous les états',
		sortBy: 'Trier par',
		sortNewest: 'Les plus récents',
		sortOldest: 'Les plus anciens',
		sortName: 'Nom',
		columnName: 'Nom',
		columnTask: 'Tâche',
		columnStatus: 'État',
		columnPieces: 'Segments',
		columnCost: 'Dépensé',
		columnDate: 'Créé le',
		files: (n: number) => (n <= 1 ? `${n} fichier` : `${n} fichiers`),
		noMatch: 'Aucun traitement ne correspond à ces filtres.',
		selectAll: 'Sélectionner tous les traitements affichés',
		select: (name: string) => `Sélectionner « ${name} »`,
		selected: (n: number) => (n <= 1 ? `${n} sélectionné` : `${n} sélectionnés`),
		clearSelection: 'Désélectionner',
		actions: 'Actions',
		addTo: 'Ajouter à un projet…',
		addedTo: (n: number, project: string) =>
			`${n <= 1 ? `${n} traitement ajouté` : `${n} traitements ajoutés`} au projet « ${project} ».`,
		delete: 'Supprimer',
		deleteConfirm: (n: number) =>
			`Supprimer ${n <= 1 ? 'ce traitement' : `ces ${n} traitements`} ? Les fichiers déjà écrits restent sur le disque.`,
		runningKept:
			'Un traitement en cours ne peut pas être supprimé : mettez-le en pause ou annulez-le d’abord.'
	},
	status: {
		pending: 'En attente',
		running: 'En cours',
		paused: 'En pause',
		interrupted: 'Interrompu',
		completed: 'Terminé',
		completed_with_errors: 'Terminé avec des erreurs',
		cancelled: 'Annulé',
		done: 'Terminé',
		cached: 'En cache',
		submitted: 'Chez le fournisseur',
		failed: 'En échec'
	},
	review: {
		title: 'Relecture',
		back: 'Retour au traitement',
		page: (label: string) => `Page ${label}`,
		pageLabelled: (page: string, label: string) => `${page} · ${label}`,
		pageHalf: (n: number, half: 'left' | 'right') =>
			`Page ${n}, moitié ${half === 'left' ? 'gauche' : 'droite'}`,
		pageHalfShort: (n: number, half: 'left' | 'right') => `${n}${half === 'left' ? 'g' : 'd'}`,
		passage: (n: number) => `Passage ${n}`,
		turns: (n: number, first: number, last: number) =>
			`Morceau ${n} (prises de parole ${first} à ${last})`,
		segment: (label: string) => `À partir de ${label}`,
		document: 'Document entier',
		video: 'Vidéo entière',
		openVideo: 'Ouvrir sur YouTube',
		originalFile: (name: string) => `Original : ${name}`,
		originalHint: 'Ouvrir l’image d’origine de cette page',
		videoPlayer: 'La vidéo, dans le lecteur de YouTube',
		videoHint: 'Cliquez sur une ligne pour lire la vidéo à partir de là.',
		videoHintOpen: 'Cliquez sur une ligne pour ouvrir la vidéo à ce moment sur YouTube.',
		playVideo: 'Lire la vidéo',
		playVideoNote: 'Lue depuis YouTube, dans son lecteur à confidentialité renforcée.',
		videoBlocked:
			'Cette vidéo ne peut pas être lue ici : son propriétaire ne l’autorise peut-être pas, ou cet ordinateur est hors ligne.',
		videoNotHere:
			'Le lecteur de YouTube ne lit pas les vidéos dans Kalamu sur cet ordinateur. Ouvrez plutôt la vidéo sur YouTube.',
		previous: 'Précédent',
		next: 'Suivant',
		source: 'Source',
		showOriginal: 'Voir le texte de départ',
		showOriginalHint: 'Le texte de la page tel que le modèle l’a reçu, à la place de l’image',
		showPage: 'Voir la page',
		showPageHint: 'L’image de la page, à la place du texte reçu par le modèle',
		itemMenu: (name: string) => `Que faire de « ${name} » ?`,
		renameItem: 'Renommer',
		removeItem: 'Retirer des réponses',
		itemKeys:
			'Marqué dans la source tant qu’il a le focus. Entrée, ou la touche de menu, le renomme ou le retire.',
		pageImage: 'Image de la page : les flèches la déplacent, avec Maj par pas plus longs',
		itemRemoved: (name: string) => `« ${name} » retiré des réponses`,
		itemEverywhere:
			'Modifié dans les réponses corrigées de ce document, pour chaque modèle qui l’a relevé. Les réponses du modèle sont conservées.',
		/** The button at the end of a list answer that opens a field to add to it. */
		addItem: 'Ajouter',
		addTo: (field: string) => `Ajouter à « ${field} »`,
		addName: (field: string) =>
			`Ajouter à « ${field} » : un nom, ou plusieurs séparés par des points-virgules`,
		addChoice: (field: string) => `Choix à ajouter à « ${field} »`,
		addPlaceholder: 'Un nom ; un autre nom',
		addHint:
			'Entrée ajoute et garde le champ ouvert ; Échap le ferme. Ajouté pour chaque modèle qui a lu le document ; les réponses des modèles sont conservées.',
		addEmpty: 'Saisissez un nom à ajouter.',
		allChosen: 'Tous les choix sont déjà dans la liste.',
		itemsAdded: (names: string[]) =>
			names.length === 1
				? `« ${names[0]} » ajouté aux réponses`
				: `${names.map((n) => `« ${n} »`).join(', ')} ajoutés aux réponses`,
		alreadyListed: (names: string[]) =>
			`Déjà dans la liste : ${names.map((n) => `« ${n} »`).join(', ')}`,
		notAChoice: (names: string[]) =>
			`Ne fait pas partie des choix de ce champ : ${names.map((n) => `« ${n} »`).join(', ')}`,
		/** Read after a name the researcher added or renamed, which no model listed. */
		yours: (name: string) => `${name}, votre correction`,
		yoursHint: 'Ajouté ou renommé par vous ; aucun modèle ne l’a relevé',
		choiceKeys:
			'Marqué dans la source tant qu’il a le focus. Entrée, ou la touche de menu, le retire.',
		edit: 'Corriger',
		save: 'Enregistrer la correction',
		discard: 'Abandonner les modifications',
		revert: 'Revenir au texte du modèle',
		reviewed: 'Relu',
		markReviewed: 'Marquer comme relu',
		corrected: 'Corrigé',
		showDiff: 'Mettre en évidence les différences',
		scores: 'Scores',
		cer: 'Taux d’erreur par caractère',
		wer: 'Taux d’erreur par mot',
		scoredPages: (n: number) => (n === 1 ? 'sur 1 page relue' : `sur ${n} pages relues`),
		noReference:
			'Corrigez une page, ou marquez-la comme relue, pour évaluer les modèles par rapport à elle. En attendant, la vue montre où ils divergent.',
		agreement: (pct: string) => `${pct} de différence`,
		truncated:
			'La réponse du modèle s’est arrêtée ici à sa longueur maximale : la fin manque peut-être. Vérifiez-la sur la source, ou corrigez-la.',
		truncatedFilter:
			'Le filtre du fournisseur a arrêté ici la réponse du modèle : la fin manque peut-être. Vérifiez-la sur la source, ou corrigez-la ; un autre modèle la lira peut-être en entier.',
		truncatedOther:
			'Le fournisseur a arrêté ici la réponse du modèle avant la fin : la fin manque peut-être. Vérifiez-la sur la source, ou corrigez-la.',
		truncatedRepetition:
			'Kalamu a arrêté ici la réponse du modèle parce qu’il écrivait les mêmes mots encore et encore. Faites relire la page par un autre modèle, ou faites-la d’abord pivoter ou recadrez-la.',
		noPreview: 'Pas d’aperçu pour ce type de fichier.',
		notDone: 'Pas encore lu.',
		saved: 'Enregistré ; les fichiers de résultats suivent dans quelques secondes.',
		pieceReviewed: (label: string) => `${label}, relu`,
		pieceNumbered: (number: string, label: string) => `${number}, ${label}`,
		zoomOutShortcut: '−',
		zoomInShortcut: '+',
		zoomFitShortcut: '0',
		zoomIn: 'Agrandir',
		zoomOut: 'Réduire',
		zoomHint: (key: string) =>
			`${key} + molette : zoomer · glisser : déplacer · double-clic : agrandir`,
		turnLeft: 'Faire pivoter la page vers la gauche',
		turnRight: 'Faire pivoter la page vers la droite',
		regionsShow: 'Afficher les zones de texte',
		regionsHint:
			'Encadre les blocs, les lignes et les mots que le modèle a situés sur la page ; choisissez-en un pour trouver son texte',
		regionsFallback:
			'Ce modèle n’a pas situé le texte sur cette page : comparez le texte à la page entière.',
		regionsLabel: 'Zones de texte de la page : les flèches passent de l’une à l’autre',
		regionMarked: 'Marqué dans le texte.',
		regionNotPlaced:
			'Non marqué dans le texte : ces mots y figurent plusieurs fois, ou pas exactement tels qu’ils ont été lus.',
		regionNotPlacedCorrected:
			'Non marqué dans le texte : la page a été corrigée, et ces mots n’y figurent plus une seule fois tels qu’ils ont été lus.',
		regionEstimated:
			'Approximatif : le modèle n’a situé que le bloc entier, ses lignes et ses mots sont donc estimés.',
		regionClose: 'Fermer',
		regionEdit: {
			ownHint:
				'Affiche les zones que vous avez tracées sur la page, et permet d’en tracer d’autres',
			/** The switch where a page has only the researcher's own regions. */
			showOwn: 'Afficher les zones',
			draw: 'Tracer une zone',
			drawHint:
				'Faites glisser sur la page pour encadrer une partie. Appuyez de nouveau pour placer un cadre au milieu de la page et le déplacer avec les flèches.',
			drawing:
				'Faites glisser sur la page pour tracer le cadre, ou appuyez de nouveau sur « Tracer une zone » pour en placer un au milieu. Échap annule.',
			adjusting: (shift: string) =>
				`Faites glisser le cadre pour le déplacer, ou ses coins et ses côtés pour en changer la taille. Au clavier : les flèches le déplacent, ${shift} et les flèches changent sa taille, Entrée enregistre, Échap annule.`,
			box: 'Le cadre de la zone',
			moveResize: 'Déplacer ou changer la taille',
			done: 'Terminé',
			cancel: 'Annuler',
			remove: 'Supprimer',
			putBack: 'Remettre le cadre du modèle',
			adjusted:
				'Vous avez déplacé ce cadre ou changé sa taille. Celui du modèle est conservé et peut être remis.',
			yours: 'Votre zone',
			ownName: (text: string) => (text ? `Votre zone : ${text}` : 'Votre zone'),
			adjustedName: (text: string) => `${text} (votre cadre)`,
			text: 'Ce qui est écrit ici (facultatif)',
			textHint: (keys: string) => `Enregistré quand vous quittez le champ, ou avec ${keys}.`,
			moveCard: 'Déplacer ce panneau',
			moveCardHint:
				'Faites glisser pour écarter ce panneau, ou utilisez les flèches haut et bas. Un double-clic le remet en place.',
			menu: 'Que faire de cette zone',
			copyText: 'Copier son texte',
			read: 'Relire cette zone…',
			saved: 'Zone enregistrée.',
			removed: 'Zone supprimée.',
			putBackDone: 'Le cadre du modèle est remis.',
			noPositions:
				'Ce modèle n’a pas situé le texte sur cette page : comparez le texte à la page entière, ou tracez une zone vous-même.',
			noneYet:
				'Aucune zone sur cette page pour l’instant. Tracez-en une autour d’une partie à noter.',
			said: {
				right: 'Déplacé à droite',
				left: 'Déplacé à gauche',
				up: 'Déplacé vers le haut',
				down: 'Déplacé vers le bas',
				wider: 'Plus large',
				narrower: 'Plus étroit',
				taller: 'Plus haut',
				shorter: 'Moins haut'
			}
		},
		play: 'Lire',
		pausePlayback: 'Pause',
		position: 'Position dans ce segment',
		noAudio: 'Ce segment n’a pas pu être lu.',
		lines: 'Lignes de la transcription',
		noTimings:
			'Ce modèle n’a pas donné de minutage : les lignes ne peuvent pas suivre l’enregistrement.',
		reviewedOf: (n: number, total: number) => `${n} relu${n > 1 ? 's' : ''} sur ${total}`,
		readingText: 'Texte lu',
		correcting: 'Correction',
		noText: '(aucun texte)',
		speakers: 'Locuteurs',
		speakersHint:
			'Donnez de vrais noms aux étiquettes du modèle. Ils les remplacent ici et dans chaque fichier ; le texte du modèle lui-même est conservé.',
		speakerPlaceholder: 'Nom',
		speakerName: (label: string) => `Nom pour ${label}`,
		speakerRole: (label: string) => `Rôle pour ${label}`,
		speakerRoles: {
			none: 'Sans rôle',
			interviewer: 'Enquêteur / Enquêtrice',
			interlocutor: 'Interlocuteur / Interlocutrice',
			interpreter: 'Interprète',
			other: 'Autre participant'
		},
		saveNames: 'Enregistrer les noms',
		namesSaved: 'Noms enregistrés ; les fichiers de résultats suivent dans quelques secondes.',
		speakersPieces:
			'Cet enregistrement a été envoyé en plusieurs segments : une même étiquette peut désigner une personne différente dans chacun. Les noms s’appliquent à tout l’enregistrement.',
		yourCorrections: 'Vos corrections',
		answers: 'Réponses',
		noneFound: 'Rien de relevé',
		onePerLine: 'Un par ligne.',
		reviewedShortcut: '↵',
		markNotReviewed: 'Marquer comme non relu',
		pages: 'Pages',
		differences: (n: number) => (n <= 1 ? `${n} différence` : `${n} différences`),
		noDifferences: 'Les modèles concordent',
		previousDifference: 'Différence précédente',
		nextDifference: 'Différence suivante',
		differenceOf: (n: number, total: number) => `${n} sur ${total}`,
		disagree: 'Les modèles lisent ce passage différemment',
		corrected_here: 'Vous avez corrigé ce passage',
		useReading: 'Mettre dans le texte',
		showReadings: 'Afficher les versions à cet endroit',
		copyCompared: 'Copier tout le texte comparé',
		compareMenu: 'Que faire dans le texte comparé',
		inUse: 'Dans le texte',
		ownReading: 'Votre propre lecture',
		ownReadingPlaceholder: 'Ce que porte la source',
		apply: 'Appliquer',
		readingKept: 'Le texte du modèle est conservé ; votre choix est enregistré comme correction.',
		modelText: (label: string) => `${label}, texte du modèle`,
		models: 'Modèles',
		legendDiffer: 'Les modèles divergent',
		legendCorrected: 'Votre correction',
		fitWidth: 'Ajuster à la largeur',
		compare: 'Comparer',
		compareWith: 'Texte comparé',
		closeCompare: 'Fermer la comparaison',
		resizeSource: 'Redimensionner la source et le texte',
		resizeCompare: 'Redimensionner le texte et le texte comparé',
		addedHere: 'Un autre modèle ajoute des mots ici',
		leftOutHere: 'Ce modèle omet des mots ici',
		pickReading: 'Choisir la bonne version',
		moveReadings: 'Déplacer cette boîte (faites-la glisser ou utilisez les flèches)',
		original: 'Texte d’origine',
		changedHere: 'La correction a modifié ce passage',
		legendChanged: 'Modifié par rapport à l’original',
		originalSiglum: 'O',
		contentsTitle: 'Table des matières',
		entries: (n: number) => (n <= 1 ? `${n} entrée` : `${n} entrées`),
		entryPages: 'Pages',
		entryTitle: 'Titre',
		addEntry: 'Ajouter une entrée',
		removeEntry: 'Retirer cette entrée',
		goToPage: (page: string) => `Afficher la page ${page}`,
		pageReading: 'Lu sur cette page',
		pageNote: 'Aussi sur cette page',
		notCombined: 'Les pages n’ont pas encore été regroupées.',
		editEntries: 'Corriger les entrées',
		search: 'Rechercher',
		searchShortcut: 'F',
		copyText: 'Copier le texte',
		copyTextHint: 'Copier le texte : le texte affiché, en texte brut, avec vos corrections',
		copyMenu: 'Autres façons de copier le texte',
		copyShown: 'Copier le texte affiché',
		copyDocument: 'Copier le texte de tout le document',
		textCopied: 'Texte copié.',
		documentCopied: 'Le texte de tout le document est copié.',
		searchText: 'Rechercher dans ce document',
		searchEntries: 'Rechercher dans les entrées',
		found: (n: number) => (n <= 1 ? `${n} trouvé` : `${n} trouvés`),
		foundAt: (at: number, n: number) => `${at} sur ${n}`,
		notFound: 'Introuvable',
		previousMatch: 'Occurrence précédente',
		nextMatch: 'Occurrence suivante',
		listMatches: 'Liste',
		listMatchesHint: 'Lister les occurrences par page',
		matches: 'Occurrences',
		moreMatches: (shown: number, n: number) => `Les ${shown} premières sur ${n} sont listées.`,
		closeSearch: 'Fermer la recherche',
		entriesFound: (n: number, total: number) =>
			`${n} ${n <= 1 ? 'entrée' : 'entrées'} sur ${total}`,
		noEntryFound: 'Aucune entrée ne contient ces mots.',
		searchAnswers: 'Rechercher dans les réponses',
		searchAnswersAndText: 'Rechercher dans les réponses et le document',
		answersFound: (n: number, total: number) =>
			`${n} ${n <= 1 ? 'réponse' : 'réponses'} sur ${total}`,
		inDocument: (n: number) => `${n} dans le document`,
		noAnswerFound: 'Aucune réponse ne contient ces mots.',
		rowsTitle: 'Lignes de cette page',
		rows: (n: number) => (n <= 1 ? `${n} ligne` : `${n} lignes`),
		rowNumber: 'N°',
		rowActions: 'Ligne',
		noRows: 'Aucune entrée n’a été relevée sur cette page.',
		rowsNotRead:
			'Cette page n’a pas pu être lue : ses entrées manquent. Relancez-la depuis la page du traitement.',
		addRow: 'Ajouter une ligne',
		insertRow: (n: number) => `Ajouter une ligne après la ligne ${n}`,
		removeRow: (n: number) => `Retirer la ligne ${n}`,
		cell: (column: string, n: number) => `${column}, ligne ${n}`,
		noChoice: 'Aucun',
		rowsBy: 'Lignes relevées par',
		rowsKept:
			'Chaque modification est enregistrée aussitôt, à part des lignes du modèle, qui restent telles quelles. Séparez les noms d’une liste par des points-virgules.'
	},
	/** Corriger avec un modèle un passage sélectionné dans la vérification d’un texte. */
	passage: {
		menu: 'Que faire du texte sélectionné',
		copy: 'Copier',
		correct: 'Corriger ce passage avec un modèle…',
		button: 'Corriger avec un modèle…',
		buttonHint:
			'Demander à un modèle de corriger le texte sélectionné. Rien ne change tant que vous n’acceptez pas sa proposition.',
		title: 'Corriger un passage avec un modèle',
		passage: 'Passage sélectionné',
		context: 'Contexte envoyé avec lui, à ne pas modifier',
		chars: (n: number) => (n <= 1 ? `${n} caractère` : `${n} caractères`),
		sentCloud: (provider: string, context: number) =>
			`Envoyé à ${provider} : le passage sélectionné et jusqu’à ${context} caractères avant et après lui, pris sur la même page ou partie et signalés comme contexte que le modèle ne doit pas modifier. Rien d’autre du document n’est envoyé.`,
		sentOffline: (model: string) => `Lu sur cet ordinateur par ${model} ; rien n’est envoyé.`,
		sentServer: (server: string, host: string, context: number) =>
			`Envoyé au serveur « ${server} » à l’adresse ${host} : le passage sélectionné et jusqu’à ${context} caractères avant et après, pris dans la même page ou partie et signalés comme un contexte que le modèle ne doit pas modifier. Rien d’autre du document n’est envoyé.`,
		cut: 'La sélection débordait du texte de cette page ou partie : seul ce texte est pris.',
		tooShort: (n: number) => `Sélectionnez au moins ${n} lettres ou chiffres.`,
		tooLong: (n: number, max: number) =>
			`La sélection compte ${n} caractères. ${max} au plus sont envoyés à la fois, pour que le passage corrigé revienne entier en une seule réponse ; corrigez un texte plus long avec un traitement de correction.`,
		costAbout: (usd: string) => `Environ ${usd}`,
		costStored: 'Déjà demandé : la proposition gardée est montrée de nouveau, sans frais.',
		costOffline: 'Sur cet ordinateur, sans frais.',
		costUnknown: 'Ce modèle n’a pas de prix publié.',
		noKey: (provider: string) => `Ajoutez d’abord une clé pour ${provider} dans Paramètres.`,
		notInstalled: (model: string) => `Téléchargez d’abord ${model} dans Paramètres.`,
		ask: 'Demander une proposition',
		waiting: (model: string) => `En attente de ${model}…`,
		stop: 'Ne plus attendre',
		stopped:
			'Vous n’attendez plus. Si la réponse arrive quand même, elle est gardée, et redemander ne coûtera rien.',
		ready: 'Proposition prête.',
		proposal: 'Correction proposée, modifications signalées',
		removed: 'supprimé',
		added: 'ajouté',
		notes: {
			context_removed: 'Le modèle a renvoyé une partie du contexte ; elle a été retirée.',
			commentary_removed:
				'Le modèle a ajouté ses propres mots autour du passage ; ils ont été retirés.',
			length_changed:
				'La proposition est bien plus longue ou plus courte que le passage : vérifiez-la de près.',
			unchanged: 'Le modèle n’a rien trouvé à corriger.'
		},
		accept: 'Accepter',
		edit: 'Modifier avant d’accepter',
		editLabel: 'Correction proposée, à modifier',
		discard: 'Écarter',
		failed: (reason: string) =>
			`Pas de proposition (${reason}). Une réponse qui n’est pas une correction du passage n’est pas proposée : réessayez, ou essayez un autre modèle ou un autre prompt.`,
		changed:
			'Le texte sélectionné a changé pendant que le modèle répondait : la proposition n’a pas été appliquée.',
		lookAgain: 'Revoir le texte',
		accepted: 'Passage corrigé ; les fichiers de résultats suivent dans quelques secondes.',
		undone: 'Correction du passage annulée.'
	},
	regionReading: {
		title: 'Relire cette zone',
		picture: 'La partie de la page qui sera lue',
		noPicture: 'La partie de la page à l’intérieur du cadre sera lue.',
		readBy: (model: string) => `Lu par ${model}`,
		change: 'Choisir un autre modèle',
		defaultPrompt: 'Par défaut',
		sentCloud: (provider: string) =>
			`Seule cette partie de la page est envoyée à ${provider}, sous forme d’image. Rien d’autre du document n’est envoyé.`,
		sentOffline: 'Lu sur cet ordinateur ; rien n’est envoyé.',
		sentServer: (server: string, host: string) =>
			`Seule cette partie de la page est envoyée au serveur « ${server} » à l’adresse ${host}, sous forme d’image. Rien d’autre du document n’est envoyé.`,
		costAbout: (usd: string) => `Environ ${usd}.`,
		costOffline: 'Gratuit, sur cet ordinateur.',
		costStored: 'Déjà lu : sans frais.',
		costUnknown: 'Ce modèle n’a pas de prix publié.',
		noKey: (provider: string) => `Ajoutez d’abord une clé pour ${provider} dans Paramètres.`,
		notInstalled: (model: string) => `Téléchargez d’abord ${model} dans Paramètres.`,
		noModel:
			'Aucun de vos modèles ne lit les images de pages. Ajoutez une clé dans Paramètres, ou téléchargez un modèle qui fonctionne sur cet ordinateur.',
		read: 'Lire',
		waiting: (model: string) => `${model} lit cette partie de la page…`,
		stop: 'Arrêter',
		stopped: 'Arrêté. Si la réponse arrive quand même, elle est gardée, et relire ne coûtera rien.',
		ready: 'Lecture prête.',
		answer: 'Ce que le modèle a lu',
		replaced: 'Les mots actuels du texte de la page, et les nouveaux',
		removed: 'supprimé',
		added: 'ajouté',
		useRegion: 'En faire le texte de cette zone',
		useText: 'Remplacer ces mots dans le texte de la page',
		edit: 'Modifier d’abord',
		editLabel: 'Ce que le modèle a lu, à modifier',
		copy: 'Copier',
		copied: 'Copié.',
		discard: 'Écarter',
		close: 'Fermer',
		nowhere:
			'Kalamu ne sait pas exactement où se trouvent les mots de cette zone dans le texte de la page : vous pouvez copier cette lecture, mais pas la mettre dans le texte.',
		failed: (reason: string) =>
			`Rien à proposer (${reason}). Réessayez, ou choisissez un autre modèle.`,
		changed: 'Les mots du texte de la page ont changé pendant la lecture : rien n’a été remplacé.',
		lookAgain: 'Revoir le texte',
		acceptedRegion: 'Le texte de la zone est enregistré.',
		acceptedText: 'Mots remplacés ; les fichiers de résultats suivent dans quelques secondes.',
		undone: 'Lecture de la zone annulée.'
	},
	prompts: {
		title: 'Prompts',
		backToNewJob: 'Retour au nouveau traitement',
		hint: 'Chaque tâche est livrée avec des prompts éprouvés. Modifiez-en un pour l’adapter ; votre version le remplace jusqu’à ce que vous le réinitialisiez. Variables : {languages}, {speakers}.',
		builtin: 'Par défaut',
		modified: 'Modifié',
		own: 'Le vôtre',
		name: 'Nom',
		description: 'Description',
		instructions: 'Instructions (prompt système)',
		userPrompt: 'Requête envoyée avec chaque page',
		userPromptDocument: 'Requête envoyée avec chaque document',
		question: 'Sur quoi porte votre recherche ?',
		questionHint:
			'Facultatif. Envoyé avec chaque document : vous l’écrivez une fois pour tous vos entretiens. Un texte écrit dans Analyser cet entretien le remplace.',
		themes: 'Vos propres thèmes ou votre guide d’entretien',
		themesHint:
			'Facultatif. Un thème par ligne, envoyé avec chaque document. Des thèmes écrits dans Analyser cet entretien les remplacent.',
		mergeInstructions: 'Instructions pour regrouper les pages',
		dense: 'Pages chargées de texte',
		denseHint:
			'Pour les journaux et autres pages aux colonnes serrées. Quand un traitement lit plusieurs pages par appel, il en regroupe moins, pour que la réponse ait la place de tout leur texte.',
		save: 'Enregistrer',
		duplicate: 'Dupliquer',
		copyName: (name: string) => `${name} (copie)`,
		newPrompt: 'Nouveau prompt',
		newName: 'Mon prompt',
		task: 'Utilisé pour',
		taskHint:
			'Un prompt appartient à une tâche : Nouveau traitement le propose quand cette tâche est choisie.',
		newHint:
			'Écrivez vos instructions. La requête et, pour une analyse ou une table des matières, ses champs partent du prompt par défaut de cette tâche ; modifiez-les au besoin.',
		instructionsPlaceholder:
			'Par exemple : Vous lisez des pages de journaux imprimés d’Afrique occidentale française, de 1940 à 1960. Transcrivez le texte tel qu’il est imprimé, colonne par colonne, en gardant l’orthographe d’origine.',
		discard: 'Abandonner',
		reset: 'Rétablir la version par défaut',
		/** The questions before a prompt's own version is removed (#388). */
		resetConfirm: (name: string) =>
			`Rétablir la version par défaut de « ${name} » ? Votre version est supprimée ; les traitements déjà faits gardent le prompt qu’ils ont utilisé.`,
		delete: 'Supprimer',
		deleteConfirm: (name: string) =>
			`Supprimer le prompt « ${name} » ? Cette action est définitive ; les traitements déjà faits gardent le prompt qu’ils ont utilisé.`,
		export: 'Exporter…',
		import: 'Importer…',
		imported: (n: number) => (n <= 1 ? `${n} importé` : `${n} importés`),
		saved: 'Enregistré',
		unsaved: 'Modifications non enregistrées',
		analysisHint:
			'Une analyse est un ensemble de champs à remplir pour chaque document. Créez un nouveau prompt, ou dupliquez l’une de celles-ci pour partir d’elle.',
		contentsHint:
			'Une table des matières se fait en deux étapes : des instructions pour lire chaque page, et des instructions pour regrouper les pages. Chaque entrée a un titre et des pages ; les champs ci-dessous ajoutent ce que vous voulez pour chacune.',
		dictionary: 'Dictionnaire',
		dictionaryHint:
			'Envoyé quand vous demandez à un modèle de proposer des regroupements dans le dictionnaire d’un projet. Modifiez les instructions pour changer ce qu’il regroupe ; la réinitialisation rétablit la version par défaut.',
		dictionaryFields:
			'Les champs de la réponse sont fixes (les lignes de chaque groupe, un libellé, une justification et un degré de certitude), car le dictionnaire les lit. Les instructions disent quoi regrouper.',
		translated:
			'Traduction pour la lecture. Le modèle reçoit ce prompt en anglais, tel qu’il est enregistré.',
		translatedMarks:
			'Les marques et les valeurs que le modèle doit écrire, comme [illegible] ou les choix d’un champ, sont laissées en anglais.',
		showOriginal: 'Afficher l’original',
		showTranslation: 'Afficher la traduction',
		duplicateTranslated: 'Dupliquer en français',
		duplicateTranslatedHint:
			'Crée un prompt à vous avec ce texte et les noms des champs en français, envoyé au modèle tel qu’il est écrit.'
	},
	fields: {
		title: 'Champs',
		hint: 'Ce qu’il faut relever dans chaque document. Chaque champ devient une colonne dans l’export en tableur.',
		name: 'Nom',
		kind: 'Réponse',
		kinds: {
			text: 'Texte',
			list: 'Liste de noms ou de termes',
			choice: 'Un choix',
			choices: 'Plusieurs choix',
			cited: 'Passages cités du texte'
		},
		citedNote:
			'Kalamu vérifie chaque citation mot pour mot dans le texte. Le contenu de chaque entrée vient avec le prompt prêt à l’emploi et ne se modifie pas ici.',
		max: 'Au plus',
		values: 'Choix, séparés par des virgules',
		valuesPlaceholder: 'Positive, Neutre, Négative',
		instructions: 'Ce qui relève de ce champ',
		instructionsPlaceholder:
			'Par exemple : villes, villages et régions ; les mosquées comptent comme des lieux.',
		reason: 'Demander une justification',
		remove: (label: string) => `Retirer ${label || 'ce champ'}`,
		up: 'Monter',
		down: 'Descendre',
		add: 'Ajouter un champ',
		rowsToggle: 'Une ligne par entrée',
		rowsHint:
			'Pour un registre, un annuaire ou une liste de noms : chaque page est lue séparément, et chaque entrée de la page devient une ligne dont les colonnes sont les champs ci-dessous. Désactivé, l’analyse répond une fois par document.',
		rowsLabel: 'Entrées',
		rowsInstructions: 'Chaque entrée de cette page, une ligne par entrée, dans l’ordre de lecture.',
		rowsWhich: 'Les entrées à relever',
		columns: 'Colonnes',
		columnsHint:
			'Ce qu’il faut relever dans chaque entrée. Chaque colonne devient une colonne du tableur exporté, avec la page et la place de l’entrée sur la page.',
		firstColumn: 'Nom',
		addColumn: 'Ajouter une colonne',
		removeColumn: (label: string) => `Retirer ${label || 'cette colonne'}`,
		templates: {
			summary: {
				label: 'Résumé',
				instructions: 'Ce que dit ce document en particulier : qui, quoi, où, quand.'
			},
			people: { label: 'Personnes', instructions: 'Les personnes nommées dans le document.' },
			places: { label: 'Lieux', instructions: 'Les lieux nommés dans le document.' },
			organisations: {
				label: 'Organisations',
				instructions:
					'Associations, partis, administrations, entreprises, institutions religieuses.'
			},
			keywords: {
				label: 'Mots-clés',
				instructions: 'Les termes que l’on chercherait, précis plutôt que généraux.'
			},
			tone: {
				label: 'Tonalité',
				instructions: 'La manière dont le document présente son sujet principal.'
			},
			custom: { label: 'Autre', instructions: '' }
		},
		toneValues: ['Positive', 'Neutre', 'Négative', 'Mitigée']
	},
	/** Paramètres › Dépenses (#281). */
	qda: {
		title: 'Pour NVivo, MAXQDA ou ATLAS.ti',
		lede: 'Un projet REFI-QDA (.qdpx) que ces logiciels importent : chaque texte, et chaque citation comme un passage codé sous cette analyse, son champ et son thème. Chaque passage indique que le modèle l’a proposé, et si vous l’avez vérifié. Fait à partir de ce que Kalamu garde ; rien n’est envoyé.',
		export: 'Exporter comme projet REFI-QDA…',
		exportOf: (label: string) => `Exporter ${label} comme projet REFI-QDA…`,
		exported:
			'Projet REFI-QDA enregistré. Dans votre logiciel, ses codes sont rangés sous un code au nom de l’analyse : vérifiez-les avant de vous y fier.'
	},
	spending: {
		title: 'Dépenses',
		lede: 'Ce que votre travail a coûté, mois par mois, d’après le relevé que Kalamu tient sur cet ordinateur de chaque appel payé. Les prix sont en dollars américains, tels que les fournisseurs les fixent ; les montants sont calculés par Kalamu à partir d’eux, ce ne sont pas les factures des fournisseurs.',
		limitsTitle: 'Limites',
		defaultCeiling: 'Arrêter un traitement à ($US)',
		defaultCeilingHint:
			'Proposé au lancement dans Nouveau traitement, et appliqué à tout traitement lancé sans plafond propre : les étapes d’une chaîne de traitement, la suite d’un échantillon. Vide : aucun.',
		monthCeiling: 'Arrêter tout travail dans un mois à ($US)',
		monthCeilingHint:
			'Quand ce qu’ont coûté ce mois-ci tous les traitements et la recherche par le sens atteint ce montant, chaque traitement se met en pause avant son prochain appel payant et dit pourquoi. Les appels déjà envoyés sont payés. Les mois suivent le calendrier de cet ordinateur. Vide : aucun.',
		pastEstimate: 'Mettre en pause un traitement dont le coût dépasse nettement l’estimation',
		pastEstimateHint:
			'Un traitement qui a coûté la moitié de plus que son estimation, et au moins dix cents de plus, se met en pause et dit pourquoi. Reprendre le laisse continuer.',
		reportTitle: 'Ce qui a été dépensé',
		year: 'Année',
		allYears: 'Toutes les années',
		month: 'Mois',
		cost: 'Coût',
		notPriced: 'Sans prix',
		here: 'Sur cet ordinateur',
		hereShare: 'Sur cet ordinateur, rien à payer',
		byProvider: 'Par fournisseur',
		byProject: 'Par projet',
		noProject: 'Hors projet',
		calls: (n: number) => (n === 1 ? '1 appel' : `${n} appels`),
		total: (amount: string) => `${amount} au total`,
		unpricedNote:
			'Les appels sur cet ordinateur, à un moteur de Kalamu ou à un serveur personnel installé là sans prix, ne coûtent rien et sont comptés à part. Les appels à un serveur personnel sur le réseau sans prix sont « sans prix » : ils sont comptés à part et jamais additionnés comme s’ils ne coûtaient rien.',
		earlierNote: (day: string) =>
			`Les dépenses antérieures au ${day} ont été comptées d’après les traitements et projets que Kalamu conservait ce jour-là ; les traitements supprimés auparavant ne sont pas comptés.`,
		nothing: 'Aucune dépense pour l’instant.',
		export: 'Exporter en tableur…',
		exportTitle:
			'Chaque appel payé de l’année affichée, en classeur Excel accompagné d’un fichier CSV.',
		exportName: 'Dépenses Kalamu',
		exported: 'Dépenses exportées.',
		ceiling: 'Arrêter à ($US)',
		ceilingHint:
			'Le traitement se met en pause dès que son coût atteint ce montant ; les appels déjà envoyés sont payés, et un lot déjà envoyé l’est à son retour. Vide : aucun plafond.',
		ceilingAnalysis:
			'Chaque traitement de la lecture et de l’analyse qui la suit prend le plafond fixé dans Paramètres › Dépenses.',
		ceilingNotice: (limit: string, spent: string) =>
			`Mis en pause par Kalamu : ce traitement a coûté ${spent}, ce qui atteint son plafond de ${limit}. Plus rien n’a été envoyé ; les segments terminés sont enregistrés, et rien n’est envoyé ni payé deux fois. Pour continuer, fixez un plafond plus élevé ou aucun.`,
		newCeiling: 'Nouveau plafond ($US)',
		resumeWith: 'Reprendre avec ce plafond',
		resumeWithout: 'Reprendre sans plafond',
		ceilingAbove: (spent: string) =>
			`Fixez un plafond supérieur à ${spent}, ce que le traitement a déjà coûté.`,
		pastEstimateNotice: (estimate: string, spent: string) =>
			`Mis en pause par Kalamu : ce traitement a coûté ${spent}, bien au-delà de son estimation de ${estimate}. Vérifiez le coût des segments terminés avant de continuer. Reprendre le laisse continuer, et il n’est plus mis en pause pour cette raison.`,
		monthNotice: (limit: string, spent: string) =>
			`Mis en pause par Kalamu : votre travail a coûté ${spent} ce mois-ci, ce qui atteint le plafond mensuel de ${limit} fixé dans Paramètres › Dépenses. Plus rien n’a été envoyé ; les segments terminés sont enregistrés, et rien n’est envoyé ni payé deux fois. Pour continuer, relevez le plafond mensuel ou supprimez-le ; il vaut pour tous les traitements.`,
		newMonthCeiling: 'Nouveau plafond mensuel ($US)',
		resumeWithMonth: 'Reprendre avec ce plafond mensuel',
		resumeWithoutMonth: 'Reprendre sans plafond mensuel',
		monthCeilingAbove: (spent: string) =>
			`Fixez un plafond mensuel supérieur à ${spent}, ce que ce mois a déjà coûté.`
	},
	settings: {
		title: 'Paramètres',
		lede: 'Clés, modèles hors ligne, autres serveurs, traitement, dépenses, apparence et langue.',
		tabsLabel: 'Sections des paramètres',
		tabs: {
			keys: 'Clés d’API',
			offline: 'Modèles hors ligne',
			servers: 'Autres serveurs',
			general: 'Général',
			spending: 'Dépenses',
			about: 'À propos'
		},
		welcomeTitle: 'Bienvenue dans Kalamu',
		welcomeLede:
			'Pour lire vos documents et vos enregistrements, Kalamu a besoin d’un modèle. Choisissez l’une des deux façons de commencer ; vous pourrez ajouter l’autre plus tard.',
		welcomeOffline: 'Utiliser un modèle sur cet ordinateur',
		welcomeOfflineHint:
			'Gratuit, sans compte. Rien ne quitte votre ordinateur. Le modèle se télécharge une seule fois ; il est plus lent qu’un modèle en ligne.',
		welcomeKey: 'Ajouter la clé d’un service en ligne',
		welcomeKeyHint:
			'Plus rapide et souvent plus juste. Vous ouvrez un compte chez le fournisseur, qui facture ce que vous utilisez, et vos fichiers lui sont envoyés.',
		welcomeGuide: 'Vous découvrez ces outils ? Le guide explique chaque étape.',
		aboutGuide: 'Pas à pas, de l’installation de Kalamu à l’export des résultats vérifiés.',
		aboutCite: 'Pour citer Kalamu dans une publication, indiquez la version ci-dessus et son DOI :',
		keysTitle: 'Clés d’API',
		keysHint: (keychain: string) =>
			`Les clés sont conservées dans ${keychain} et envoyées seulement à leur fournisseur. Les fichiers vont directement de cet ordinateur au fournisseur que vous choisissez.`,
		keySaved: 'Enregistrée',
		keyMissing: 'Aucune clé',
		keyPlaceholder: 'Collez la clé',
		save: 'Enregistrer',
		test: 'Tester',
		remove: 'Retirer',
		removeKeyAsk: (provider: string, keychain: string) =>
			`Retirer la clé ${provider} ? La clé enregistrée dans ${keychain} sera supprimée. Pour utiliser de nouveau ${provider}, il faudra coller une clé.`,
		getKey: 'Obtenir une clé',
		testOk: (n: number) =>
			n <= 1
				? `La clé fonctionne : ${n} modèle disponible`
				: `La clé fonctionne : ${n} modèles disponibles`,
		more: 'Plus de choix',
		perMinute: 'Requêtes par minute, au plus',
		perMinuteNone: 'Sans limite',
		perMinuteHint:
			'Pour un compte dont l’offre permet peu de requêtes par minute. Laissé vide, Kalamu envoie aussi vite que le fournisseur répond, et ralentit de lui-même pour tous les traitements quand le fournisseur le demande.',
		offlineTitle: 'Travailler hors ligne',
		whisperTitle: 'Transcription avec Whisper',
		tesseractTitle: 'Extraction de texte avec Tesseract',
		tesseractHint: (version: string) =>
			`Tesseract ${version} lit les pages imprimées sur cet ordinateur : rien n’est envoyé, aucune clé ni aucun compte n’est nécessaire, et il fonctionne sans connexion internet une fois une langue téléchargée. Il est fait pour l’imprimé net ; l’écriture manuscrite, les pages pâlies ou abîmées et les mises en page complexes se lisent mieux avec un modèle en ligne. Sa vitesse dépend du processeur de cet ordinateur : d’environ une seconde à plusieurs secondes par page. Il ne détecte pas la langue : téléchargez chaque langue que vous lisez, puis choisissez-la dans Nouveau traitement.`,
		latinScript: (languages: string) =>
			`Langues écrites en lettres latines sans modèle propre : ${languages}`,
		noLanguageData: 'Aucune langue téléchargée pour l’instant.',
		ocrTitle: 'Extraction de texte avec des modèles OCR',
		ocrHint:
			'De petits modèles de vision entraînés à lire des pages, qui s’exécutent sur cet ordinateur : rien n’est envoyé, aucune clé ni aucun compte n’est nécessaire, et ils fonctionnent sans connexion internet une fois téléchargés. Ils lisent bien mieux que Tesseract l’imprimé abîmé, les vieux journaux en colonnes, les tableaux et les mises en page mêlées, mais ils sont bien plus lents : de quelques dizaines de secondes à plus d’une minute par page, selon le processeur de cet ordinateur, sa mémoire et la quantité de texte sur la page. Sur un Mac, et sous Windows et Linux quand Kalamu trouve un processeur graphique qu’il peut utiliser, ils s’exécutent sur le processeur graphique et vont plusieurs fois plus vite. Comme tout modèle de langue, ils peuvent écrire du texte qui n’est pas sur la page : comparez les pages douteuses avec Tesseract ou un modèle en ligne. Pour l’imprimé net, Tesseract est plus rapide ; pour de gros volumes, un modèle en ligne.',
		ocrSpeed: (seconds: number, graphics: boolean) =>
			`Sur cet ordinateur${graphics ? ', avec son processeur graphique' : ''} : environ ${seconds} s par page, d’après les dernières pages lues.`,
		ocrGraphics: (name: string) =>
			`Faire tourner Whisper, les modèles OCR et les modèles de langue sur le processeur graphique (${name})`,
		ocrGraphicsHint:
			'En général plus rapide que le processeur, souvent plusieurs fois. Seuls les modèles dont on sait qu’ils lisent correctement sur ce processeur graphique l’utilisent ; les autres lisent avec le processeur. Si une page y échoue, Kalamu la relit avec le processeur et s’en tient au processeur jusqu’à son prochain démarrage. Les modèles de langue hors ligne ci-dessous suivent aussi ce choix, en y plaçant autant du modèle que sa mémoire en contient, de même que Whisper sous Windows et Linux : un enregistrement qui y échoue est retranscrit avec le processeur. Désactivez cette option pour laisser le processeur graphique libre pour d’autres tâches.',
		ocrNotTimed: 'Pas encore mesuré sur cet ordinateur : les premières pages lues le diront.',
		ocrNoEngine:
			'Cette copie de Kalamu a été compilée sans le moteur qui fait tourner les modèles OCR : les installateurs et la version du Store le contiennent.',
		ocrCpu: (missing: string) =>
			`Il manque à ce processeur ${missing}, dont les modèles OCR hors ligne ont besoin. Utilisez plutôt Tesseract ou un modèle en ligne.`,
		llmTitle: 'Analyses avec des modèles de langue',
		llmHint:
			'De petits modèles de langue de Google, qui s’exécutent sur cet ordinateur, pour les analyses, les tables des matières et les corrections : rien n’est envoyé, aucune clé ni aucun compte n’est nécessaire, et ils fonctionnent sans connexion internet une fois téléchargés. Ils sont bien moins bons que les modèles en ligne : leurs réponses sont plus pauvres, ils peuvent oublier ou inventer des noms et des faits, et ils suivent moins bien les longues consignes, alors vérifiez ce qu’ils écrivent. Ils lisent des textes d’environ 11 000 mots au plus, et des pages photographiées ; pour analyser un PDF, extrayez d’abord son texte. Ils sont lents sur le processeur, jusqu’à plusieurs minutes pour un long texte, et plusieurs fois plus rapides sur un processeur graphique : celui d’un Mac, ou sous Windows et Linux un processeur graphique que Kalamu peut utiliser ; s’il a peu de mémoire propre, il prend une partie du modèle. Chacun demande plusieurs gigaoctets de mémoire libre pendant qu’il travaille.',
		llmNoEngine:
			'Cette copie de Kalamu a été compilée sans le moteur qui fait tourner les modèles de langue hors ligne : les installateurs et la version du Store le contiennent.',
		llmCpu: (missing: string) =>
			`Il manque à ce processeur ${missing}, dont les modèles de langue hors ligne ont besoin. Utilisez plutôt un modèle en ligne.`,
		embeddingTitle: 'Recherche par le sens',
		embeddingHint:
			'Un petit modèle de Google, qui s’exécute sur cet ordinateur, grâce auquel la recherche d’un projet trouve des passages d’après ce qu’ils veulent dire, pas seulement d’après leurs mots, et qui dessine la carte de ses documents : rien n’est envoyé, aucune clé ni aucun compte n’est nécessaire, et il fonctionne sans connexion internet une fois téléchargé. Il lit plus d’une centaine de langues. Il est rapide, même sur le processeur, et demande moins d’un gigaoctet de mémoire libre pendant qu’il travaille.',
		embeddingNoEngine:
			'Cette copie de Kalamu a été compilée sans le moteur qui fait tourner la recherche par le sens hors ligne : les installateurs et la version du Store le contiennent.',
		embeddingCpu: (missing: string) =>
			`Il manque à ce processeur ${missing}, dont la recherche par le sens hors ligne a besoin. Choisissez plutôt un modèle en ligne pour elle.`,
		embeddingName: 'EmbeddingGemma 2',
		embeddingDescription:
			'Le modèle de Google qui rapproche les textes de sens voisin, pour les textes seulement, dans plus d’une centaine de langues.',
		addLanguageData: 'Télécharger une langue pour Tesseract',
		askedByNewJob: 'Nouveau traitement a besoin de cette langue. Téléchargez-la ici.',
		findLanguageData: 'Chercher une langue par son nom',
		oneDownload:
			'Un téléchargement à la fois : le suivant pourra commencer une fois celui-ci terminé.',
		offlineHint:
			'Whisper s’exécute sur cet ordinateur : les enregistrements ne le quittent jamais, aucune clé ni aucun compte n’est nécessaire, et il fonctionne sans connexion internet une fois un modèle téléchargé. Il est plus lent que les modèles en ligne et ne sait pas identifier les locuteurs. Large v3 Turbo convient à la plupart des ordinateurs.',
		offlineCpu: (missing: string) =>
			`Il manque à ce processeur ${missing}, dont la transcription hors ligne a besoin. Utilisez plutôt un modèle en ligne.`,
		modelInstalled: 'Téléchargé',
		modelMissing: 'Non téléchargé',
		modelDownloading: (pct: number) => `Téléchargement… ${pct} %`,
		modelStarting: 'Début du téléchargement…',
		modelStopped: (pct: number) => `Interrompu à ${pct} %`,
		modelKept: (size: string) =>
			`Les ${size} déjà téléchargés sont gardés : le téléchargement reprendra à partir de là.`,
		continueDownload: 'Reprendre le téléchargement',
		discardDownload: 'Abandonner',
		modelInUse: 'Utilisé par un traitement',
		download: 'Télécharger',
		cancelDownload: 'Annuler',
		removeModel: 'Supprimer',
		size: (bytes: number) =>
			bytes >= 1e9
				? `${new Intl.NumberFormat('fr', { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(bytes / 1e9)} Go`
				: bytes > 0 && bytes < 5e5
					? 'moins de 1 Mo'
					: `${Math.round(bytes / 1e6)} Mo`,
		jobsTitle: 'Traitement',
		concurrency: 'Pages envoyées simultanément',
		concurrencyHint:
			'Prend effet à la prochaine ouverture de Kalamu. Quand un fournisseur demande à Kalamu de ralentir, tous les traitements le font d’eux-mêmes ; une limite par minute peut être fixée pour chaque fournisseur sous Clés d’API.',
		catalogTitle: 'Modèles',
		catalogUpdated: (date: string) => `Liste des modèles du ${date}`,
		catalogRefresh: 'Chercher une liste de modèles à jour',
		catalogAuto: 'Vérifier au démarrage',
		catalogRefused:
			'La dernière liste de modèles publiée par Kalamu contient des erreurs : elle n’est pas utilisée. Kalamu garde la liste ci-dessus.',
		catalogNote:
			'Les prix sont en dollars américains, tirés de la liste que publie chaque fournisseur à la date ci-dessus. Ils changent : Kalamu n’affiche donc que des estimations. Un modèle marqué « préversion » peut changer ou être retiré.',
		appearanceTitle: 'Apparence et langue',
		theme: 'Thème',
		themeSystem: 'Celui du système',
		themeLight: 'Clair',
		themeDark: 'Sombre',
		language: 'Langue de l’interface',
		languageSystem: 'Celle du système',
		languageHint:
			'Les prompts, les réponses des modèles et les fichiers écrits par Kalamu gardent leur propre langue : choisissez la langue des réponses dans Nouveau traitement.',
		aboutTitle: 'À propos',
		version: (v: string) => `Version ${v}`,
		dataFolder: 'Dossier des données',
		credits:
			'Kalamu utilise {ffmpeg} sous licence LGPL v2.1 (son {source} est publié avec chaque version), {opus} (BSD), {whisper} (MIT), les {models} (MIT), {tesseract} et ses données de langue (Apache 2.0), {leptonica} (BSD), {hayro} (MIT), {llama} (MIT), {lighton} (Apache 2.0), {glm} (MIT) et {gemma} (Apache 2.0). Les licences complètes se trouvent dans le dossier des licences installé avec l’application.',
		creditNames: {
			ffmpeg: 'FFmpeg',
			source: 'code source',
			opus: 'Opus',
			whisper: 'whisper.cpp',
			models: 'modèles Whisper',
			tesseract: 'Tesseract',
			leptonica: 'Leptonica',
			hayro: 'hayro',
			llama: 'llama.cpp',
			lighton: 'LightOnOCR-3',
			glm: 'GLM-OCR',
			gemma: 'Gemma 4'
		},
		privacy:
			'Rien n’est envoyé au développeur : ni fichiers, ni clés, ni résultats, ni données d’utilisation. Un texte produit par l’IA peut être fluide mais faux ; vérifiez un échantillon sur la source.',
		newerRelease: (version: string) => `Kalamu ${version} est disponible.`,
		releasePage: 'Les nouveautés et le téléchargement',
		hideRelease: 'Masquer jusqu’à la prochaine version',
		storageTitle: 'Réponses conservées',
		storageHint:
			'Kalamu conserve chaque réponse donnée par un modèle : une page demandée de nouveau avec les mêmes réglages ne coûte rien. Le nettoyage supprime les réponses conservées des traitements que vous avez supprimés, pour libérer de la place sur le disque ; redemander l’une de ces pages serait de nouveau payant.',
		clearUnused: 'Supprimer les résultats inutilisés',
		clearUnusedBusy: 'Disponible quand aucun traitement n’est en cours.',
		clearUnusedOk: 'Supprimer',
		clearUnusedDone: (count: number, answers: string, size: string) =>
			count === 0
				? 'Aucune réponse inutilisée à supprimer.'
				: `${answers} ${count === 1 ? 'réponse supprimée' : 'réponses supprimées'}, ${size} libérés.`,
		setAside: (path: string) =>
			`Vos paramètres n’ont pas pu être lus : Kalamu a démarré avec ses réglages par défaut. L’ancien fichier est conservé sous ${path}.`,
		clearUnusedNothing:
			'Rien à supprimer : chaque réponse conservée appartient à un traitement que vous avez gardé.',
		clearUnusedAsk: (count: number, answers: string, bytes: number) =>
			`Supprimer ${answers} ${count === 1 ? 'réponse conservée' : 'réponses conservées'} de traitements supprimés (${
				bytes < 1e6
					? 'moins de 1 Mo'
					: `environ ${
							bytes >= 1e9
								? `${new Intl.NumberFormat('fr', { maximumFractionDigits: 1, minimumFractionDigits: 1 }).format(bytes / 1e9)} Go`
								: `${Math.round(bytes / 1e6)} Mo`
						}`
			}) ? Redemander les mêmes pages serait de nouveau payant.`
	},
	database: {
		title: 'Copies de sécurité',
		hint: 'Kalamu garde des copies de sa base de données, qui contient vos traitements, vos corrections, vos projets et les réponses que vous avez payées : une chaque jour où vous ouvrez Kalamu, les trois dernières étant gardées, et une avant qu’une mise à jour ne la modifie. Elles restent sur cet ordinateur, dans ce dossier :',
		show: {
			windows: 'Afficher dans l’Explorateur de fichiers',
			macos: 'Afficher dans le Finder',
			linux: 'Afficher dans le gestionnaire de fichiers'
		},
		none: 'Aucune copie pour l’instant : la première est faite peu après l’ouverture de Kalamu.',
		listLabel: 'Copies gardées',
		kinds: {
			daily: 'Copie du jour',
			before_update: 'Avant une mise à jour',
			set_aside: 'Mise de côté',
			brought_in: 'Venue d’un autre dossier'
		},
		line: (date: string, kind: string, size: string) => `${date} · ${kind} · ${size}`,
		setAsideHint:
			'Un fichier mis de côté est votre base de données telle qu’elle était quand une copie a pris sa place, ou quand elle ne pouvait pas être lue. Kalamu ne l’efface jamais : vous pouvez l’effacer vous-même quand vous n’en avez plus besoin.',
		open: 'Ouvrir cette copie…',
		openBusy: 'Disponible quand aucun traitement n’est en cours.',
		openAsk: (date: string) =>
			`Ouvrir la copie du ${date} à la place de votre base de données ? Kalamu va redémarrer. Votre base telle qu’elle est maintenant est gardée dans le dossier des copies, rien n’est donc effacé, mais ce que vous avez fait après le ${date} n’apparaîtra pas.`,
		openOk: 'Ouvrir et redémarrer',
		skipped: (free: string) =>
			`Aucune copie n’a été faite cette fois : il serait resté trop peu de place libre sur le disque (${free} libres). Libérez de la place pour que Kalamu puisse de nouveau faire des copies.`,
		damaged:
			'Kalamu a trouvé un problème dans sa base de données peu après son ouverture. Ouvrez la copie la plus récente ci-dessous pour revenir à elle.',
		damagedAsk: (date: string) =>
			`Kalamu a trouvé un problème dans sa base de données. Ouvrir à sa place la copie du ${date} ? Kalamu va redémarrer. Le fichier abîmé est gardé dans le dossier des copies, rien n’est donc effacé, mais ce que vous avez fait après le ${date} n’apparaîtra pas.`,
		damagedNoCopy:
			'Kalamu a trouvé un problème dans sa base de données, et il n’en existe encore aucune copie. Exportez dès maintenant ce qui compte pour vous ; les journaux de Kalamu en disent plus.',
		later: 'Pas maintenant',
		restored: (date: string) =>
			`La copie du ${date} est ouverte à la place de votre base de données. La base qu’elle remplace est gardée dans le dossier des copies.`,
		restoreFailed:
			'La copie choisie n’a pas pu être ouverte : Kalamu a donc ouvert votre base de données telle qu’elle était. Les journaux de Kalamu disent pourquoi.',
		startedEmpty:
			'Votre base de données n’a pas pu être lue : Kalamu a donc démarré avec une liste vide. Le fichier abîmé est gardé dans le dossier des copies.',
		unreadable: (names: string, count: number) =>
			count === 1
				? `Un traitement n’a pas pu être lu par cette version de Kalamu ; il n’apparaît donc pas dans la liste : ${names}. Il est gardé tel quel ; une version plus récente de Kalamu pourra peut-être le lire.`
				: `${count} traitements n’ont pas pu être lus par cette version de Kalamu ; ils n’apparaissent donc pas dans la liste : ${names}. Ils sont gardés tels quels ; une version plus récente de Kalamu pourra peut-être les lire.`
	},
	secondPlace: {
		title: 'Une copie à un second endroit',
		hint: 'Ces copies sont sur cet ordinateur : s’il est perdu, volé ou en panne, elles disparaissent avec lui. Kalamu peut aussi mettre la copie la plus récente dans un dossier de votre choix : un dossier que OneDrive, Google Drive, iCloud Drive, Dropbox ou Proton Drive synchronise, ou une clé USB.',
		choose: 'Garder aussi une copie dans un autre dossier…',
		refused: {
			not_absolute: 'Choisissez un dossier.',
			missing: 'Ce dossier est introuvable. Choisissez-en un autre.',
			inside_data:
				'Ce dossier se trouve dans le dossier de données de Kalamu : il serait perdu lui aussi avec cet ordinateur. Choisissez-en un autre.',
			redirected:
				'Ce dossier fait partie de l’espace que cet ordinateur réserve à Kalamu, qu’aucun service ne synchronise. Choisissez-en un autre.'
		},
		keptHere: (names: string, count: number) =>
			count === 1
				? `Le projet ${names} est gardé sur cet ordinateur : aucune copie de votre base de données ne doit donc en sortir, car une copie contient tous les projets.`
				: `Les projets ${names} sont gardés sur cet ordinateur : aucune copie de votre base de données ne doit donc en sortir, car une copie contient tous les projets.`,
		askWhere: (folder: string) =>
			`Chaque jour où vous ouvrez Kalamu, il mettra la copie la plus récente de votre base de données dans ce dossier, et supprimera celle qu’il y avait mise avant :\n\n${folder}`,
		askService: (service: string) =>
			`${service} synchronise ce dossier : la copie sera donc aussi conservée sur les serveurs de ${service}.`,
		askUnnamed:
			'Un service en ligne synchronise ce dossier : la copie sera donc aussi conservée sur ses serveurs.',
		askMaybe: (service: string) =>
			`${service} synchronise peut-être ce dossier, si vous l’avez activé. La copie sera alors aussi conservée sur ses serveurs.`,
		askUnknown:
			'Kalamu ne peut pas savoir si un service synchronise ce dossier. S’il se trouve sur le disque de cet ordinateur et que rien ne le synchronise, la copie sera perdue avec l’ordinateur.',
		askWhat:
			'La copie contient tout : le texte de vos sources, vos transcriptions et vos corrections, vos projets et votre dictionnaire.',
		ok: 'Garder une copie là',
		sending: 'Kalamu y met la copie la plus récente…',
		done: 'Une copie est désormais gardée là aussi.',
		chosenNoCopy: (why: string) => `Kalamu mettra désormais ses copies dans ce dossier. ${why}`,
		on: 'La copie la plus récente est aussi gardée dans ce dossier :',
		there: (date: string, size: string) => `Copie présente : ${date} · ${size}`,
		noneYet: 'Pas encore de copie : la prochaine y sera mise peu après l’ouverture de Kalamu.',
		unreachable:
			'Ce dossier est inaccessible pour le moment (un disque débranché, ou un service déconnecté) : aucune copie n’y a été mise. Kalamu réessaiera à sa prochaine ouverture.',
		skipped: (needed: string, free: string) =>
			`Aucune copie n’y a été mise : son disque doit garder 1 Go libre en plus de la copie (${needed}), et n’a que ${free} libres.`,
		failed:
			'Aucune copie n’a pu y être mise. Le journal de Kalamu en donne la raison ; il réessaiera à sa prochaine ouverture.',
		earlierLeft:
			'Une copie plus ancienne que Kalamu y avait mise n’a pas encore pu être supprimée (son service de synchronisation l’utilise peut-être encore). Kalamu réessaiera à sa prochaine ouverture.',
		heldBack: (names: string, count: number) =>
			count === 1
				? `Aucune copie n’y est mise tant que le projet ${names} est gardé sur cet ordinateur. La copie déjà présente reste : supprimez-la vous-même si elle ne doit pas être gardée là.`
				: `Aucune copie n’y est mise tant que les projets ${names} sont gardés sur cet ordinateur. La copie déjà présente reste : supprimez-la vous-même si elle ne doit pas être gardée là.`,
		stop: 'Ne plus garder de copie là',
		stopAsk: (folder: string) =>
			`Ne plus mettre de copies dans ${folder} ? La copie déjà présente reste : supprimez-la vous-même si vous ne voulez plus qu’elle y soit.`,
		stopOk: 'Arrêter',
		bringIn: 'Ouvrir une copie venue d’un autre dossier…',
		bringInHint:
			'Sur un nouvel ordinateur, ou après une perte : ouvrez la copie que vous avez gardée dans un autre dossier. Kalamu la vérifie avant de proposer de l’ouvrir.',
		bringing: 'Vérification de la copie…',
		bringRefused: {
			not_kalamu: 'Ce fichier n’est pas une copie de la base de données de Kalamu.',
			newer:
				'Cette copie a été faite par une version plus récente de Kalamu. Mettez Kalamu à jour, puis ouvrez-la de nouveau.',
			damaged:
				'Cette copie ne peut pas être lue en entier : elle n’est peut-être pas encore complètement téléchargée, ou elle est abîmée. Réessayez quand votre service aura fini de la synchroniser, ou choisissez une autre copie.',
			too_little_room: (needed: string, free: string) =>
				`Il n’y a pas assez de place libre pour faire venir cette copie : elle occupe ${needed}, et 1 Go doit rester libre en plus (${free} libres).`
		}
	},
	storage: {
		title: 'Stockage',
		hint: 'Tout ce que Kalamu garde est dans son dossier des données, sur cet ordinateur :',
		show: {
			windows: 'Afficher dans l’Explorateur de fichiers',
			macos: 'Afficher dans le Finder',
			linux: 'Afficher dans le gestionnaire de fichiers'
		},
		measuring: 'Mesure de ce que prend chaque partie…',
		total: (size: string, files: string) => `${size} en ${files} fichiers.`,
		free: (size: string) => `${size} libres sur ce disque.`,
		unreadable: (count: number) =>
			count === 1
				? 'Un dossier ou fichier n’a pas pu être lu et n’est pas compté.'
				: `${count} dossiers ou fichiers n’ont pas pu être lus et ne sont pas comptés.`,
		listLabel: 'Ce que prend chaque partie',
		parts: {
			models: 'Modèles hors ligne',
			originals: 'Fichiers originaux des fichiers de projet',
			job_database: 'Traitements, réponses et corrections',
			frozen: 'Textes figés et pages des éléments',
			search_index: 'Index de la recherche par mots',
			vectors: 'Recherche par le sens',
			safety_copies: 'Copies de sécurité',
			logs: 'Journaux',
			working: 'Copies de travail',
			other: 'Paramètres, prompts et le reste'
		},
		costs: {
			models:
				'Supprimez un modèle dans Paramètres › Modèles hors ligne ; le télécharger de nouveau ne coûte que le temps.',
			originals:
				'Supprimés avec le projet qui les a apportés. Ses traitements indiquent alors ces fichiers comme manquants.',
			job_database:
				'Votre travail : jamais vidé ici. Supprimer les résultats inutilisés, plus bas, le réduit ; supprimer un traitement efface ses corrections.',
			frozen:
				'Gardés : les traitements qui les lisent ne trouveraient plus leur texte. Supprimés à la désinstallation de Kalamu.',
			search_index:
				'Refait à partir de vos résultats, sur cet ordinateur et sans frais : Préparer à nouveau le texte, dans la recherche d’un projet.',
			vectors:
				'Refaite seulement en envoyant de nouveau le texte à vectoriser, ce qui est de nouveau payant : gardée sauf si vous supprimez la préparation d’un projet.',
			safety_copies:
				'Les trois dernières copies du jour et une d’avant une mise à jour sont gardées et remplacées d’elles-mêmes. Un fichier mis de côté peut être supprimé quand vous n’en avez plus besoin.',
			logs: 'Supprimés d’eux-mêmes après trente jours.',
			working:
				'Les copies d’enregistrements converties pour l’écoute sont refaites à la lecture ; le reste est supprimé une fois le travail fini.',
			other:
				'Peu de place : vos paramètres, prompts, configurations, chaînes de traitement et les données propres à la fenêtre.'
		},
		clearListening: 'Vider les copies pour l’écoute',
		clearListeningDone: (size: string) => `${size} libérés.`,
		moveTitle: 'Déplacer le dossier des données',
		moveHint:
			'Vers un disque plus grand, ou chiffré. Kalamu copie tout et vérifie chaque fichier, puis utilise le nouveau dossier dès sa prochaine ouverture. L’ancien dossier reste tel quel jusqu’à ce que vous le supprimiez.',
		move: 'Déplacer…',
		moveBusy: 'Disponible quand aucun traitement n’est en cours.',
		moveStoreBuild:
			'Le Kalamu du Mac App Store garde ses données dans le dossier que macOS lui donne, qu’il ne peut pas déplacer. La copie installée depuis l’image disque de Kalamu le peut.',
		moveAsk: (to: string, size: string, free: string) =>
			`Copier ${size} dans ${to} ? Ce disque a ${free} libres. Kalamu vérifie chaque fichier, puis utilise le nouveau dossier dès sa prochaine ouverture ; d’ici là rien ne change, et vous pouvez annuler.`,
		moveWarning: (service: string) =>
			`${service} synchronise peut-être ce dossier. Un dossier synchronisé peut endommager la base de données pendant que Kalamu y écrit : choisissez un dossier hors de lui, sauf si vous savez qu’il n’est pas synchronisé.`,
		moveOk: 'Copier',
		refused: {
			not_absolute: 'Choisissez un dossier.',
			same: 'C’est déjà le dossier des données.',
			inside_current: 'Ce dossier est dans le dossier des données : choisissez-en un ailleurs.',
			holds_current: 'Ce dossier contient le dossier des données : choisissez-en un ailleurs.',
			synced: (service: string | null) =>
				`${service ?? 'Un service en ligne'} synchronise ce dossier. Un dossier synchronisé peut endommager la base de données pendant que Kalamu y écrit : choisissez un dossier hors de lui.`,
			redirected:
				'Windows réserve ce dossier aux applications du Microsoft Store et le supprime avec elles : choisissez un dossier hors d’AppData.',
			moved_from: (folder: string) =>
				`${folder} est l’endroit où se trouvaient les données de Kalamu avant leur déplacement, laissé tel quel. Pour revenir à cet endroit, renommez ce dossier ou déplacez-le ailleurs (gardez-le tant que vous n’êtes pas sûr de ne plus en avoir besoin : ce qui y a été fait pendant que le dossier déplacé était introuvable n’est que là), puis choisissez de nouveau cet endroit. Kalamu y copie le dossier des données en usage et l’utilise dès sa prochaine ouverture.`,
			not_empty: (folder: string) =>
				`${folder} contient déjà des fichiers : choisissez un dossier vide, ou un autre endroit.`,
			too_little_room: (needed: string, free: string) =>
				`Ce disque a ${free} libres ; la copie demande ${needed}, un gigaoctet de marge compris.`,
			unreachable: (detail: string) => `Ce dossier est inaccessible (${detail}).`
		},
		copying: (done: string, total: string, files: string, totalFiles: string) =>
			`Copie et vérification : ${done} sur ${total}, ${files} fichiers sur ${totalFiles}…`,
		stop: 'Arrêter',
		copied: (to: string) => `Copié et vérifié. Kalamu utilise ${to} dès sa prochaine ouverture.`,
		restart: 'Redémarrer maintenant',
		cancelMove: 'Annuler le déplacement',
		stopped: 'La copie a été arrêtée et supprimée. Rien n’a changé.',
		copyFailed: (reason: string) =>
			`La copie a échoué et a été supprimée ; rien n’a changé. (${reason})`,
		copyFull: 'Ce disque s’est rempli pendant la copie, qui a été supprimée. Rien n’a changé.',
		movedFrom: (from: string) =>
			`Le dossier des données a été déplacé à l’ouverture de Kalamu. L’ancien dossier, ${from}, est resté tel quel : supprimez-le une fois vérifié que votre travail est bien ici.`,
		previous: (from: string) =>
			`L’ancien dossier des données, ${from}, n’est plus utilisé. Vous pouvez le supprimer.`,
		failed: (to: string) =>
			`Le déplacement vers ${to} n’a pas pu être terminé à l’ouverture de Kalamu : l’ancien dossier reste utilisé et la copie a été supprimée. Les journaux de Kalamu disent pourquoi.`,
		missing: (folder: string) =>
			`Le dossier des données déplacé, ${folder}, était introuvable à l’ouverture de Kalamu, qui s’est donc ouvert avec le dossier de cet ordinateur. Branchez son disque et redémarrez Kalamu pour l’utiliser de nouveau.`
	},
	report: {
		link: 'Signaler un problème',
		review: 'Signaler un problème',
		note: 'Un bogue, une idée, ou un texte choquant écrit par un modèle : dites-le-nous sur GitHub. La page s’ouvre dans votre navigateur ; Kalamu n’envoie rien, ne partagez donc que ce qui peut être rendu public.'
	},
	diagnostics: {
		button: 'Enregistrer un fichier de diagnostic…',
		title: 'Enregistrer un fichier de diagnostic',
		lede: 'Un seul fichier zip à joindre à un signalement de bogue, pour qu’on trouve ce qui n’a pas marché. Kalamu ne l’envoie pas : vous choisissez où il est enregistré, et vous pouvez l’ouvrir pour voir ce qu’il contient.',
		reading: 'Kalamu rassemble ce que le fichier contiendra…',
		inFile: 'Dans le fichier',
		parts: {
			readme: 'Ce qu’est chaque fichier, en anglais',
			about:
				'Les versions de Kalamu, du système, de la vue web, de FFmpeg, de llama.cpp et de Tesseract, les modèles hors ligne installés et le processeur graphique trouvé',
			settings: 'Vos réglages, sans les dossiers que vous avez choisis',
			log: (day: string) => `Le journal du ${day}`,
			panic: 'Ce que Kalamu a écrit quand il a planté'
		},
		never:
			'Jamais dans le fichier : ni vos documents ni aucun texte lu dans ceux-ci, ni vos consignes et les réponses, ni vos clés d’API, ni votre nom d’utilisateur, ni les noms et adresses de vos propres serveurs. Chaque chemin ne garde que ses deux dernières parties.',
		size: (size: string) => `Le fichier pèsera ${size}.`,
		bytes: (bytes: number) =>
			bytes < 1e6
				? `${Math.max(1, Math.round(bytes / 1e3))} Ko`
				: `${(bytes / 1e6).toFixed(1).replace('.', ',')} Mo`,
		saveButton: 'Enregistrer…',
		cancel: 'Annuler',
		close: 'Fermer',
		saving: 'Enregistrement du fichier…',
		saved: (path: string) => `Enregistré dans ${path}. Joignez-le à votre signalement sur GitHub.`,
		show: {
			windows: 'Afficher dans l’Explorateur de fichiers',
			macos: 'Afficher dans le Finder',
			linux: 'Afficher dans le gestionnaire de fichiers'
		},
		fileType: 'Archive zip'
	},
	unexpected: {
		screenTitle: 'Cet écran ne fonctionne plus',
		screenBody:
			'Un problème est survenu dans Kalamu pendant son affichage. Tout ce que vous avez enregistré est conservé, et les traitements en cours continuent. Revenez en arrière, ou choisissez un autre écran dans la barre latérale.',
		back: 'Revenir en arrière',
		reload: 'Recharger la fenêtre',
		message:
			'Un problème est survenu dans Kalamu. Tout ce que vous avez enregistré est conservé. Si l’écran ne s’affiche pas bien, rouvrez-le depuis la barre latérale.',
		retry: 'Réessayer'
	},
	glossary: {
		title: 'Glossaire',
		lede: 'Les mots qu’emploie Kalamu, pour les collègues qui découvrent ces outils, et l’usage de chaque format d’export.',
		guideLead: 'Pour apprendre Kalamu pas à pas, du premier traitement à l’export :',
		wordsTitle: 'Mots',
		formatsTitle: 'Formats d’export',
		keysTitle: 'Clavier',
		keysLede:
			'Les raccourcis, selon l’endroit où ils agissent. Ceux de l’écran derrière attendent tant qu’une boîte de dialogue est ouverte.',
		keysOr: 'ou',
		keyPlaces: {
			everywhere: 'Partout',
			newJob: 'Nouveau traitement',
			review: 'En relecture',
			search: 'Dans la recherche d’une relecture',
			scan: 'Sur un scan'
		},
		keys: {
			newJob: 'Ouvrir Nouveau traitement',
			sidebar: 'Replier ou déplier la barre latérale',
			find: 'Aller au champ de filtre ou de recherche : dans Traitements, les documents d’un projet, sa recherche et son dictionnaire, et ici',
			back: (pageBack: string) =>
				`Revenir à l’écran d’où vous venez, comme le bouton Précédent de la souris. En relecture, ${pageBack} tourne plutôt à la page précédente.`,
			escape:
				'Fermer un menu ou une boîte de dialogue, ou ranger un message d’échec qui a le focus',
			undo: 'Annuler ce que dit le message en bas de la fenêtre, tant qu’il propose Annuler (hors d’une zone de texte)',
			interfaceLarger: 'Agrandir toute l’interface (en relecture d’un scan, agrandir le scan)',
			interfaceSmaller: 'Réduire toute l’interface (en relecture d’un scan, réduire le scan)',
			interfaceUsual:
				'Rendre à l’interface sa taille habituelle (en relecture d’un scan, ajuster la page au volet)',
			start: 'Lancer le traitement',
			addLinks: 'Ajouter les liens YouTube collés',
			newLine: 'Commencer une autre ligne de liens',
			reviewed:
				'Marquer la page comme relue, ou non relue ; pendant une correction, l’enregistrer, ce qui marque la page comme relue, comme le fait Enregistrer la correction',
			nextPage: 'Page ou partie suivante ; Pg suiv fait plutôt défiler un volet qui a le focus',
			previousPage:
				'Page ou partie précédente ; Pg préc fait plutôt défiler un volet qui a le focus',
			differenceSteps: 'Sur une différence du texte : la précédente ou la suivante',
			differenceEnds: 'Sur une différence du texte : la première ou la dernière',
			openReadings: 'Sur une différence du texte : ouvrir ses versions, le focus dedans',
			nameSteps:
				'Sur un nom d’une analyse : le précédent ou le suivant (Début et Fin : le premier ou le dernier)',
			nameMenu: 'Sur un nom d’une analyse : le menu pour le renommer ou le retirer',
			passageMenu:
				'Sur un texte sélectionné : le menu pour le copier ou le faire corriger par un modèle',
			nextDifference: 'Passage suivant où les modèles divergent, ses versions ouvertes',
			previousDifference: 'Passage précédent où les modèles divergent',
			closeReadings: 'Fermer les versions, depuis leur propre champ aussi',
			moveReadings: 'Écarter les versions, depuis la poignée à leur gauche ; avec Maj, plus loin',
			splitter:
				'Déplacer la limite entre deux volets, une fois qu’elle a le focus ; avec Maj, plus loin',
			search: 'Chercher dans le texte, ou revenir au champ de recherche',
			nextMatch: 'Occurrence suivante',
			previousMatch: 'Occurrence précédente',
			closeSearch: 'Fermer la liste des occurrences, puis la recherche',
			zoomIn: 'Agrandir',
			zoomOut: 'Réduire',
			fit: 'Ajuster la page à la largeur du volet',
			pan: 'Sur l’image de la page : déplacer la page ; avec Maj, de presque tout le volet'
		},
		filter: 'Chercher un mot',
		noMatch: 'Aucun mot de ce nom.',
		seeAlso: 'Voir aussi',
		whatIs: (word: string) => `Ce que l’on entend par « ${word} »`,
		openGlossary: 'Ouvrir le glossaire',
		openPrompts: 'Voir et modifier les prompts',
		terms: {
			ocr: {
				word: 'OCR et HTR',
				text: 'La reconnaissance optique de caractères (OCR) transforme le texte imprimé d’une image en un texte que l’on peut chercher et modifier ; la reconnaissance d’écriture manuscrite (HTR) en fait autant pour l’écriture à la main. Kalamu fait l’une et l’autre avec des modèles d’IA qui lisent la page entière d’un coup, plutôt que lettre par lettre comme les anciens moteurs d’OCR. Ils s’en sortent mieux avec les colonnes, l’impression pâlie et les écritures difficiles, mais peuvent aussi se tromper de façons nouvelles (voir Hallucination). Pour l’imprimé net, Kalamu propose aussi Tesseract, un moteur d’OCR de l’ancienne sorte, sur votre propre ordinateur.'
			},
			llm: {
				word: 'LLM (grand modèle de langage)',
				text: 'Un modèle entraîné sur de très grandes quantités de texte pour écrire la suite la plus probable de ce qu’on lui donne. Les modèles Gemini, GPT, Claude et ceux de Mistral sont des LLM qui lisent aussi les images et le son. Ce qu’ils écrivent est fluide et souvent juste, mais jamais garanti : c’est un texte probable, pas une copie.'
			},
			whisper: {
				word: 'Transcription hors ligne (Whisper)',
				text: 'Whisper est un modèle ouvert de reconnaissance de la parole que Kalamu exécute sur votre propre ordinateur, après un téléchargement unique dans Paramètres. Rien n’est envoyé nulle part et rien n’est facturé. Il est plus lent que les modèles en ligne et ne sait pas distinguer les locuteurs.'
			},
			tesseract: {
				word: 'Extraction de texte hors ligne (Tesseract)',
				text: 'Tesseract est un moteur d’OCR ouvert que Kalamu exécute sur votre propre ordinateur. Téléchargez une fois dans Paramètres chaque langue que vous lisez ; ensuite, rien n’est envoyé nulle part et rien n’est facturé. Il lit bien l’imprimé net et note l’emplacement de chaque mot sur la page, ce qui donne des fichiers ALTO et PAGE XML et des PDF interrogeables. L’écriture manuscrite, les pages pâlies ou abîmées et les mises en page complexes se lisent mieux avec un modèle d’IA. Il ne détecte pas la langue, vous la choisissez donc, et sa vitesse dépend du processeur de votre ordinateur.'
			},
			apiKey: {
				word: 'Clé d’API',
				text: 'Un code délivré par un fournisseur d’IA (Google, OpenAI, Anthropic, Mistral) qui permet à Kalamu d’envoyer du travail sous votre compte ; le fournisseur facture ce qui est utilisé. Kalamu conserve les clés dans le trousseau du système (le Gestionnaire d’identification sous Windows, le trousseau sur Mac) et envoie chacune seulement au fournisseur qui l’a délivrée.'
			},
			prompt: {
				word: 'Prompt',
				text: 'Les instructions envoyées au modèle avec chaque page, enregistrement ou texte : quoi transcrire, comment le mettre en forme, dans quelle langue, quoi laisser de côté. Kalamu est livré avec des prompts rédigés pour les types de documents courants. Dans Prompts (menu de gauche), ils sont listés par tâche : lisez ce qui est envoyé, adaptez-les à vos documents, ou écrivez le vôtre avec Nouveau prompt. Nouveau traitement propose ceux de la tâche choisie. Les modèles spécialisés d’OCR et de reconnaissance de la parole, comme Mistral OCR, Voxtral et Whisper, ne prennent pas de prompt.'
			},
			setup: {
				word: 'Combinaison et comparaison',
				text: 'Une combinaison, c’est un fournisseur, un modèle et un prompt appliqués aux fichiers d’un traitement. Un traitement qui en compte deux ou plus les compare : en relecture, chacune est désignée par une lettre (son sigle), et les passages où elles lisent différemment sont mis en évidence, comme une édition critique note les variantes de ses témoins.'
			},
			pipeline: {
				word: 'Configuration',
				text: 'Les réglages d’un traitement enregistrés sous un nom : tâche, modèles, prompts, langues, formats et destination, pour que le traitement suivant démarre en un clic. Exportée, une configuration emporte ses prompts complets et une notice Markdown à citer dans une section méthodologique ou à partager avec des collègues. Plusieurs configurations exécutées l’une après l’autre forment une chaîne de traitement.'
			},
			workflow: {
				word: 'Chaîne de traitement',
				text: 'Plusieurs traitements exécutés l’un après l’autre sur les mêmes fichiers, chacun appelé étape : lire le texte des numérisations, le vérifier, puis y relever les personnes et les lieux. Une étape porte sur les fichiers ou sur le texte produit par une étape précédente, tel que vous l’avez corrigé. Là où vous avez demandé à vérifier, Kalamu attend que vous cliquiez sur Continuer, sur la page du traitement ou dans sa relecture, pour que l’étape suivante lise le texte que vous avez validé. Choisissez « Ensuite » en bas de Nouveau traitement pour la plus simple, ou composez-en de plus longues dans Chaînes de traitement.'
			},
			tokens: {
				word: 'Tokens',
				text: 'Les unités dans lesquelles les modèles comptent le texte et les fournisseurs le facturent. Un token est un fragment de mot, environ quatre caractères d’anglais en moyenne ; les autres langues et écritures en demandent souvent davantage. Les images et le son se comptent aussi en tokens. Le coût estimé avant un traitement, comme le coût constaté après, découle du prix par million de tokens lus et écrits du fournisseur.'
			},
			reasoning: {
				word: 'Réflexion (effort de raisonnement)',
				text: 'Le travail que certains modèles consacrent à une question avant d’y répondre. Les étapes intermédiaires sont facturées comme des tokens écrits, mais ne sont pas montrées. Plus d’effort peut aider pour les jugements difficiles, comme une analyse ou une écriture ardue, mais coûte plus cher et prend plus de temps. Chaque modèle propose ses propres niveaux ; Nouveau traitement suggère le plus bas pour la lecture des pages et des enregistrements, et vous pouvez en choisir un autre pour chaque modèle sous Réflexion. Le niveau utilisé est consigné dans la provenance.'
			},
			tier: {
				word: 'Puissance',
				text: 'La place d’un modèle parmi ceux de son fournisseur : le plus puissant (plus lent et plus cher, pour les écritures et les documents les plus difficiles), le milieu de sa gamme, ou le plus léger (rapide et bon marché, pour l’imprimé net). Ce classement compare les modèles d’un même fournisseur entre eux, non avec ceux d’un autre : un modèle équilibré de l’un peut lire mieux que le plus puissant d’un autre. Les modèles sur cet ordinateur sont classés parmi ceux de leur famille. Nouveau traitement range les modèles par puissance, par fournisseur ou tous ensemble ; le prix et un essai sur quelques pages disent le reste.'
			},
			economy: {
				word: 'Mode économique (par lots)',
				text: 'Envoie un traitement au service de traitement par lots du fournisseur, qui répond dans la journée pour environ la moitié du prix. Kalamu récupère les réponses à sa prochaine ouverture ; l’application n’a pas besoin de rester ouverte entre-temps. Une analyse qui cite le texte et une transcription traduite ligne par ligne partent quand même tout de suite, au prix habituel, pour que Kalamu puisse vérifier chaque réponse dans le texte.'
			},
			groundTruth: {
				word: 'Vérité terrain',
				text: 'Un texte tenu pour exact, par rapport auquel on mesure le texte produit par un modèle. Dans Kalamu, chaque page que vous corrigez, ou que vous marquez comme relue sans la modifier, devient la vérité terrain de cette page.'
			},
			errorRates: {
				word: 'Taux d’erreur par caractère et par mot (CER, WER)',
				text: 'La part des caractères, ou des mots, qu’un modèle a mal lus par rapport à la vérité terrain : ajoutés, omis ou remplacés, rapportés à la longueur du texte exact. Un taux d’erreur par caractère de 2 % correspond à environ un caractère erroné sur cinquante. Kalamu ne les calcule que sur les pages que vous avez relues : ils montrent les erreurs que vous avez repérées, pas celles qui vous ont échappé. Une comparaison faite à partir d’un traitement terminé est évaluée par rapport aux pages que vous aviez corrigées ou relues dans ce traitement, figées au moment où la comparaison a été faite : une correction ultérieure ne la change pas.'
			},
			agreement: {
				word: 'Accord entre les modèles (kappa)',
				text: 'La fréquence à laquelle deux modèles, sur les mêmes documents, ont donné les mêmes réponses à une analyse. Pour un choix dans une liste, Kalamu montre la part des documents où les deux ont choisi la même valeur, et le kappa de Cohen, qui met de côté l’accord dû au hasard : deux modèles qui répondent presque toujours « Neutre » sont souvent d’accord sans que cela dise grand-chose. Un kappa de 1 est un accord complet, 0 un accord qui ne fait pas mieux que le hasard. Pour une liste de noms ou de thèmes, Kalamu montre combien des noms trouvés par l’un ou l’autre l’ont été par les deux. La page d’un traitement le montre quand il compare des modèles sur une analyse ; ce sont les réponses des modèles eux-mêmes qui sont comparées, avant vos corrections.'
			},
			hallucination: {
				word: 'Hallucination',
				text: 'Un texte qu’écrit un modèle et qui ne figure pas dans la source : un mot plausible là où la page est illisible, une phrase que personne n’a prononcée, un nom qu’une analyse puise ailleurs. La fluidité d’un texte ne prouve pas son exactitude. La vérification d’un échantillon sur la source, que permet la relecture, en est la garantie.'
			},
			provenance: {
				word: 'Provenance',
				text: 'La trace de la façon dont un résultat a été produit. À côté de chaque résultat, Kalamu écrit un fichier provenance.json avec le modèle et sa version exacte, le prompt, les réglages de chaque requête, les dates, les coûts, les pages corrigées ou relues et, pour un document d’un projet, son titre et la description de sa source, pour que la méthode puisse être décrite et reproduite.'
			},
			machineReadable: {
				word: 'Lisible par machine',
				text: 'Sous une forme qu’un logiciel peut traiter sans qu’une personne la lise. Le JSON et le CSV sont lisibles par machine ; un document Word beaucoup moins, et une numérisation pas du tout. Choisissez-les quand les résultats seront comptés, interrogés ou importés dans une base de données.'
			},
			openModels: {
				word: 'Modèles ouverts (poids ouverts)',
				text: 'Des modèles dont les auteurs publient le modèle lui-même, ses poids, pour que chacun le télécharge et l’exécute : Whisper, Gemma de Google, les modèles d’OCR et de recherche par le sens de Paramètres › Modèles hors ligne, et la plupart des modèles que sert Ollama. Exécutés sur votre ordinateur ou sur un serveur à vous, ils n’envoient rien à une entreprise et ne facturent rien, et fonctionnent sans connexion à Internet une fois téléchargés. Ceux qui tiennent sur un ordinateur portable sont plus lents et plus faibles que les grands modèles en ligne, et peuvent omettre ou inventer du texte : vérifiez ce qu’ils écrivent. « Ouvert » varie : les poids sont publiés, rarement les textes sur lesquels ils ont été entraînés, et chaque modèle a sa propre licence.'
			},
			ownServer: {
				word: 'Serveur à vous (Ollama)',
				text: 'Un ordinateur qui exécute des modèles pour vous ou votre établissement plutôt que pour une entreprise : Ollama sur cet ordinateur ou sur un autre de votre bureau, ou un service que votre université ou votre centre de calcul offre à ses membres, à une adresse qui parle comme celle d’OpenAI. Ajoutez-en un dans Paramètres › Autres serveurs. Kalamu essaie chacun de ses modèles par trois petites requêtes (une réponse, une image lue, un formulaire rempli) et ne le propose que pour ce qu’il a su faire. Vos fichiers ne vont qu’à ce serveur, et aucun fournisseur ne facture le travail ; une clé, quand le serveur en demande une, est gardée dans le trousseau du système. Un serveur ailleurs sur le réseau n’est pas cet ordinateur : un projet gardé sur cet ordinateur n’utilise qu’un serveur à une adresse de cet ordinateur.'
			},
			iiif: {
				word: 'IIIF (bibliothèques numériques)',
				text: 'IIIF (International Image Interoperability Framework) est une façon commune pour les bibliothèques numériques, les archives et les musées de servir leurs images. Chaque volume est décrit par un manifeste : un petit fichier à une adresse propre, qui liste les pages du volume et leurs images, et ce que la bibliothèque en dit, comme son titre et ses droits. Collez cette adresse dans Ajouter depuis une bibliothèque numérique (IIIF), dans Nouveau traitement ou un projet, et Kalamu en liste les pages, puis télécharge celles que vous choisissez dans son dossier de données, comme un seul document. La bibliothèque voit ce que vous téléchargez, comme lorsque vous visitez son site ; aucun de vos fichiers n’est envoyé. Sa déclaration de droits dit comment les images peuvent être utilisées.'
			},
			meaning: {
				word: 'Recherche par le sens (plongements)',
				text: 'Une recherche qui trouve les passages proches par le sens d’une question, même écrits avec d’autres mots ou dans une autre langue. Un modèle d’une sorte particulière, un modèle de plongements (embeddings), transforme chaque passage du texte corrigé d’un projet en une liste de nombres une fois, quand vous préparez le projet, et chaque question que vous tapez ; les passages dont les nombres sont les plus proches de ceux de la question viennent en premier. Un modèle en ligne reçoit le texte et vos questions, une fois que vous l’acceptez, et les facture en tokens ; le modèle de Paramètres › Modèles hors ligne n’envoie rien. Les nombres sont gardés dans le dossier de données de Kalamu : perdus, ils ne coûtent qu’une nouvelle préparation. Proche ne veut pas dire pertinent, et le modèle peut manquer ce que trouve une recherche par les mots. Dans la Recherche d’un projet, sous Sens.'
			},
			pseudonym: {
				word: 'Copie pseudonymisée',
				text: 'Une copie du texte d’un document où les noms auxquels vous avez donné un remplacement dans le dictionnaire du projet, sous Pseudonymes, sont remplacés partout où le texte les écrit comme le dictionnaire. Le document, son texte et vos corrections restent tels quels. Elle n’est pas anonyme : Kalamu ne trouve ni un nom écrit autrement, ni un nom absent du dictionnaire, ni les détails qui désignent quelqu’un sans le nommer, comme un métier, un village ou une date. Relisez une copie en entier avant de la partager, et gardez à part la table des remplacements, qui relie chaque pseudonyme au vrai nom.'
			},
			keptHere: {
				word: 'Gardé sur cet ordinateur',
				text: 'Un projet verrouillé pour que ses documents ne soient lus que par des moteurs sur cet ordinateur : Tesseract, Whisper, les modèles que Kalamu télécharge, et un serveur à vous à une adresse de cet ordinateur. Activez-le par Garder sur cet ordinateur, sur la page du projet. Nouveau traitement, les chaînes de traitement, les propositions du dictionnaire, la relecture et la recherche par le sens ne proposent alors rien d’autre, et Kalamu refuse tout autre moteur : un modèle en ligne ne peut pas être choisi par erreur. Levez le verrou pour que les documents puissent de nouveau être envoyés, dès qu’un modèle ailleurs est choisi.'
			}
		},
		formats: {
			txt: 'Texte brut, lisible partout, le plus simple à interroger ou à reprendre dans d’autres outils. Un repère indique le début de chaque page.',
			markdown:
				'Du texte avec un balisage léger pour les titres et les listes, lisible tel quel et bien adapté aux outils de prise de notes comme Obsidian.',
			docx: 'Un document Word avec un titre pour chaque page, à lire, annoter ou partager avec des collègues qui travaillent sous Word.',
			json: 'Chaque page, segment, réponse ou entrée avec ses détails, lisible par machine, pour les scripts et les bases de données.',
			xlsx: 'Un tableau avec une ligne par page, segment, document ou entrée (une analyse a une colonne par champ), qui s’ouvre d’un double clic dans Excel, LibreOffice ou Numbers, quelle que soit leur langue. Chaque cellule est du texte, tel qu’il est écrit. À choisir pour lire, trier ou filtrer les résultats dans un tableur.',
			csv: 'Le même tableau en texte brut, séparé par des virgules, pour R, Python, un logiciel de statistiques ou l’import dans une base de données. Excel réglé en français ou en allemand peut tout afficher dans une seule colonne : ouvrez plutôt le .xlsx.',
			srt: 'Des sous-titres avec leur minutage, pour les lecteurs vidéo et les logiciels de montage.',
			vtt: 'Des sous-titres pour le web (WebVTT), tels que les utilisent les lecteurs vidéo en ligne.',
			searchable_pdf:
				'Le PDF d’origine avec une couche texte invisible, pour pouvoir y chercher et en copier le texte. Seulement avec les modèles qui indiquent l’emplacement du texte sur la page : pour l’instant, Tesseract et Mistral OCR.',
			alto: 'Le texte de chaque page avec l’emplacement de chaque bloc, ligne et mot, au format ALTO que lisent les bibliothèques numériques, eScriptorium et Transkribus. Seulement avec les modèles qui indiquent l’emplacement du texte sur la page : Tesseract place chaque mot ; Mistral OCR place les paragraphes, dont les lignes et les mots sont alors estimés. Les corrections gardent l’emplacement de leurs mots.',
			page_xml:
				'Le texte de chaque page dans un fichier à part (nom.p0001.page.xml), avec l’emplacement de chaque zone, ligne et mot, au format PAGE que lisent Transkribus, eScriptorium et Aletheia. Seulement avec les modèles qui indiquent l’emplacement du texte sur la page : Tesseract place chaque mot ; Mistral OCR place les blocs, dont les lignes sont alors estimées et signalées comme telles. Les corrections gardent l’emplacement de leurs mots.',
			provenance:
				'Toujours écrit à côté des résultats : comment ils ont été produits (voir Provenance).'
		}
	},
	support: {
		title: 'Soutenir le développement',
		note: 'Kalamu est un projet de {author} (Université de Bayreuth). S’il vous est utile, vous pouvez contribuer à financer son développement. Ce soutien est entièrement facultatif et ne débloque aucune fonction supplémentaire.',
		link: 'Offrez-moi un café'
	},
	servers: {
		title: 'Autres serveurs',
		intro:
			'Utilisez les modèles d’un serveur que vous ou votre établissement faites tourner : un service que votre université ou votre centre de calcul offre à ses membres, ou Ollama sur cet ordinateur ou sur un autre de votre bureau. Kalamu essaie chaque modèle avant de le proposer, et vos fichiers ne vont qu’au serveur que vous ajoutez.',
		guide: 'Comment ajouter un serveur',
		empty: 'Aucun serveur ajouté pour l’instant.',
		add: 'Ajouter un serveur',
		addTitle: 'Ajouter un serveur',
		editTitle: (name: string) => `Modifier « ${name} »`,
		name: 'Nom',
		nameHint: 'Le nom que vous lui donnez, affiché partout où figure le nom d’un fournisseur.',
		address: 'Adresse',
		addressHint:
			'Là où le serveur répond. Ollama sur cet ordinateur répond à http://localhost:11434.',
		asksKey: 'Ce serveur demande une clé',
		key: 'Clé',
		keyHint: (keychain: string) => `Conservée dans ${keychain} et envoyée seulement à ce serveur.`,
		keyKept: (keychain: string) =>
			`Une clé est enregistrée dans ${keychain}. Laissez le champ vide pour la garder.`,
		keyRetype:
			'La clé enregistrée valait pour l’ancienne adresse : saisissez-la de nouveau pour celle-ci.',
		connect: 'Se connecter',
		connecting: 'Connexion…',
		foundOllama: (version: string, where: string) => `Ollama ${version}, ${where}.`,
		foundOpenAi: (where: string) => `Un serveur de type OpenAI, ${where}.`,
		thisComputer: 'sur cet ordinateur',
		network: (host: string) => `sur le réseau, à l’adresse ${host}`,
		unencrypted:
			'Cette adresse commence par http:// : vos fichiers circulent sur le réseau sans chiffrement. Ne l’utilisez que sur un réseau de confiance, ou demandez une adresse en https:// à la personne qui gère le serveur.',
		unencryptedKey:
			'Cette adresse commence par http:// : vos fichiers et la clé circulent sur le réseau sans chiffrement. Ne l’utilisez que sur un réseau de confiance, ou demandez une adresse en https:// à la personne qui gère le serveur.',
		modelsTitle: 'Modèles de ce serveur',
		modelsHint: 'Cochez les modèles à utiliser. Kalamu essaie chacun avant de le proposer.',
		noModels:
			'Ce serveur n’a encore aucun modèle. Ajoutez-en un sur le serveur, puis connectez-vous de nouveau.',
		readsImages: 'lit les images, selon le serveur',
		noImages: 'ne lit pas les images, selon le serveur',
		imagesUnknown: 'le serveur ne dit pas s’il lit les images',
		elsewhere: (host: string) =>
			`S’exécute chez ${host}, pas sur ce serveur : il ne peut donc pas être ajouté.`,
		parameters: (size: string) => `${size} paramètres`,
		loaded: 'chargé',
		notLoaded: 'non chargé',
		apartTitle: 'Non proposés pour le travail',
		apartHint:
			'Selon le serveur, ces modèles n’écrivent pas de réponse : ils ne peuvent ni lire une page ni remplir un formulaire.',
		apart: {
			embeddings: 'Un modèle de plongements : il change les textes en nombres pour la recherche.',
			speech: 'Un modèle de parole : il écoute des enregistrements et n’écrit pas de réponse.',
			other: 'Il n’écrit pas de réponse, selon le serveur.'
		},
		added: 'Ajouté',
		more: 'Plus de choix',
		serverMore: 'Plus de choix pour ce serveur',
		context: 'Lit jusqu’à',
		maxOutput: 'Réponse la plus longue',
		tokens: 'jetons',
		contextHint: 'En jetons, réponse comprise. Davantage prend plus de mémoire sur le serveur.',
		maxOutputHint: 'En jetons.',
		contextTrained: (tokens: string) => `Entraîné à lire jusqu’à ${tokens} jetons.`,
		pictureSide: 'Plus grand côté d’une image',
		pictureSideHint:
			'En pixels, de 512 à 7 680. Une page est réduite à cette taille avant d’être envoyée : plus petite, elle prend moins de mémoire sur le serveur, mais une écriture fine peut se perdre.',
		pictureSideOut: 'De 512 à 7 680 pixels.',
		limitsNoAnswer: '« Réponse la plus longue » doit dépasser 0 jeton.',
		limitsTooSmall:
			'Ce modèle doit lire plus de jetons que sa réponse la plus longue : augmentez « Lit jusqu’à » ou réduisez « Réponse la plus longue ».',
		changedSince: (day: string | null) =>
			day
				? `Modifié sur le serveur depuis son essai du ${day} : « Essayer et enregistrer » l’essaie donc de nouveau.`
				: 'Modifié sur le serveur depuis son essai : « Essayer et enregistrer » l’essaie donc de nouveau.',
		priceIn: 'Prix par million de jetons lus',
		priceOut: 'Prix par million de jetons écrits',
		priceHint:
			'En dollars américains. Laissé vide, le coût d’un traitement se lit « rien à payer » pour un serveur sur cet ordinateur, et « sans prix » pour un serveur sur le réseau, qui peut coûter quelque chose.',
		atOnce: 'Requêtes simultanées',
		atOnceHint: 'De 1 à 8. Davantage n’accélère que si le serveur répond à plusieurs à la fois.',
		tryAndAdd: 'Essayer et ajouter',
		tryAndSave: 'Essayer et enregistrer',
		trying: 'Essai en cours… un modèle peut mettre quelques minutes à se charger la première fois.',
		waiting: 'Attend son tour.',
		stop: 'Arrêter',
		stopped: 'Arrêté : il n’est donc pas ajouté.',
		readsPages: 'Lit les pages',
		fillsForms: 'Remplit le formulaire d’une analyse',
		yes: 'Oui',
		no: 'Non',
		readsPagesYes: 'proposé pour l’extraction de texte',
		readsPagesNo: 'non proposé pour l’extraction de texte',
		fillsFormsYes: 'proposé pour les analyses, les corrections et les traductions',
		fillsFormsNo: 'non proposé pour les analyses, les corrections et les traductions',
		both: 'Avec les deux, il est aussi proposé pour les tables des matières.',
		neither: 'Non proposé : il n’a fait ni l’un ni l’autre.',
		embeds: 'Pour la recherche par le sens',
		embedsYes: (n: number) =>
			`a transformé le texte de l’essai en ${n} nombres : proposé pour la recherche par le sens, les voisins des documents et leur carte, et pour rien d’autre`,
		embedsAbout: (n: number | null) =>
			n
				? `Un modèle de plongements : il transforme les textes en ${n} nombres, dit le serveur. Essayé pour la recherche par le sens seulement.`
				: 'Un modèle de plongements : il transforme les textes en nombres. Essayé pour la recherche par le sens seulement.',
		embedsContextHint:
			'En jetons : le plus long passage qui lui est envoyé d’un coup. Kalamu découpe le texte en conséquence, en comptant deux jetons par caractère.',
		noAnswer: (reason: string) => `Le modèle n’a pas répondu. ${reason}`,
		said: 'Le serveur a répondu :',
		kept: (day: string) => `Essayé le ${day} à cette adresse : gardé tel quel.`,
		notSaved:
			'Le serveur n’est pas enregistré : aucun de ses modèles n’a lu l’image de l’essai, rempli son formulaire ni transformé son texte en nombres. Cochez d’autres modèles, ou vérifiez-les sur le serveur, puis essayez de nouveau.',
		saved: (name: string) =>
			`« ${name} » est enregistré. Ses modèles sont proposés dans Nouveau traitement pour ce qu’ils ont fait lors de leur essai.`,
		done: 'Terminé',
		listTitle: 'Vos serveurs',
		onThisComputer: 'Sur cet ordinateur',
		onNetwork: 'Sur le réseau',
		keySaved: 'Clé enregistrée',
		offered: {
			pages: 'l’extraction de texte',
			forms: 'les analyses, les corrections et les traductions',
			both: 'l’extraction de texte, les analyses, les tables des matières, les corrections et les traductions',
			meaning: 'la recherche par le sens'
		},
		offeredFor: (what: string) => `Proposé pour ${what}`,
		triedOn: (day: string) => `essayé le ${day}`,
		tryAgain: 'Essayer de nouveau',
		tryAgainLabel: (model: string) => `Essayer ${model} de nouveau`,
		edit: 'Modifier',
		remove: 'Retirer',
		removeAsk: (name: string) =>
			`Retirer le serveur « ${name} » ? Ses traitements et leurs résultats restent. Un traitement en pause ou interrompu sur ce serveur ne pourra pas être terminé, et les configurations et chaînes de traitement enregistrées qui l’utilisent échoueront : un serveur ajouté de nouveau est un nouveau serveur, dont on choisit de nouveau les modèles.`,
		removed: (name: string) => `« ${name} » retiré.`,
		gone: (model: string) => `${model} n’est plus sur ce serveur : il n’a donc pas été essayé.`,
		changedList: (day: string | null) =>
			day
				? `Modifié sur le serveur depuis son essai du ${day} : le modèle sous ce nom n’est plus celui qui a été essayé. Choisissez « Essayer de nouveau » avant de l’utiliser.`
				: 'Modifié sur le serveur depuis son essai : le modèle sous ce nom n’est plus celui qui a été essayé. Choisissez « Essayer de nouveau » avant de l’utiliser.',
		wasChanged:
			'Le modèle sous ce nom avait changé sur le serveur depuis son dernier essai : cet essai porte sur le modèle qui s’y trouve maintenant.',
		reasons: {
			no_pictures: () => 'Son serveur indique que ce modèle ne lit pas d’images.',
			picture_misread: (words: string) =>
				`Il n’a pas lu le nombre de l’image ; il a répondu : « ${words} »`,
			picture_failed: (words: string) => `Il n’a pas pu lire l’image : ${words}`,
			form_wrong: (words: string) =>
				`Il n’a pas rempli le formulaire correctement ; il a répondu : « ${words} »`,
			form_failed: (words: string) => `Il n’a pas pu remplir le formulaire : ${words}`,
			text_failed: (words: string) =>
				`Il n’a pas répondu à la question de texte (${words}), mais il a lu l’image.`
		},
		removedAfterTrial: (model: string) =>
			`${model} a été retiré de la liste de ce serveur après ce nouvel essai. Ce que l’essai a montré :`,
		changedBeforeJob: (models: string, count: number) =>
			`${models} ${count === 1 ? 'a changé' : 'ont changé'} sur le serveur depuis ${count === 1 ? 'son essai' : 'leurs essais'} : le modèle sous ${count === 1 ? 'ce nom' : 'ces noms'} n’est plus celui qui a été essayé, et ne lira peut-être pas les pages ni ne remplira les formulaires comme l’essai l’a montré. ${count === 1 ? 'Essayez-le' : 'Essayez-les'} de nouveau dans Paramètres › Autres serveurs d’abord, ou lancez quand même.`,
		startAnyway: 'Lancer quand même',
		tryFirst: 'Essayer de nouveau d’abord',
		changedFailed: (models: string, count: number) =>
			`${models} ${count === 1 ? 'a changé' : 'ont changé'} sur le serveur depuis ${count === 1 ? 'son essai' : 'leurs essais'} : le modèle sous ${count === 1 ? 'ce nom' : 'ces noms'} n’est plus celui qui a été essayé, ce qui explique peut-être l’échec de pages. ${count === 1 ? 'Essayez-le' : 'Essayez-les'} de nouveau dans Paramètres › Autres serveurs avant de réessayer.`,
		openServers: 'Ouvrir Autres serveurs',
		modelOn: (model: string, server: string) => `« ${model} » sur « ${server} »`,
		raiseContext: (model: string, server: string) =>
			`Pour que ${model} lise davantage, augmentez son « Lit jusqu’à » dans Paramètres › Autres serveurs : Modifier « ${server} », Se connecter, puis Plus de choix.`,
		summaryOllama: (where: string) => `Ollama ${where}`,
		summaryOpenAi: (where: string) => `Un serveur de type OpenAI ${where}`,
		noPrice: 'Sans prix : aucun prix n’est indiqué pour ce modèle.'
	},
	consent: {
		title: 'Envoyer vos fichiers à un fournisseur d’IA ?',
		ask: (providers: string, policy: string) =>
			`Kalamu va envoyer le contenu de vos fichiers à ${providers} : les pages, les enregistrements ou le texte, avec les noms et toute autre donnée personnelle qu’ils contiennent. Chaque fournisseur les lit avec ses modèles d’IA, sous votre propre compte et votre clé d’API, et les conserve selon ses propres conditions. Le développeur de Kalamu ne reçoit rien.\n\nCette question n’est posée qu’une fois par fournisseur. Politique de confidentialité de Kalamu : ${policy}`,
		serverNamed: (name: string, host: string) => `au serveur « ${name} » à l’adresse ${host}`,
		titleServer: 'Envoyer vos fichiers à un autre serveur ?',
		titleBoth: 'Envoyer vos fichiers à un fournisseur d’IA et à un serveur ?',
		askServers: (servers: string, policy: string) =>
			`Kalamu va envoyer le contenu de vos fichiers ${servers} : les pages, les enregistrements ou le texte, avec les noms et toute autre donnée personnelle qu’ils contiennent. Ils ne vont pas à une entreprise sous votre propre compte et votre clé : la personne qui fait tourner ce serveur les lit avec ses modèles selon ses propres règles, et décide de ce qui est conservé. Le développeur de Kalamu ne reçoit rien.\n\nCette question n’est posée qu’une fois par serveur, et de nouveau si son adresse change. Politique de confidentialité de Kalamu : ${policy}`,
		askBoth: (providers: string, servers: string, policy: string) =>
			`Kalamu va envoyer le contenu de vos fichiers à ${providers}, et ${servers} : les pages, les enregistrements ou le texte, avec les noms et toute autre donnée personnelle qu’ils contiennent. Chaque fournisseur les lit avec ses modèles d’IA, sous votre propre compte et votre clé d’API, et les conserve selon ses propres conditions. Un serveur n’est pas une entreprise sous votre compte : la personne qui le fait tourner les lit selon ses propres règles, et décide de ce qui est conservé. Le développeur de Kalamu ne reçoit rien.\n\nCette question n’est posée qu’une fois par fournisseur et par serveur. Politique de confidentialité de Kalamu : ${policy}`,
		send: 'Envoyer'
	},
	access: {
		ask: (folder: string) =>
			`Pour enregistrer les résultats à côté de vos fichiers, Kalamu a besoin de votre autorisation pour le dossier « ${folder} ». Choisissez ce dossier dans la fenêtre suivante.`,
		choose: 'Choisir le dossier…',
		missing: (folder: string) =>
			`Kalamu ne peut pas enregistrer dans « ${folder} ». Choisissez ce dossier quand il vous est demandé, ou choisissez un seul dossier pour tous les résultats sous Résultats.`
	},
	format: {
		txt: 'Texte (.txt)',
		markdown: 'Markdown (.md)',
		docx: 'Word (.docx)',
		json: 'JSON',
		srt: 'Sous-titres (.srt)',
		vtt: 'Sous-titres (.vtt)',
		xlsx: 'Tableur pour Excel (.xlsx)',
		csv: 'Tableau pour d’autres outils : R, Python… (.csv)',
		searchable_pdf: 'PDF interrogeable',
		alto: 'ALTO XML (position des mots)',
		page_xml: 'PAGE XML (un fichier par page)'
	},
	close: {
		title: 'Des traitements sont en cours',
		body: (tray: string) =>
			`Ils peuvent continuer en arrière-plan, avec Kalamu dans ${tray}. Ou quittez maintenant : les traitements sont mis en pause, les pages terminées sont conservées, et vous les reprendrez la prochaine fois depuis Traitements.`,
		background: 'Continuer en arrière-plan',
		quit: 'Mettre en pause et quitter',
		stay: 'Annuler',
		waiting: (n: number) =>
			n === 1
				? 'En attente d’1 segment déjà envoyé. Il est payé : Kalamu l’enregistre avant de se fermer, ce qui prend quelques minutes au plus.'
				: `En attente de ${n} segments déjà envoyés. Ils sont payés : Kalamu les enregistre avant de se fermer, ce qui prend quelques minutes au plus.`,
		quitNow: 'Quitter maintenant',
		hidden: (reopen: string) =>
			`Kalamu travaille toujours. Cliquez sur son icône dans ${reopen} pour le rouvrir.`
	},
	/** A project saved as one file, to open on another computer or give to a colleague. */
	projectFile: {
		save: 'Enregistrer dans un fichier…',
		title: 'Enregistrer ce projet dans un fichier',
		lede: 'Un seul fichier avec ce projet, pour l’ouvrir sur un autre ordinateur, le confier à un collègue ou le garder en lieu sûr.',
		reading: 'Kalamu regarde ce que le fichier contiendra…',
		inFile: 'Dans le fichier',
		documents: (documents: number, jobs: number) =>
			`${documents === 1 ? '1 document' : `${documents} documents`} et ce que ${
				jobs === 1 ? '1 traitement' : `${jobs} traitements`
			} en ont lu`,
		yourWork:
			'Vos corrections et ce que vous avez marqué comme vérifié, les collections, les étiquettes et les descriptions, et le dictionnaire',
		never:
			'Jamais dans le fichier : vos clés d’API, vos paramètres, ni rien de vos autres projets.',
		originals: 'Inclure les fichiers d’origine (numérisations, enregistrements)',
		originalsHint: (files: number, size: string) =>
			`${files === 1 ? '1 fichier' : `${files} fichiers`}, ${size}. Sans eux, le fichier contient le texte et votre travail, et les pages et les enregistrements restent sur cet ordinateur.`,
		noOriginals: 'Ce projet n’a aucun fichier d’origine sur cet ordinateur.',
		originalsMissing: (n: number) =>
			n === 1
				? '1 fichier d’origine est introuvable sur cet ordinateur et sera laissé de côté.'
				: `${n} fichiers d’origine sont introuvables sur cet ordinateur et seront laissés de côté.`,
		size: (size: string) => `Le fichier fera ${size}.`,
		bytes: (bytes: number) =>
			bytes < 1e6
				? 'moins de 1 Mo'
				: bytes < 1e9
					? `environ ${Math.round(bytes / 1e6)} Mo`
					: `environ ${(bytes / 1e9).toFixed(1).replace('.', ',')} Go`,
		saveButton: 'Enregistrer…',
		cancel: 'Annuler',
		close: 'Fermer',
		saving: 'Enregistrement du projet…',
		leftOut: (n: number) =>
			n === 1
				? '1 fichier d’origine a été laissé de côté : il est introuvable, ou il a changé depuis sa lecture.'
				: `${n} fichiers d’origine ont été laissés de côté : ils sont introuvables, ou ils ont changé depuis leur lecture.`,
		show: {
			windows: 'Afficher dans l’Explorateur de fichiers',
			macos: 'Afficher dans le Finder',
			linux: 'Afficher dans le gestionnaire de fichiers'
		},
		fileType: 'Projet Kalamu',
		open: 'Ouvrir un fichier de projet…',
		opening: 'Ouverture du fichier de projet…',
		opened: (name: string, documents: number, jobs: number) =>
			`« ${name} » est ouvert, avec ${documents === 1 ? '1 document' : `${documents} documents`} et ${
				jobs === 1 ? '1 traitement' : `${jobs} traitements`
			}. C’est un nouveau projet, à côté des vôtres, qui n’ont pas été modifiés.`,
		openedWithout:
			'Les fichiers d’origine n’y ont pas été enregistrés : le texte, vos corrections et les exports sont bien là. Les pages et les enregistrements s’afficheront quand leurs fichiers auront été retrouvés sur cet ordinateur (Retrouver les fichiers… sur la page du projet), ou quand le projet sera de nouveau enregistré avec ses fichiers d’origine.',
		openedPreparations: (n: number, kept: number) =>
			`${
				n === 1
					? 'La façon dont 1 page photographiée avait été tournée ou recadrée est venue avec le projet'
					: `La façon dont ${n} pages photographiées avaient été tournées ou recadrées est venue avec le projet`
			}, pour les prochains traitements.${
				kept === 0
					? ''
					: kept === 1
						? ' Cet ordinateur avait déjà préparé 1 de ces pages à sa façon : elle a été gardée telle quelle.'
						: ` Cet ordinateur avait déjà préparé ${kept} de ces pages à sa façon : elles ont été gardées telles quelles.`
			}`,
		missingTexts: (n: number) =>
			n === 1
				? 'Un texte corrigé lu par un traitement manquait dans le fichier : le traitement et ses résultats sont là, mais pas le texte qu’il a lu.'
				: `${n} textes corrigés lus par des traitements manquaient dans le fichier : les traitements et leurs résultats sont là, mais pas les textes qu’ils ont lus.`,
		missingText: (what: string, jobs: string) => `${what}, lu par ${jobs}`,
		check: 'Vérifier un fichier de projet…',
		checkTitle: 'Vérifier un fichier de projet',
		checkLede:
			'Kalamu lit le fichier et vérifie que tout ce qu’il contient est intact. Il ne l’ouvre pas comme projet et ne modifie rien.',
		checking: 'Vérification du fichier…',
		verdict: {
			whole: 'Ce fichier est complet : tout ce qu’il contient peut être ouvert.',
			incomplete: 'Ce fichier s’ouvre, mais il y manque des textes.',
			damaged:
				'Ce fichier est abîmé : certaines parties ne correspondent plus à ce qui a été enregistré, il ne peut donc pas être ouvert. Demandez-le de nouveau, ou enregistrez-le de nouveau.'
		},
		checkedFile: (name: string, date: string, version: string) =>
			`« ${name} », enregistré le ${date} par Kalamu ${version}.`,
		textsWhole: (n: number) =>
			n === 1
				? 'Le texte corrigé lu par les traitements s’y trouve, intact.'
				: `Les ${n} textes corrigés lus par les traitements s’y trouvent, intacts.`,
		checkMissingTexts: (n: number) =>
			n === 1
				? 'Un texte corrigé lu par un traitement manque dans le fichier : à l’ouverture, le traitement et ses résultats reviennent, mais pas le texte qu’il a lu.'
				: `${n} textes corrigés lus par des traitements manquent dans le fichier : à l’ouverture, les traitements et leurs résultats reviennent, mais pas les textes qu’ils ont lus.`,
		damagedParts: (n: number) =>
			n === 1
				? 'Cette partie ne correspond plus à ce qui a été enregistré :'
				: 'Ces parties ne correspondent plus à ce qui a été enregistré :',
		originalsIn: (n: number) =>
			n === 1
				? '1 fichier d’origine s’y trouve, intact.'
				: `${n} fichiers d’origine s’y trouvent, intacts.`,
		originalsNotChosen:
			'Il a été enregistré sans les fichiers d’origine (numérisations, enregistrements) : le texte et votre travail s’y trouvent.',
		originalsNotCarried: (n: number) =>
			n === 1
				? '1 fichier d’origine n’a pas pu y être mis : il était introuvable, ou il avait changé depuis sa lecture.'
				: `${n} fichiers d’origine n’ont pas pu y être mis : ils étaient introuvables, ou ils avaient changé depuis leur lecture.`,
		toFind: (n: number, missing: string) =>
			n === 1
				? `Sur un autre ordinateur, ce document s’affichera comme « ${missing} » tant que son fichier n’aura pas été retrouvé :`
				: `Sur un autre ordinateur, ces ${n} documents s’afficheront comme « ${missing} » tant que leurs fichiers n’auront pas été retrouvés :`,
		renamed: (n: number) =>
			n === 1
				? 'Ouvert sur cet ordinateur, 1 fichier d’origine prendrait un autre nom, parce que ce système refuse son nom tel quel ou qu’un autre fichier le porte déjà :'
				: `Ouvert sur cet ordinateur, ${n} fichiers d’origine prendraient un autre nom, parce que ce système refuse leur nom tel quel ou qu’un autre fichier le porte déjà :`,
		renamedFile: (documents: string, from: string, to: string) =>
			`${documents ? `${documents} : ` : ''}${from} devient ${to}`,
		savedChecked: (path: string) =>
			`Le projet est enregistré dans ${path} et vérifié : tout ce qu’il contient peut être ouvert.`
	},
	originals: {
		notice: (n: number) =>
			n === 1
				? 'Le fichier d’1 document est introuvable : ses résultats sont conservés, mais ses pages ne peuvent être ni affichées ni relues.'
				: `Les fichiers de ${n} documents sont introuvables : leurs résultats sont conservés, mais leurs pages ne peuvent être ni affichées ni relues.`,
		find: 'Retrouver les fichiers…',
		title: 'Retrouver les fichiers introuvables',
		lede: 'Choisissez un dossier : Kalamu y cherche, et dans ses sous-dossiers, les fichiers dont le contenu est exactement celui des fichiers introuvables, quel que soit leur nom. Rien n’est déplacé, copié ni modifié.',
		choose: 'Choisir un dossier…',
		another: 'Choisir un autre dossier…',
		looking: (n: number) =>
			n === 1 ? 'Recherche… 1 fichier examiné' : `Recherche… ${n} fichiers examinés`,
		stop: 'Arrêter',
		looked: (folder: string, n: number) =>
			`Dans ${folder} : ${n === 1 ? '1 fichier examiné' : `${n} fichiers examinés`}.`,
		stopped: 'Vous avez arrêté la recherche : voici ce qu’elle avait trouvé jusque-là.',
		cutShort:
			'Le dossier contient trop de fichiers, ou des dossiers trop profonds, pour être parcouru d’un coup : certains n’ont pas été examinés. Choisissez un dossier plus proche des fichiers.',
		found: (n: number) => (n === 1 ? 'Trouvé : 1 fichier' : `Trouvés : ${n} fichiers`),
		foundAt: (documents: string, path: string) => `${documents} : ${path}`,
		different: 'Même nom, autre contenu : non utilisés',
		differentHint:
			'Ces fichiers portent le nom d’un fichier introuvable, mais leur contenu n’est pas le même : Kalamu ne les utilise pas.',
		missing: (n: number) =>
			n === 1 ? 'Toujours introuvable : 1 fichier' : `Toujours introuvables : ${n} fichiers`,
		none: 'Aucun des fichiers introuvables n’est dans ce dossier.',
		use: (n: number) => (n === 1 ? 'Utiliser ce fichier' : `Utiliser ces ${n} fichiers`),
		used: (n: number) =>
			n === 1
				? '1 document utilise le fichier trouvé : ses pages s’affichent de nouveau.'
				: `${n} documents utilisent les fichiers trouvés : leurs pages s’affichent de nouveau.`,
		close: 'Fermer'
	},
	textSize: {
		title: 'Taille du texte',
		interface: 'Taille de l’interface',
		interfaceHint: (larger: string, smaller: string, usual: string) =>
			`Tout ce que montre la fenêtre, gardé sur cet ordinateur. ${larger} et ${smaller} la changent depuis n’importe quel écran, et ${usual} revient à 100 %. En relecture d’un scan, ces touches agrandissent ou réduisent plutôt le scan.`,
		reading: 'Taille du texte relu',
		readingHint:
			'Le texte que vous vérifiez et corrigez en relecture, en plus de la taille de l’interface. Gardée sur cet ordinateur.',
		usual: (size: string) => `${size} (habituelle)`,
		sample: 'Le Gouverneur général a reçu ce matin les délégués de la Mission catholique.',
		changed: (size: string) => `Taille de l’interface : ${size}`,
		largest: (size: string) => `Taille de l’interface : ${size}, la plus grande`,
		smallest: (size: string) => `Taille de l’interface : ${size}, la plus petite`
	},
	os: {
		windows: {
			keychain: 'le Gestionnaire d’identification Windows',
			tray: 'la zone de notification, à côté de l’horloge',
			reopen: 'la zone de notification',
			about: 'voyez les Paramètres de Windows › Système › Informations système'
		},
		macos: {
			keychain: 'le trousseau de macOS',
			tray: 'la barre des menus',
			reopen: 'la barre des menus ou le Dock',
			about: 'voyez menu Pomme › À propos de ce Mac'
		},
		linux: {
			keychain: 'le trousseau de votre bureau (Secret Service)',
			tray: 'la zone de notification, si votre bureau en affiche une',
			reopen: 'la zone de notification (ou rouvrez Kalamu depuis vos applications)',
			about: 'voyez les paramètres du système, rubrique À propos'
		}
	},
	ollamaHere: {
		running: 'Ollama fonctionne sur cet ordinateur.',
		add: 'L’ajouter',
		name: 'Ollama sur cet ordinateur',
		install: 'Ollama sur cet ordinateur : comment l’installer',
		installSection: 'avant-de-commencer',
		downloadTitle: 'Télécharger un modèle',
		downloadIntro:
			'Des modèles que Kalamu propose, selon la mémoire de l’ordinateur. Ollama télécharge le modèle depuis ollama.com, pas Kalamu, et le garde sur cet ordinateur ; Kalamu l’essaie ensuite, comme tout modèle.',
		memory: (about: string) =>
			`Kalamu ne sait pas combien de mémoire a cet ordinateur : ${about}. Choisissez un modèle qui laisse de la marge.`,
		allThere: 'Tous les modèles que Kalamu propose sont déjà sur cet ordinateur.',
		forTasks: (list: string) => `Proposé pour ${list}`,
		tasks: {
			read_pages: 'la lecture des pages',
			analyse: 'les analyses, corrections et traductions',
			search_by_meaning: 'la recherche par le sens'
		},
		downloadSize: (size: string) => `${size} à télécharger`,
		forMemory: (gb: number) => `pour un ordinateur de ${gb} Go de mémoire ou plus`,
		thinks: 'réfléchit avant de répondre, donc plus lent',
		download: 'Télécharger',
		downloadLabel: (model: string) => `Télécharger ${model}`,
		stop: 'Arrêter',
		stage: {
			starting: 'Demande du modèle à ollama.com…',
			downloading: (done: string, total: string) => `Téléchargement… ${done} sur ${total}`,
			checking: 'Ollama vérifie ce qu’il a téléchargé…',
			finishing: 'Ollama termine…',
			done: 'Téléchargé.'
		},
		stopped:
			'Arrêté. Ollama garde ce qu’il a téléchargé : Télécharger reprend là où il s’est arrêté.',
		pulled: (model: string) => `${model} est sur cet ordinateur. Kalamu l’essaie maintenant.`,
		pulledTried: (model: string) =>
			`${model} est sur cet ordinateur et a été essayé : la liste ci-dessus dit ce qu’il fait.`
	},
	keys: {
		ctrl: 'Ctrl',
		shift: 'Maj',
		alt: 'Alt',
		escape: 'Échap',
		pageUp: 'Pg préc',
		pageDown: 'Pg suiv',
		home: 'Début',
		end: 'Fin',
		space: 'Espace',
		menu: 'Touche de menu'
	},
	tray: {
		open: 'Ouvrir Kalamu',
		pause: 'Mettre en pause tous les traitements',
		quit: 'Quitter',
		quitPausing: 'Mettre en pause et quitter',
		idle: 'Aucun traitement en cours',
		runningOne: (percent: string) => `1 traitement en cours · ${percent} %`,
		runningMany: (jobs: string, percent: string) => `${jobs} traitements en cours · ${percent} %`
	},
	/** Comment un modèle tourne sur son serveur, tel que le serveur le dit une fois le modèle
	 * chargé (#375) : après l’essai d’un modèle dans Paramètres › Autres serveurs, et sur la page
	 * d’un traitement en cours ; et le temps qu’une page y a pris, sous l’estimation de Nouveau
	 * traitement. Tailles et heures arrivent mises en forme. */
	modelLoad: {
		graphics: (model: string, size: string) =>
			`${model} tient entièrement dans la mémoire graphique (${size}) : la façon la plus rapide dont ce serveur peut le faire tourner.`,
		partly: (model: string, percent: string, size: string) =>
			`Seuls ${percent} de ${model} (${size}) tiennent dans la mémoire graphique ; le reste tourne sur le processeur, ce qui ralentit chaque page. Un modèle plus petit, ou un « Lit jusqu’à » plus bas, l’y fait tenir.`,
		processor: (model: string, size: string) =>
			`${model} tourne sur le processeur (${size}), sans mémoire graphique : comme sur un ordinateur sans carte graphique. Les pages y prennent plus de temps qu’avec une carte, et rien n’est en défaut ; un modèle plus petit lit plus vite.`,
		gigabytes: (size: string) => `${size} Go`,
		megabytes: (size: string) => `${size} Mo`,
		context: (tokens: string) => `lit jusqu’à ${tokens} jetons`,
		until: (time: string) => `reste chargé jusqu’à ${time}`,
		pace: (seconds: string) => `environ ${seconds} s par page sur ce serveur`,
		paceLoading: (seconds: string, loading: string) =>
			`environ ${seconds} s par page sur ce serveur, et ${loading} s de plus pour la première, le temps de charger le modèle`
	},
	/** Registres lus avec la page précédente (#54) : le choix dans Nouveau traitement, et ce que
	 * la vérification en montre. */
	pageBefore: {
		title: 'Entrées sur deux pages',
		label: 'Lire chaque page avec la page précédente',
		hint: 'Pour un registre ou une liste dont les entrées passent d’une page à la suivante. Chaque page est envoyée avec la dernière entrée lue sur la page précédente : une entrée coupée par le changement de page est signalée comme une suite, et une date comme « le 14 dudit mois » est complétée à côté de ce qui est écrit, avec les mots d’où elle vient. Les pages d’un document sont alors lues l’une après l’autre, ce qui prend plus de temps.',
		cost: (tokens: string, price: string | null) =>
			price
				? `Chaque page envoie et écrit environ ${tokens} jetons de plus : environ ${price} de plus pour ce traitement.`
				: `Chaque page envoie et écrit environ ${tokens} jetons de plus.`,
		pace: (names: string) =>
			`Avec ${names}, les pages lues avec la page précédente sont envoyées tout de suite, au prix habituel, car chaque page attend la réponse de celle d’avant.`,
		readWith: {
			first: 'Première page du document : il n’y a pas de page précédente.',
			read: 'Lue avec la dernière entrée de la page précédente.',
			no_entries: 'La page précédente n’a aucune entrée : cette page a été lue seule.',
			not_in_job:
				'La page précédente ne fait pas partie de ce traitement : cette page a été lue seule.',
			not_read: 'La page précédente n’a pas pu être lue : cette page a été lue seule.',
			cut_off: 'La lecture de la page précédente a été coupée : cette page a été lue seule.'
		},
		leftOut: (n: number) =>
			n === 1
				? '1 valeur déduite a été écartée : ses mots sont introuvables.'
				: `${n} valeurs déduites ont été écartées : leurs mots sont introuvables.`,
		continues: (page: string) => `Suite de la dernière entrée de la page ${page}`,
		notContinued: 'Pas une suite',
		markContinued: 'Marquer comme la suite de la page précédente',
		inferred: 'Déduit',
		fromBefore: (page: string, words: string) => `d’après la page ${page} : « ${words} »`,
		fromHere: (words: string) => `d’après cette page : « ${words} »`,
		dropInferred: (column: string, row: number) =>
			`Retirer la valeur déduite pour ${column}, ligne ${row}`
	},
	common: {
		cancel: 'Annuler',
		yes: 'Oui',
		no: 'Non',
		undo: 'Annuler',
		save: 'Enregistrer',
		close: 'Fermer',
		dismissMessage: 'Fermer ce message',
		loading: 'Chargement…',
		colon: ' :',
		semicolon: ' ; ',
		quoted: (text: string) => `« ${text} »`,
		sources: 'Sources',
		unknown: 'Inconnu',
		none: 'Aucun',
		preview: 'préversion',
		retiring: 'bientôt retiré',
		replaced: 'remplacé',
		retired: 'plus servi',
		notDownloaded: 'pas téléchargé',
		costly: 'très cher',
		opensInBrowser: ' (s’ouvre dans votre navigateur)',
		/** An exported record's Markdown, written under another name than the JSON's. */
		markdownBeside: (name: string) =>
			`Le Markdown a été enregistré sous « ${name} », un de vos fichiers portant déjà son nom.`,
		tableBeside: (names: string, count: number) =>
			count === 1
				? `Le tableau a été enregistré sous ${names}, car vous aviez déjà un fichier de ce nom.`
				: `Le tableau a été enregistré sous ${names}, car vous aviez déjà des fichiers de ces noms.`,
		linkFailed: (url: string) =>
			`Cette page n’a pas pu être ouverte dans votre navigateur : ${url}`,
		unsaved: 'Vos modifications ne sont pas enregistrées. Quitter et les abandonner ?',
		discardChanges: 'Abandonner les modifications',
		keepEditing: 'Continuer à modifier',
		shownRows: (shown: number, total: number) => `${shown} affichés sur ${total}`,
		showMore: (n: number) => `Afficher ${n} de plus`,
		atStep: (n: number, sentence: string) => `Étape ${n} : ${sentence}`
	},
	error: {
		'library.address_empty': 'Collez l’adresse d’un manifeste IIIF.',
		'library.address_unreadable':
			'Kalamu ne peut pas lire cette adresse. Collez l’adresse entière du manifeste, commençant par https://.',
		'library.address_scheme': 'L’adresse d’une bibliothèque commence par https://.',
		'library.address_credentials': 'Retirez le nom d’utilisateur et le mot de passe de l’adresse.',
		'library.address_local':
			'Kalamu ne demande que des adresses sur internet, jamais cet ordinateur ni le réseau local.',
		'library.refused':
			'La bibliothèque a refusé la demande. Le volume est peut-être réservé, ou demande une connexion que Kalamu ne fait pas.',
		'library.not_found': 'La bibliothèque n’a plus rien à cette adresse.',
		'library.failed': 'Le serveur de la bibliothèque n’a pas répondu. Réessayez plus tard.',
		'library.busy':
			'La bibliothèque a demandé à Kalamu d’attendre plus longtemps qu’il n’attend. Réessayez plus tard : ce qui a été téléchargé est gardé.',
		'library.unreachable':
			'La bibliothèque n’a pas pu être jointe. Vérifiez la connexion, ou que le serveur de la bibliothèque répond en https.',
		'library.too_large': 'La réponse de la bibliothèque dépasse ce que Kalamu accepte.',
		'library.not_a_manifest':
			'Cette adresse ne donne aucun manifeste IIIF. Cherchez sur la page de la bibliothèque le lien IIIF, souvent marqué du logo IIIF.',
		'library.no_pages': 'Ce manifeste ne liste aucune page.',
		'library.too_many_pages':
			'Ce manifeste liste plus de pages que Kalamu n’en lit comme un seul volume.',
		'library.not_an_image':
			'La bibliothèque a répondu par autre chose qu’une image que Kalamu lit (JPEG, PNG, TIFF ou WebP).',
		'library.no_image': 'Aucune des pages choisies n’a d’image que Kalamu puisse télécharger.',
		'library.stopped': 'Arrêté.',
		'library.write_failed': 'La page n’a pas pu être gardée dans le dossier de données de Kalamu.',
		'library.confirm_many': (p: Record<string, string>) =>
			`Confirmez que Kalamu doit télécharger les ${p.count} pages.`,
		'references.empty': 'Le fichier est vide.',
		'references.too_large': 'Le fichier dépasse ce que Kalamu lit (50 Mo).',
		'references.too_many':
			'Le fichier contient plus de 20 000 références. Exportez de Zotero une collection plus petite.',
		'references.unknown_format':
			'Kalamu lit les formats BibTeX, RIS et CSL JSON. Dans Zotero, exportez de nouveau la collection dans l’un de ces trois formats.',
		'references.not_json':
			'Le fichier ressemble à du CSL JSON mais il est incomplet. Exportez-le de nouveau depuis Zotero.',
		'references.not_csl':
			'Ce fichier JSON n’est pas une liste de références. Dans Zotero, exportez la collection au format CSL JSON.',
		'references.none': 'Aucune référence du fichier n’a pu être lue.',
		'meaning.unavailable':
			'La recherche par le sens n’est pas disponible dans cette copie de Kalamu.',
		'meaning.no_model': 'Choisissez d’abord un modèle pour la recherche par le sens.',
		'meaning.unknown_model': 'Ce modèle n’est plus proposé. Choisissez-en un autre.',
		'meaning.no_consent':
			'Acceptez d’abord d’envoyer le texte de ce projet au fournisseur du modèle : rien n’a été envoyé.',
		'meaning.running': 'Le texte du projet est déjà en cours de préparation.',
		'meaning.model_changed':
			'Le modèle a changé sur son serveur depuis la préparation du texte de ce projet : un autre modèle répond désormais sous son nom, et ses nombres ne peuvent pas être comparés aux anciens. Préparez de nouveau le texte. Ce que l’ancien modèle a préparé est gardé jusqu’à ce que vous le retiriez.',
		'meaning.empty_query': 'Tapez une question ou une description.',
		'meaning.search_first': 'Relancez la recherche de cette question, puis demandez une réponse.',
		'meaning.cannot_answer':
			'Ce modèle ne peut pas écrire de réponse à partir d’un texte. Choisissez-en un autre.',
		'meaning.month_ceiling':
			'Les dépenses de ce mois ont atteint le plafond fixé dans Paramètres › Dépenses : la préparation s’est donc arrêtée. Ce qu’elle a préparé est conservé : relevez le plafond, puis choisissez Mettre à jour pour reprendre là où elle s’est arrêtée.',
		'spending.month_ceiling':
			'Les dépenses de ce mois ont atteint le plafond fixé dans Paramètres › Dépenses. Rien n’a été envoyé.',
		'search.too_short': 'Tapez un mot d’au moins deux lettres.',
		'search.stopped': 'La recherche a été remplacée par une plus récente.',
		'search.index':
			'La recherche n’a pas pu lire sa copie du texte de vos résultats. Préparez à nouveau le texte depuis la recherche ; vos résultats ne sont pas touchés.',
		'project.not_found': 'Ce projet, ou ce à quoi il renvoie, n’existe plus.',
		'project.elsewhere': 'Cet élément appartient à un autre projet, ou n’existe plus.',
		'project.no_name': 'Donnez-lui un nom.',
		'project.kept_here': (p: Record<string, string>) =>
			`« ${p.project} » est gardé sur cet ordinateur : ${p.provider} enverrait ses fichiers ailleurs. Choisissez un moteur sur cet ordinateur, ou levez le verrou dans le projet. Rien n’a été envoyé.`,
		'project.no_tag': 'Tapez l’étiquette à ajouter.',
		'project.seed': 'Un numéro de tirage a six chiffres au plus.',
		'project.export': 'L’export n’a pas pu être écrit.',
		'dictionary.no_entry':
			'Cette entrée ne figure plus dans le dictionnaire. Elle a peut-être été fusionnée ou scindée.',
		'dictionary.no_label': 'Donnez un libellé à l’entrée.',
		'dictionary.namespaces':
			'Ces lignes proviennent de champs différents, des personnes et des lieux par exemple, et restent distinctes.',
		'dictionary.kept_apart':
			'Vous avez décidé de garder certaines de ces lignes distinctes. Revenez d’abord sur cette décision pour les fusionner.',
		'dictionary.too_few': 'Choisissez au moins deux lignes.',
		'dictionary.same_entry': 'Elles forment déjà une seule entrée. Retirez-en d’abord une.',
		'dictionary.nothing_to_compare': 'Ce champ compte moins de deux lignes à comparer.',
		'dictionary.no_replacement': 'Saisissez un remplacement.',
		'dictionary.replacement_is_a_name':
			'Le remplacement doit être différent des noms qu’il remplace.',
		'dictionary.copy_changed':
			'Le texte a changé depuis l’affichage de la copie. Revoyez la copie avant de l’exporter.',
		'dictionary.copy_dictionary_changed':
			'Le dictionnaire a changé depuis l’affichage de cette copie : le fichier ne serait pas la copie que vous avez lue. La copie est affichée de nouveau : relisez-la avant de l’exporter.',
		'unit.pages_empty': 'Indiquez au moins une page.',
		'unit.pages_unreadable':
			'Utilisez des numéros et des étendues de pages, comme 1, 3-5, 8 (gauche).',
		'unit.no_such_page': 'Ce document n’a pas de telle page.',
		'unit.not_contents': 'Seule une table des matières comporte des pièces.',
		'unit.already_made': 'Les pièces ont déjà été créées à partir de ces entrées.',
		'unit.no_pages': 'Indiquez d’abord les pages de cette pièce.',
		'unit.not_pdf': 'Pour l’instant, seules les pièces d’un PDF peuvent être lues séparément.',
		'unit.not_joinable':
			'Seules deux pièces différentes de la même table des matières peuvent être réunies.',
		'unit.other_result':
			'Cette pièce appartient à une autre table des matières. Ouvrez-la depuis celle-ci.',
		'unit.bad_split': 'Coupez une pièce entre deux de ses pages.',
		'unit.none_chosen': 'Choisissez au moins une pièce.',
		'job.not_found': 'Ce traitement n’existe plus.',
		'job.not_text':
			'Seuls le texte extrait, les transcriptions, le texte corrigé et les traductions peuvent être analysés de cette façon.',
		'job.nothing_read':
			'Rien n’a encore été lu : il n’y a donc rien à analyser. Lancez le traitement, ou attendez ses premières pages.',
		'passage.too_short': 'Sélectionnez au moins 3 lettres ou chiffres à corriger.',
		'passage.too_long':
			'Le passage est trop long pour être corrigé d’un coup ; corrigez un texte plus long avec un traitement de correction.',
		'passage.context': 'Le contexte autour du passage est trop long.',
		'passage.changed':
			'Le texte sélectionné a changé : rien n’a été envoyé ni appliqué. Sélectionnez de nouveau le passage.',
		'passage.empty': 'La réponse du modèle était vide.',
		'passage.too_different':
			'La réponse du modèle est trop différente du passage pour en être une correction.',
		'passage.not_waiting': 'Cette proposition n’attend plus de décision.',
		'region.not_finite': 'La zone n’a pas pu être mesurée. Tracez-la de nouveau.',
		'region.outside': 'La zone dépasse de la page. Tracez-la à l’intérieur de la page.',
		'region.too_small': 'La zone est trop petite. Tracez un cadre plus grand.',
		'region.no_page': 'Cette page n’est pas dans le fichier : on ne peut pas y tracer de zone.',
		'region.adjusts':
			'La zone que vous avez modifiée n’est plus sur cette page telle qu’elle a été lue. Tracez de nouveau le cadre.',
		'region.not_found': 'Cette zone n’existe plus.',
		'region_reading.changed':
			'Les mots où irait cette lecture ont changé : rien n’a été envoyé ni remplacé. Revoyez la page.',
		'region_reading.nowhere':
			'Cette lecture n’a pas de place sûre dans le texte de la page. Copiez-la plutôt.',
		'region_reading.empty': 'Le modèle n’a trouvé aucun texte dans cette zone.',
		'region_reading.cannot_read':
			'Ce modèle ne sait pas lire le texte d’une page. Choisissez-en un autre.',
		'region_reading.not_waiting': 'Cette lecture n’attend plus de décision.',
		'media.region_not_finite': 'La zone n’a pas pu être mesurée. Tracez-la de nouveau.',
		'media.region_outside_page':
			'La zone est en dehors de la page. Tracez-la de nouveau sur la partie à lire.',
		'media.region_too_small': 'La zone est trop petite pour être lue. Tracez un cadre plus grand.',
		'media.region_no_page': 'Seule une page d’un PDF ou une image peut être relue par zone.',
		'media.preparation_invalid':
			'Cette page ne peut pas être tournée ou recadrée ainsi. Gardez au moins un dixième de la page dans chaque sens, et la pliure loin des bords.',
		'media.region_no_images':
			'Ce modèle ne lit pas les images, et une zone est envoyée comme image. Choisissez un modèle qui lit les pages.',
		'job.database': 'La base de données des traitements n’a pas pu être lue ou écrite.',
		'job.running': 'Ce traitement est déjà en cours.',
		'job.empty': 'Ajoutez au moins un fichier et choisissez un modèle.',
		'job.no_language': 'Choisissez la langue dans laquelle traduire.',
		'job.same_setup':
			'Ce modèle figure déjà dans le traitement avec le même prompt et les mêmes réglages : il serait comparé à lui-même. Choisissez un autre modèle, ou changez son prompt ou ses réglages.',
		'job.mixed_reading':
			'Une analyse qui donne une ligne par entrée lit page par page : elle ne peut pas être comparée à une analyse qui répond une fois par document. Choisissez le même genre d’analyse pour chaque modèle.',
		'job.link_needs_folder':
			'Choisissez un dossier pour les résultats : une vidéo YouTube, ou des pages téléchargées d’une bibliothèque, n’ont pas de dossier à elles à côté duquel les écrire.',
		'source.private':
			'Cette vidéo est privée : elle ne peut pas être lue. Seules les vidéos publiques peuvent être transcrites.',
		'source.not_found': 'YouTube n’a pas de vidéo à ce lien : elle a peut-être été supprimée.',
		'source.not_youtube':
			'Ce n’est pas le lien d’une vidéo YouTube. Utilisez un lien watch, youtu.be, Shorts ou en direct ; les playlists et les chaînes ne peuvent pas être lues.',
		'media.encrypted':
			'Ce PDF est protégé par un mot de passe. Retirez le mot de passe, puis ajoutez de nouveau le fichier.',
		'media.unsupported': 'Ce type de fichier n’est pas encore pris en charge.',
		'media.read': (p: Record<string, string>) =>
			p.file ? `${p.file} n’a pas pu être lu.` : 'Le fichier n’a pas pu être lu.',
		'media.pdf': 'Le PDF n’a pas pu être ouvert.',
		'media.image': 'L’image n’a pas pu être lue.',
		'media.no_such_page': (p: Record<string, string>) =>
			`La page ${p.page} n’existe pas dans ce fichier.`,
		'media.ffmpeg': 'FFmpeg n’a pas pu convertir ou découper ce fichier.',
		'media.changed':
			'Ce fichier a changé depuis son ajout au traitement. Lancez un nouveau traitement avec lui pour le lire tel qu’il est maintenant.',
		'media.page_changed': (p: Record<string, string>) =>
			`Le fichier de la page, ${p.file}, a changé depuis son ajout au traitement. Lancez un nouveau traitement avec lui pour le lire tel qu’il est maintenant.`,
		'media.no_text_to_correct':
			'Ce fichier ne contient aucun texte à corriger. Extrayez d’abord son texte, puis corrigez le résultat.',
		'media.no_text_for_model':
			'Ce modèle ne lit que du texte, et ce fichier n’en contient pas. Choisissez un modèle qui lit les PDF et les images.',
		'media.page_without_text': (p: Record<string, string>) =>
			`La page ${p.page} n’a pas de texte à lire : c’est une numérisation sans couche de texte. Extrayez d’abord son texte, ou choisissez un modèle qui lit les images de pages.`,
		'media.no_pdf_of_pages': 'Ce modèle ne lit pas les PDF de plusieurs pages.',
		'media.no_text_files': 'Ce modèle ne peut pas lire les fichiers texte.',
		'media.analysis_of_text_only':
			'Ce modèle ne lit que du texte. Extrayez d’abord le texte, puis analysez le résultat, ou choisissez un modèle qui lit les PDF et les images.',
		'media.no_whole_pdf':
			'Ce modèle ne lit pas les PDF en entier. Extrayez d’abord le texte, puis analysez le résultat, ou choisissez un modèle qui lit les PDF.',
		'media.no_images': 'Ce modèle n’accepte pas les images.',
		'media.image_format': (p: Record<string, string>) =>
			`Ce modèle n’accepte pas les images ${p.format}, et elles ne peuvent pas encore être converties. Convertissez-les en JPEG ou en PNG, ou choisissez Gemini, qui les lit directement.`,
		'media.no_pages_nor_images': 'Ce modèle ne lit ni les pages de PDF ni les images de pages.',
		'media.photograph_format':
			'Cette photographie ne peut pas être affichée : convertissez-la d’abord en JPEG ou en PNG.',
		'media.analysis_of_pages':
			'Une analyse lit un document comme un seul fichier. Extrayez d’abord le texte de ces pages, puis analysez le résultat.',
		'media.analysis_of_image_pages': (p: Record<string, string>) =>
			`Cette image contient ${p.pages} pages, et une analyse lit un document d’un seul tenant. Enregistrez les pages dans un seul PDF pour les analyser ensemble.`,
		'media.document_kind': 'Ce modèle ne peut pas lire ce type de document.',
		'media.no_youtube':
			'Ce modèle ne peut pas lire les vidéos YouTube. Choisissez un modèle Gemini qui les lit.',
		'media.reading_needs_ffmpeg':
			'La lecture de ce fichier demande FFmpeg, qui n’a pas été trouvé à côté de l’application.',
		'media.converting_needs_ffmpeg':
			'Ce modèle demande que l’enregistrement soit converti ou découpé, ce qui demande FFmpeg ; il n’a pas été trouvé à côté de l’application.',
		'media.no_audio_format': 'Aucun format audio accepté par ce modèle ne peut être écrit.',
		'media.playing_needs_ffmpeg':
			'L’écoute de cet enregistrement demande FFmpeg, qui n’a pas été trouvé à côté de l’application.',
		'media.no_playing_format': 'Aucun format audio lu par le lecteur ne peut être écrit.',
		'source.lines_unreadable':
			'Les lignes horodatées de la transcription dont ce texte est tiré ne peuvent pas être lues. Renvoyez la transcription avec Utiliser ce texte dans un nouveau traitement.',
		'source.frozen_unreadable':
			'La transcription à partir de laquelle ce texte a été figé ne peut plus être lue. Renvoyez-la avec Utiliser ce texte dans un nouveau traitement.',
		'job.pages_unread':
			'Certaines pages n’ont pas pu être lues. Relancez-les, et les pages seront combinées.',
		'job.no_page_read': 'Aucune page n’a pu être lue.',
		'job.no_part_read':
			'Aucune partie du texte n’a pu être lue. Relancez-les, et elles seront rassemblées.',
		'job.batch_ended':
			'Le fournisseur a clos le lot sans répondre pour ces pages. Cliquez sur Relancer les pages en échec pour les envoyer à nouveau.',
		'job.batch_unreadable':
			'Le lot n’a pas pu être lu auprès du fournisseur. Cliquez sur Relancer les pages en échec pour les envoyer à nouveau.',
		'job.batch_overdue':
			'Le fournisseur est resté injoignable au sujet de ce lot longtemps après son échéance, et ses réponses sont donc abandonnées. Cliquez sur Relancer les pages en échec pour les envoyer à nouveau.',
		'prompt.invalid':
			'Le prompt n’a pas pu être enregistré : il lui faut un nom et des instructions.',
		'prompt.no_fields': 'Une analyse demande au moins un champ.',
		'prompt.unnamed_field': 'Chaque champ doit avoir un nom.',
		'prompt.duplicate_field': 'Deux champs portent le même nom.',
		'prompt.reserved_field':
			'Kalamu donne déjà ce nom aux citations : choisissez-en un autre pour le champ.',
		'job.cited_needs_text':
			'Les citations ne se trouvent que dans une transcription ou un texte. Transcrivez ou lisez d’abord ce fichier, puis choisissez Utiliser ce texte.',
		'job.text_too_long':
			'Ce texte est trop long pour être lu d’un coup par le modèle choisi. Choisissez un modèle qui en lit davantage.',
		'cited.not_cited': 'Cette réponse ne contient aucune citation à modifier.',
		'cited.no_entry': 'Cette entrée ne figure plus dans les réponses. Regardez-les à nouveau.',
		'cited.no_quotation':
			'Cette citation ne figure plus dans les réponses. Regardez-les à nouveau.',
		'cited.no_field': 'Ce champ ne fait pas partie de l’entrée.',
		'cited.not_a_choice': 'Choisissez l’une des valeurs du champ, ou laissez-le vide.',
		'cited.not_in_turn': 'Sélectionnez un passage pris dans une seule prise de parole.',
		'cited.invented':
			'Seules les citations que Kalamu a retrouvées mot pour mot dans le texte peuvent être gardées : celle-ci n’en fait pas partie.',
		'prompt.few_values': 'Un choix demande au moins deux valeurs entre lesquelles choisir.',
		'prompt.empty_group': 'Une ligne par entrée demande au moins une colonne.',
		'prompt.nested_group': 'Une colonne ne peut pas contenir elle-même des lignes.',
		'prompt.two_groups': 'Une analyse donne une ligne par entrée une seule fois, pas deux.',
		'prompt.group_alone':
			'Avec une ligne par entrée, chaque champ est une colonne de la ligne : placez-y les autres champs.',
		'records.not_records': 'Cette analyse n’a pas de lignes à corriger.',
		'records.no_row': 'Cette ligne n’est plus sur la page. Les lignes ont été relues.',
		'records.no_column': 'Cette colonne ne fait pas partie de l’analyse.',
		'records.not_a_choice': 'Choisissez l’une des valeurs de la colonne, ou laissez la case vide.',
		'records.no_page_before': 'Cette page n’a pas été lue avec la page précédente.',
		'prompt.unnamed_pipeline': 'Une configuration demande un nom et au moins un modèle.',
		'workflow.incomplete':
			'Une chaîne de traitement demande un nom et au moins une étape, chacune avec un modèle.',
		'workflow.no_steps': 'Une chaîne de traitement demande au moins une étape.',
		'workflow.not_earlier': 'Une étape ne peut lire qu’une étape qui la précède.',
		'workflow.not_text':
			'Une étape ne peut lire que le texte d’une extraction, d’une transcription, d’une correction ou d’une traduction.',
		'workflow.cannot_read_text':
			'La tâche de cette étape ne lit pas de texte : faites-lui plutôt lire les fichiers.',
		'workflow.not_finished': 'Cette étape n’est pas encore terminée.',
		'profile.no_name': 'Un profil d’export a besoin d’un nom.',
		'profile.no_columns': 'Un profil d’export a besoin d’au moins une colonne.',
		'profile.unnamed_column': 'Chaque colonne d’un profil d’export a besoin d’un intitulé.',
		'profile.bad_heading': 'L’intitulé d’une colonne doit tenir sur une ligne.',
		'profile.duplicate_heading': 'Deux colonnes ont le même intitulé.',
		'profile.bad_separator':
			'Le séparateur de liste ne peut être vide ni contenir de retour à la ligne.',
		'profile.bad_value': 'Une colonne demande une valeur que Kalamu ne peut pas donner.',
		'prompt.invalid_file':
			'Ce n’est pas un fichier de prompts, de configuration ou de chaîne de traitement Kalamu, ou il provient d’une version plus récente de Kalamu.',
		'provider.unknown': 'Fournisseur inconnu.',
		'provider.missing_key':
			'Aucune clé d’API n’est enregistrée pour ce fournisseur. Ajoutez-en une dans Paramètres.',
		'provider.consent':
			'Kalamu n’a pas l’autorisation d’envoyer vos fichiers à ce fournisseur. Recommencez et choisissez Envoyer quand la question est posée.',
		'provider.unsupported': 'Ce modèle ne sait pas effectuer cette tâche.',
		'provider.retired':
			'Son fournisseur ne sert plus ce modèle. Choisissez celui qui le remplace dans Nouveau traitement.',
		'provider.retired_unkept': (p: Record<string, string>) =>
			`Son fournisseur ne sert plus ${p.model}, et sa réponse précédente pour cette partie n’est plus conservée : elle ne peut donc pas être relue.`,
		'provider.cannot_read':
			'Ce modèle ne sait pas lire certains des fichiers : une image demande un modèle qui lit les images, et l’analyse d’un PDF un modèle qui lit les PDF. Choisissez un autre modèle, ou extrayez d’abord le texte puis analysez le résultat.',
		'source.unsupported':
			'L’un des fichiers ne peut pas être lu pour cette tâche. Retirez-le, ou choisissez une autre tâche.',
		'provider.auth': 'Le fournisseur a refusé la clé d’API. Vérifiez-la dans Paramètres.',
		'provider.quota': 'Votre compte chez ce fournisseur n’a plus de crédit ni de quota.',
		'provider.rate_limited':
			'La limite de débit du fournisseur a été atteinte, même après attente. Attendez quelques minutes, puis réessayez.',
		'provider.transient': 'Le fournisseur n’a pas pu être joint.',
		'provider.unreachable':
			'Kalamu n’a pas pu se connecter au fournisseur. Vérifiez la connexion à internet ; un traitement se met en pause et reprend de lui-même dès que la connexion revient.',
		'provider.proxy':
			'Un proxy ou un pare-feu de ce réseau a répondu à la place du fournisseur : le fournisseur n’a pas été joint et la clé d’API n’a pas été vérifiée. Adressez-vous aux administrateurs du réseau, ou connectez-vous par un autre réseau.',
		'provider.blocked': 'Le fournisseur a refusé de renvoyer le texte de cette page.',
		'provider.invalid_request': 'Le fournisseur a rejeté la requête.',
		'provider.other': 'Le fournisseur a envoyé une réponse inattendue.',
		'provider.invalid_answer':
			'La réponse du modèle ne donnait pas les champs de l’analyse, même après une nouvelle demande. Choisissez un niveau plus élevé sous Réflexion, ou un autre modèle.',
		'provider.cut_off':
			'La réponse s’est arrêtée à la limite de sortie du modèle avant d’être complète. Envoyez moins de pages par appel, demandez des champs moins nombreux ou plus courts, ou choisissez un modèle capable d’écrire une réponse plus longue.',
		'provider.cut_off_filter':
			'Le filtre du fournisseur a arrêté la réponse avant qu’elle soit complète, elle ne peut donc pas être lue : le fournisseur refuse d’écrire sur un passage de ce texte. Essayez un autre modèle ou un autre fournisseur.',
		'provider.cut_off_other':
			'Le fournisseur a arrêté la réponse avant qu’elle soit complète, pour une autre raison que la limite de sortie, elle ne peut donc pas être lue. Réessayez plus tard, ou choisissez un autre modèle.',
		'provider.cut_off_repetition':
			'Le modèle écrivait les mêmes mots encore et encore : Kalamu a arrêté sa réponse avant la réponse la plus longue et n’en a rien gardé. Essayez un autre modèle, ou faites pivoter ou recadrez la page pour qu’elle soit plus lisible, puis cliquez sur Relancer les pages en échec.',
		'provider.not_installed':
			'Ce modèle hors ligne ou ses données de langue n’ont pas encore été téléchargés. Téléchargez-les dans Paramètres.',
		'provider.interrupted': 'Arrêté avant la fin ; il reprendra quand le traitement reprendra.',
		'provider.out_of_memory':
			'L’ordinateur a manqué de mémoire, ou de mémoire graphique, pour le modèle hors ligne. Fermez d’autres applications, puis cliquez sur Relancer les pages en échec.',
		'offline.unknown_model': 'Ce modèle hors ligne est inconnu de cette version de Kalamu.',
		'offline.busy': 'Un autre modèle est en cours de téléchargement ; attendez qu’il se termine.',
		'offline.in_use': 'Un traitement en cours utilise ce modèle ; mettez-le d’abord en pause.',
		'offline.cancelled': 'Téléchargement annulé.',
		'offline.download':
			'Le modèle n’a pas pu être téléchargé. Vérifiez votre connexion internet et réessayez : le téléchargement reprendra là où il s’est arrêté.',
		'offline.integrity': 'Le modèle téléchargé était endommagé et a été supprimé. Réessayez.',
		'offline.io': 'Le fichier du modèle n’a pas pu être lu ou écrit.',
		'offline.no_space':
			'Il n’y a pas assez d’espace libre sur le disque qui contient les modèles. Libérez de la place et réessayez.',
		'output.write': 'Les fichiers de résultats n’ont pas pu être écrits.',
		'disk.full':
			'Le disque est plein. Libérez de la place, puis réessayez : Paramètres › Général › Stockage montre ce que Kalamu garde.',
		'disk.short': (p: Record<string, string>) =>
			`Pas assez de place sur le disque : ${diskSize(p.free)} libres, quand il faudrait environ ${diskSize(p.needed)}. Rien n’a été écrit. Libérez de la place ou choisissez un autre disque, puis réessayez.`,
		'ollama.pull_not_here': (p: Record<string, string>) =>
			`Kalamu ne télécharge un modèle que pour Ollama sur cet ordinateur, jamais pour un serveur à ${p.host}.`,
		'ollama.pull_nothing_answers': (p: Record<string, string>) =>
			`Rien ne répond à ${p.host} : vérifiez qu’Ollama fonctionne, puis réessayez.`,
		'ollama.pull_refused': (p: Record<string, string>) =>
			`Ollama n’a pas pu télécharger ${p.model}.`,
		'ollama.pull_silent': (p: Record<string, string>) =>
			`Ollama n’a rien envoyé pendant dix minutes en téléchargeant ${p.model}. Téléchargez de nouveau : le téléchargement reprend là où il s’est arrêté.`,
		'ollama.pull_unfinished': (p: Record<string, string>) =>
			`Le téléchargement de ${p.model} s’est terminé avant que le modèle soit complet. Téléchargez de nouveau : il reprend là où il s’est arrêté.`,
		'ollama.pull_not_suggested': (p: Record<string, string>) =>
			`${p.model} n’est pas parmi les modèles que Kalamu propose : téléchargez-le avec Ollama lui-même.`,
		'ollama.pull_busy':
			'Un modèle est déjà en cours de téléchargement : attendez la fin, ou arrêtez-le.',
		'storage.refused':
			'Ce dossier ne peut pas recevoir les données de Kalamu : choisissez-en un autre.',
		'storage.busy': 'Un déplacement du dossier des données est déjà en cours.',
		'storage.store_build':
			'Le Kalamu du Mac App Store ne peut pas déplacer son dossier des données.',
		'keys.keychain': 'Le trousseau du système a refusé la demande.',
		'keys.no_keychain':
			'Aucun trousseau n’est ouvert sur ce bureau : la clé n’a pas été enregistrée. Créez ou déverrouillez-en un dans le gestionnaire de mots de passe du bureau (Mots de passe et clés sur GNOME, KWallet sur KDE), puis enregistrez de nouveau la clé. Kalamu ne garde jamais de clé dans un simple fichier.',
		'keys.format':
			'Cette clé contient un caractère qu’aucune clé d’API ne comporte : elle n’a pas été enregistrée.',
		'settings.write': 'Les paramètres n’ont pas pu être enregistrés.',
		'catalog.download': 'La liste des modèles n’a pas pu être téléchargée.',
		'catalog.invalid': 'La liste des modèles téléchargée n’a pas pu être lue.',
		'catalog.refused':
			'La liste des modèles téléchargée contient des erreurs : elle n’est pas utilisée. Kalamu garde celle qu’il a.',
		'file.read': 'Le fichier n’a pas pu être lu ou écrit.',
		'file.open': 'Ce fichier n’a pas pu être ouvert. Il a peut-être été déplacé ou supprimé.',
		'file.missing':
			'Le fichier n’est plus là où il a été ajouté : ses pages ne peuvent pas être affichées. Ses résultats sont conservés ; remettez-le à sa place pour le voir ici.',
		'app.internal': 'Une erreur s’est produite dans l’application.',
		'app.jobs_running':
			'Pas pendant qu’un traitement est en cours : mettez-le en pause ou attendez qu’il se termine.',
		'app.notDesktop': 'Cette fonction n’est disponible que dans l’application de bureau.',
		'project.file_not_kalamu': 'Ce fichier n’est pas un fichier de projet Kalamu.',
		'project.file_damaged':
			'Ce fichier de projet est abîmé, peut-être coupé pendant sa copie. Demandez-le de nouveau, ou copiez-le de nouveau.',
		'project.file_newer':
			'Ce fichier de projet a été enregistré par une version plus récente de Kalamu. Mettez Kalamu à jour, puis ouvrez-le de nouveau.',
		'project.file_write':
			'Le fichier de projet n’a pas pu être écrit. Vérifiez qu’il reste assez de place, ou choisissez un autre endroit.',
		'project.file_read': 'Le fichier de projet n’a pas pu être lu.',
		'project.frozen_text_missing':
			'Le projet n’a pas été enregistré : le texte corrigé qu’un traitement a lu, que Kalamu avait gardé tel quel, ne se trouve plus dans son dossier de données. Un fichier enregistré auparavant sous ce nom n’a pas été modifié.',
		'project.frozen_text_changed':
			'Le projet n’a pas été enregistré : le texte corrigé qu’un traitement a lu, que Kalamu avait gardé tel quel, a été modifié depuis. Un fichier enregistré auparavant sous ce nom n’a pas été modifié.',
		'server.address_empty': (p: Record<string, string>) =>
			p.server
				? `Le serveur « ${p.server} » n’a pas d’adresse. Modifiez-le dans Paramètres › Autres serveurs.`
				: 'Indiquez l’adresse du serveur, par exemple http://localhost:11434.',
		'server.address_unreadable': (p: Record<string, string>) =>
			p.server
				? `L’adresse du serveur « ${p.server} » est illisible. Modifiez-la dans Paramètres › Autres serveurs.`
				: 'Kalamu ne sait pas lire cette adresse. Écrivez-la comme http://localhost:11434.',
		'server.address_scheme': (p: Record<string, string>) =>
			p.server
				? `L’adresse du serveur « ${p.server} » doit commencer par http:// ou https://.`
				: 'L’adresse doit commencer par http:// ou https://.',
		'server.address_credentials': (p: Record<string, string>) =>
			p.server
				? `L’adresse du serveur « ${p.server} » contient un nom d’utilisateur ou un mot de passe. Retirez-les, et indiquez une clé sous « Ce serveur demande une clé ».`
				: 'Retirez le nom d’utilisateur et le mot de passe de l’adresse. Si le serveur demande une clé, cochez « Ce serveur demande une clé » et indiquez-la là.',
		'server.address_query': (p: Record<string, string>) =>
			p.server
				? `L’adresse du serveur « ${p.server} » contient un ? ou un #. Retirez ce qui les suit.`
				: 'Retirez de l’adresse ce qui suit ? ou #.',
		'server.nothing_answers': (p: Record<string, string>) =>
			`Rien ne répond à l’adresse ${p.host}. Vérifiez l’adresse, et que le programme du serveur (Ollama, par exemple) tourne sur cet ordinateur. S’il s’agit d’un autre ordinateur, vérifiez qu’il a été réglé pour accepter les connexions venues du réseau : Ollama n’accepte que celles de son propre ordinateur tant qu’on ne lui dit pas le contraire.`,
		'server.not_a_server': (p: Record<string, string>) =>
			`Quelque chose répond à l’adresse ${p.host}, mais ce n’est pas un serveur que Kalamu connaît : Ollama, ou un serveur de type OpenAI. Vérifiez l’adresse auprès de la personne qui le gère.`,
		'server.key_needed': (p: Record<string, string>) =>
			`Le serveur à l’adresse ${p.host} demande une clé. Cochez « Ce serveur demande une clé » et indiquez-la.`,
		'server.key_refused': (p: Record<string, string>) =>
			`Le serveur à l’adresse ${p.host} a refusé la clé. Vérifiez-la auprès de la personne qui gère le serveur.`,
		'server.unreadable': (p: Record<string, string>) =>
			`Le serveur à l’adresse ${p.host} a répondu, mais Kalamu n’a pas pu lire sa réponse.`,
		'server.not_found':
			'Ce serveur n’est plus dans la liste. Fermez le formulaire et regardez de nouveau.',
		'server.not_tried': (p: Record<string, string>) =>
			`${p.model} n’a pas été essayé à cette adresse. Essayez-le d’abord.`,
		'server.did_nothing': (p: Record<string, string>) =>
			`${p.model} n’a ni lu l’image de l’essai, ni rempli son formulaire, ni transformé son texte en nombres : il est laissé de côté.`,
		'server.key_empty':
			'Saisissez la clé que ce serveur demande, ou décochez « Ce serveur demande une clé ».',
		'server.key_missing': (p: Record<string, string>) =>
			`« ${p.server} » demande une clé : saisissez-la, ou décochez « Ce serveur demande une clé ».`,
		'server.bad_id': (p: Record<string, string>) =>
			`Le serveur « ${p.server} » est enregistré sous un identifiant que Kalamu n’accepte pas. Retirez-le et ajoutez-le de nouveau.`,
		'server.same_id': (p: Record<string, string>) =>
			`Le serveur « ${p.server} » est enregistré deux fois sous le même identifiant. Retirez-le et ajoutez-le de nouveau.`,
		'server.no_name': 'Donnez un nom au serveur.',
		'server.same_name': (p: Record<string, string>) =>
			`Un serveur s’appelle déjà « ${p.name} ». Choisissez un autre nom.`,
		'server.at_once': (p: Record<string, string>) =>
			`Les requêtes simultanées pour « ${p.server} » doivent aller de 1 à ${p.most}.`,
		'server.model_no_name': (p: Record<string, string>) =>
			`Un modèle du serveur « ${p.server} » n’a pas de nom.`,
		'server.model_twice': (p: Record<string, string>) =>
			`${p.model} figure deux fois pour le serveur « ${p.server} ».`,
		'server.no_answer_room': (p: Record<string, string>) =>
			`La réponse la plus longue de ${p.model} sur « ${p.server} » doit dépasser 0 jeton.`,
		'server.context_too_small': (p: Record<string, string>) =>
			`${p.model} sur « ${p.server} » doit lire plus de jetons que sa réponse la plus longue : augmentez « Lit jusqu’à » ou réduisez « Réponse la plus longue ».`,
		'server.price': (p: Record<string, string>) =>
			`Un prix de ${p.model} sur « ${p.server} » n’est pas un nombre égal ou supérieur à 0.`,
		'server.trial_day': (p: Record<string, string>) =>
			`Le jour où ${p.model} a été essayé sur « ${p.server} » est illisible. Essayez-le de nouveau.`,
		'server.picture_side': (p: Record<string, string>) =>
			`Le plus grand côté d’une image envoyée à ${p.model} sur « ${p.server} » doit être de ${p.least} à ${p.most} pixels.`,
		'server.write': 'La liste de vos serveurs n’a pas pu être enregistrée.',
		'server.key_elsewhere':
			'La clé d’un serveur se règle avec le serveur, dans Paramètres › Autres serveurs.',
		'server.trial_stopped': (p: Record<string, string>) => `L’essai de ${p.model} a été arrêté.`,
		'server.in_use': (p: Record<string, string>) =>
			`« ${p.server} » est utilisé par un traitement en cours, ou par une préparation de la recherche par le sens. Mettez-le en pause, ou laissez-le se terminer, puis modifiez ou retirez le serveur.`,
		'server.removed':
			'Ceci utilise un serveur retiré dans Paramètres › Autres serveurs. Ajoutez le serveur de nouveau, puis lancez un nouveau traitement avec lui : un serveur ajouté de nouveau est un nouveau serveur, que les traitements précédents ne nomment pas.'
	}
};
