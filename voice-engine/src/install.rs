// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Installing models from verified archives into a models directory.
//!
//! The layout is `<root>/<model id>/<file>`. An install verifies the archive's
//! SHA-256 before reading it, extracts only the files the registry lists into
//! a staging directory, and moves the result into place, so a failed install
//! never leaves a half-written model where the engine would load it.

use crate::models::ModelSpec;
use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Seek};
use std::path::{Component, Path, PathBuf};

/// Where `spec` is, or would be, installed under `root`.
pub fn model_dir(root: &Path, spec: &ModelSpec) -> PathBuf {
    root.join(spec.id)
}

/// Whether every file `spec` needs is present under `root`.
pub fn is_installed(root: &Path, spec: &ModelSpec) -> bool {
    let dir = model_dir(root, spec);
    spec.files.iter().all(|f| dir.join(f.name).is_file())
}

/// Verify the installed files against the digests of the upstream contents.
pub fn verify(root: &Path, spec: &ModelSpec) -> Result<()> {
    verify_files(&model_dir(root, spec), spec)
}

fn verify_files(dir: &Path, spec: &ModelSpec) -> Result<()> {
    for file in spec.files {
        let path = dir.join(file.name);
        let actual =
            sha256(&mut File::open(&path).with_context(|| format!("Opening {}", path.display()))?)
                .with_context(|| format!("Reading {}", path.display()))?;
        if actual != file.sha256 {
            bail!(
                "SHA-256 mismatch for {}; remove and reinstall {}",
                path.display(),
                spec.id
            );
        }
    }
    Ok(())
}

