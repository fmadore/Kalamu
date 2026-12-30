//! Whisper as a provider: what it is ready for, what provenance records, and one piece's
//! transcription in its turn.

use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, LanguageChoice, LanguageCode, ProcessOutput, ProcessRequest, Provider, ProviderError,
    ProviderId, RequestSetting, SetupOptions, StoredResult, Task, Tuning,
};

use crate::diarize;
use crate::models;
use crate::speech_helper as helper;
use crate::transcription::audio::{WINDOW, to_float};
use crate::transcription::{
    SAMPLE_RATE, accepted_inputs, diarizer_ready, ensure_cpu, ensure_pcm, finished, labelled,
    may_lack_words, output, voice_detection,
};

use super::engine::{BEAM_SIZE, MAX_LINE_CHARS};
use super::graphics::Placement;
use super::prompt::initial_prompt;
use super::transcribe::{Job, Runner, Transcript, transcribe};
use super::{PROVIDER_ID, Runtime, Whisper, language, whisper_error};

/// Refuses a translation into English asked of a model that cannot write one (the turbo
/// model), before a job starts as when a piece is read.
fn can_translate(model: &str, translate: bool) -> Result<(), ProviderError> {
    if translate && !models::translates(model) {
        Err(ProviderError::Unsupported(format!(
            "{model} does not translate into English"
        )))
    } else {
        Ok(())
    }
}

#[async_trait]
impl Provider for Whisper {
    fn id(&self) -> ProviderId {
        ProviderId::new(PROVIDER_ID)
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn check_ready(&self, model: &str, _languages: &LanguageChoice) -> Result<(), ProviderError> {
        ensure_cpu()?;
        let file = models::find(model)
            .ok_or_else(|| ProviderError::Unsupported(format!("Unknown Whisper model {model}")))?;
        if self.inner.models.is_installed(file) {
            Ok(())
        } else {
            Err(ProviderError::NotInstalled(model.to_owned()))
        }
    }

    fn check_ready_with_options(
        &self,
        model: &str,
        languages: &LanguageChoice,
        options: &SetupOptions,
    ) -> Result<(), ProviderError> {
        self.check_ready(model, languages)?;
        can_translate(model, options.translate)?;
        diarizer_ready(self.inner.diarizer.as_ref(), options.diarize)
    }

    fn accepted_inputs(&self, task: Task) -> &'static [&'static str] {
        accepted_inputs(task)
    }

    fn request_settings(&self, task: Task, _model: &str, _tuning: &Tuning) -> Vec<RequestSetting> {
        if task != Task::AudioTranscription {
            return Vec::new();
        }
        vec![
            RequestSetting::new("beam_size", BEAM_SIZE),
            RequestSetting::new("no_context", true),
            RequestSetting::new("window_seconds", WINDOW / SAMPLE_RATE),
            RequestSetting::new("language_detection", "loudest_30_seconds_of_each_window"),
            RequestSetting::new("max_line_chars", MAX_LINE_CHARS),
            RequestSetting::new("split_on_word", true),
            RequestSetting::new("repetition_guard", true),
        ]
    }

    /// The fixed settings, and what is decided on this PC, so a pipeline's record leaves it out
    /// and each result's provenance says it: whether only the speech is decoded (when the
    /// voice-activity model is downloaded), and on which device.
    fn sent_settings(&self, request: &ProcessRequest<'_>, _batched: bool) -> Vec<RequestSetting> {
        let mut settings = self.request_settings(request.task, request.model, request.tuning);
        if request.task == Task::AudioTranscription {
            settings.extend(voice_detection(self.inner.models.vad_path().is_some()));
            let placement = self.inner.graphics.placement();
            settings.push(RequestSetting::new("device", placement.kind()));
            if let Placement::Vulkan(name) = &placement {
                settings.push(RequestSetting::new("device_name", name.as_str()));
            }
            if request.options.translate {
                settings.push(RequestSetting::new("translate", true));
            }
            if let Some(prompt) = initial_prompt(&request.options.vocabulary_terms()) {
                settings.push(RequestSetting::new("initial_prompt", prompt));
            }
            if request.options.diarize {
                settings.extend(diarize::provenance_settings(request.options.speakers));
            }
        }
        settings
    }

    /// A transcript made before quiet passages were heard, when its model is still there to
    /// hear them.
    fn gives_more_now(&self, earlier: &StoredResult) -> bool {
        may_lack_words(earlier)
            && self
                .check_ready(&earlier.model, &LanguageChoice::default())
                .is_ok()
    }

