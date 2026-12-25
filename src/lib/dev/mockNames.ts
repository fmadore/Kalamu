// What the sample data calls its own things: the project, its documents, the jobs. They are
// English in both interface languages, as the tests read them; `?names=fr` says them in French,
// for the pictures of the French guide (scripts/site-pictures.mjs). Development builds only.

const french =
	typeof location !== 'undefined' && new URLSearchParams(location.search).get('names') === 'fr';

/** The words in the language the sample data speaks. */
export const say = (english: string, inFrench: string): string => (french ? inFrench : english);

/** A document of the project, and the job that read it. */
export const BULLETIN_TITLE = say('Bulletin, May 1957', 'Bulletin, mai 1957');
export const INTERVIEW_TITLE = say('Interview with the imam', 'Entretien avec l’imam');
export const WORKFLOW_NAME = say(
	'Bulletins: text, then people and places',
	'Bulletins : le texte, puis les personnes et les lieux'
);