fn sha256(file: &mut impl Read) -> io::Result<String> {
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex(&hasher.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Verify `archive` against `spec` and install its model files under `root`,
/// replacing any existing install. Returns the model directory.
pub fn install_from_archive(spec: &ModelSpec, archive: &Path, root: &Path) -> Result<PathBuf> {
    let mut file =
        File::open(archive).with_context(|| format!("Failed to open {}", archive.display()))?;
    let actual = sha256(&mut (&mut file).take(spec.archive_bytes + 1))
        .with_context(|| format!("Failed to read {}", archive.display()))?;
    if actual != spec.archive_sha256 {
        bail!(
            "{} does not match the pinned archive for {}: expected SHA-256 {}, got {}. \
             The download may be incomplete or altered; nothing was installed.",
            archive.display(),
            spec.id,
            spec.archive_sha256,
            actual
        );
    }

    fs::create_dir_all(root).with_context(|| format!("Failed to create {}", root.display()))?;
    let staging = tempfile::Builder::new()
        .prefix(".installing-")
        .tempdir_in(root)?;
    file.rewind()?;
    extract_model_files(spec, file, staging.path())?;
    verify_files(staging.path(), spec)?;
    let target = model_dir(root, spec);
    if target.exists() {
        bail!(
            "{} already exists; remove the old model before reinstalling",
            target.display()
        );
    }
    fs::rename(staging.path(), &target)
        .with_context(|| format!("Failed to move the model into {}", target.display()))?;
    Ok(target)
}

fn extract_model_files(spec: &ModelSpec, file: File, staging: &Path) -> Result<()> {
    let wanted: HashSet<&str> = spec.files.iter().map(|f| f.name).collect();
    let mut tar = tar::Archive::new(bzip2::read::BzDecoder::new(BufReader::new(file)));
    let mut found = HashSet::new();

    for entry in tar.entries().context("Failed to read the model archive")? {
        let mut entry = entry.context("Failed to read the model archive")?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry.path()?.into_owned();
        let Some(name) = model_file_name(&path, spec.archive_root) else {
            continue;
        };
        if !wanted.contains(name.as_str()) || !found.insert(name.clone()) {
            continue;
        }
        let dest = staging.join(&name);
        let mut out =
            File::create(&dest).with_context(|| format!("Failed to write {}", dest.display()))?;
        copy_entry(&mut entry, &mut out).with_context(|| format!("Failed to extract {name}"))?;
    }

    let missing: Vec<&str> = spec
        .files
        .iter()
        .map(|f| f.name)
        .filter(|n| !found.contains(*n))
        .collect();
    if !missing.is_empty() {
        bail!(
            "The archive for {} is missing {}; nothing was installed.",
            spec.id,
            missing.join(", ")
        );
    }
    Ok(())
}

fn copy_entry(entry: &mut impl Read, out: &mut File) -> io::Result<()> {
    io::copy(entry, out)?;
    out.sync_all()
}

/// The file name of an archive entry at `<root>/<name>`, or `None` for any
/// other path. Only direct children of the root are model files, which also
/// rules out absolute paths and `..` components.
fn model_file_name(path: &Path, root: &str) -> Option<String> {
    let mut parts = path
        .components()
        .filter(|c| !matches!(c, Component::CurDir));
    match (parts.next(), parts.next(), parts.next()) {
        (Some(Component::Normal(r)), Some(Component::Normal(name)), None) if r == root => {
            name.to_str().map(str::to_owned)
        }
        _ => None,
    }
}

/// Remove an installed model. Returns whether there was one to remove.
pub fn remove(root: &Path, spec: &ModelSpec) -> Result<bool> {
    let dir = model_dir(root, spec);
    if !dir.exists() {
        return Ok(false);
    }
    fs::remove_dir_all(&dir).with_context(|| format!("Failed to remove {}", dir.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Architecture, FileRole, ModelFile};
    use std::io::Write;

    fn sha256_file(path: &Path) -> io::Result<String> {
        sha256(&mut File::open(path)?)
    }

    const FILES: &[ModelFile] = &[
        ModelFile {
            role: FileRole::Encoder,
            name: "encoder.onnx",
            sha256: "5fb2ab76ed9bda034b192c48c7069359252fccda168d925acc0ae7d316c0b53e",
        },
        ModelFile {
            role: FileRole::Decoder,
            name: "decoder.onnx",
            sha256: "e7502c799b8f76fbed077ff2cd55c906ab144d5b88ef09a71abc70b5fad601f1",
        },
        ModelFile {
            role: FileRole::Tokens,
            name: "tokens.txt",
            sha256: "1a7674eb4ee78df7e1ac439a93c3fa8e3c945784d4dec9fd8e3011738b2f1d62",
        },
    ];

    fn spec(sha: &str) -> ModelSpec {
        ModelSpec {
            id: "test-model",
            name: "Test",
            languages: "English",
            licence: "MIT",
            attribution: "test",
            architecture: Architecture::MoonshineV2,
            archive_url: "https://example.invalid/test-root.tar.bz2",
            archive_sha256: Box::leak(sha.to_owned().into_boxed_str()),
            archive_bytes: 100_000,
            archive_root: "test-root",
            files: FILES,
        }
    }

    /// Build a `.tar.bz2` holding `entries` of (path, contents).
    fn archive(dir: &Path, entries: &[(&str, &[u8])]) -> PathBuf {
        let path = dir.join("model.tar.bz2");
        let encoder =
            bzip2::write::BzEncoder::new(File::create(&path).unwrap(), bzip2::Compression::fast());
        let mut builder = tar::Builder::new(encoder);
        for (name, data) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o644);
            header.set_entry_type(tar::EntryType::Regular);
            // Write the name bytes directly so the test can build hostile
            // paths that `set_path` would refuse.
            let raw = &mut header.as_old_mut().name;
            raw[..name.len()].copy_from_slice(name.as_bytes());
            header.set_cksum();
            builder.append(&header, *data).unwrap();
        }
        builder
            .into_inner()
            .unwrap()
            .finish()
            .unwrap()
            .flush()
            .unwrap();
        path
    }

    fn complete_archive(dir: &Path) -> PathBuf {
        archive(
            dir,
            &[
                ("test-root/encoder.onnx", b"enc"),
                ("test-root/decoder.onnx", b"dec"),
                ("test-root/tokens.txt", b"tok"),
                ("test-root/test_wavs/0.wav", b"wav"),
                ("test-root/README.md", b"readme"),
            ],
        )
    }

    #[test]
    fn installs_only_the_listed_files() {
        let tmp = tempfile::tempdir().unwrap();
        let archive = complete_archive(tmp.path());
        let spec = spec(&sha256_file(&archive).unwrap());
        let root = tmp.path().join("models");

        let dir = install_from_archive(&spec, &archive, &root).unwrap();

        assert!(is_installed(&root, &spec));
        let mut names: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, ["decoder.onnx", "encoder.onnx", "tokens.txt"]);
        assert_eq!(fs::read(dir.join("encoder.onnx")).unwrap(), b"enc");
        let leftovers: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(
            leftovers,
            [std::ffi::OsString::from("test-model")],
            "no staging directory left"
        );
    }

    #[test]
    fn rejects_an_archive_that_does_not_match_the_pin() {
        let tmp = tempfile::tempdir().unwrap();
        let archive = complete_archive(tmp.path());
        let spec = spec(&"0".repeat(64));
        let root = tmp.path().join("models");

        let err = install_from_archive(&spec, &archive, &root)
            .unwrap_err()
            .to_string();

        assert!(err.contains("does not match the pinned archive"), "{err}");
        assert!(!is_installed(&root, &spec));
        assert!(!model_dir(&root, &spec).exists());
    }

    #[test]
    fn rejects_an_incomplete_archive_and_keeps_the_existing_install() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("models");
        let good = complete_archive(tmp.path());
        install_from_archive(&spec(&sha256_file(&good).unwrap()), &good, &root).unwrap();

        let partial_dir = tmp.path().join("partial");
        fs::create_dir_all(&partial_dir).unwrap();
        let partial = archive(&partial_dir, &[("test-root/encoder.onnx", b"enc")]);
        let spec = spec(&sha256_file(&partial).unwrap());

        let err = install_from_archive(&spec, &partial, &root)
            .unwrap_err()
            .to_string();

        assert!(err.contains("missing decoder.onnx, tokens.txt"), "{err}");
        assert!(
            is_installed(&root, &spec),
            "the earlier install is untouched"
        );
        assert_eq!(
            fs::read(model_dir(&root, &spec).join("tokens.txt")).unwrap(),
            b"tok"
        );
    }

    #[test]
    fn ignores_entries_outside_the_archive_root() {
        let tmp = tempfile::tempdir().unwrap();
        let archive = archive(
            tmp.path(),
            &[
                ("test-root/../tokens.txt", b"evil"),
                ("other-root/tokens.txt", b"evil"),
                ("tokens.txt", b"evil"),
                ("test-root/nested/tokens.txt", b"evil"),
                ("test-root/encoder.onnx", b"enc"),
                ("test-root/decoder.onnx", b"dec"),
                ("test-root/tokens.txt", b"tok"),
            ],
        );
        let spec = spec(&sha256_file(&archive).unwrap());
        let root = tmp.path().join("models");

        install_from_archive(&spec, &archive, &root).unwrap();

        assert_eq!(
            fs::read(model_dir(&root, &spec).join("tokens.txt")).unwrap(),
            b"tok"
        );
        assert!(!root.join("tokens.txt").exists());
    }

    #[test]
    fn remove_reports_whether_anything_was_removed() {
        let tmp = tempfile::tempdir().unwrap();
        let archive = complete_archive(tmp.path());
        let spec = spec(&sha256_file(&archive).unwrap());
        let root = tmp.path().join("models");
        install_from_archive(&spec, &archive, &root).unwrap();

        assert!(remove(&root, &spec).unwrap());
        assert!(!is_installed(&root, &spec));
        assert!(!remove(&root, &spec).unwrap());
    }
}