    async fn process(
        &self,
        key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.process_with_progress(key, request, None).await
    }

    async fn process_with_progress(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
        on_preview: Option<Arc<dyn Fn(String) + Send + Sync>>,
    ) -> Result<ProcessOutput, ProviderError> {
        ensure_pcm(&request.input.mime, "Whisper")?;
        ensure_cpu()?;
        let model = models::find(request.model).ok_or_else(|| {
            ProviderError::Unsupported(format!("Unknown Whisper model {}", request.model))
        })?;
        can_translate(model.id, request.options.translate)?;
        diarizer_ready(self.inner.diarizer.as_ref(), request.options.diarize)?;
        self.start_janitor();
        // Where `sent_settings` said, just before: the record must name the device that ran.
        let planned = self.inner.graphics.placement();
        let inner = self.inner.clone();
        let samples = to_float(&request.input.bytes);
        let diarize = request.options.diarize;
        let expected_speakers = request.options.speakers;
        let job = Job {
            language: language(request.languages),
            terms: request.options.vocabulary_terms(),
            translate: request.options.translate,
        };
        let stop = request.stop.clone();
        let transcript = tokio::task::spawn_blocking(move || {
            let transcript = {
                let _turn = inner.slot.turn();
                // A pause that came while waiting for the turn.
                if stop.is_stopped() {
                    return Err(ProviderError::Interrupted);
                }
                // Transcribed from here: a pause lets the piece finish, only a stop at once ends
                // it between windows.
                let stop = stop.in_flight();
                let placement = inner.graphics.placement();
                if placement != planned {
                    return Err(ProviderError::Transient(
                        "Whisper moved to another device; the piece is transcribed again there"
                            .into(),
                    ));
                }
                // Leased for this piece only, before taking the kept model out of the slot so
                // removing another model in Settings never blocks on this transcription.
                let lease = inner.models.lease(model)?;
                let mut current = inner.load(inner.slot.take(), &lease, &placement, &stop)?;
                let mut vad = inner.slot.vad(inner.models.vad_path());
                let result = match &mut current.engine.runtime {
                    Runtime::InProcess(context) => {
                        let mut runner = Runner::InProcess {
                            context: context.as_ref(),
                            state: context.create_state().map_err(whisper_error)?,
                        };
                        transcribe(
                            &mut runner,
                            &samples,
                            &job,
                            vad.as_mut(),
                            &stop,
                            on_preview.as_deref(),
                        )
                        .map_err(|failure| match failure {
                            helper::Failure::Stopped => ProviderError::Interrupted,
                            helper::Failure::Failed(reason) => whisper_error(reason),
                        })
                    }
                    Runtime::Helper(worker) => {
                        let mut runner = Runner::Helper(worker);
                        transcribe(
                            &mut runner,
                            &samples,
                            &job,
                            vad.as_mut(),
                            &stop,
                            on_preview.as_deref(),
                        )
                        .map_err(|failure| inner.helper_failed(&failure, &placement))
                    }
                    #[cfg(test)]
                    Runtime::Stand => Err(ProviderError::Other("no model in tests".into())),
                };
                current.last_used = Instant::now();
                // A helper that failed or was stopped mid-window is of no further use; keep
                // working helpers and in-process contexts loaded for the next piece.
                if result.is_ok() || !matches!(current.engine.runtime, Runtime::Helper(_)) {
                    inner.slot.put(current);
                }
                result?
            };
            let segments = labelled(
                inner.diarizer.as_ref(),
                diarize,
                &samples,
                transcript.segments,
                expected_speakers,
                &stop,
            )?;
            let transcript = Transcript {
                segments: finished(&segments),
                detected: transcript.detected,
            };
            Ok((transcript, samples.len()))
        })
        .await
        .map_err(|e| ProviderError::Other(format!("Whisper stopped unexpectedly: {e}")))?;
        let (transcript, sample_count) = transcript?;
        Ok(output(
            transcript.segments,
            transcript.detected.map(LanguageCode::new),
            sample_count,
            model.file.trim_end_matches(".bin").to_owned(),
        ))
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(models::MODELS
            .iter()
            .filter(|m| self.inner.models.is_installed(m))
            .map(|m| m.id.to_owned())
            .collect())
    }
}
