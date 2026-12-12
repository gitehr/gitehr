// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! On-device speech-to-text for clinical dictation.
//!
//! A leaf crate with no GitEHR dependency: a registry of pinned models
//! ([`models`]), verified installation from model archives ([`install`]), WAV
//! loading ([`audio`]) and transcription ([`Transcriber`]), built on the
//! sherpa-onnx runtime. Audio stays in memory; nothing is sent anywhere.
//!
//! ```no_run
//! # fn main() -> anyhow::Result<()> {
//! use std::path::Path;
//! use voice_engine::{Options, Transcriber, audio, models};
//!
//! let root = Path::new("/path/to/models");
//! let spec = models::get(models::DEFAULT_MODEL).unwrap();
//! let transcriber = Transcriber::load(spec, root, &Options::default())?;
//! let transcript = transcriber.transcribe(&audio::read_wav(Path::new("note.wav"))?)?;
//! println!("{}", transcript.text);
//! # Ok(())
//! # }
//! ```

pub mod audio;
#[cfg(feature = "microphone")]
pub mod capture;
pub mod install;
pub mod models;
mod transcribe;

pub use transcribe::{
    LOW_CONFIDENCE, MAX_DURATION_SECONDS, MODEL_SAMPLE_RATE, Options, Transcriber, Transcript,
    Word, group_words,
};

/// The sherpa-onnx release this crate is built against.
pub const SHERPA_ONNX_VERSION: &str = "2.0.4";
