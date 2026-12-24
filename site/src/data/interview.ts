// The first turns of Kalamu's sample interview (samples/interview-two-speakers.wav, CC0, read by
// two synthetic voices), as a model transcribed it, the speakers named in the review: the
// stores' screenshots show the whole (docs/store/screenshots/windows/en/06-transcript.png).

export interface Turn {
	at: number;
	speaker: 0 | 1;
	text: string;
}

export const RECORDING = { file: '/audio/interview.mp3', seconds: 39 };

export const SPEAKERS = ['Mariam Kaboré', 'Adama Sawadogo'] as const;

export const TURNS: Turn[] = [
	{
		at: 0,
		speaker: 0,
		text: 'Bonjour et merci de me recevoir. Pour commencer, pouvez-vous vous présenter et me dire comment vous êtes arrivé au journal?'
	},
	{
		at: 9,
		speaker: 1,
		text: "Bonjour. Je m'appelle Adama Sawadogo. Je suis entré au journal Le Réveil en 1982 à Ouagadougou comme apprenti typographe. J'avais 17 ans."
	},
	{ at: 21, speaker: 0, text: "Comment se passait le travail à l'atelier à cette époque?" },
	{
		at: 26,
		speaker: 1,
		text: "On composait encore les titres à la main, lettre par lettre. Le texte courant passait par la linotype. Le jeudi soir, toute l'équipe restait jusqu'à minuit pour que le journal sorte le vendredi matin."
	}
];

/** How loud the recording is, in 160 equal parts of its 39 seconds (100: the loudest). */
export const LOUDNESS = [
	54, 79, 66, 86, 75, 87, 100, 80, 63, 33, 2, 2, 2, 69, 78, 74, 77, 37, 89, 77, 70, 81, 97, 83, 75,
	85, 87, 82, 94, 74, 69, 26, 2, 2, 2, 2, 2, 52, 40, 10, 2, 2, 8, 54, 66, 58, 42, 69, 51, 11, 2, 2,
	35, 39, 50, 51, 49, 56, 57, 60, 56, 54, 40, 40, 55, 58, 32, 55, 55, 32, 20, 53, 42, 31, 38, 31, 2,
	2, 2, 43, 57, 45, 29, 3, 2, 2, 2, 2, 4, 97, 71, 63, 92, 66, 77, 76, 76, 75, 52, 83, 52, 8, 2, 2,
	2, 2, 2, 39, 58, 60, 47, 38, 37, 48, 25, 54, 37, 41, 12, 2, 2, 2, 49, 49, 13, 57, 45, 60, 45, 54,
	15, 2, 2, 2, 45, 51, 34, 43, 8, 41, 25, 50, 63, 44, 49, 38, 42, 53, 54, 55, 36, 52, 50, 49, 23, 2,
	2, 2, 2, 2
];

/** One theme of the interview's analysis, as a model gave it with a researcher's guide of two
 * themes: the guide's screenshots show it (docs/guide/images/{en,fr}/interview-review.png). */
export const THEME = {
	en: {
		name: 'Printing and typesetting',
		summary:
			'Sawadogo explains that headlines were composed by hand letter by letter while body text was set using a linotype machine, with the whole team working until midnight on Thursdays for the Friday morning edition.',
		quotations: [
			{
				at: 9,
				text: 'Je suis entré au journal Le Réveil en 1982 à Ouagadougou comme apprenti typographe.'
			},
			{ at: 26, text: TURNS[3]!.text }
		]
	},
	fr: {
		name: 'L’atelier et la composition',
		summary:
			'L’interviewé décrit la composition manuelle des titres, l’utilisation de la linotype pour le texte courant et le bouclage du jeudi soir jusqu’à minuit.',
		quotations: [{ at: 26, text: TURNS[3]!.text }]
	}
} as const;

/** The second turn, cut where a name is replaced and where a detail still points to its speaker:
 * the replacements are what the dictionary's rule gives (crates/dictionary), the details are
 * marked by hand. */
export const PSEUDONYMISED: (
	string | { name: string; kind: 'person' | 'organisation' | 'place' } | { detail: string }
)[] = [
	"Bonjour. Je m'appelle ",
	{ name: 'Adama Sawadogo', kind: 'person' },
	'. Je suis entré au journal ',
	{ name: 'Le Réveil', kind: 'organisation' },
	' ',
	{ detail: 'en 1982' },
	' à ',
	{ name: 'Ouagadougou', kind: 'place' },
	' comme ',
	{ detail: 'apprenti typographe' },
	'. ',
	{ detail: "J'avais 17 ans" },
	'.'
];
