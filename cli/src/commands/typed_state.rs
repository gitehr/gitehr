// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::{Context, Result};
use serde::{Serialize, de::DeserializeOwned};
use serde_yaml_ng::Value as YamlValue;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::{document, git, journal};

pub fn ensure_gitehr_repository() -> Result<()> {
    if !Path::new(".gitehr").exists() {
        anyhow::bail!("Not a GitEHR repository (or not in the repository root).");
    }
    Ok(())
}

/// Validates a calendar date given as exactly `YYYY-MM-DD`.
///
/// `NaiveDate::parse_from_str` alone also accepts unpadded (`2026-1-5`),
/// signed (`+2026-01-05`) and whitespace-padded values, which would then be
/// stored verbatim. Typed state keeps the raw string, so only the canonical
/// form is accepted: it sorts lexically and maps directly to FHIR `date`.
pub fn validate_date(value: &str, label: &str) -> Result<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .ok()
        .filter(|date| date.format("%Y-%m-%d").to_string() == value)
        .ok_or_else(|| anyhow::anyhow!("{label} must use YYYY-MM-DD format"))
}

/// Checks that every stored record id in `state/<state_file>` can be
/// addressed. Commands such as `stop`, `correct` and `entered-in-error` match
/// ids exactly and change the first match, so an id must be non-blank, have no
/// surrounding whitespace (or it could never be matched), and be unique (or a
/// command could change the wrong copy).
pub fn validate_record_ids<'a>(
    ids: impl IntoIterator<Item = &'a str>,
    record: &str,
    state_file: &str,
) -> Result<()> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if id.trim().is_empty() {
            anyhow::bail!("Stored {record} id must not be empty in state/{state_file}");
        }
        if id.trim() != id {
            anyhow::bail!(
                "Stored {record} id has leading or trailing whitespace in state/{state_file}: {id:?}"
            );
        }
        if !seen.insert(id) {
            anyhow::bail!("Duplicate {record} id in state/{state_file}: {id}");
        }
    }
    Ok(())
}

pub fn state_path(filename: &str) -> PathBuf {
    PathBuf::from("state").join(filename)
}

pub fn read_front_matter<T>(filename: &str) -> Result<T>
where
    T: DeserializeOwned + Default,
{
    let path = state_path(filename);
    refuse_symlinked_path(&path)?;
    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(T::default()),
        Err(error) => {
            return Err(error)
                .with_context(|| format!("Failed to read state file {}", path.display()));
        }
    };
    if content.trim().is_empty() {
        return Ok(T::default());
    }

    let yaml = extract_front_matter(&content).unwrap_or(content.as_str());
    if yaml.trim().is_empty() {
        return Ok(T::default());
    }

    serde_yaml_ng::from_str(yaml)
        .with_context(|| format!("Failed to parse YAML front matter in {}", path.display()))
}

pub fn write_front_matter<T>(filename: &str, value: &T) -> Result<PathBuf>
where
    T: Serialize,
{
    let path = state_path(filename);
    refuse_symlinked_path(&path)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let yaml = serde_yaml_ng::to_string(value)?;
    let body = match fs::read_to_string(&path) {
        Ok(content) => markdown_body(&content)
            .map(str::to_owned)
            .unwrap_or_default(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            return Err(error)
                .with_context(|| format!("Failed to read state file {}", path.display()));
        }
    };
    let content = format!("---\n{yaml}---{body}");
    write_atomic(&path, content.as_bytes())?;
    Ok(path)
}

/// Persist typed state and its audit narrative as one isolated Git commit.
/// On failure, restore the prior state and remove the uncommitted journal file.
pub(crate) fn write_with_journal<T>(
    filename: &str,
    value: &T,
    journal_body: &str,
    pristine_untracked_contents: &[&[u8]],
) -> Result<()>
where
    T: Serialize,
{
    let state_path = state_path(filename);
    let state_name = state_path.to_string_lossy().into_owned();
    refuse_symlinked_path(&state_path)?;
    let original = match fs::read(&state_path) {
        Ok(content) => Some(content),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            return Err(error)
                .with_context(|| format!("Failed to read state file {}", state_path.display()));
        }
    };
    let status = git::git_path_status(&state_name)?;
    let is_pristine_untracked = status.starts_with("?? ")
        && original
            .as_deref()
            .is_some_and(|content| pristine_untracked_contents.contains(&content));
    if !status.is_empty() && !is_pristine_untracked {
        anyhow::bail!(
            "Refusing to update {} while it has uncommitted changes",
            state_path.display()
        );
    }

    let mut journal_name = None;
    let mut state_written = false;
    let result = (|| {
        write_front_matter(filename, value)?;
        state_written = true;
        let name = journal::write_journal_entry(journal_body)?;
        journal_name = Some(name.clone());
        git::git_add(&state_name)?;
        git::git_add(&name)?;
        git::git_commit_paths(
            &format!("Journal entry: {name}"),
            &[state_name.as_str(), name.as_str()],
        )?;
        println!("Created journal entry: {name}");
        Ok(())
    })();

    if let Err(error) = result {
        let mut rollback_errors = Vec::new();
        let paths = journal_name
            .as_deref()
            .map(|name| vec![state_name.as_str(), name])
            .unwrap_or_else(|| vec![state_name.as_str()]);
        if let Err(rollback_error) = git::git_unstage_paths(&paths) {
            rollback_errors.push(format!("unstage failed: {rollback_error}"));
        }
        if state_written {
            let restore_result = match original.as_deref() {
                Some(content) => write_atomic(&state_path, content),
                None => remove_if_present(&state_path),
            };
            if let Err(rollback_error) = restore_result {
                rollback_errors.push(format!("state restore failed: {rollback_error}"));
            }
        }
        if let Some(name) = journal_name.as_deref()
            && let Err(rollback_error) = remove_if_present(Path::new(name))
        {
            rollback_errors.push(format!("journal cleanup failed: {rollback_error}"));
        }
        if rollback_errors.is_empty() {
            return Err(error);
        }
        anyhow::bail!(
            "{error}\nRollback incomplete: {}",
            rollback_errors.join("; ")
        );
    }

    Ok(())
}

