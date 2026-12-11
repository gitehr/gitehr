// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Engine tests. The ignored tests need a downloaded model: s/test-voice
//! downloads one into `GITEHR_VOICE_TEST_MODELS` and runs them, as CI does.

use std::path::{Path, PathBuf};
use voice_engine::{Options, Transcriber, audio, install, models};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn pinned_version(text: &str, prefix: &str) -> Option<String> {
    text.lines().find_map(|line| {
        line.trim().strip_prefix(prefix).map(|rest| {
            rest.trim_matches(|c| c == '"' || c == '=' || c == ' ')
                .to_owned()
        })
    })
}

/// The Cargo pin, the engine's reported version and the archive that
/// s/fetch-sherpa-onnx verifies must all name the same release, or the
/// build would link a native library the checksum was not checked for.
#[test]
fn sherpa_onnx_versions_agree() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let script = std::fs::read_to_string(root.join("../s/fetch-sherpa-onnx")).unwrap();

    let cargo = pinned_version(&manifest, "sherpa-onnx =").expect("sherpa-onnx pin in Cargo.toml");
    let fetched = pinned_version(&script, "version=").expect("version in s/fetch-sherpa-onnx");

    assert_eq!(cargo, voice_engine::SHERPA_ONNX_VERSION);
    assert_eq!(fetched, voice_engine::SHERPA_ONNX_VERSION);
}

#[test]
fn fixture_is_16khz_mono_speech_length() {
    let audio = audio::read_wav(&fixture("clinic-dictation.wav")).unwrap();
    assert_eq!(audio.sample_rate, 16_000);
    assert!((7.0..8.0).contains(&audio.duration_seconds()));
}

fn test_models() -> PathBuf {
    PathBuf::from(
        std::env::var_os("GITEHR_VOICE_TEST_MODELS")
            .expect("set GITEHR_VOICE_TEST_MODELS to a models directory (s/test-voice does this)"),
    )
}

#[test]
#[ignore = "needs a downloaded model; run s/test-voice"]
fn moonshine_transcribes_the_dictation_fixture() {
    let root = test_models();
    let spec = models::get("moonshine-tiny-en").unwrap();
    assert!(
        install::is_installed(&root, spec),
        "moonshine-tiny-en is not installed in {}",
        root.display()
    );

    let transcriber = Transcriber::load(spec, &root, &Options::default()).unwrap();
    let transcript = transcriber
        .transcribe(&audio::read_wav(&fixture("clinic-dictation.wav")).unwrap())
        .unwrap();

    let text = transcript.text.to_lowercase();
    for phrase in ["chest pain", "milligrams", "two weeks"] {
        assert!(
            text.contains(phrase),
            "expected '{phrase}' in: {}",
            transcript.text
        );
    }
    assert_eq!(transcript.model, "moonshine-tiny-en");
    assert!(!transcript.words.is_empty());
}

#[test]
#[ignore = "needs a downloaded model; run s/test-voice"]
fn resamples_audio_recorded_at_another_rate() {
    let root = test_models();
    let spec = models::get("moonshine-tiny-en").unwrap();
    let original = audio::read_wav(&fixture("clinic-dictation.wav")).unwrap();
    // Upsample 16 kHz to 48 kHz by repeating each sample three times.
    let upsampled = audio::Audio {
        samples: original.samples.iter().flat_map(|s| [*s; 3]).collect(),
        sample_rate: 48_000,
    };

    let transcriber = Transcriber::load(spec, &root, &Options::default()).unwrap();
    let transcript = transcriber.transcribe(&upsampled).unwrap();

    assert!(
        transcript.text.to_lowercase().contains("two weeks"),
        "{}",
        transcript.text
    );
    assert!((transcript.duration_seconds - original.duration_seconds()).abs() < 0.01);
}

#[test]
#[ignore = "needs a downloaded model; run s/test-voice"]
fn refuses_empty_and_overlong_recordings() {
    let root = test_models();
    let spec = models::get("moonshine-tiny-en").unwrap();
    let transcriber = Transcriber::load(spec, &root, &Options::default()).unwrap();

    let empty = audio::Audio {
        samples: vec![],
        sample_rate: 16_000,
    };
    assert!(
        transcriber
            .transcribe(&empty)
            .unwrap_err()
            .to_string()
            .contains("empty")
    );

    let long = audio::Audio {
        samples: vec![0.0; 16_000 * 601],
        sample_rate: 16_000,
    };
    let err = transcriber.transcribe(&long).unwrap_err().to_string();
    assert!(err.contains("limit is 600 seconds"), "{err}");
}

#[test]
fn loading_a_model_that_is_not_installed_names_it() {
    let tmp = tempfile::tempdir().unwrap();
    let spec = models::get("moonshine-tiny-en").unwrap();

    let err = Transcriber::load(spec, tmp.path(), &Options::default())
        .err()
        .expect("load should fail")
        .to_string();

    assert!(err.contains("moonshine-tiny-en is not installed"), "{err}");
}
