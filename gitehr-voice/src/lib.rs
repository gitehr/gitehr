// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Command dispatch for the on-device GitEHR voice plugin.

mod model_commands;
mod recording;
mod review;
mod transcription;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum, ValueHint};
use model_commands::{ModelsCommand, default_models_dir};
use std::path::{Path, PathBuf};
use transcription::{SpeechArgs, TranscribeArgs};

#[derive(Parser)]
#[command(name = "gitehr-voice")]
#[command(about = "Transcribe speech on this device for GitEHR journal entries")]
#[command(version)]
#[command(
    after_help = "Audio is transcribed on this device. Captured microphone audio is not saved. Developer preview: use synthetic speech only and review every word."
)]
struct Cli {
    #[arg(
        long,
        global = true,
        env = "GITEHR_VOICE_MODELS",
        value_name = "DIR",
        value_hint = ValueHint::DirPath,
        help = "Directory for downloaded models [default: $XDG_DATA_HOME/gitehr/voice/models]"
    )]
    models_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: VoiceCommand,
}

#[derive(Subcommand)]
enum VoiceCommand {
    #[command(about = "List, download, verify and remove speech models")]
    Models {
        #[command(subcommand)]
        command: ModelsCommand,
    },
    #[command(about = "Transcribe a WAV recording")]
    Transcribe(TranscribeArgs),
    #[command(about = "Dictate a short note with the default microphone")]
    Dictate(SpeechArgs),
    #[command(about = "Print plugin and speech-runtime versions")]
    Version {
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    Text,
    Json,
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    let models_dir = || match &cli.models_dir {
        Some(dir) => Ok(expand_tilde(dir)),
        None => default_models_dir(),
    };
    match &cli.command {
        VoiceCommand::Models { command } => model_commands::run(&models_dir()?, command),
        VoiceCommand::Transcribe(args) => transcription::run(&models_dir()?, args),
        VoiceCommand::Dictate(args) => transcription::dictate(&models_dir()?, args),
        VoiceCommand::Version { format } => print_version(*format),
    }
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn expand_tilde(path: &Path) -> PathBuf {
    let (Some(text), Some(home)) = (path.to_str(), home_dir()) else {
        return path.to_path_buf();
    };
    if text == "~" {
        home
    } else if let Some(rest) = text.strip_prefix("~/") {
        home.join(rest)
    } else {
        path.to_path_buf()
    }
}

fn print_version(format: Format) -> Result<()> {
    match format {
        Format::Text => println!(
            "gitehr-voice {}\nsherpa-onnx {}",
            env!("CARGO_PKG_VERSION"),
            voice_engine::SHERPA_ONNX_VERSION
        ),
        Format::Json => println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "name": env!("CARGO_PKG_NAME"),
                "version": env!("CARGO_PKG_VERSION"),
                "sherpa_onnx_version": voice_engine::SHERPA_ONNX_VERSION,
            }))?
        ),
    }
    Ok(())
}