fn write_atomic(path: &Path, content: &[u8]) -> Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .with_context(|| format!("Failed to create temporary file for {}", path.display()))?;
    // Preserve Unix mode bits; replacement files inherit access controls from the directory.
    if let Ok(metadata) = fs::metadata(path) {
        temporary
            .as_file()
            .set_permissions(metadata.permissions())?;
    }
    temporary.write_all(content)?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(path)
        .map_err(|error| error.error)
        .with_context(|| format!("Failed to write state file {}", path.display()))?;
    Ok(())
}

fn remove_if_present(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("Failed to remove {}", path.display())),
    }
}

pub(crate) fn refuse_symlinked_path(path: &Path) -> Result<()> {
    for candidate in path
        .ancestors()
        .take_while(|candidate| *candidate != Path::new(""))
    {
        match candidate.symlink_metadata() {
            Ok(metadata) if metadata.file_type().is_symlink() => {
                anyhow::bail!("Refusing to access through symlink {}", candidate.display());
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(error)
                    .with_context(|| format!("Failed to inspect path {}", candidate.display()));
            }
        }
    }
    Ok(())
}

fn extract_front_matter(content: &str) -> Option<&str> {
    split_front_matter(content).map(|(yaml, _)| yaml)
}

fn markdown_body(content: &str) -> Option<&str> {
    split_front_matter(content).map(|(_, body)| body)
}

fn split_front_matter(content: &str) -> Option<(&str, &str)> {
    let rest = content
        .strip_prefix("---\n")
        .or_else(|| content.strip_prefix("---\r\n"))?;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end_matches(['\r', '\n', ' ', '\t']) == "---" {
            // Keep the closing delimiter's whitespace and newline with the body.
            return Some((&rest[..offset], &rest[offset + 3..]));
        }
        offset += line.len();
    }
    None
}

/// Where an asserted fact came from (R60 Part 1, `spec/record-provenance-and-acquisition.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
#[value(rename_all = "kebab-case")]
pub enum SourceType {
    SelfReported,
    ClinicianAsserted,
    PortalExtracted,
    Sar,
    PaperTranscribed,
    Device,
    Inferred,
}

/// How strongly a fact is evidenced. An inference must never masquerade as a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum EvidenceLevel {
    Documented,
    Inferred,
    Assumed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    High,
    Medium,
    Low,
}

/// Resolves a provenance document reference and anchors it using the same
/// path and hash contract as journal Document references.
fn resolve_document_ref(path: &str) -> Result<journal::DocumentRef> {
    use std::path::Component;

    let candidate = Path::new(path.trim());
    let mut components = candidate.components();
    let root_ok = matches!(
        components.next(),
        Some(Component::Normal(root)) if document::DOCUMENT_ROOTS.iter().any(|allowed| root == *allowed)
    );
    if !root_ok
        || components.clone().next().is_none()
        || !components.all(|component| matches!(component, Component::Normal(_)))
    {
        anyhow::bail!(
            "--document-ref must be a relative path to a Document under documents/ or imaging/"
        );
    }
    refuse_symlinked_path(candidate)?;
    let metadata = fs::symlink_metadata(candidate)
        .with_context(|| format!("Document {} not found", candidate.display()))?;
    let sha256 = if metadata.file_type().is_file() {
        document::hash_file(candidate)?
    } else if metadata.file_type().is_dir() {
        let manifest = candidate.join(document::MANIFEST_FILENAME);
        refuse_symlinked_path(&manifest)?;
        let manifest_metadata = fs::symlink_metadata(&manifest).with_context(|| {
            format!(
                "Directory Document {} has no {}",
                candidate.display(),
                document::MANIFEST_FILENAME
            )
        })?;
        if !manifest_metadata.file_type().is_file() {
            anyhow::bail!(
                "Directory Document {} has an invalid {}",
                candidate.display(),
                document::MANIFEST_FILENAME
            );
        }
        document::hash_file(&manifest)?
    } else {
        anyhow::bail!(
            "--document-ref {} must be a regular file or manifest-backed directory Document",
            candidate.display()
        );
    };
    Ok(journal::DocumentRef {
        path: candidate
            .components()
            .map(|component| component.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/"),
        sha256,
        original_filename: None,
        extra: BTreeMap::new(),
    })
}

/// Optional, reusable metadata about an assertion.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Provenance {
    pub source_type: Option<SourceType>,
    pub source_detail: Option<String>,
    pub acquired_via: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_ref: Option<journal::DocumentRef>,
    pub evidence_level: Option<EvidenceLevel>,
    pub confidence: Option<Confidence>,
    /// Fields this version does not model, kept so rewriting a state file
    /// never erases provenance written by a newer GitEHR (R93).
    #[serde(flatten)]
    pub extra: BTreeMap<String, YamlValue>,
}

