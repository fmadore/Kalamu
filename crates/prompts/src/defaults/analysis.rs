//! The analysis presets' requests and schemas: the summaries, the entities, the tone and the
//! image description.

use kalamu_core::analysis::{THEME_FROM_GUIDE, THEME_FROM_INTERVIEW};
use kalamu_core::{AnalysisSchema, Field, FieldKind};

use super::{choice, field, field_no_dict, list};

pub(super) const ANALYSIS_REQUEST: &str =
    "Read the document above and fill in each field, following the instructions given.";

pub(super) const INTERVIEW_REQUEST: &str = "Read the interview above and fill in each field, \
following the instructions given. Quote only words that stand in the transcript, exactly as \
written, each with the number of its turn.";

pub(super) const SCREENING_REQUEST: &str = "Read the document above and say whether it speaks of \
the researcher's question, following the instructions given. Quote only words that stand in the \
document, exactly as written, each with the number of its passage.";

pub(super) const EVIDENCE_REQUEST: &str = "Read the publication above and fill in each field, \
following the instructions given. Give an answer only when words of the text show it, quoted \
exactly as written, each with the number of its passage.";

pub(super) const IMAGE_REQUEST: &str =
    "Look at the image above and fill in each field, following the instructions given.";

const KEYWORDS: &str = "Keywords and short key phrases in {languages} that someone would search \
for: people, organisations, places, events and specific themes. Prefer the specific (\"Hajj \
1957\") to the general (\"religion\"), and keep proper names as in the source.";

pub(super) fn summary_research() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Summary",
                "What this document in particular says, following the instructions above.",
                FieldKind::Text,
                false,
            ),
            field("Keywords", KEYWORDS, list(12), false),
        ],
    }
}

/// What kinds of publication a literature review meets, by the names both its analyses give them.
const PUBLICATIONS: [&str; 7] = [
    "Journal article",
    "Book chapter",
    "Book",
    "Thesis",
    "Working paper or report",
    "Review",
    "Other",
];

/// The parts of a social-science publication a literature review compares: question, argument,
/// theory, method, case and findings, kept apart so each becomes a CSV column.
pub(super) fn summary_publication() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Reference",
                "Authors, year, title, and the journal, book or institution it appeared in, as \
                 the publication gives them. Leave out what it does not state.",
                FieldKind::Text,
                false,
            ),
            field(
                "Type",
                "What kind of publication this is.",
                choice(&PUBLICATIONS),
                false,
            ),
            field(
                "Abstract",
                "An abstract of 150 to 250 words in your own words: the question, the case, the \
                 approach, the argument and the main findings.",
                FieldKind::Text,
                false,
            ),
            field(
                "Research question",
                "The question or puzzle the publication sets out to answer, in one or two \
                 sentences.",
                FieldKind::Text,
                false,
            ),
            field(
                "Argument",
                "The central argument or thesis, and the debate or received view it speaks to or \
                 argues against.",
                FieldKind::Text,
                false,
            ),
            field(
                "Theoretical framework",
                "The theories and concepts the analysis rests on, and the scholars it explicitly \
                 builds on or discusses.",
                FieldKind::Text,
                false,
            ),
            field(
                "Methods",
                "The methods the publication itself uses, not those it only discusses.",
                FieldKind::Choices {
                    values: [
                        "Ethnography and participant observation",
                        "Interviews",
                        "Oral history",
                        "Archival research",
                        "Press or media analysis",
                        "Discourse or content analysis",
                        "Survey",
                        "Statistical analysis",
                        "Comparative case study",
                        "Literature review or theoretical essay",
                    ]
                    .map(String::from)
                    .to_vec(),
                },
                false,
            ),
            field(
                "Data and sources",
                "What the study rests on: fieldwork (where, when, how long), interviews (how many, \
                 with whom), archives, press, surveys or corpora, as the publication describes \
                 them.",
                FieldKind::Text,
                false,
            ),
            field(
                "Places studied",
                "Countries, regions, towns or sites the study is about, not every place mentioned.",
                list(10),
                false,
            ),
            field(
                "Period studied",
                "The period the study covers, as precisely as the publication states it (\"1960 \
                 to 1990\", \"the 2010s\").",
                FieldKind::Text,
                false,
            ),
            field(
                "Main findings",
                "The main findings or claims, each in one sentence, the most important first, as \
                 plain prose.",
                FieldKind::Text,
                false,
            ),
            field(
                "Contribution and limits",
                "What the authors say the publication adds to the field, and the limits they \
                 acknowledge themselves.",
                FieldKind::Text,
                false,
            ),
            field(
                "Key concepts",
                "The analytical concepts the publication uses or proposes, in its own terms.",
                list(8),
                false,
            ),
            field(
                "Keywords",
                "Keywords in {languages} that someone would search for: the topic, groups, \
                 institutions, places and themes. Prefer the specific (\"Islamic reformism in \
                 Niger\") to the general (\"religion\").",
                list(10),
                false,
            ),
        ],
    }
}

