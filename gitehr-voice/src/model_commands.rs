// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{Format, expand_tilde, home_dir};
use anyhow::{Context, Result, bail};
use clap::{Subcommand, ValueHint};
use indicatif::{ProgressBar, ProgressStyle};
use serde::Serialize;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use voice_engine::{
    install,
    models::{self, ModelSpec},
};

#[derive(Subcommand)]
pub(crate) enum ModelsCommand {
    #[command(about = "List the available models and whether each is installed")]
    List {
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    #[command(about = "Download a model and check it against its pinned SHA-256")]
    Download {
        #[arg(help = "Model id (see `gitehr voice models list`)")]
        model: String,
        #[arg(
            long,
            value_name = "ARCHIVE",
            value_hint = ValueHint::FilePath,
            help = "Install from an archive already on this device instead of downloading"
        )]
        from: Option<PathBuf>,
    },
    #[command(about = "Verify an installed model's files against their pinned SHA-256 digests")]
    Verify { model: String },
    #[command(about = "Remove a downloaded model")]
    Remove {
        #[arg(help = "Model id")]
        model: String,
    },
}

pub(crate) fn run(root: &Path, command: &ModelsCommand) -> Result<()> {
    match command {
        ModelsCommand::List { format } => list_models(root, *format),
        ModelsCommand::Download { model, from } => download_model(root, model, from.as_deref()),
        ModelsCommand::Verify { model } => {
            install::verify(root, find_model(model)?)?;
            eprintln!("Verified {model}");
            Ok(())
        }
        ModelsCommand::Remove { model } => remove_model(root, model),
    }
}

/// `$XDG_DATA_HOME/gitehr/voice/models`, falling back to
/// `~/.local/share/...`; `%LOCALAPPDATA%\gitehr\voice\models` on Windows.
pub(crate) fn default_models_dir() -> Result<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .context("LOCALAPPDATA is not set; pass --models-dir")?
    } else if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        PathBuf::from(xdg)
    } else {
        home_dir()
            .context("HOME is not set; pass --models-dir")?
            .join(".local")
            .join("share")
    };
    Ok(base.join("gitehr").join("voice").join("models"))
}

pub(crate) fn find_model(id: &str) -> Result<&'static ModelSpec> {
    models::get(id).with_context(|| {
        let ids: Vec<_> = models::all().iter().map(|m| m.id).collect();
        format!("Unknown model '{id}'. Available: {}", ids.join(", "))
    })
}

pub(crate) fn megabytes(bytes: u64) -> String {
    format!("{} MB", bytes.div_ceil(1_000_000))
}

#[derive(Serialize)]
struct ModelListing {
    #[serde(flatten)]
    spec: &'static ModelSpec,
    default: bool,
    installed: bool,
    path: PathBuf,
}

fn list_models(root: &Path, format: Format) -> Result<()> {
    let listings: Vec<ModelListing> = models::all()
        .iter()
        .map(|spec| ModelListing {
            spec,
            default: spec.id == models::DEFAULT_MODEL,
            installed: install::is_installed(root, spec),
            path: install::model_dir(root, spec),
        })
        .collect();

    match format {
        Format::Json => println!("{}", serde_json::to_string_pretty(&listings)?),
        Format::Text => {
            let width = listings.iter().map(|l| l.spec.id.len()).max().unwrap_or(2) + 2;
            println!(
                "{:width$}{:>8}  {:11}{:11}NAME",
                "ID", "SIZE", "LICENCE", "INSTALLED"
            );
            for l in &listings {
                let id = if l.default {
                    format!("{} *", l.spec.id)
                } else {
                    l.spec.id.to_owned()
                };
                println!(
                    "{id:width$}{:>8}  {:11}{:11}{}",
                    megabytes(l.spec.archive_bytes),
                    l.spec.licence,
                    if l.installed { "yes" } else { "no" },
                    l.spec.name
                );
            }
            eprintln!("\n* default model. Models directory: {}", root.display());
            eprintln!("Download a model with `gitehr voice models download <id>`.");
        }
    }
    Ok(())
}

fn download_model(root: &Path, id: &str, from: Option<&Path>) -> Result<()> {
    let spec = find_model(id)?;
    if from.is_none() && install::is_installed(root, spec) {
        eprintln!("{} is already installed in {}", spec.id, root.display());
        return Ok(());
    }

    let dir = match from {
        Some(archive) => install::install_from_archive(spec, &expand_tilde(archive), root)?,
        None => {
            fs::create_dir_all(root)
                .with_context(|| format!("Failed to create {}", root.display()))?;
            let part = tempfile::Builder::new()
                .prefix(".download-")
                .tempfile_in(root)?;
            fetch(spec, part.as_file())?;
            install::install_from_archive(spec, part.path(), root)?
        }
    };
    eprintln!("Installed {} in {}", spec.id, dir.display());
    eprintln!("Model licence: {}. {}", spec.licence, spec.attribution);
    Ok(())
}

/// Download a model archive, refusing anything larger than the
/// pinned size. The caller verifies the SHA-256.
fn fetch(spec: &ModelSpec, mut out: &fs::File) -> Result<()> {
    eprintln!(
        "Downloading {} ({}) from {}",
        spec.id,
        megabytes(spec.archive_bytes),
        spec.archive_url
    );
    let response = ureq::get(spec.archive_url)
        .call()
        .with_context(|| format!("Failed to download {}", spec.archive_url))?;
    let mut reader = response
        .into_body()
        .into_with_config()
        .limit(spec.archive_bytes + 1)
        .reader();

    let bar = ProgressBar::new(spec.archive_bytes).with_style(
        ProgressStyle::with_template("{bar:40} {bytes}/{total_bytes} ({eta})")
            .expect("valid progress template"),
    );
    let mut buf = vec![0u8; 1 << 16];
    let mut total = 0u64;
    loop {
        let n = reader
            .read(&mut buf)
            .with_context(|| format!("Download of {} failed", spec.id))?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > spec.archive_bytes {
            bail!(
                "The download of {} is larger than the pinned {} bytes; stopped.",
                spec.id,
                spec.archive_bytes
            );
        }
        out.write_all(&buf[..n])?;
        bar.set_position(total);
    }
    out.sync_all()?;
    bar.finish_and_clear();
    Ok(())
}

fn remove_model(root: &Path, id: &str) -> Result<()> {
    let spec = find_model(id)?;
    if install::remove(root, spec)? {
        eprintln!("Removed {}", spec.id);
    } else {
        eprintln!("{} is not installed", spec.id);
    }
    Ok(())
}
