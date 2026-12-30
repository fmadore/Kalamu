---
title: Transcribe recordings and videos
nav: Transcribe
lede: Who speaks, when, and what they say, from a recording, a video file or a YouTube link.
description: Transcribe interviews and video files with speakers and timestamps, online or offline, spell names right, and read YouTube videos with sound and picture.
---

[Français](fr/transcribe.md)

## Recordings and video files

**Transcribe audio** takes the recordings and video files on your computer (MP3, M4A, WAV, MP4,
MOV, WebM, MKV, AVI, MPEG) and returns the text with speakers and timestamps. It skips silence and
music. The work is done online, or on your own computer with **Whisper**, **Cohere Transcribe 2**,
**GigaAM** or, for the languages of West Africa, **Omnilingual ASR**; download **Speaker labelling** as
well and all four can tell the speakers apart.
[Working offline](offline.md#languages-of-the-speech-models) says which languages each one knows. Search in
New job for one the chosen model does not know, and the models that do are named.

In the review, the player follows the text: choose a line to hear it. Under **Speakers**, below the
transcript, give each speaker their real name once, for the whole recording.

![A transcript with speakers and timestamps beside the audio player](../store/screenshots/windows/en/06-transcript.png)
*A transcript: speakers, timestamps, and the recording to listen to while you check.*

Three online models are made only for speech:

| Model | Speakers | Timestamps | Billed by |
| --- | --- | --- | --- |
| **Gemini Transcribe 1** (Google) | Yes | Yes | The tokens it reads and writes |
| **Voxtral** (Mistral) | Yes | Yes | The minute |
| **GPT Transcribe** (OpenAI) | No | No, so no subtitles | The minute |

They take no prompt, since a plain transcript needs none. When you leave the language for them to
detect, Gemini Transcribe 1 and Voxtral say which one they heard. When you choose a language for
Gemini Transcribe 1, Kalamu sends all its regional variants, for example European and Canadian
French.

Gemini's general models, such as Gemini Helium, transcribe too, and follow a [prompt](prompts.md)
that you can read and change: **Interview or recording, transcribed** writes down what is said word
for word, in the languages spoken.

## Names and words to spell

A model spells a name it has never seen the way it sounds. With Whisper, Gemini Transcribe 1, GPT
Transcribe or Voxtral, New job offers **Names and words to spell**: people, places and terms as you
write them, one on each line, or **Add the names in this project's dictionary**. They are hints. The
model writes a name only when it hears it.

Whisper reads your list on your computer. The others receive it with the recording: Gemini
Transcribe 1 up to 1,000 terms, Voxtral the first 6,000 characters or so, GPT Transcribe with each
part of the recording.

## Long recordings

A long recording is cut at pauses, sent in parts, and joined again into one transcript. New job
counts the parts before you start (*Cut at pauses into 4 pieces of about 12 min*).

- Parts last up to 20 minutes, or less where a model needs it: 12 minutes with Gemini Transcribe 1,
  which labels speakers in no more than 15 and can leave minutes out of a longer part.
- **Speakers' labels may differ from one part to the next.** The person called *Speaker 1* at the
  start may be *Speaker 2* later on. Giving real names in the review settles it.

Kalamu tells you when an answer looks wrong. If a model was asked for speakers and returned none,
returned no text, or gave times that do not fit the recording, the review says so above the
transcript, which is left as the model wrote it. An answer caught repeating itself is refused and
asked for again.

It also says where a transcript has no words for a minute or more, with any model. The recording may
be silent there, or the model may have left out what is said: press the line before, and listen.

## Correct a transcript

Press **Correct** and change the words. Each line keeps its times and its speaker, so the subtitles, the
tables and a translation all follow your text.

- **A sentence the model missed** goes where it is said, on a line of its own. Begin it with the
  speaker’s name and a colon.
- **To cut a line in two**, leave an empty line inside it.
- **Listen again to a long passage you typed anew.** Its times are shared out evenly over your words, so
  they are close rather than exact.
- **When little is left of what the model wrote in a part**, nothing says when your words are heard. The
  review tells you so above the text, and that part cannot be written as subtitles. Choose **Undo**, or
  begin each paragraph with its time, counted from the start of the part, as in `[00:01:30]`.

## Import a transcript you already have

A subtitle file (SRT or WebVTT) from Live Translation, an archive or a colleague already holds a
transcript with its times. Kalamu takes it as it is: correct it, translate it, analyse it and quote it
without transcribing the recording again. No model reads the file, nothing is sent and it costs nothing.

1. Choose **Import a transcript…**, in **New job** under **Transcribe audio**, or in a project under
   **Add**. You can also drop the files on the window.
2. Check what Kalamu found: the first and last subtitles, who speaks, and anything odd. Under
   **Speakers**, untick a name that is not one.
3. If you have the recording, choose **Pair with a recording…**. One with the same name in the same
   folder is found for you. It stays where it is and is not sent.
4. Choose **Import the transcript**.

The transcript is then a finished job. On its page, **Use this text in a new job** translates, corrects or
analyses it. Only the text is sent, never the recording, and you see the cost first.

- **Keep one paragraph for each subtitle when you correct**, with an empty line between them: that is how
  each keeps its times. If you join or split some, the review says that their times are lost. Choose
  **Undo**, or put the paragraphs back.
- **You can pair the recording later**, on the job's page. Until then, the review has no player. Kalamu
  warns you when a recording is too short or too long for the transcript, and never moves the times to make
  them fit.
- **A file with a damaged subtitle is left out.** The window gives its number and its line: put it right in
  a text editor, then add the file again.
- **Italics, colours, places on the screen and comments are not kept.** The window says so when a file has
  some. Your own file is never changed: exported beside it as SRT, the transcript is called
  `interview.kalamu.srt`.

## In another language

There are three ways to get a transcript in a language other than the one spoken:

- **Transcribe, check, then translate.** This is the safest, because you correct the transcript
  first. Choose **Use this text in a new job**, then **Translate it**. The translation keeps the
  speakers and the times line by line, so it can be written as subtitles too.
- **In one go, online.** With one of Gemini's general models, the prompt **Interview or recording,
  translated into English** gives everything said in English, with speakers and timestamps. For
  another language, duplicate the prompt and change the language it names.
- **In one go, on your computer.** With Whisper Large v3, Small or Base, tick **Write it in
  English**.

In the last two, the words spoken are not written down: check the translation by listening.

## YouTube videos

**Read a YouTube video** takes the links of public videos and reads them with Gemini, sound and
picture. Under the links, **What to ask of the video** offers five choices:

- **Transcript**: what is said, with timestamps and speakers, as for a recording.
- **Transcript with visual notes**: the transcript, with timed notes of what is seen (text on
  screen, slides, a change of scene, a document shown), each on a line of its own that begins
  with `[Visual: …]`. Subtitle files (SRT and VTT) leave the notes out; the other formats keep
  them.
- **Visual description**: what the video shows, scene by scene, with timestamps, the text on
  screen and the people, places and organisations named. Useful when the picture is the source:
  footage with little speech, a ceremony, a demonstration.
- **Summary**: what is said and shown, its main parts with timestamps, so each point can be
  checked against the video.
- **Closed questions**: a saved question set of [Quick decision](quick-decision.md), asked with
  Gemini Decision 2, which answers with probabilities and not with free text.

The description and the summary are analyses: their answers come in fields, reviewed and exported
as any analysis is. Each choice starts from a ready-made prompt that you can change like any other.
Whatever you ask, the sidebar and **All jobs** list the job as **Read a YouTube video**, with a
camera.

Whatever you ask for, Google reads the video itself from its link, in one call. Nothing is
downloaded to your computer, and the video is billed by its length. Reading YouTube links is a
preview feature of Gemini, and it suits videos up to about two hours. A summary made from a
transcript, in a workflow of two steps, costs less but sees only the words.

In the review, the video plays from YouTube beside its transcript. On macOS and Linux, where
YouTube's player does not play inside Kalamu, **Open on YouTube** opens it in your browser, and a
click on a line opens it at that moment.