pub(super) fn entities() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field("People", "People named in the document.", list(30), false),
            field(
                "Organisations",
                "Associations, parties, administrations, companies, religious bodies.",
                list(20),
                false,
            ),
            field("Places", "Places named in the document.", list(20), false),
            field(
                "Subjects",
                "The document's specific subjects.",
                list(6),
                false,
            ),
        ],
    }
}

pub(super) fn tone() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Main subject",
                "What the document is mainly about, in a few words, in {languages}.",
                FieldKind::Text,
                false,
            ),
            field(
                "Tone",
                "How the document presents its main subject.",
                choice(&["Positive", "Neutral", "Negative", "Mixed"]),
                true,
            ),
            field(
                "Register",
                "How much the document reports facts and how much it gives opinions.",
                choice(&[
                    "Factual",
                    "Mostly factual",
                    "Mixed",
                    "Mostly opinion",
                    "Opinion",
                ]),
                true,
            ),
        ],
    }
}

/// A catalogue entry for an image: what it shows, what it is, keywords, its own text, and the
/// names that text gives. The lists carry the entities preset's labels, so the project
/// dictionary gathers their names with the documents'.
pub(super) fn image_description() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Description",
                "What is visibly there, following the instructions above, in {languages}; the \
                 first sentence a summary on its own.",
                FieldKind::Text,
                false,
            ),
            field(
                "Kind of image",
                "What the image is as an object, not what it shows.",
                choice(&[
                    "Photograph",
                    "Poster or advertisement",
                    "Map or plan",
                    "Drawing or painting",
                    "Printed page",
                    "Manuscript page",
                    "Object",
                    "Other",
                ]),
                false,
            ),
            field(
                "Keywords",
                "Subjects visibly present, in {languages}, specific before general, with no two \
                 saying the same thing.",
                list(12),
                false,
            ),
            field(
                "Text in the image",
                "Captions, signs, inscriptions and stamps, as written, one per line; empty when \
                 there is none.",
                FieldKind::Text,
                false,
            ),
            field(
                "People",
                "People named in the image's own text.",
                list(20),
                false,
            ),
            field(
                "Places",
                "Places named in the image's own text.",
                list(20),
                false,
            ),
            field(
                "Organisations",
                "Organisations named in the image's own text.",
                list(20),
                false,
            ),
        ],
    }
}

