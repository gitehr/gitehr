// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::model_commands::{find_model, megabytes};
use crate::recording;
use crate::review::{review_and_add, warn_low_confidence};
use crate::{Format, expand_tilde};
use anyhow::{Result, bail};
use clap::{Args, ValueHint};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use voice_engine::{Options, Transcriber, audio, install, models};

#[derive(Args)]
pub(crate) struct TranscribeArgs {
    #[arg(help = "WAV recording to transcribe", value_hint = ValueHint::FilePath)]
    file: PathBuf,
    #[command(flatten)]
    speech: SpeechArgs,
}

#[derive(Args)]
pub(crate) struct SpeechArgs {
    #[arg(long, default_value = models::DEFAULT_MODEL, help = "Model id")]
    model: String,
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,
    #[arg(
        long,
        conflicts_with = "format",
        help = "Open the transcript in your editor and ask before adding it"
    )]
    add: bool,
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..=32), help = "CPU threads to use [default: up to 4]")]
    threads: Option<u32>,
}

pub(crate) fn run(root: &Path, args: &TranscribeArgs) -> Result<()> {
    if args.speech.add && !std::io::stdin().is_terminal() {
        bail!("--add opens your editor, so it needs a terminal");
    }
    let spec = installed_model(root, &args.speech.model)?;
    let file = expand_tilde(&args.file);
    let recording = audio::read_wav(&file)?;
    let transcriber = Transcriber::load(spec, root, &args.speech.options())?;
    let transcript = transcriber.transcribe(&recording)?;
    drop(recording);
    if transcript.text.is_empty() {
        bail!("No speech was recognised in {}", file.display());
    }
    output(&transcript, &args.speech)
}

pub(crate) fn dictate(root: &Path, args: &SpeechArgs) -> Result<()> {
    recording::require_terminal()?;
    let spec = installed_model(root, &args.model)?;
    let Some(recording) = recording::record()? else {
        eprintln!("Cancelled; nothing was added.");
        return Ok(());
    };
    eprintln!("Transcribing on this device…");
    let transcript = Transcriber::load(spec, root, &args.options())?.transcribe(&recording)?;
    drop(recording);
    if transcript.text.is_empty() {
        bail!("No speech was recognised. Check the selected input and try again.");
    }
    output(&transcript, args)
}

fn installed_model(root: &Path, model: &str) -> Result<&'static models::ModelSpec> {
    let spec = find_model(model)?;
    if !install::is_installed(root, spec) {
        bail!(
            "Model {} is not installed. Download it ({}) with:\n  gitehr voice models download {}",
            spec.id,
            megabytes(spec.archive_bytes),
            spec.id
        );
    }
    Ok(spec)
}

impl SpeechArgs {
    fn options(&self) -> Options {
        match self.threads {
            Some(threads) => Options {
                threads: threads as usize,
            },
            None => Options::default(),
        }
    }
}

fn output(transcript: &voice_engine::Transcript, args: &SpeechArgs) -> Result<()> {
    if args.add {
        return review_and_add(transcript);
    }
    match args.format {
        Format::Json => println!("{}", serde_json::to_string_pretty(transcript)?),
        Format::Text => {
            println!("{}", transcript.text);
            warn_low_confidence(transcript);
            eprintln!(
                "Review the whole transcript before it enters the record; --add opens it in your editor first."
            );
        }
    }
    Ok(())
}
