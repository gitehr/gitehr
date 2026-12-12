// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `gitehr-voice` command-line behaviour. Every test uses its own models
//! directory, so none touches the user's data directory or the network.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn voice(models: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_gitehr-voice"));
    cmd.env("GITEHR_VOICE_MODELS", models);
    cmd
}

fn run(cmd: &mut Command) -> Output {
    cmd.output().expect("run gitehr-voice")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../voice-engine/tests/fixtures/clinic-dictation.wav")
}

#[test]
fn lists_every_model_as_json_with_the_default_marked() {
    let tmp = tempfile::tempdir().unwrap();

    let out = run(voice(tmp.path()).args(["models", "list", "--format", "json"]));

    assert!(out.status.success(), "{}", stderr(&out));
    let listing: Vec<Value> = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(listing.len(), voice_engine::models::all().len());
    let defaults: Vec<_> = listing.iter().filter(|m| m["default"] == true).collect();
    assert_eq!(defaults.len(), 1);
    assert_eq!(defaults[0]["id"], "parakeet-tdt-0.6b-v3");
    for model in &listing {
        assert_eq!(model["installed"], false);
        assert!(model["archive_sha256"].as_str().unwrap().len() == 64);
        assert!(model["licence"].as_str().is_some_and(|l| !l.is_empty()));
    }
}

#[test]
fn text_listing_keeps_hints_off_stdout() {
    let tmp = tempfile::tempdir().unwrap();

    let out = run(voice(tmp.path()).args(["models", "list"]));

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.starts_with("ID"), "{stdout}");
    assert!(stdout.contains("moonshine-tiny-en"));
    assert!(!stdout.contains("Download a model"));
    assert!(stderr(&out).contains("gitehr voice models download"));
}

#[test]
fn refuses_an_archive_that_does_not_match_the_pin() {
    let tmp = tempfile::tempdir().unwrap();
    let models = tmp.path().join("models");
    let bogus = tmp.path().join("bogus.tar.bz2");
    std::fs::write(&bogus, b"not the model").unwrap();

    let out = run(voice(&models)
        .args(["models", "download", "moonshine-tiny-en", "--from"])
        .arg(&bogus));

    assert!(!out.status.success());
    assert!(
        stderr(&out).contains("does not match the pinned archive"),
        "{}",
        stderr(&out)
    );
    assert!(!models.join("moonshine-tiny-en").exists());
}

#[test]
fn unknown_models_list_the_valid_ids() {
    let tmp = tempfile::tempdir().unwrap();

    let out = run(voice(tmp.path()).args(["models", "download", "whisper-huge"]));

    assert!(!out.status.success());
    let err = stderr(&out);
    assert!(
        err.contains("Unknown model 'whisper-huge'") && err.contains("moonshine-tiny-en"),
        "{err}"
    );
}

#[test]
fn transcribing_without_the_model_says_how_to_get_it() {
    let tmp = tempfile::tempdir().unwrap();

    let out = run(voice(tmp.path()).arg("transcribe").arg(fixture()));

    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let err = stderr(&out);
    assert!(
        err.contains("parakeet-tdt-0.6b-v3 is not installed")
            && err.contains("gitehr voice models download parakeet-tdt-0.6b-v3"),
        "{err}"
    );
}

#[test]
fn a_file_that_is_not_wav_is_explained_before_any_model_loads() {
    let tmp = tempfile::tempdir().unwrap();
    // A stand-in install: the files exist, so the command gets as far as
    // reading the audio, which fails before the (fake) model is loaded.
    let dir = tmp.path().join("moonshine-tiny-en");
    std::fs::create_dir_all(&dir).unwrap();
    for f in [
        "encoder_model.ort",
        "decoder_model_merged.ort",
        "tokens.txt",
    ] {
        std::fs::write(dir.join(f), b"").unwrap();
    }
    let note = tmp.path().join("note.m4a");
    std::fs::write(&note, b"not audio").unwrap();

    let out = run(voice(tmp.path())
        .args(["transcribe", "--model", "moonshine-tiny-en"])
        .arg(&note));

    assert!(!out.status.success());
    assert!(stderr(&out).contains("ffmpeg"), "{}", stderr(&out));
}