/// An interview read for a researcher: a summary, its themes and the passages worth quoting,
/// each backed by quotations Kalamu finds in the transcript word for word before they are kept
/// (`FieldKind::Cited`), keywords, and named entities for the project dictionary. Each theme says
/// whether it comes from the researcher's own guide or emerged from the interview, and the guide's
/// themes the interview does not take up are listed apart (`no_dictionary: true`), never padded
/// with weak quotations.
pub(super) fn interview() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Summary",
                "Who speaks and what the interview covers, following the instructions above.",
                FieldKind::Text,
                false,
            ),
            field(
                "Themes",
                "The subjects the interlocutor(s) come back to or develop, the most important \
                 first, each backed by one to three quotations.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Name",
                            "The theme in a few words, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Description",
                            "What is said about it, in one or two sentences, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Origin",
                            "Where the theme comes from: the researcher's own guide, listed in \
                             the request, or the interview itself. Without a guide, always the \
                             interview.",
                            choice(&[THEME_FROM_GUIDE, THEME_FROM_INTERVIEW]),
                            false,
                        ),
                    ],
                    max: None,
                    answer: false,
                },
                false,
            ),
            field_no_dict(
                "Guide themes not found",
                "The themes of the researcher's guide that the interview does not take up, as \
                 the guide words them. Empty when the request lists no guide.",
                FieldKind::List { max: None },
                false,
            ),
            field("Keywords", KEYWORDS, list(12), false),
            field(
                "People",
                "People named in the transcript, spelled as written.",
                list(30),
                false,
            ),
            field(
                "Places",
                "Places named in the transcript, spelled as written.",
                list(20),
                false,
            ),
            field(
                "Organisations",
                "Associations, parties, administrations, companies and religious bodies named in \
                 the transcript, spelled as written.",
                list(20),
                false,
            ),
            field(
                "Quotations",
                "The passages most worth quoting, the most telling first, preferring the \
                 interlocutors' words.",
                FieldKind::Cited {
                    fields: vec![field(
                        "Why it matters",
                        "In one sentence, in {languages}.",
                        FieldKind::Text,
                        false,
                    )],
                    max: Some(15),
                    answer: false,
                },
                false,
            ),
        ],
    }
}

/// Emic / vernacular terms, code-switching moments, and metaphors/proverbs in an interview.
pub(super) fn interview_emic() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Summary",
                "Languages used, registers and notable terminological features, in {languages}.",
                FieldKind::Text,
                false,
            ),
            field(
                "Local terms and idioms",
                "Emic categories, vernacular expressions, titles or culturally specific terms kept \
                 untranslated or glossed in the transcript.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Term",
                            "The term or phrase exactly as written in the transcript.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Language",
                            "The language or register, if stated or evident.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Use and nuance",
                            "How the speaker uses the term in this context, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                    max: None,
                    answer: false,
                },
                false,
            ),
            field(
                "Code-switching moments",
                "Passages where a speaker shifts language or register.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Languages",
                            "The languages switched between (e.g. Hausa to French).",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "What prompts the switch",
                            "What triggers or is accomplished by the switch, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                    max: Some(12),
                    answer: false,
                },
                false,
            ),
            field(
                "Metaphors and proverbs",
                "Figurative expressions, proverbs or recurring images used by speakers.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Expression",
                            "The metaphor, proverb or image, named briefly in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Meaning in context",
                            "What point the speaker makes with it here, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                    max: Some(10),
                    answer: false,
                },
                false,
            ),
        ],
    }
}

/// Interactional and reflexive audit of an interview: tensions, framing, and unexplored leads.
pub(super) fn interview_interactional() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Interactional summary",
                "How the conversation unfolded, rapport, shifts in tone or footing, in {languages}.",
                FieldKind::Text,
                false,
            ),
            field(
                "Tensions, hesitations and pushback",
                "Moments where an interlocutor deflects, qualifies, contradicts or laughs at a \
                 sensitive point.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Moment",
                            "Short label for the moment, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Kind",
                            "What kind of interactional moment this is.",
                            choice(&[
                                "Hesitation or evasion",
                                "Pushback or reframing",
                                "Contradiction",
                                "Laughter or emotional shift",
                                "Topic shift",
                            ]),
                            false,
                        ),
                        field(
                            "Observation",
                            "What happens in the turn sequence, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                    max: Some(15),
                    answer: false,
                },
                false,
            ),
            field(
                "Interviewer framing and reflexivity",
                "Questions, interruptions or framings by the interviewer that visibly shape \
                 the reply.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Question or intervention",
                            "Short label in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Effect on the exchange",
                            "How it guides, narrows or provokes the response, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                    max: Some(10),
                    answer: false,
                },
                false,
            ),
            field(
                "Silences and unexplored leads",
                "Allusions, third-party hints or topics mentioned in passing without follow-up.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Lead",
                            "The allusion or topic in a few words, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "What was left unsaid or unprobed",
                            "What remained implicit or unasked, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                    max: Some(10),
                    answer: false,
                },
                false,
            ),
        ],
    }
}

