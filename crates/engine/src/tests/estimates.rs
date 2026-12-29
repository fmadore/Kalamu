//! What a job is estimated to cost before it is sent.

use super::*;

/// The estimates the 1.10.0 test pass found far too low. Screening ten corrected texts with
/// Gemini 4 Hydrogen was estimated at about $0.018 and billed $0.20: each document is answered
/// in a call of its own, with the instructions and the model's thinking, and its text is
/// counted as text, not as pages. A newspaper's pages (the newspaper prompt) were estimated at
/// a third of what they were billed: their text and thinking are counted as a dense page's.
#[test]
fn screening_is_priced_document_by_document_and_newspaper_pages_as_dense() {
    let f = fixture();
    let hydrogen = |preset: &str| SetupRequest {
        question_set: None,
        provider: ProviderId::new("gemini"),
        model: "gemini-4-hydrogen".into(),
        preset_id: Some(preset.into()),
        label: None,
        options: Default::default(),
        merge: None,
    };
    let text = |name: &str, chars: usize| {
        let path = f.dir.path().join(name);
        std::fs::write(&path, "word ".repeat(chars / 5)).unwrap_or_else(|_| panic!("write"));
        kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"))
    };
    let mut issues: Vec<SourceFile> = (1..=9)
        .map(|n| text(&format!("issue-{n}.txt"), 28_800))
        .collect();
    issues.push(text("letter.txt", 1_500));
    let screening = f.engine.estimate(&EstimateRequest {
        task: Task::Analysis,
        sources: issues.clone(),
        setups: vec![hydrogen("analysis.screening")],
        sample_pages: None,
        sample_spread: false,
    });
    let usd = screening.total_usd.unwrap_or_default();
    assert!((0.17..0.26).contains(&usd), "screening: ${usd:.3}");
    // One document of them costs about a tenth: each is priced alone, not the set as one.
    let one = f
        .engine
        .estimate(&EstimateRequest {
            task: Task::Analysis,
            sources: issues[..1].to_vec(),
            setups: vec![hydrogen("analysis.screening")],
            sample_pages: None,
            sample_spread: false,
        })
        .total_usd
        .unwrap_or_default();
    assert!(one > usd / 11.0 && one < usd / 8.0, "{one} against {usd}");

    // 36 pages read with the newspaper prompt, billed $1.21; with the printed page's, far less.
    let pdf = f.pdf("nebraskan.pdf", 36);
    let pages = |preset: &str| {
        f.engine
            .estimate(&EstimateRequest {
                task: Task::TextExtraction,
                sources: vec![pdf.clone()],
                setups: vec![hydrogen(preset)],
                sample_pages: None,
                sample_spread: false,
            })
            .total_usd
            .unwrap_or_default()
    };
    let newspaper = pages("text_extraction.newspaper");
    assert!(
        (1.1..1.6).contains(&newspaper),
        "newspaper: ${newspaper:.2}"
    );
    assert!(pages("text_extraction.printed") < newspaper / 1.5);
}

/// The 1.10.0-rc2 test pass read a one-page newspaper whose text layer holds about 1,940 words
/// with the printed-document prompt, and Gemini 4 Hydrogen was billed twice the estimate: pages
/// whose text layer is small print are now priced as dense pages whatever the prompt, as the
/// newspaper prompt's are; a PDF of ordinary print, or one added before Kalamu counted them,
/// keeps the prompt's pricing.
#[test]
fn pages_whose_text_layer_is_small_print_are_priced_as_dense_whatever_the_prompt() {
    let f = fixture();
    let hydrogen = |preset: &str| SetupRequest {
        question_set: None,
        provider: ProviderId::new("gemini"),
        model: "gemini-4-hydrogen".into(),
        preset_id: Some(preset.into()),
        label: None,
        options: Default::default(),
        merge: None,
    };
    let mut issue = f.pdf("issue.pdf", 4);
    assert_eq!(issue.dense_pages, Some(0), "a scan without text");
    let price = |source: &SourceFile, preset: &str, sample_pages: Option<u32>| {
        f.engine
            .estimate(&EstimateRequest {
                task: Task::TextExtraction,
                sources: vec![source.clone()],
                setups: vec![hydrogen(preset)],
                sample_pages,
                sample_spread: false,
            })
            .total_usd
            .unwrap_or_default()
    };
    let ordinary = price(&issue, "text_extraction.printed", None);
    issue.dense_pages = Some(4);
    let dense = price(&issue, "text_extraction.printed", None);
    let newspaper = price(&issue, "text_extraction.newspaper", None);
    assert!(dense > 1.5 * ordinary, "{dense} against {ordinary}");
    // As the newspaper prompt's pages, but for the length of the instructions.
    assert!(
        (dense / newspaper - 1.0).abs() < 0.05,
        "{dense} against {newspaper}"
    );
    // Half its pages small print: half of them priced so; a sample of two pages, one of them.
    issue.dense_pages = Some(2);
    let half = price(&issue, "text_extraction.printed", None);
    assert!((half - (ordinary + dense) / 2.0).abs() < 1e-9, "{half}");
    let sample = price(&issue, "text_extraction.printed", Some(2));
    assert!((sample - half / 2.0).abs() < 1e-9, "{sample}");
    // Not counted (a PDF added before 1.10): the prompt's pricing.
    issue.dense_pages = None;
    assert_eq!(price(&issue, "text_extraction.printed", None), ordinary);
}

