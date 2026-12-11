// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The registry of speech-recognition models the engine can run.
//!
//! Every model is pinned to one upstream archive by URL, size and SHA-256, so
//! an install is reproducible and a tampered or truncated download is
//! rejected. Weights are never bundled with GitEHR; they are downloaded on
//! request into the user's data directory.

use serde::Serialize;

/// How the engine drives a model's files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Architecture {
    /// NVIDIA NeMo token-and-duration transducer (Parakeet TDT):
    /// `encoder`, `decoder` and `joiner` networks.
    NemoTransducer,
    /// Moonshine v2: an `encoder` and a merged `decoder`.
    MoonshineV2,
}

/// The role a file plays in a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum FileRole {
    Encoder,
    Decoder,
    Joiner,
    Tokens,
}

/// One file the engine needs from a model archive.
#[derive(Debug, Clone, Serialize)]
pub struct ModelFile {
    pub role: FileRole,
    /// File name inside the archive's top-level directory.
    pub name: &'static str,
    /// SHA-256 of the extracted file, for an explicit integrity check.
    pub sha256: &'static str,
}

/// A pinned, downloadable model.
#[derive(Debug, Clone, Serialize)]
pub struct ModelSpec {
    /// Stable identifier used on the command line and in transcripts.
    pub id: &'static str,
    pub name: &'static str,
    pub languages: &'static str,
    /// SPDX licence identifier of the model weights.
    pub licence: &'static str,
    /// Attribution to show wherever the model is used.
    pub attribution: &'static str,
    pub architecture: Architecture,
    pub archive_url: &'static str,
    pub archive_sha256: &'static str,
    pub archive_bytes: u64,
    /// The archive's top-level directory.
    pub archive_root: &'static str,
    /// The files to install; everything else in the archive is skipped.
    pub files: &'static [ModelFile],
}

impl ModelSpec {
    /// The file with `role`, if the model has one.
    pub fn file(&self, role: FileRole) -> Option<&'static str> {
        self.files.iter().find(|f| f.role == role).map(|f| f.name)
    }
}

/// The model used when none is chosen.
pub const DEFAULT_MODEL: &str = "parakeet-tdt-0.6b-v3";

const MODELS: &[ModelSpec] = &[
    ModelSpec {
        id: "parakeet-tdt-0.6b-v3",
        name: "NVIDIA Parakeet TDT 0.6B v3 (int8)",
        languages: "25 European languages, detected automatically",
        licence: "CC-BY-4.0",
        attribution: "Parakeet TDT 0.6B v3 by NVIDIA, CC-BY-4.0; ONNX export by the sherpa-onnx project",
        architecture: Architecture::NemoTransducer,
        archive_url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8.tar.bz2",
        archive_sha256: "1495e91b59d7fc53ddca91f3431758ec99f8fa253fdb0e1e851be0f72b14b0f9",
        archive_bytes: 487_211_443,
        archive_root: "sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8",
        files: &[
            ModelFile {
                role: FileRole::Encoder,
                name: "encoder.int8.onnx",
                sha256: "1afbe69c1ffdabee94755f42e4daf1d93549131a3da11356bda84fcef0f2c479",
            },
            ModelFile {
                role: FileRole::Decoder,
                name: "decoder.int8.onnx",
                sha256: "0222a86147299d4dee90edf95b6d13827edb42ad8b7c9cf0b2582f030937c0b5",
            },
            ModelFile {
                role: FileRole::Joiner,
                name: "joiner.int8.onnx",
                sha256: "cbd02f3696e9944970111fb439d9c3fd365a80374565f13f2b9c7007d253fc98",
            },
            ModelFile {
                role: FileRole::Tokens,
                name: "tokens.txt",
                sha256: "d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d",
            },
        ],
    },
    ModelSpec {
        id: "moonshine-tiny-en",
        name: "Moonshine Tiny, English (quantised)",
        languages: "English",
        licence: "MIT",
        attribution: "Moonshine by Moonshine AI, MIT; ONNX export by the sherpa-onnx project",
        architecture: Architecture::MoonshineV2,
        archive_url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-moonshine-tiny-en-quantized-2026-02-27.tar.bz2",
        archive_sha256: "9ec31b342d8fa3240c3b81b8f82e1cf7e3ac467c93ca5a999b741d5887164f8d",
        archive_bytes: 29_858_559,
        archive_root: "sherpa-onnx-moonshine-tiny-en-quantized-2026-02-27",
        files: &[
            ModelFile {
                role: FileRole::Encoder,
                name: "encoder_model.ort",
                sha256: "94e90a4654fc45cdfedb77c4c08e1739f48862998e58fada384b25118134f221",
            },
            ModelFile {
                role: FileRole::Decoder,
                name: "decoder_model_merged.ort",
                sha256: "cf524c4862d36e9e5ab032eddc73637efd822d70e868ac575cf1a46e1e4708a0",
            },
            ModelFile {
                role: FileRole::Tokens,
                name: "tokens.txt",
                sha256: "2870d843e14c1e187bf1913a521562a63b53933814bd7f2145120468f494a049",
            },
        ],
    },
];

/// Every registered model, default first.
pub fn all() -> &'static [ModelSpec] {
    MODELS
}

/// The model with this id.
pub fn get(id: &str) -> Option<&'static ModelSpec> {
    MODELS.iter().find(|m| m.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn default_model_is_registered_and_listed_first() {
        assert!(get(DEFAULT_MODEL).is_some());
        assert_eq!(all()[0].id, DEFAULT_MODEL);
    }

    #[test]
    fn every_model_is_pinned_and_complete() {
        let mut ids = HashSet::new();
        for m in all() {
            assert!(ids.insert(m.id), "duplicate model id {}", m.id);
            assert!(
                m.id.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.'),
                "{}: ids are lower-case slugs",
                m.id
            );
            assert_eq!(
                m.archive_sha256.len(),
                64,
                "{}: SHA-256 is 64 hex digits",
                m.id
            );
            assert!(
                m.archive_sha256
                    .chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
                "{}: SHA-256 is lower-case hex",
                m.id
            );
            assert!(
                m.archive_url
                    .starts_with("https://github.com/k2-fsa/sherpa-onnx/releases/download/"),
                "{}: archives come from sherpa-onnx releases over HTTPS",
                m.id
            );
            assert!(
                m.archive_url
                    .ends_with(&format!("/{}.tar.bz2", m.archive_root)),
                "{}: archive root matches the archive name",
                m.id
            );
            assert!(m.archive_bytes > 0);
            assert!(!m.licence.is_empty() && !m.attribution.is_empty());
            assert!(
                m.file(FileRole::Encoder).is_some(),
                "{}: needs an encoder",
                m.id
            );
            assert!(
                m.file(FileRole::Decoder).is_some(),
                "{}: needs a decoder",
                m.id
            );
            assert!(m.file(FileRole::Tokens).is_some(), "{}: needs tokens", m.id);
            assert_eq!(
                m.file(FileRole::Joiner).is_some(),
                m.architecture == Architecture::NemoTransducer,
                "{}: only transducers have a joiner",
                m.id
            );
            for f in m.files {
                assert_eq!(f.sha256.len(), 64, "{}: {} needs a SHA-256", m.id, f.name);
                assert!(f.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
                assert!(
                    !f.name.contains('/') && !f.name.contains('\\') && !f.name.starts_with('.'),
                    "{}: file names are plain names",
                    m.id
                );
            }
        }
    }
}