/// Life history and oral-history trajectory: chronology, turning points, and social ties.
pub(super) fn interview_life_history() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Biographical summary",
                "Who recounts their life and the main trajectory covered, in {languages}.",
                FieldKind::Text,
                false,
            ),
            field(
                "Chronology and turning points",
                "Dated or periodised events, migrations, apprenticeships or milestones in order.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Period or date",
                            "Year, decade or period as the speaker states it.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Event or turning point",
                            "What happened, in a few words, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Place",
                            "Place named in connection with this event, or empty.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Significance",
                            "Why this moment mattered in the narrator's trajectory, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                    max: None,
                    answer: false,
                },
                false,
            ),
            field(
                "Social ties and networks",
                "Named mentors, kin, patrons, peers or institutions that shaped the narrator's path.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Person or group",
                            "Name or role as spoken in the transcript.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Relationship",
                            "Kinship, apprenticeship, patronage, friendship or rivalry, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Context",
                            "What the transcript says about this tie, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                    max: None,
                    answer: false,
                },
                false,
            ),
            field(
                "People",
                "People named in the transcript, spelled as written.",
                list(30),
                false,
            ),
            field(
                "Places",
                "Places named in the transcript, spelled as written.",
                list(20),
                false,
            ),
            field(
                "Organisations",
                "Organisations and institutions named in the transcript, spelled as written.",
                list(20),
                false,
            ),
        ],
    }
}

/// Focus group / multi-speaker discussion: consensus, disagreement, dynamics, and themes.
pub(super) fn interview_focus_group() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Discussion summary",
                "Participants present and the overall arc of the discussion, in {languages}.",
                FieldKind::Text,
                false,
            ),
            field(
                "Points of consensus",
                "Subjects on which speakers explicitly agree or build together.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Subject",
                            "The point of consensus in a few words, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Shared view",
                            "What participants agree on and who voices it, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                    max: None,
                    answer: false,
                },
                false,
            ),
            field(
                "Points of disagreement",
                "Subjects on which speakers diverge, qualify or contest one another.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Subject",
                            "The point of divergence in a few words, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Positions and speakers",
                            "The contrasting views and which speakers hold them, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                    max: None,
                    answer: false,
                },
                false,
            ),
            field(
                "Group dynamics",
                "Speaking dominance, marginal voices, shifts in stance or alliances.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Observation",
                            "What happens in the group interaction, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Kind",
                            "The kind of group dynamic observed.",
                            choice(&[
                                "Dominant voice",
                                "Quiet or marginalised voice",
                                "Shift in position",
                                "Interruption or alliance",
                            ]),
                            false,
                        ),
                    ],
                    max: Some(12),
                    answer: false,
                },
                false,
            ),
            field(
                "Themes",
                "The subjects the participants develop, each backed by one to three quotations.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Name",
                            "The theme in a few words, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Description",
                            "What the group says about it, in one or two sentences, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Origin",
                            "Where the theme comes from: the researcher's own guide, listed in \
                             the request, or the interview itself. Without a guide, always the \
                             interview.",
                            choice(&[THEME_FROM_GUIDE, THEME_FROM_INTERVIEW]),
                            false,
                        ),
                    ],
                    max: None,
                    answer: false,
                },
                false,
            ),
            field_no_dict(
                "Guide themes not found",
                "The themes of the researcher's guide that the discussion does not take up, as \
                 the guide words them. Empty when the request lists no guide.",
                FieldKind::List { max: None },
                false,
            ),
        ],
    }
}

/// Review a transcript (often after pseudonymisation) for remaining indirect/contextual identifiers.
pub(super) fn quasi_identifiers() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Overview",
                "Summary of re-identification risks remaining in this text, in {languages}.",
                FieldKind::Text,
                false,
            ),
            field(
                "Indirect identifiers",
                "Passages containing missed names, kinship/role clues, small places, exact dates \
                 or distinctive events that could identify someone.",
                FieldKind::Cited {
                    fields: vec![
                        field(
                            "Identifier",
                            "Short label for the identifying detail, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Kind",
                            "Category of identifying detail.",
                            choice(&[
                                "Direct name missed",
                                "Kinship or role",
                                "Place or institution",
                                "Date or rare event",
                                "Other",
                            ]),
                            false,
                        ),
                        field(
                            "Why it could identify someone",
                            "Brief explanation of the re-identification risk, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                    max: None,
                    answer: false,
                },
                false,
            ),
        ],
    }
}

