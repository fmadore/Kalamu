import type { Case } from '../../components/Choose.astro';
import { chapter } from '../../paths.ts';

const guide = (slug: string, anchor?: string) => chapter(slug, 'en', anchor);

export const interviews = {
	heading: 'Research interviews, from the recording to the themes',
	lede: 'Kalamu transcribes a recording with its speakers and times, lets you hear any line again while you correct it, then proposes themes and quotes only what was said. When an interview is confidential, all of this can happen on your own computer.',

	recording: {
		heading: 'Every line plays the moment it was said',
		lede: 'This is the start of the sample interview that comes with Kalamu, in French, read by two synthetic voices. Choose a line to hear it.',
		play: 'Play the recording',
		pause: 'Pause',
		from: (time: string) => `Play from ${time}`,
		points: [
			[
				'Who speaks',
				'The voices are told apart. Name each of them once, and the whole transcript follows.'
			],
			[
				'Names to expect',
				'List the people, places and terms you know will come up. They are hints: a model writes a name only when it hears it.'
			],
			['Long recordings', 'Cut at pauses, read in parts, and joined again into one transcript.'],
			[
				'Sound and video',
				`MP3, M4A, WAV, MP4, MOV and more. Or the link of a public <a href="${guide('transcribe')}">YouTube video</a>.`
			],
			[
				'Already transcribed',
				`A subtitle file (SRT or WebVTT) can be <a href="${guide('transcribe', 'import-a-transcript-you-already-have')}">imported</a> with its times, with no model and at no cost.`
			],
			['Into English', 'The same transcript, translated as it is heard, when you ask for it.'],
			['Files', 'Word and text to read, SRT and WebVTT to subtitle, tables to count.']
		]
	},

	analysis: {
		heading: 'Themes, with the words they rest on',
		lede: 'Say what your research is about, and give your own themes or your interview guide if you have one. The model proposes. Kalamu then looks for each quotation in the transcript, and leaves out any whose words are not there.',
		theme: 'What the model proposes',
		origin: ['Origin:', 'the researcher’s guide'] as [string, string],
		quotations: 'What was said',
		listen: (time: string) => `Hear it, from ${time}`,
		caption: `A theme from the same interview, as Kalamu’s analysis gave it. You can change a theme, add a quotation of your own or remove one: <a href="${guide('review', 'check-an-analysis')}">checking an analysis</a>.`,
		approaches: 'Six ways to read an interview',
		counter:
			'With any of them you can ask for a counter-reading: tensions, counter-examples and silences, set against each theme.'
	},

	pseudonyms: {
		heading: 'Names replaced in the copy you share',
		lede: 'An ethics board, an archive or a journal may ask for transcripts without names. Kalamu replaces them by rule, on your computer, and shows you every place where it did.',
		transcript: 'Your transcript',
		copy: 'The copy you share',
		table: 'The table you keep apart',
		replacements: { person: 'Person 1', organisation: 'Organisation 1', place: 'Place 1' },
		caption: `In blue, the names Kalamu replaced. In yellow, marked by hand here, what may still tell a reader who is speaking. A pseudonymised copy is not anonymous: <b>Check for indirect identifiers…</b> asks a model to look for such details. <a href="${guide('dictionary', 'pseudonyms')}">How pseudonyms work</a>.`
	},

	themes: {
		heading: 'Across all your interviews',
		screenshot:
			'The Themes screen: a table with one row per theme and one column per interview, and the themes of the guide that some interviews do not take up',
		points: [
			[
				'One table',
				'Each theme against each interview, with its quotations. An interview silent on one of your themes is listed too.'
			],
			[
				'A synthesis of a theme',
				'Written from its quotations alone, every sentence checked against the passages it cites.'
			],
			[
				'The next interview',
				'What your interviews already cover, what they leave out, and questions to take further.'
			],
			[
				'Your memos',
				'Kept beside a document, a theme or a quotation. They are not sent to any model.'
			],
			[
				'NVivo, MAXQDA, ATLAS.ti',
				`Go on coding there, from a <a href="${guide('export', 'for-nvivo-maxqda-or-atlasti')}">REFI-QDA project</a>. This export is new and has not yet been tried in each program.`
			]
		]
	},

	models: {
		heading: 'Which model to start with',
		lede: 'If your consent form says that a recording stays with you, choose from the first row. For the analysis that follows, a language model such as Gemma can also run on your computer; it is weaker than the large online ones, so check a sample first.',
		cases: [
			{
				for: 'The recording must not leave your computer',
				models: [
					['whisper-large-v3-turbo', 'Most recordings, in most languages. 574 MB.'],
					[
						'cohere-transcribe-2',
						'Fourteen languages, Arabic, French and German among them: the most accurate offline in those. 1.4 GB.'
					],
					[
						'gigaam-multilingual-v2',
						'The languages of Central Asia and the Caucasus, and Russian. 828 MB.'
					],
					[
						'omnilingual-asr-1b',
						'Mooré, Dioula, Fon, Hausa, Yoruba, Wolof and many other languages: a draft to correct, without punctuation. 1.0 GB.'
					]
				]
			},
			{
				for: 'Several speakers, long recordings',
				models: [
					[
						'voxtral-small-transcribe-3-1',
						'The one Kalamu recommends online: accurate, with speakers and times.'
					],
					['gemini-transcribe-1', 'Speakers and the time of each word, in many languages.']
				]
			},
			{
				for: 'Two languages in one conversation',
				models: [
					['gpt-transcribe', 'Good on mixed languages, but it gives no speakers and no times.']
				]
			}
		] as Case[],
		free: 'free',
		note: (date: string) =>
			`Price of one hour of recording, in US dollars, estimated as Kalamu does before a job from the prices published on ${date}. <a href="${guide('offline')}">What works offline</a>, and <a href="${guide('projects', 'keep-a-project-on-this-computer')}">how to keep a whole project on your computer</a>.`
	},

	wrong: {
		heading: 'Where to be careful',
		points: [
			[
				'Names',
				'A model writes the spelling it knows best. Give yours beforehand, and check them afterwards.'
			],
			[
				'Voices that overlap',
				'When two people speak at once, or far from the microphone, turns can go to the wrong speaker. Listen to those passages again.'
			],
			[
				'From one part to the next',
				'In a long recording read in parts, the same voice can be given another label. Check where the parts meet.'
			],
			[
				'Themes that fit too well',
				'A model finds what it is asked to find. Ask for a counter-reading, and look at the themes of yours it lists as absent.'
			]
		]
	},

	guide: 'In the guide'
};