/// The interview analysis of the 1.10.0-rc2 test pass (Gemini 4 Hydrogen, a transcript of
/// 1,568 bytes) was billed $0.024 against $0.013 estimated: its themes and quotations, entries
/// that describe and quote the text, make a longer answer, now counted. A screening's passages,
/// quotations alone, are not.
#[test]
fn an_interview_analysis_is_priced_with_its_longer_answer() {
    let f = fixture();
    let path = f.dir.path().join("interview-two-speakers.txt");
    std::fs::write(
        &path,
        "[00:00:00] Mariam Kaboré: Bonjour et merci de me recevoir. ".repeat(26),
    )
    .unwrap_or_else(|_| panic!("write"));
    let source = kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"));
    assert!((1_500..1_700).contains(&source.size_bytes));
    let estimate = |preset: &str| {
        f.engine
            .estimate(&EstimateRequest {
                task: Task::Analysis,
                sources: vec![source.clone()],
                setups: vec![SetupRequest {
                    question_set: None,
                    provider: ProviderId::new("gemini"),
                    model: "gemini-4-hydrogen".into(),
                    preset_id: Some(preset.into()),
                    label: None,
                    options: Default::default(),
                    merge: None,
                }],
                sample_pages: None,
                sample_spread: false,
            })
            .total_usd
            .unwrap_or_default()
    };
    let interview = estimate("analysis.interview");
    // 3,082 tokens read and 2,521 written at $1.50 and $7.50 a million.
    let billed = (3_082.0 * 1.5 + 2_521.0 * 7.5) / 1_000_000.0;
    assert!(
        (0.8 * billed..=1.3 * billed).contains(&interview),
        "interview: ${interview:.4} against ${billed:.4}"
    );
    // The screening prompt's passages add nothing to its answer.
    let catalog = f.engine.catalog();
    let model = catalog
        .model(&ProviderId::new("gemini"), "gemini-4-hydrogen")
        .unwrap_or_else(|| panic!("no Hydrogen"));
    let instructions = f
        .engine
        .with_prompts(|p| p.get("analysis.screening"))
        .map(|p| p.instructions.len())
        .unwrap_or_else(|e| panic!("{e}"));
    let plain = catalog.estimate(
        model,
        Task::Analysis,
        &kalamu_catalog::Workload {
            text_chars: source.size_bytes,
            documents: 1,
            prompt_chars: instructions,
            ..Default::default()
        },
    );
    assert_eq!(Some(estimate("analysis.screening")), plain.usd);
}

/// The weekly live check, which runs without FFmpeg, estimated a 20-second recording at $0 on
/// every provider and billed up to $0.0057: a length FFmpeg did not read counted as none. A
/// WAV file's header now gives its length, and a recording whose length is still unknown has no
/// price, so New job shows the cost as unknown rather than as nothing, and a limit on spending
/// is never passed by a recording priced at $0.
#[test]
fn a_recording_whose_length_is_unknown_has_no_price_never_nothing() {
    let f = fixture();
    let price = |sources: &[SourceFile]| {
        f.engine
            .estimate(&EstimateRequest {
                task: Task::AudioTranscription,
                sources: sources.to_vec(),
                setups: vec![SetupRequest {
                    question_set: None,
                    provider: ProviderId::new("gemini"),
                    model: "gemini-4-hydrogen".into(),
                    preset_id: None,
                    label: None,
                    options: Default::default(),
                    merge: None,
                }],
                sample_pages: None,
                sample_spread: false,
            })
            .total_usd
    };
    // Twenty seconds of silence in a WAV file, read with no FFmpeg.
    let wav = f.dir.path().join("interview.wav");
    let samples: u32 = 16_000 * 2 * 20;
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"RIFF    WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&[1, 0, 1, 0]);
    bytes.extend_from_slice(&16_000u32.to_le_bytes());
    bytes.extend_from_slice(&32_000u32.to_le_bytes());
    bytes.extend_from_slice(&[2, 0, 16, 0]);
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&samples.to_le_bytes());
    bytes.resize(bytes.len() + samples as usize, 0);
    std::fs::write(&wav, bytes).unwrap_or_else(|_| panic!("write"));
    let read = kalamu_media::inspect(&wav, None).unwrap_or_else(|_| panic!("inspect"));
    assert_eq!(read.duration_ms, Some(20_000));
    let usd = price(std::slice::from_ref(&read)).unwrap_or_default();
    assert!(usd > 0.0, "a WAV file read without FFmpeg: ${usd}");

    // An MP3 file says its length only to FFmpeg.
    let mp3 = f.dir.path().join("interview.mp3");
    std::fs::write(&mp3, b"ID3       not a real recording").unwrap_or_else(|_| panic!("write"));
    let unread = kalamu_media::inspect(&mp3, None).unwrap_or_else(|_| panic!("inspect"));
    assert_eq!(unread.duration_ms, None);
    assert_eq!(
        price(std::slice::from_ref(&unread)),
        None,
        "unknown, not $0"
    );
    // Nor priced as part of a job with a recording whose length is known.
    assert_eq!(price(&[read, unread]), None);
}