/// Answers with the passages that show them, at most `max`.
fn answers(max: u32, fields: Vec<Field>) -> FieldKind {
    FieldKind::Cited {
        fields,
        max: Some(max),
        answer: true,
    }
}

/// What a publication argues, rests on, finds and admits (#670): few questions, each answer with
/// the passages that show it, and for a source or a finding whose it is, so that a method only
/// discussed or a finding reported from someone else is seen to be so beside its passage.
pub(super) fn literature_evidence() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Type",
                "What kind of publication this is.",
                choice(&PUBLICATIONS),
                false,
            ),
            field(
                "Central argument",
                "The argument the authors themselves defend, not one they report or answer; none \
                 when the text states none.",
                answers(
                    1,
                    vec![field(
                        "Argument",
                        "What the authors argue, in one or two sentences, in {languages}.",
                        FieldKind::Text,
                        false,
                    )],
                ),
                false,
            ),
            field(
                "Sources and data",
                "What the publication rests on, one answer per kind of material; one it only \
                 discusses when it matters to the argument, marked so.",
                answers(
                    8,
                    vec![
                        field(
                            "Source",
                            "The material, with whom or what, where, when and how much, as far as \
                             the text says, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Kind",
                            "What kind of material it is.",
                            choice(&[
                                "Interviews",
                                "Fieldwork or observation",
                                "Archives",
                                "Press or media",
                                "Survey or statistics",
                                "Published works",
                                "Other",
                            ]),
                            false,
                        ),
                        field(
                            "Role",
                            "Whether the authors worked from it for this publication, or only \
                             speak of it.",
                            choice(&["Used by the authors", "Only discussed"]),
                            false,
                        ),
                    ],
                ),
                false,
            ),
            field(
                "Findings",
                "What the publication shows, or reports others to have shown, the most important \
                 first; not its questions, aims or hypotheses.",
                answers(
                    8,
                    vec![
                        field(
                            "Finding",
                            "The finding, in one or two sentences, in {languages}.",
                            FieldKind::Text,
                            false,
                        ),
                        field(
                            "Whose",
                            "Whether the authors found it themselves, or report it from someone \
                             else's work.",
                            choice(&["The authors' own", "Reported from others"]),
                            false,
                        ),
                        field(
                            "Reported from",
                            "For a finding reported from others, the author and the year as the \
                             text gives them; empty otherwise.",
                            FieldKind::Text,
                            false,
                        ),
                    ],
                ),
                false,
            ),
            field(
                "Limitations",
                "The limits the authors acknowledge in their own work; none when they state none.",
                answers(
                    5,
                    vec![field(
                        "Limitation",
                        "The limit, in one or two sentences, in {languages}.",
                        FieldKind::Text,
                        false,
                    )],
                ),
                false,
            ),
        ],
    }
}

/// One document read against the researcher's question (#51): whether it speaks of it, why, and
/// the passages that show it, each found word for word in the text before it is kept
/// (`FieldKind::Cited`). A document with nothing on the question has no passage.
pub(super) fn screening() -> AnalysisSchema {
    AnalysisSchema {
        fields: vec![
            field(
                "Relevance",
                "Whether the document speaks of the researcher's question, following the \
                 instructions above.",
                choice(&["Relevant", "Partly relevant", "Not relevant", "Unsure"]),
                false,
            ),
            field(
                "Reason",
                "Why, in one or two sentences, in {languages}.",
                FieldKind::Text,
                false,
            ),
            field(
                "Passages",
                "The passages that speak of the question, the most telling first; none when the \
                 document does not speak of it.",
                FieldKind::Cited {
                    fields: vec![],
                    max: Some(3),
                    answer: false,
                },
                false,
            ),
        ],
    }
}