fn test_models() -> PathBuf {
    PathBuf::from(
        std::env::var_os("GITEHR_VOICE_TEST_MODELS")
            .expect("set GITEHR_VOICE_TEST_MODELS to a models directory (s/test-voice does this)"),
    )
}

#[test]
fn add_refuses_to_run_without_a_terminal() {
    let tmp = tempfile::tempdir().unwrap();
    let out = run(voice(tmp.path())
        .args(["transcribe", "--model", "moonshine-tiny-en", "--add"])
        .arg(fixture())
        .stdin(std::process::Stdio::null()));

    assert!(!out.status.success());
    assert!(
        stderr(&out).contains("needs a terminal"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn microphone_capture_refuses_noninteractive_input_before_model_or_device_access() {
    let tmp = tempfile::tempdir().unwrap();
    let out = run(voice(tmp.path()).arg("dictate"));
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let err = stderr(&out);
    assert!(err.contains("needs an interactive terminal"), "{err}");
    assert!(!err.contains("Opening microphone"), "{err}");
}

#[test]
fn dictate_cannot_combine_journal_add_with_json_output() {
    let tmp = tempfile::tempdir().unwrap();
    let out = run(voice(tmp.path()).args(["dictate", "--format", "json", "--add"]));
    assert!(!out.status.success());
    let err = stderr(&out);
    assert!(err.contains("cannot be used with"), "{err}");
    assert!(!err.contains("Opening microphone"), "{err}");
}

#[cfg(target_os = "linux")]
#[test]
fn cancelling_the_start_prompt_does_not_open_the_microphone() {
    use std::io::{Read, Write};
    use std::os::fd::FromRawFd;
    use std::process::Stdio;

    let tmp = tempfile::tempdir().unwrap();
    let model = voice_engine::models::get("moonshine-tiny-en").unwrap();
    let dir = tmp.path().join(model.id);
    std::fs::create_dir(&dir).unwrap();
    for file in model.files {
        std::fs::write(dir.join(file.name), b"stand-in model file").unwrap();
    }

    let (mut master, mut slave) = (-1, -1);
    // SAFETY: openpty fills two writable descriptors and allows null
    // pointers for the name, terminal settings and window dimensions.
    let status = unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    // SAFETY: these are distinct, newly opened and owned descriptors.
    let (mut terminal, slave) = unsafe {
        (
            std::fs::File::from_raw_fd(master),
            std::fs::File::from_raw_fd(slave),
        )
    };
    terminal.write_all(b"cancel\n").unwrap();
    let out = voice(tmp.path())
        .args(["dictate", "--model", model.id, "--add"])
        .env("ALSA_CONFIG_PATH", tmp.path().join("missing-alsa.conf"))
        .stdin(Stdio::from(slave.try_clone().unwrap()))
        .stderr(Stdio::from(slave))
        .output()
        .unwrap();
    assert!(out.stdout.is_empty());
    let mut prompts = Vec::new();
    // Linux PTY masters return EIO once the child closes its last slave.
    let error = terminal.read_to_end(&mut prompts).unwrap_err();
    assert_eq!(error.raw_os_error(), Some(libc::EIO));
    let prompts = String::from_utf8_lossy(&prompts);
    assert!(out.status.success(), "{prompts}");
    assert!(
        prompts.contains("Cancelled; nothing was added."),
        "{prompts}"
    );
    assert!(!prompts.contains("Opening microphone"), "{prompts}");
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs a downloaded model; run s/test-voice"]
fn journal_add_requires_confirmation_and_receives_only_edited_text() {
    use std::io::Write;
    use std::os::fd::FromRawFd;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Stdio;

    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path().join("journal.txt");
    let script = |name: &str, body: &str| {
        let path = tmp.path().join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        path
    };
    let editor = script("editor", "printf 'Reviewed and corrected\\n' > \"$1\"");
    script(
        "gitehr",
        "[ \"$*\" = 'journal add --file -' ] && cat > \"$JOURNAL\"",
    );
    let path = std::env::join_paths([
        tmp.path().to_path_buf(),
        PathBuf::from("/usr/bin"),
        PathBuf::from("/bin"),
    ])
    .unwrap();

    for (answer, adds_entry) in [(b"\n".as_slice(), false), (b"y\n".as_slice(), true)] {
        let mut master = -1;
        let mut slave = -1;
        // SAFETY: openpty fills the two writable descriptors and allows
        // null for the name, terminal settings and window dimensions.
        assert_eq!(
            unsafe {
                libc::openpty(
                    &mut master,
                    &mut slave,
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null(),
                )
            },
            0
        );
        // SAFETY: these are distinct, newly opened and owned descriptors.
        let mut terminal = unsafe { std::fs::File::from_raw_fd(master) };
        let input = unsafe { std::fs::File::from_raw_fd(slave) };
        terminal.write_all(answer).unwrap();
        let out = run(voice(&test_models())
            .args(["transcribe", "--model", "moonshine-tiny-en", "--add"])
            .arg(fixture())
            .env("EDITOR", &editor)
            .env("JOURNAL", &journal)
            .env("PATH", &path)
            .stdin(Stdio::from(input)));
        assert!(out.status.success(), "{}", stderr(&out));
        assert!(stderr(&out).contains("[y/N]"), "{}", stderr(&out));
        if adds_entry {
            assert_eq!(
                std::fs::read_to_string(&journal).unwrap(),
                "Reviewed and corrected\n"
            );
        } else {
            assert!(!journal.exists());
        }
    }
}

#[test]
#[ignore = "needs a downloaded model; run s/test-voice"]
fn transcribes_to_stdout_with_review_guidance_on_stderr() {
    let out = run(voice(&test_models())
        .args(["transcribe", "--model", "moonshine-tiny-en"])
        .arg(fixture()));

    assert!(out.status.success(), "{}", stderr(&out));
    let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
    assert!(
        text.contains("chest pain") && text.contains("two weeks"),
        "{text}"
    );
    let err = stderr(&out);
    assert!(err.contains("does not report confidence"), "{err}");
    assert!(err.contains("Review the whole transcript"), "{err}");
}

#[test]
#[ignore = "needs a downloaded model; run s/test-voice"]
fn json_transcripts_name_the_model() {
    let out = run(voice(&test_models())
        .args([
            "transcribe",
            "--model",
            "moonshine-tiny-en",
            "--format",
            "json",
        ])
        .arg(fixture()));

    assert!(out.status.success(), "{}", stderr(&out));
    let transcript: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(transcript["model"], "moonshine-tiny-en");
    assert!(
        transcript["words"]
            .as_array()
            .is_some_and(|w| !w.is_empty())
    );
    assert!(transcript["duration_seconds"].as_f64().unwrap() > 7.0);
}

#[cfg(unix)]
#[test]
fn closed_stdout_pipe_exits_quietly() {
    use std::os::unix::process::ExitStatusExt;
    let tmp = tempfile::tempdir().unwrap();
    let (reader, writer) = std::io::pipe().expect("create pipe");
    drop(reader);

    let out = voice(tmp.path())
        .arg("version")
        .stdout(std::process::Stdio::from(writer))
        .stderr(std::process::Stdio::piped())
        .output()
        .unwrap();

    let err = stderr(&out);
    assert!(
        !err.contains("panicked") && !err.contains("Broken pipe"),
        "{err}"
    );
    assert_eq!(out.status.signal(), Some(libc::SIGPIPE));
}
