// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::{Context, Result, bail};
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use voice_engine::Transcript;

/// Point the author at words the model was unsure of. Confidence is only a
/// hint: a misheard word can still score highly, so every word needs reading.
pub(crate) fn warn_low_confidence(transcript: &Transcript) {
    if transcript.words.iter().all(|w| w.confidence.is_none()) {
        eprintln!(
            "Model {} does not report confidence; check every word.",
            transcript.model
        );
        return;
    }
    let unsure: Vec<&str> = transcript
        .low_confidence_words()
        .map(|w| w.text.trim_matches(|c: char| c.is_ascii_punctuation()))
        .collect();
    if !unsure.is_empty() {
        eprintln!("Check these words: {}", unsure.join(", "));
    }
}

/// Exiting the editor successfully is not consent to commit (e.g. `:q`).
pub(crate) fn review_and_add(transcript: &Transcript) -> Result<()> {
    let dir = tempfile::Builder::new()
        .prefix("gitehr-voice-")
        .tempdir()
        .context("Failed to create a temporary file for review")?;
    let draft = dir.path().join("review.md");
    fs::write(&draft, format!("{}\n", transcript.text))?;

    eprintln!("Review every word, especially drug names, doses and negations.");
    warn_low_confidence(transcript);
    let editor = std::env::var("EDITOR")
        .or_else(|_| std::env::var("VISUAL"))
        .unwrap_or_else(|_| "vi".to_string());
    let status = Command::new(&editor)
        .arg(&draft)
        .status()
        .with_context(|| format!("Failed to start the editor '{editor}'"))?;
    if !status.success() {
        bail!("The editor exited with {status}; nothing was added");
    }

    let reviewed = fs::read_to_string(&draft)?;
    dir.close().context("Failed to clean up the review draft")?;
    if reviewed.trim().is_empty() {
        eprintln!("The transcript was emptied; nothing was added");
        return Ok(());
    }
    eprint!("Add the reviewed text to the current record? [y/N] ");
    std::io::stderr().flush()?;
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer)?;
    if !answer.trim().eq_ignore_ascii_case("y") {
        eprintln!("Nothing was added");
        return Ok(());
    }
    let mut child = Command::new("gitehr")
        .args(["journal", "add", "--file", "-"])
        .stdin(Stdio::piped())
        .spawn()
        .context("Failed to run `gitehr journal add`; is gitehr on PATH?")?;
    let written = child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(reviewed.as_bytes());
    let status = child.wait()?;
    if !status.success() {
        bail!("`gitehr journal add` failed ({status})");
    }
    written.context("Failed to send the reviewed text to GitEHR")?;
    Ok(())
}
