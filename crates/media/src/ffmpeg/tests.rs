#![allow(clippy::unwrap_used)]

use super::*;

#[test]
fn reads_length_and_streams_and_ignores_cover_art() {
    let json = br#"{"streams":[{"codec_type":"audio"},{"codec_type":"video","disposition":{"attached_pic":1}}],
        "format":{"duration":"3725.480000"}}"#;
    let probe = parse_probe(json).unwrap();
    assert_eq!(probe.duration_ms, 3_725_480);
    assert!(probe.has_audio);
    assert!(!probe.has_video);
}

#[test]
fn reads_the_version_from_its_first_line() {
    let output = "ffmpeg version n7.1-12-g1234abc Copyright (c) 2000-2025 the FFmpeg developers\n\
                  built with clang version 19.1.0\n";
    assert_eq!(parse_version(output).as_deref(), Some("n7.1-12-g1234abc"));
    assert_eq!(parse_version("something else\n"), None);
}

#[test]
fn reads_silences_and_loudness_from_the_log() {
    let log = "[silencedetect @ 0x1] silence_start: 12.5\n\
               [silencedetect @ 0x1] silence_end: 14.25 | silence_duration: 1.75\n\
               [silencedetect @ 0x1] silence_start: -0.01\n\
               [silencedetect @ 0x1] silence_end: 0.8 | silence_duration: 0.81\n\
               [Parsed_volumedetect_1 @ 0x2] mean_volume: -27.4 dB\n\
               [Parsed_volumedetect_1 @ 0x2] max_volume: -3.1 dB\n";
    let analysis = parse_analysis(log);
    assert_eq!(analysis.silences, [(12_500, 14_250), (0, 800)]);
    assert_eq!(analysis.mean_db, Some(-27.4));
    assert_eq!(analysis.max_db, Some(-3.1));
}

#[test]
fn picks_compressed_formats_the_provider_takes() {
    let with_opus = Ffmpeg {
        ffmpeg: PathBuf::new(),
        ffprobe: PathBuf::new(),
        opus: true,
        video_frames: false,
    };
    let without = Ffmpeg {
        opus: false,
        ..with_opus.clone()
    };
    let openai = ["audio/webm", "audio/mpeg", "audio/mp4", "audio/wav"];
    assert_eq!(with_opus.choose(&openai), Some(AudioFormat::WebmOpus));
    assert_eq!(without.choose(&openai), Some(AudioFormat::Wav));
    let gemini = ["audio/flac", "audio/ogg", "audio/mpeg"];
    assert_eq!(with_opus.choose(&gemini), Some(AudioFormat::OggOpus));
    assert_eq!(without.choose(&gemini), Some(AudioFormat::Flac));
    assert_eq!(
        without.choose(&[kalamu_core::PCM_16K_MONO]),
        Some(AudioFormat::Pcm16k)
    );
    assert_eq!(with_opus.choose(&["audio/mpeg"]), None);
}

#[test]
fn pictures_written_one_after_the_other_are_told_apart() {
    let one = [0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 0xFF, 0x00, 3, 0xFF, 0xD9];
    // An end marker's bytes inside a segment, not followed by a start: not an end.
    let two = [0xFF, 0xD8, 0xFF, 0xD9, 7, 7, 0xFF, 0xD9];
    let stream = [&one[..], &two[..]].concat();
    assert_eq!(split_jpegs(&stream), [one.to_vec(), two.to_vec()]);
    assert_eq!(split_jpegs(&one), [one.to_vec()]);
    assert!(split_jpegs(&[]).is_empty());
    assert!(split_jpegs(b"no picture").is_empty());
    // A picture cut short is dropped, those before it kept.
    let cut = [&one[..], &two[..5]].concat();
    assert_eq!(split_jpegs(&cut), [one.to_vec()]);
}

