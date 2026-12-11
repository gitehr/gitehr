// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Turning audio into a transcript with an installed model.

use crate::audio::{Audio, MAX_SAMPLE_RATE};
use crate::install::model_dir;
use crate::models::{Architecture, FileRole, ModelSpec};
use anyhow::{Context, Result, bail};
use serde::Serialize;
use sherpa_onnx::{
    LinearResampler, OfflineMoonshineModelConfig, OfflineRecognizer, OfflineRecognizerConfig,
    OfflineTransducerModelConfig,
};
use std::borrow::Cow;
use std::path::Path;

/// The sample rate every registered model expects.
pub const MODEL_SAMPLE_RATE: u32 = 16_000;

/// The longest recording one call transcribes. Dictation clips are far
/// shorter; longer recordings need voice-activity segmentation, which comes
/// with ambient transcription (R97), rather than one very large decode.
pub const MAX_DURATION_SECONDS: f32 = 600.0;

/// Words below this confidence are flagged for the author to check.
pub const LOW_CONFIDENCE: f32 = 0.6;

/// A transcript of one recording. It is source material for the author to
/// review, never clinical content in its own right.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Transcript {
    /// Id of the model that produced it.
    pub model: String,
    pub text: String,
    pub duration_seconds: f32,
    /// The words, with timing and confidence where the model provides them.
    pub words: Vec<Word>,
}

impl Transcript {
    /// Words the model was unsure of, in order.
    pub fn low_confidence_words(&self) -> impl Iterator<Item = &Word> {
        self.words.iter().filter(|w| w.is_low_confidence())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Word {
    pub text: String,
    /// Offset of the word's start from the start of the recording.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_seconds: Option<f32>,
    /// The lowest token probability in the word, from 0 to 1, for models
    /// that report one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,
}

impl Word {
    pub fn is_low_confidence(&self) -> bool {
        self.confidence.is_some_and(|c| c < LOW_CONFIDENCE)
    }
}

/// Recogniser settings that do not depend on the model.
#[derive(Debug, Clone)]
pub struct Options {
    pub threads: usize,
}

impl Default for Options {
    fn default() -> Self {
        let available = std::thread::available_parallelism().map_or(1, |n| n.get());
        Self {
            threads: available.clamp(1, 4),
        }
    }
}

/// A loaded model, ready to transcribe. Loading takes a second or more for
/// large models, so load once and reuse.
pub struct Transcriber {
    spec: &'static ModelSpec,
    recognizer: OfflineRecognizer,
}

impl Transcriber {
    /// Load `spec` from its directory under the models `root`.
    pub fn load(spec: &'static ModelSpec, root: &Path, options: &Options) -> Result<Self> {
        let dir = model_dir(root, spec);
        let path = |role: FileRole| -> Result<Option<String>> {
            let Some(name) = spec.file(role) else {
                return Ok(None);
            };
            let path = dir.join(name);
            if !path.is_file() {
                bail!(
                    "Model {} is not installed in {} (missing {name})",
                    spec.id,
                    root.display()
                );
            }
            let text = path
                .to_str()
                .with_context(|| format!("Model path is not valid UTF-8: {}", path.display()))?;
            Ok(Some(text.to_owned()))
        };

        let mut config = OfflineRecognizerConfig::default();
        config.feat_config.sample_rate = MODEL_SAMPLE_RATE as i32;
        match spec.architecture {
            Architecture::NemoTransducer => {
                config.model_config.transducer = OfflineTransducerModelConfig {
                    encoder: path(FileRole::Encoder)?,
                    decoder: path(FileRole::Decoder)?,
                    joiner: path(FileRole::Joiner)?,
                };
                config.model_config.model_type = Some("nemo_transducer".into());
            }
            Architecture::MoonshineV2 => {
                config.model_config.moonshine = OfflineMoonshineModelConfig {
                    encoder: path(FileRole::Encoder)?,
                    merged_decoder: path(FileRole::Decoder)?,
                    ..Default::default()
                };
            }
        }
        config.model_config.tokens = path(FileRole::Tokens)?;
        if !(1..=32).contains(&options.threads) {
            bail!("The thread count must be between 1 and 32");
        }
        config.model_config.num_threads = options.threads as i32;
        config.model_config.provider = Some("cpu".into());
        config.model_config.debug = false;

        let recognizer = OfflineRecognizer::create(&config)
            .with_context(|| format!("Failed to load model {} from {}", spec.id, dir.display()))?;
        Ok(Self { spec, recognizer })
    }

    pub fn model(&self) -> &'static ModelSpec {
        self.spec
    }

    /// Transcribe a recording.
    pub fn transcribe(&self, audio: &Audio) -> Result<Transcript> {
        let duration = audio.duration_seconds();
        if audio.samples.is_empty() {
            bail!("The recording is empty");
        }
        if !(1..=MAX_SAMPLE_RATE).contains(&audio.sample_rate) {
            bail!("Unsupported recording sample rate: {}", audio.sample_rate);
        }
        if duration > MAX_DURATION_SECONDS {
            bail!(
                "The recording is {:.0} seconds long; the limit is {:.0} seconds. \
                 Split longer recordings into parts.",
                duration,
                MAX_DURATION_SECONDS
            );
        }
        if audio
            .samples
            .iter()
            .any(|sample| !(-1.0..=1.0).contains(sample))
        {
            bail!("Invalid recording sample: expected a finite number between -1 and 1");
        }

        let samples: Cow<'_, [f32]> = if audio.sample_rate == MODEL_SAMPLE_RATE {
            Cow::Borrowed(&audio.samples)
        } else {
            Cow::Owned(
                LinearResampler::create(audio.sample_rate as i32, MODEL_SAMPLE_RATE as i32)
                    .context("Failed to create a resampler")?
                    .resample(&audio.samples, true),
            )
        };
        if samples.is_empty() {
            bail!("The recording is too short to transcribe");
        }

        let stream = self.recognizer.create_stream();
        stream.accept_waveform(MODEL_SAMPLE_RATE as i32, &samples);
        self.recognizer.decode(&stream);
        let result = stream
            .get_result()
            .context("The recogniser returned no result")?;

        let words = group_words(
            &result.tokens,
            result.timestamps.as_deref(),
            &result.ys_log_probs,
        );
        Ok(Transcript {
            model: self.spec.id.to_owned(),
            text: result.text.trim().to_owned(),
            duration_seconds: duration,
            words,
        })
    }
}

