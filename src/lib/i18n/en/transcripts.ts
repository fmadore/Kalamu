// The English interface: transcripts imported from subtitle files (SRT, WebVTT), and the
// recordings they were made of. Assembled with the other parts in `index.ts`.

const subtitles = (n: number) => (n === 1 ? '1 subtitle' : `${n} subtitles`);
/** What is true of one subtitle, or of several. */
const of = (one: string, many: string) => (n: number) => `${subtitles(n)} ${n === 1 ? one : many}`;

export const transcripts = {
	/** In New job and in a project: what opens the dialog. */
	open: 'Import a transcript…',
	openHint:
		'A subtitle file (SRT, WebVTT) that holds a transcript with its times. No model reads it and nothing is sent.',
	title: 'Import transcripts',
	lede: 'A subtitle file (SRT or WebVTT) becomes a finished job, to correct, translate, analyse and export like any other. No model reads it, nothing is sent, and your file is not changed.',
	choose: 'Choose subtitle files…',
	more: 'Add files…',
	drop: 'Or drop them on this window.',
	/** While files are dragged over the window. */
	dropHere: 'Drop here to import them',
	noneFound: 'None of these files is a subtitle file (SRT or WebVTT).',
	looking: 'Reading the files…',
	takeOut: (file: string) => `Take out ${file}`,
	formats: { srt: 'SRT', vtt: 'WebVTT' },
	/** Under a file's name: its subtitles, and when the first begins and the last ends. */
	holds: (cues: number, from: string, to: string) => `${subtitles(cues)}, from ${from} to ${to}`,
	first: 'The first subtitles',
	last: 'The last',

	speakers: 'Speakers',
	/** Those the file itself marks as speakers. */
	voices: (names: string) => `Named by the file: ${names}.`,
	/** A name and how many subtitles it opens. */
	name: (name: string, n: number) => `${name} (${n})`,
	namesHint:
		'Names written before the words. Untick one that is not a speaker: it stays among the words.',

	recording: 'Recording',
	noRecording:
		'None. With one, each line can be heard as you check it. It stays where it is, is not sent, and can be paired later.',
	beside: 'Found beside the file.',
	/** One found there and not paired, before what makes it doubtful. */
	liesBeside: (recording: string) => `${recording} lies beside the file.`,
	pair: 'Pair with a recording…',
	pairThis: 'Pair with it all the same',
	pairOther: 'Choose another…',
	unpair: 'Take away',
	pairFor: (file: string) => `Pair ${file} with a recording…`,
	pairOtherFor: (file: string) => `Choose another recording for ${file}…`,
	unpairFor: (recording: string, file: string) => `Take ${recording} away from ${file}`,
	paired: (recording: string) => `Paired with ${recording}.`,
	unpaired: 'The recording is no longer paired. Its file is untouched.',
	/** Why a recording may be another transcript's, and the times that say so. */
	doubts: {
		ends_before: (recording: string, subtitles: string) =>
			`It ends at ${recording}, before the last subtitle does (${subtitles}): it may be the recording of another transcript.`,
		goes_on: (recording: string, subtitles: string) =>
			`It goes on until ${recording}, long after the last subtitle (${subtitles}): it may be the recording of another transcript.`,
		unmeasured: 'Kalamu could not tell how long it is, so it was not compared with the subtitles.'
	},

	/** What the researcher is told of a file before importing it; none keeps it from being
	 * imported. */
	notes: {
		overlap: of(
			'begins before another has ended. It keeps its own times.',
			'begin before another has ended. Each keeps its own times.'
		),
		out_of_order: of(
			'begins before the one above it. The file’s order is kept.',
			'begin before the one above them. The file’s order is kept.'
		),
		no_length: of('ends when it begins.', 'end when they begin.'),
		no_words: of('has no words and is left out.', 'have no words and are left out.'),
		empty_line: of(
			'has words after an empty line. They are kept with it.',
			'have words after an empty line. They are kept with them.'
		),
		several_voices: of(
			'has several people speaking. Their names stay among the words.',
			'have several people speaking. Their names stay among the words.'
		),
		formatting: of(
			'has italics, colours or a time for each word, which are not kept.',
			'have italics, colours or a time for each word, which are not kept.'
		),
		position: of(
			'says where it stands on the screen, which is not kept.',
			'say where they stand on the screen, which is not kept.'
		),
		comments: (n: number) =>
			n === 1
				? '1 comment or line that belongs to no subtitle is not kept.'
				: `${n} comments or lines that belong to no subtitle are not kept.`,
		styles: (n: number) =>
			n === 1 ? '1 style or region is not kept.' : `${n} styles or regions are not kept.`,
		short_fraction: of(
			'has a time with one or two digits after the comma, read as tenths or hundredths of a second.',
			'have a time with one or two digits after the comma, read as tenths or hundredths of a second.'
		),
		rolling: of(
			'begins with the words the one before ended on. Those words are there twice.',
			'begin with the words the one before ended on, as in subtitles made while a recording plays. Those words are there more than once.'
		)
	},
	/** A subtitle of a note, by its number and when it begins. */
	place: (number: number, at: string) => `no. ${number} (${at})`,
	/** The first subtitles a note is about, `more` of them not named. */
	places: (named: string[], more: number) =>
		more > 0 ? `See ${named.join(', ')} and ${more} more.` : `See ${named.join(', ')}.`,

	cannot: 'This file cannot be imported',
	faults: {
		no_cues:
			'No line of it holds a subtitle’s times, written as 00:00:01,000 --> 00:00:04,000. It may be another kind of file.',
		times: 'the times cannot be read',
		ends_before: 'it ends before it begins',
		no_times: 'there are no times under its number'
	},
	/** Where a fault is. */
	faultAt: (number: number, line: number) => `Subtitle ${number}, line ${line} of the file`,
	moreFaults: (n: number) => (n === 1 ? 'And 1 more.' : `And ${n} more.`),
	mend: 'Correct the file in a text editor, then add it again.',

	languages: 'Languages spoken (optional)',
	languagesHint:
		'Noted with the transcript, and told to a model you later ask to correct a passage.',
	jobName: 'Name of the job',
	import: (n: number) => (n > 1 ? `Import ${n} transcripts` : 'Import the transcript'),
	importing: 'Importing…',
	leftOut: (n: number) =>
		n === 1
			? 'The file that cannot be read is left out.'
			: `The ${n} files that cannot be read are left out.`,
	imported: (n: number) => (n === 1 ? 'Transcript imported.' : `${n} transcripts imported.`),

	/** In New job, where subtitle files were dropped or found in a folder. */
	setAside: (n: number) =>
		n === 1
			? '1 subtitle file was not added: it already holds a transcript.'
			: `${n} subtitle files were not added: they already hold a transcript.`,
	setAsideHint:
		'Import it first. Its text can then be corrected, translated or analysed, from its page, with Use this text in a new job.',
	importThem: (n: number): string =>
		n === 1 ? 'Import the transcript…' : 'Import the transcripts…',
	/** After an import in a project: what opens the job. */
	see: 'Open it',

	/** On the job's page, over the kind of file it came from. */
	format: 'Original format',
	/** In place of a model's name, in a list and as a sentence. */
	noModel: 'no model',
	byNoModel: 'Imported from a subtitle file; no model read it.',
	export: 'Export the transcript',
	/** In a project: why a new job cannot be given its file. */
	useItsText:
		'A subtitle file holds its text already. Open the document, then choose Use this text in a new job.',

	/** In the review. */
	noneHere: 'No recording is paired with it.',
	linesHint: 'Choose a line to find its words in the text.',
	/** The words of the file, under the researcher's corrections, and what goes back to them. */
	asImported: 'As imported',
	backToImported: 'Back to the imported text',
	/** Over the text being corrected. */
	editHint:
		'Each paragraph is one subtitle and keeps its times. Leave an empty line between them, and none inside one.',
	speakersHint:
		'Give the speakers the names you want. They replace the file’s here and in every file written; your subtitle file is not changed.',
	/** After a correction, or names, kept: an imported transcript has no result files to follow. */
	saved: 'Saved.',
	namesSaved: 'Names saved.',
	/** Over a translated transcript being corrected, whose lines keep their times the same way. */
	editLinesHint:
		'Each paragraph is one line of the transcript and keeps its times. Leave an empty line between them, and none inside one.',
	/** When a correction just lost the times of a part's lines, over what the note above the text
	 * says of it: one of the three below. */
	timesJustLost: 'Saved, but the times of its lines are lost. The note above the text says why.',
	/** Imported subtitles. */
	timesLost: (paragraphs: number, subtitles: number) =>
		`This part has ${paragraphs === 1 ? '1 paragraph' : `${paragraphs} paragraphs`} for ${subtitles === 1 ? '1 subtitle' : `${subtitles} subtitles`}, so the times of its words are lost: it cannot be written as subtitles. Leave one empty line between the subtitles, and none inside one.`,
	/** A translated transcript. */
	linesLost: (paragraphs: number, lines: number) =>
		`This part has ${paragraphs === 1 ? '1 paragraph' : `${paragraphs} paragraphs`} for ${lines === 1 ? '1 line' : `${lines} lines`} of the transcript, so the times of its words are lost: it cannot be written as subtitles. Leave one empty line between the lines, and none inside one.`,
	/** A model's transcript. */
	writtenAnew:
		'Too few of the model’s words are left in this part to tell when the others are said, so its times are lost: it cannot be written as subtitles. Begin each paragraph with its time, counted from the start of the part, as in [00:01:30].'
};
