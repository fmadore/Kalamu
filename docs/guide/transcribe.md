---
title: Transcribe recordings and videos
nav: Transcribe
lede: Who speaks, when, and what they say, from a recording, a video file or a YouTube link.
description: Transcribe interviews and video files with speakers and timestamps, online or offline, spell names right, and read YouTube videos with sound and picture.
---

[Français](fr/transcribe.md)

## Transcribe audio and video

**Transcribe audio** takes recordings and video files on your computer (MP3, M4A, WAV, MP4, MOV,
WebM, MKV, AVI, MPEG) and
returns the text with speakers and timestamps. In the cloud, or offline with **Whisper**,
**Cohere Transcribe 2** or **GigaAM** (with offline **Speaker labelling** for all three), skipping silence and music.
In the review, the player follows the text: choose a line to hear it.
Speakers can be given their real names once, for the whole recording, under **Speakers** below
the transcript in its review.

With Whisper, Gemini Transcribe 1, OpenAI's GPT Transcribe or Mistral's Voxtral, New job offers
**Names and words to spell**: people, places and terms as you write them, one per line, or **Add
the names in this project's dictionary**. Whisper reads them on your computer; Gemini Transcribe
1 receives up to 1,000 terms on Google's servers as custom vocabulary, GPT Transcribe receives
them with each part of the recording on OpenAI's servers as words to listen for, and Voxtral on
Mistral's (the first 6,000 characters or so). They are hints: the model writes a name only when
it hears it. Gemini Transcribe 1, GPT Transcribe and Voxtral take no prompt (a plain
transcript needs none); GPT Transcribe and Voxtral are billed by the minute of recording, and
Gemini Transcribe 1 by the tokens it reads and writes. Left to detect the language, both Gemini
Transcribe 1 and Voxtral say which one they heard.

GPT Transcribe returns the text without timestamps: New job leaves **Timestamps** off for it and
says *This model cannot give timestamps*, and its transcripts cannot be exported as subtitles.

A long recording is sent in parts cut at pauses, joined again in one transcript: parts of up to
20 minutes, or shorter where a model takes less (12 minutes with Gemini Transcribe 1, which
labels speakers in no more than 15). Speakers' labels may differ from one part to the next. With
**Label speakers** off, Gemini Transcribe 1 is sent an hour at a time: fewer seams, at the same
price, since it is billed by what it reads and writes (pieces over 15 minutes are uploaded
temporarily through Google's Files API and deleted as soon as the answer returns). When you
choose a language for Gemini Transcribe 1, Kalamu sends all of its regional variants (for example
both European and Canadian French). If a cloud or own-server transcription returns no speakers
despite **Label speakers** being on, returns no text, or gives out-of-range timestamps, the
review view (and `kalamu-cli`) shows a warning banner while keeping the model's output intact;
answers caught in a repetition loop are rejected and retried automatically. New job counts the parts with the model
and settings chosen: in its diagram (*Cut at pauses into 3 pieces of about 60 min*) and, under a
recording of more than two hours, in the note *Long recording (…): it will be sent in 3 pieces*.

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
- **Closed questions**: ask a saved [quick decision](quick-decision.md) question set of the video
  with Gemini Decision 2 and get probabilities rather than free text.

The description and the summary are analyses: their answers come in fields, reviewed and exported
as any analysis is. Each choice starts from a ready-made prompt (*Transcript with visual notes*,
*Visual description, scene by scene*, *Video summary, with its main parts*) that you can change
like any other.

Whatever you ask for, Google reads the video itself from its link, in one call: nothing is
downloaded to your computer, and the video is billed by its length. A summary made from a
transcript, in a workflow of two steps, costs less but sees only the words. Reading YouTube links
is a preview feature of Gemini, and each video is read in one go, which suits videos up to about
two hours. In the review, the video plays from YouTube beside its transcript. On macOS and Linux, where YouTube's player does not play inside Kalamu, **Open on YouTube**
opens it in your browser, and a click on a line opens it at that moment.

![A transcript with speakers and timestamps beside the audio player](../store/screenshots/windows/en/06-transcript.png)
*A transcript: speakers, timestamps, and the recording to listen to while you check.*