/// A photograph is a picture of its own in an analysis too, which OpenAI counts for more than a
/// PDF's page: ten of them were estimated as ten pages of a PDF, a sixth under what they cost.
#[test]
fn photographs_in_an_analysis_are_priced_as_pictures() {
    let f = fixture();
    let pdf = f.pdf("letters.pdf", 10);
    let photographs = SourceFile {
        kind: InputKind::Image,
        ..pdf.clone()
    };
    let estimate = |preset: &str, source: &SourceFile| {
        f.engine
            .estimate(&EstimateRequest {
                task: Task::Analysis,
                sources: vec![source.clone()],
                setups: vec![SetupRequest {
                    question_set: None,
                    provider: ProviderId::new("openai"),
                    model: "gpt-6.2-sol".into(),
                    preset_id: Some(preset.into()),
                    label: None,
                    options: Default::default(),
                    merge: None,
                }],
                sample_pages: None,
                sample_spread: false,
            })
            .total_usd
            .unwrap_or_default()
    };
    // Ten pictures of 3,000 tokens for ten pages of 1,100, at $2 a million.
    for preset in ["analysis.summary_research", "analysis.register"] {
        let more = estimate(preset, &photographs) - estimate(preset, &pdf);
        assert!((more - 0.038).abs() < 1e-9, "{preset}: ${more:.4}");
    }
}

/// A Word file is compressed and holds its pictures: its size says nothing of its text. It was
/// the size that was priced, so that a letter with a photograph in it cost a book, and a long
/// text without one a fraction of itself; a text saved in UTF-16 was priced twice.
#[test]
fn a_word_file_is_priced_by_its_text_whatever_the_size_of_its_file() {
    let f = fixture();
    let text = "Le Hajj de 1957, raconté par un pèlerin de Ségou.\n".repeat(2_000);
    let price = |name: &str, bytes: &[u8], task: Task| {
        let path = f.dir.path().join(name);
        std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("{e}"));
        let source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
        let ask = || {
            f.engine
                .estimate(&EstimateRequest {
                    task,
                    sources: vec![source.clone()],
                    setups: vec![SetupRequest {
                        question_set: None,
                        provider: ProviderId::new("gemini"),
                        model: "gemini-4-hydrogen".into(),
                        preset_id: None,
                        label: None,
                        options: Default::default(),
                        merge: None,
                    }],
                    sample_pages: None,
                    sample_spread: false,
                })
                .total_usd
                .unwrap_or_else(|| panic!("{name} has no price"))
        };
        let price = ask();
        // Read once: the next setting changed in New job does not wait for the file.
        std::fs::remove_file(&path).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(ask(), price, "{name}, its file gone");
        price
    };
    let word = kalamu_media::sample_docx(&text, "Triaud, p. 23.");
    let with_picture = kalamu_media::with_picture(word.clone(), 5_000_000);
    let libreoffice = kalamu_media::sample_odt(&text, "Triaud, p. 23.");
    let utf_16: Vec<u8> = [0xff, 0xfe]
        .into_iter()
        .chain(text.encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    let (text_size, word_size) = (text.len(), word.len());
    assert!(
        word_size * 2 < text_size && text_size * 20 < with_picture.len(),
        "{text_size}, {word_size}"
    );
    for task in [Task::Analysis, Task::TextCorrection, Task::Translation] {
        let plain = price("text.txt", text.as_bytes(), task);
        for (name, bytes) in [
            ("word.docx", &word),
            ("with-a-picture.docx", &with_picture),
            ("libreoffice.odt", &libreoffice),
            ("utf-16.txt", &utf_16),
        ] {
            let price = price(name, bytes, task);
            assert!(
                (price / plain - 1.0).abs() < 0.02,
                "{task:?}, {name}: ${price:.4} against ${plain:.4}"
            );
        }
    }
}