impl Provenance {
    /// Builds a block from CLI inputs, or `None` when nothing was supplied.
    pub fn from_parts(
        source_type: Option<SourceType>,
        source_detail: Option<&str>,
        acquired_via: Option<&str>,
        document_ref: Option<&str>,
        evidence_level: Option<EvidenceLevel>,
        confidence: Option<Confidence>,
    ) -> Result<Option<Self>> {
        let clean = |v: Option<&str>| {
            v.map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        let source_detail = clean(source_detail);
        let acquired_via = clean(acquired_via);
        let document_ref = clean(document_ref);
        if source_type.is_none()
            && (source_detail.is_some()
                || acquired_via.is_some()
                || document_ref.is_some()
                || evidence_level.is_some()
                || confidence.is_some())
        {
            anyhow::bail!("--source-type is required with other provenance metadata");
        }
        let document_ref = document_ref
            .as_deref()
            .map(resolve_document_ref)
            .transpose()?;
        let provenance = Provenance {
            source_type,
            source_detail,
            acquired_via,
            document_ref,
            evidence_level,
            confidence,
            extra: BTreeMap::new(),
        };
        Ok((provenance != Provenance::default()).then_some(provenance))
    }

    /// Prints the block for a human `show` view, indented under a
    /// `provenance:` heading. Consumers must display provenance so a documented
    /// fact can be told apart from an inference, so no field is left out.
    pub fn print_human(&self) {
        println!("provenance:");
        if let Some(source_type) = self.source_type {
            println!("  source_type: {}", value_name(&source_type));
        }
        if let Some(detail) = self.source_detail.as_deref() {
            println!("  source_detail: {detail}");
        }
        if let Some(acquired_via) = self.acquired_via.as_deref() {
            println!("  acquired_via: {acquired_via}");
        }
        if let Some(document_ref) = &self.document_ref {
            println!(
                "  document_ref: {} (sha256 {})",
                document_ref.path, document_ref.sha256
            );
        }
        if let Some(evidence_level) = self.evidence_level {
            println!("  evidence_level: {}", value_name(&evidence_level));
        }
        if let Some(confidence) = self.confidence {
            println!("  confidence: {}", value_name(&confidence));
        }
    }
}

/// The stored (serde) spelling of a unit enum variant, e.g. `self-reported`.
fn value_name<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{EvidenceLevel, Provenance, SourceType, split_front_matter};

    #[test]
    fn front_matter_requires_a_whole_delimiter_line() {
        for newline in ["\n", "\r\n"] {
            let yaml = format!("conditions: []{newline}---source: imported{newline}");
            let body = format!("{newline}{newline}Clinical notes{newline}");
            let content = format!("---{newline}{yaml}---{body}");
            assert_eq!(
                split_front_matter(&content),
                Some((yaml.as_str(), body.as_str()))
            );
            assert_eq!(split_front_matter(&format!("---{newline}{yaml}")), None);
            assert_eq!(
                split_front_matter(&format!("---{newline}---{body}")),
                Some(("", body.as_str()))
            );
            assert_eq!(
                split_front_matter(&format!("---{newline}{yaml}---")),
                Some((yaml.as_str(), ""))
            );
        }
        assert_eq!(split_front_matter("conditions: []\n"), None);
        assert_eq!(
            split_front_matter("---\nconditions: []\n---invalid\n"),
            None
        );
    }

    #[test]
    fn provenance_requires_a_source_type() {
        assert!(
            Provenance::from_parts(
                None,
                Some("Example GP Practice"),
                None,
                None,
                Some(EvidenceLevel::Documented),
                None,
            )
            .is_err()
        );
        assert_eq!(
            Provenance::from_parts(Some(SourceType::Sar), None, None, None, None, None).unwrap(),
            Some(Provenance {
                source_type: Some(SourceType::Sar),
                ..Default::default()
            })
        );
    }
}