/// With a real FFmpeg that can sample video (on PATH in development; skipped where there
/// is none, as with the bundled audio-only build): frames come back as pictures of the
/// size asked, and nothing is written beside the video or in the temporary folder.
#[test]
fn frames_of_a_real_video_come_through_the_pipe_and_leave_nothing_on_disk() {
    let Some(ffmpeg) = Ffmpeg::locate(&[]).filter(Ffmpeg::supports_video_frames) else {
        eprintln!("no FFmpeg that samples video found; skipped");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let video = dir.path().join("test.avi");
    let made = quiet(Command::new(&ffmpeg.ffmpeg).args([
        "-hide_banner",
        "-v",
        "error",
        "-f",
        "lavfi",
        "-i",
        "testsrc=duration=4:size=320x240:rate=5",
        "-c:v",
        "mjpeg",
    ]))
    .arg(&video)
    .status();
    if !made.is_ok_and(|status| status.success()) {
        eprintln!("this FFmpeg cannot make the test video; skipped");
        return;
    }
    let frames = ffmpeg
        .extract_video_frames(&video, 0, 4000, 3, 160, &StopSignal::default())
        .unwrap();
    assert_eq!(frames.len(), 3);
    for frame in &frames {
        let picture = image::load_from_memory(frame).unwrap();
        assert_eq!((picture.width(), picture.height()), (160, 120));
    }
    let left: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(left, ["test.avi"]);
}

/// With a real FFmpeg (on PATH in development; skipped where there is none): a recording
/// with a pause in the middle is measured, its pause found, and pieces written in every
/// format.
#[test]
fn probes_analyses_and_converts_a_real_recording() {
    let Some(ffmpeg) = Ffmpeg::locate(&[]) else {
        eprintln!("no FFmpeg found; skipped");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let wav = dir.path().join("pause.wav");
    let tone = "aevalsrc='if(between(t,3,5),0,0.5*sin(2*PI*440*t))':s=44100:d=8";
    let made = quiet(Command::new(&ffmpeg.ffmpeg).args([
        "-hide_banner",
        "-v",
        "error",
        "-f",
        "lavfi",
        "-i",
        tone,
        "-ac",
        "2",
    ]))
    .arg(&wav)
    .status()
    .unwrap();
    assert!(made.success());

    let probe = ffmpeg.probe(&wav).unwrap();
    assert!((7_900..=8_100).contains(&probe.duration_ms), "{probe:?}");
    assert!(probe.has_audio && !probe.has_video);

    let analysis = ffmpeg.analyse(&wav).unwrap();
    assert!(
        analysis
            .silences
            .iter()
            .any(|(s, e)| (2_900..3_200).contains(s) && (4_800..5_100).contains(e)),
        "{analysis:?}"
    );

    let pcm = ffmpeg
        .extract(&wav, 1_000, Some(3_000), AudioFormat::Pcm16k, false)
        .unwrap();
    assert_eq!(
        pcm.len(),
        2 * 16_000 * 2,
        "two seconds of 16 kHz mono samples"
    );
    for format in [AudioFormat::Flac, AudioFormat::Wav] {
        assert!(
            !ffmpeg
                .extract(&wav, 0, None, format, true)
                .unwrap()
                .is_empty()
        );
    }
    if ffmpeg.opus {
        let ogg = ffmpeg
            .extract(&wav, 0, Some(8_000), AudioFormat::OggOpus, false)
            .unwrap();
        assert!(ogg.starts_with(b"OggS"));
    }
}

/// A recording written as it was made, as a browser's is, states no length in its header. Kalamu
/// asked FFmpeg for a stretch of ninety million years, which it refuses, so the recording could
/// not be converted (#581). Its length is measured, and its last piece runs to its end.
#[test]
fn a_recording_that_states_no_length_is_measured_and_converted_to_its_end() {
    let Some(ffmpeg) = Ffmpeg::locate(&[]) else {
        eprintln!("no FFmpeg found; skipped");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("live.flac");
    // Written to a pipe, FFmpeg cannot go back to say how long it was.
    let made = quiet(Command::new(&ffmpeg.ffmpeg).args([
        "-hide_banner",
        "-v",
        "error",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=440:duration=7",
        "-f",
        "flac",
        "pipe:1",
    ]))
    .output()
    .unwrap();
    std::fs::write(&path, made.stdout).unwrap();
    assert_eq!(ffmpeg.stated(&path).unwrap().duration_ms, 0);

    let mut source = crate::inspect(&path, Some(&ffmpeg)).unwrap();
    let measured = source.duration_ms.unwrap();
    assert!((6_800..=7_100).contains(&measured), "{measured}");

    // Converted whole, whether its length is known or was not when an earlier version added it.
    source.even_out_volume = true;
    for duration_ms in [Some(measured), None] {
        source.duration_ms = duration_ms;
        let audio = crate::AudioSource::open(&source, Some(&ffmpeg)).unwrap();
        let pieces = audio.pieces(crate::audio::DEFAULT_PIECE_MS);
        assert_eq!(pieces.len(), 1);
        let sent = audio
            .prepare(&pieces[0], &[AudioFormat::Pcm16k.mime()], "live", None)
            .unwrap();
        let seconds = sent.bytes.len() as f32 / (2.0 * 16_000.0);
        assert!(
            (6.95..=7.1).contains(&seconds),
            "{duration_ms:?}: {seconds}"
        );
    }
}

#[test]
fn how_far_a_run_came_is_read_from_its_last_report() {
    let log = "out_time_us=1500000\nout_time_ms=1500000\nprogress=continue\n\
               out_time_us=7000500\nout_time_ms=7000500\nprogress=end\n";
    assert_eq!(reached(log), Some(7_000));
    assert_eq!(reached("out_time_us=N/A\nprogress=end\n"), None);
}

#[test]
fn an_error_is_read_past_the_progress_reports() {
    let log = b"[in#0 @ 0x1] Error opening input: No such file or directory\n\
                out_time_us=0\nspeed=N/A\nprogress=end\n";
    assert_eq!(
        last_line(log),
        "[in#0 @ 0x1] Error opening input: No such file or directory"
    );
    assert!(!is_progress(
        "size=N/A time=00:00:02.99 bitrate=N/A speed= 317x"
    ));
}

/// With a real FFmpeg: a run asked to stop ends as stopped, not as failed, and writes
/// nothing.
#[test]
fn a_stopped_run_is_not_a_failure() {
    let Some(ffmpeg) = Ffmpeg::locate(&[]) else {
        eprintln!("no FFmpeg found; skipped");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let wav = dir.path().join("tone.wav");
    let mut command = Command::new(&ffmpeg.ffmpeg);
    command
        .args(["-hide_banner", "-v", "error", "-f", "lavfi", "-i"])
        .arg("sine=d=600")
        .arg(&wav);
    assert!(quiet(&mut command).status().unwrap().success());
    let stop = StopSignal::default();
    stop.stop();
    assert!(matches!(
        ffmpeg.analyse_with_stop(&wav, &stop),
        Err(MediaError::Stopped)
    ));
    assert!(matches!(
        ffmpeg.extract_with_stop(&wav, 0, Some(600_000), AudioFormat::Wav, false, &stop),
        Err(MediaError::Stopped)
    ));
    // Unstopped, the progress reports are not taken for the log.
    let analysis = ffmpeg.analyse(&wav).unwrap();
    assert!(analysis.mean_db.is_some(), "{analysis:?}");
}

#[test]
fn times_are_written_as_seconds_with_milliseconds() {
    assert_eq!(seconds(1_234_567), "1234.567");
    assert_eq!(seconds(5), "0.005");
}