/// Group sub-word tokens into words. A token that starts with a space (or the
/// SentencePiece marker `▁`) starts a new word. A word's start is its first
/// token's timestamp and its confidence is its least confident token, so one
/// doubtful syllable flags the whole word. Timestamps and log probabilities
/// are used only when there is one per token.
pub fn group_words(tokens: &[String], timestamps: Option<&[f32]>, log_probs: &[f32]) -> Vec<Word> {
    let timestamps = timestamps.filter(|t| t.len() == tokens.len());
    let log_probs = (log_probs.len() == tokens.len()).then_some(log_probs);

    let mut words: Vec<Word> = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        let starts_word = token.starts_with(' ') || token.starts_with('▁');
        let piece = token.trim_start_matches([' ', '▁']);
        let probability = log_probs
            .map(|p| p[i].exp())
            .filter(|p| (0.0..=1.0).contains(p));

        match words.last_mut() {
            Some(word) if !starts_word => {
                word.text.push_str(piece);
                word.confidence = word.confidence.zip(probability).map(|(c, p)| c.min(p));
            }
            // A bare boundary token opens an empty word that the following
            // tokens fill in.
            _ => words.push(Word {
                text: piece.to_owned(),
                start_seconds: timestamps
                    .map(|t| t[i])
                    .filter(|t| t.is_finite() && *t >= 0.0),
                confidence: probability,
            }),
        }
    }
    words.retain(|w| !w.text.trim().is_empty());
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(t: &[&str]) -> Vec<String> {
        t.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn groups_tokens_into_words_with_start_and_weakest_confidence() {
        let t = tokens(&[" No", " chest", " p", "ain", "."]);
        let ts = [0.0, 0.4, 0.8, 0.9, 1.1];
        let lp = [0.0f32, -0.1, -0.05, -1.0, 0.0];

        let words = group_words(&t, Some(&ts), &lp);

        let text: Vec<_> = words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(text, ["No", "chest", "pain."]);
        assert_eq!(words[2].start_seconds, Some(0.8));
        let pain = words[2].confidence.unwrap();
        assert!(
            (pain - (-1.0f32).exp()).abs() < 1e-6,
            "weakest token wins: {pain}"
        );
        assert!(words[2].is_low_confidence());
        assert!(!words[0].is_low_confidence());
    }

    #[test]
    fn handles_sentencepiece_markers_and_a_leading_continuation() {
        let words = group_words(&tokens(&["ram", "▁ip", "ril", "▁five"]), None, &[]);

        let text: Vec<_> = words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(text, ["ram", "ipril", "five"]);
        assert!(
            words
                .iter()
                .all(|w| w.start_seconds.is_none() && w.confidence.is_none())
        );
    }

    #[test]
    fn ignores_timing_and_confidence_that_do_not_line_up_with_tokens() {
        let words = group_words(&tokens(&[" a", " b"]), Some(&[0.0]), &[-0.1]);

        assert_eq!(words.len(), 2);
        assert!(
            words
                .iter()
                .all(|w| w.start_seconds.is_none() && w.confidence.is_none())
        );
    }

    #[test]
    fn a_bare_boundary_token_opens_the_next_word() {
        let words = group_words(&tokens(&[" ", "five", " mg"]), Some(&[0.0, 0.1, 0.5]), &[]);

        let text: Vec<_> = words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(text, ["five", "mg"]);
        assert_eq!(words[0].start_seconds, Some(0.0));
    }

    #[test]
    fn options_default_to_a_bounded_thread_count() {
        let threads = Options::default().threads;
        assert!((1..=4).contains(&threads));
    }
}
