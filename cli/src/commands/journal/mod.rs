// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use uuid::Uuid;

use super::{contributor, git, typed_state};

pub mod add;
pub mod draft;
pub mod extract;
pub mod list;
pub(crate) mod medmd;
pub mod show;

#[derive(Subcommand)]
pub enum JournalCommands {
    #[command(
        about = "Add a journal entry (inline text, --file <path>, --file - for stdin, or your editor)"
    )]
    Add {
        #[arg(help = "Entry text. Omit (on a terminal) to open your $EDITOR, or use --file.")]
        text: Option<String>,
        #[arg(
            long,
            value_name = "PATH",
            conflicts_with = "text",
            help = "Read the entry from a file, or '-' for stdin"
        )]
        file: Option<String>,
    },
    #[command(name = "list-entry", aliases = ["list", "ls"], about = "List journal entries")]
    List,
    #[command(aliases = ["cat"], about = "Show a journal entry (body by default; --raw or --metadata for more)")]
    Show {
        #[arg(help = "Journal entry filename (or LATEST, LATEST^, LATEST~N)")]
        filename: String,
        #[arg(long, help = "Print raw file content including frontmatter")]
        raw: bool,
        #[arg(long, help = "Print only the frontmatter")]
        metadata: bool,
        #[arg(
            long,
            conflicts_with_all = ["raw", "metadata"],
            help = "Print the Medical Markdown structure as JSON (same as `journal extract`)"
        )]
        structured: bool,
    },
    #[command(
        about = "Extract Medical Markdown CODE/ sections from an entry as JSON (read-only, derived)"
    )]
    Extract {
        #[arg(help = "Journal entry filename (or LATEST, LATEST^, LATEST~N)")]
        filename: String,
    },
    #[command(aliases = ["draft", "review"], about = "Review MCP-authored drafts (ADR-0007): list, approve, or reject")]
    Drafts {
        #[arg(
            long,
            conflicts_with = "reject",
            help = "Approve a draft by filename: strips the draft marker, stages, and commits it"
        )]
        approve: Option<String>,
        #[arg(
            long,
            conflicts_with = "approve",
            help = "Reject a draft by filename: deletes the uncommitted file"
        )]
        reject: Option<String>,
    },
}

pub fn run(command: JournalCommands) -> Result<()> {
    if !PathBuf::from(".gitehr").exists() {
        anyhow::bail!(
            "Not a GitEHR repository (or not in the repository root). Run 'gitehr store init' to create a new repository."
        );
    }

    match command {
        JournalCommands::Add { text, file } => add::run(text, file),
        JournalCommands::List => list::run(),
        JournalCommands::Show {
            filename,
            raw,
            metadata,
            structured,
        } => show::run(filename, raw, metadata, structured),
        JournalCommands::Extract { filename } => extract::run(filename),
        JournalCommands::Drafts { approve, reject } => {
            draft::run(Path::new("."), approve.as_deref(), reject.as_deref())
        }
    }
}

// ── Core data structures ──────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEntry {
    pub timestamp: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub documents: Option<Vec<DocumentRef>>,
    /// True while an entry is a machine-authored draft (ADR-0007): written to
    /// disk but not committed, pending human approval. Never present on a
    /// committed entry - approval strips it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mcp_draft: bool,
}

/// A reference from a journal entry to a Document in the record.
/// The sha256 is a verifiability proof: for a file Document it hashes the
/// file itself, for a directory Document it hashes the manifest (ADR-0003).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentRef {
    pub path: String,
    pub sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_filename: Option<String>,
    /// Fields this version does not model, kept so rewriting a typed-state
    /// file never erases a `provenance.document_ref` field written by a newer
    /// GitEHR (R93).
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_yaml_ng::Value>,
}

/// Parsed journal entry with metadata and content
pub struct ParsedEntry {
    pub filename: String,
    pub metadata: JournalEntry,
    pub content: String,
}

// ── Entry resolution (LATEST syntax) ─────────────────────────────────────────

/// Committed journal entry filenames, sorted newest-first.
pub fn sorted_entries() -> Result<Vec<String>> {
    let dir = PathBuf::from("journal");
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut entries: Vec<String> = fs::read_dir(&dir)?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if is_journal_entry_file(&name) {
                Some(name)
            } else {
                None
            }
        })
        .collect();

    entries.sort();
    entries.reverse();
    Ok(entries)
}

/// Splits an entry reference into `(anchor, offset)`.
///
/// Recognised suffixes (applied after stripping the anchor):
///   `^`, `^^`, `^^^^` … → offset = number of carets
///   `~N`                → offset = N
///
/// Examples: `"LATEST"` → `("LATEST", 0)`, `"foo.md^^^"` → `("foo.md", 3)`,
/// `"foo.md~5"` → `("foo.md", 5)`.
fn parse_entry_ref(input: &str) -> Result<(&str, usize)> {
    // ~N suffix takes priority
    if let Some(tilde) = input.rfind('~') {
        let after = &input[tilde + 1..];
        if !after.is_empty() && after.chars().all(|c| c.is_ascii_digit()) {
            let n: usize = after.parse()?;
            return Ok((&input[..tilde], n));
        }
    }

    // trailing ^ characters
    let carets = input.chars().rev().take_while(|&c| c == '^').count();
    if carets > 0 {
        return Ok((&input[..input.len() - carets], carets));
    }

    Ok((input, 0))
}

/// Resolve a filename or LATEST expression to a concrete filename.
///
/// Anchor may be `LATEST` (most recent) or any literal filename.
/// Offset moves toward older entries: `LATEST^` = one before most recent,
/// `some-file.md~3` = three entries older than `some-file.md`.
pub fn resolve_entry(input: &str) -> Result<String> {
    let (anchor, offset) = parse_entry_ref(input)?;

    // No LATEST and no offset: a plain filename. Callers join it under
    // `journal/`, so it must not be able to reach outside the journal.
    if anchor != "LATEST" && offset == 0 {
        return bare_journal_filename(input)
            .map(str::to_string)
            .ok_or_else(|| anyhow::anyhow!("Invalid journal entry filename: {input}"));
    }

    let entries = sorted_entries()?;

    if entries.is_empty() {
        anyhow::bail!("no entries found");
    }

    let base_idx = if anchor == "LATEST" {
        0
    } else {
        entries
            .iter()
            .position(|e| e == anchor)
            .ok_or_else(|| anyhow::anyhow!("entry not found: {}", anchor))?
    };

    let target = base_idx + offset;
    entries.get(target).cloned().ok_or_else(|| {
        anyhow::anyhow!(
            "'{}' is out of range: only {} entr{}",
            input,
            entries.len(),
            if entries.len() == 1 { "y" } else { "ies" }
        )
    })
}

// ── Core helper functions (used by children and siblings) ────────────────────

/// Parse a journal file into metadata and content
pub fn parse_journal_file(path: &PathBuf) -> Result<ParsedEntry> {
    let filename = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();

    let file_content = fs::read_to_string(path)?;

    let parts: Vec<&str> = file_content.splitn(3, "---").collect();
    if parts.len() < 3 {
        anyhow::bail!("Invalid journal entry format: missing YAML front matter");
    }

    let yaml_content = parts[1].trim();
    let body_content = parts[2].trim().to_string();

    let metadata: JournalEntry = serde_yaml_ng::from_str(yaml_content)?;

    Ok(ParsedEntry {
        filename,
        metadata,
        content: body_content,
    })
}

pub fn is_journal_entry_file(filename: &str) -> bool {
    filename.contains('T') && filename.contains('-') && filename.ends_with(".md")
}

/// Parse every journal entry, oldest first. Entries that fail to parse are
/// skipped with a warning on stderr.
pub fn parsed_entries() -> Result<Vec<ParsedEntry>> {
    let journal_dir = PathBuf::from("journal");
    if !journal_dir.exists() {
        return Ok(Vec::new());
    }

    let mut paths: Vec<_> = fs::read_dir(&journal_dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .map(is_journal_entry_file)
                .unwrap_or(false)
        })
        .collect();
    paths.sort();

    let mut entries = Vec::new();
    for path in &paths {
        match parse_journal_file(path) {
            Ok(parsed) => entries.push(parsed),
            Err(e) => eprintln!("Warning: skipping {}: {}", path.display(), e),
        }
    }
    Ok(entries)
}

pub fn create_journal_entry(content: &str) -> Result<()> {
    create_journal_entry_with_documents(content, Vec::new(), &[])
}

/// Create a journal entry and commit it together with `co_commit_paths`
/// (repo-relative files the caller has already written and staged, such as
/// the Document files an entry refers to), so the entry never lands in
/// history without the files it describes.
pub fn create_journal_entry_with_documents(
    content: &str,
    documents: Vec<DocumentRef>,
    co_commit_paths: &[&str],
) -> Result<()> {
    let filename = create_journal_entry_at(
        Path::new("."),
        content,
        documents,
        contributor::get_current_contributor(),
        co_commit_paths,
    )?;
    println!("Created journal entry: {}", filename);
    Ok(())
}

/// Create a journal entry rooted at `repo_path`, without depending on the
/// process's current directory (the MCP server may be given a `--repo-path`
/// that differs from cwd). Writes the entry, stages it, and commits it
/// (along with any already-staged `co_commit_paths`), then returns the entry's repo-relative filename (e.g. `journal/<name>.md`).
/// If staging or committing fails, the entry is removed again.
///
/// Unlike [`create_journal_entry_with_documents`], this does not print to
/// stdout: an MCP server speaking JSON-RPC over stdio would have any stray
/// stdout output corrupt the protocol stream.
pub fn create_journal_entry_at(
    repo_path: &Path,
    content: &str,
    documents: Vec<DocumentRef>,
    author: Option<String>,
    co_commit_paths: &[&str],
) -> Result<String> {
    let relative_filename = write_journal_entry_at(repo_path, content, documents, author, false)?;

    let committed = git::git_add_in(repo_path, &relative_filename).and_then(|()| {
        let commit_message = format!("Journal entry: {relative_filename}");
        let mut paths: Vec<&str> = vec![&relative_filename];
        paths.extend_from_slice(co_commit_paths);
        git::git_commit_paths_in(repo_path, &commit_message, &paths)
    });
    // An entry that never reached history must not stay in the working tree,
    // where every reader would present it as part of the record. The
    // co-committed paths belong to the caller, which rolls them back itself.
    if let Err(error) = committed {
        return Err(git::roll_back_new_paths_in(
            repo_path,
            &[&relative_filename],
            error,
        ));
    }

    Ok(relative_filename)
}

pub(crate) fn write_journal_entry(content: &str) -> Result<String> {
    write_journal_entry_at(
        Path::new("."),
        content,
        Vec::new(),
        contributor::get_current_contributor(),
        false,
    )
}

fn write_journal_entry_at(
    repo_path: &Path,
    content: &str,
    documents: Vec<DocumentRef>,
    author: Option<String>,
    mcp_draft: bool,
) -> Result<String> {
    let entry = JournalEntry {
        timestamp: Utc::now(),
        author,
        documents: if documents.is_empty() {
            None
        } else {
            Some(documents)
        },
        mcp_draft,
    };

    let relative_filename = format!(
        "journal/{}-{}.md",
        entry.timestamp.format("%Y%m%dT%H%M%S%.3fZ"),
        Uuid::new_v4()
    );

    let yaml = serde_yaml_ng::to_string(&entry)?;
    let file_content = format!("---\n{}---\n\n{}", yaml, content);

    // Resolve the explicitly selected repository root before checking paths within it.
    let path = repo_path.canonicalize()?.join(&relative_filename);
    typed_state::refuse_symlinked_path(&path)?;
    let mut builder = tempfile::Builder::new();
    builder.prefix(".gitehr-journal-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Match fs::write's creation mode; the OS still applies umask/default ACLs.
        builder.permissions(fs::Permissions::from_mode(0o666));
    }
    let mut temporary = builder.tempfile_in(path.parent().unwrap())?;
    temporary
        .write_all(file_content.as_bytes())
        .with_context(|| format!("Failed to write journal entry {}", path.display()))?;
    temporary
        .as_file()
        .sync_all()
        .with_context(|| format!("Failed to sync journal entry {}", path.display()))?;
    // Failed writes leave only a temporary file, removed on drop, never a partial entry.
    temporary
        .persist_noclobber(&path)
        .map_err(|error| error.error)
        .with_context(|| format!("Failed to publish journal entry {}", path.display()))?;

    Ok(relative_filename)
}

// ── MCP drafts (ADR-0007) ─────────────────────────────────────────────────────

/// Write an MCP-authored entry as an **uncommitted draft** (ADR-0007): the
/// file lands on disk with `mcp_draft: true` front matter, is not staged or
/// committed, and is pending human approval through
/// [`super::draft::run`]. Returns the draft's repo-relative filename.
///
/// The record's custody layer (git) stays free of machine-authored content
/// until a human approves the draft.
pub fn create_mcp_draft_entry(
    repo_path: &Path,
    content: &str,
    author: Option<String>,
) -> Result<String> {
    write_journal_entry_at(repo_path, content, Vec::new(), author, true)
}

/// Every unapproved MCP draft in `repo_path`, oldest first.
pub fn mcp_drafts(repo_path: &Path) -> Result<Vec<(String, ParsedEntry)>> {
    let journal_dir = repo_path.join("journal");
    refuse_symlink(&journal_dir)?;
    if !journal_dir.exists() {
        return Ok(Vec::new());
    }

    let mut drafts = Vec::new();
    for entry in fs::read_dir(&journal_dir)? {
        let entry = entry?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !is_journal_entry_file(name) || entry.file_type()?.is_symlink() {
            continue;
        }
        let Ok(parsed) = parse_journal_file(&path) else {
            continue;
        };
        if parsed.metadata.mcp_draft && !is_committed(repo_path, name)? {
            drafts.push((name.to_string(), parsed));
        }
    }
    drafts.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(drafts)
}

/// Whether `journal/<filename>` is already in the record (`HEAD`). A committed
/// entry is never a pending draft, whatever its front matter says (it may have
/// been committed with plain `git commit`, or received that way): it must not
/// be listed for review, approved (which rewrites it) or rejected (which
/// deletes it), because journal entries are append-only (ADR-0002).
fn is_committed(repo_path: &Path, filename: &str) -> Result<bool> {
    git::git_path_committed_in(repo_path, &format!("journal/{filename}"))
}

/// Accept a draft filename either bare (`<name>.md`, as `journal drafts`
/// lists it) or repo-relative (`journal/<name>.md`, as the MCP tool reports it).
/// Anything else (separators, `..`, non-journal names) is refused so a
/// caller-supplied name can never leave `journal/` (R86).
fn draft_filename(filename: &str) -> Result<String> {
    match bare_journal_filename(filename) {
        Some(name) if is_journal_entry_file(name) => Ok(name.to_string()),
        _ => anyhow::bail!("Invalid draft filename: {filename}"),
    }
}

/// `name` as a bare filename inside `journal/`, with an optional `journal/`
/// prefix removed. Anything that could reach outside the journal (a path
/// separator, `..`, an absolute path) gives `None`.
fn bare_journal_filename(name: &str) -> Option<&str> {
    let name = name.strip_prefix("journal/").unwrap_or(name);
    let mut components = Path::new(name).components();
    let is_bare = matches!(
        (components.next(), components.next()),
        (Some(std::path::Component::Normal(_)), None)
    );
    (is_bare && !name.contains(['/', '\\'])).then_some(name)
}

/// Refuse a path that is itself a symlink, live or dangling.
fn refuse_symlink(path: &Path) -> Result<()> {
    match path.symlink_metadata() {
        Ok(m) if m.file_type().is_symlink() => {
            anyhow::bail!("Refusing to access through symlink {}", path.display())
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("Failed to inspect {}", path.display())),
    }
}

/// Resolve a draft's path under `journal/`, refusing symlinked directory or file.
fn draft_path(repo_path: &Path, filename: &str) -> Result<(String, PathBuf)> {
    let filename = draft_filename(filename)?;
    let journal_dir = repo_path.join("journal");
    refuse_symlink(&journal_dir)?;
    let path = journal_dir.join(&filename);
    refuse_symlink(&path)?;
    Ok((filename, path))
}

/// Split GitEHR-written entry text (`---\n<yaml>---\n<body>`) into its YAML
/// front matter and the remainder, which starts at the closing `---`.
fn split_front_matter(content: &str) -> Option<(&str, &str)> {
    let rest = content.strip_prefix("---\n")?;
    let end = if rest.starts_with("---\n") {
        0
    } else {
        rest.find("\n---\n")? + 1
    };
    Some(rest.split_at(end))
}

/// Remove the `mcp_draft: true` line from an entry's front matter, leaving
/// every other byte as written. Returns `None` when the front matter carries
/// no such marker. Only the front matter is touched, so a body that happens
/// to mention the marker is never altered, and fields GitEHR does not model
/// (such as an audit entry's `mcp_audit` block) survive approval.
fn clear_draft_marker(content: &str) -> Option<String> {
    let (yaml, rest) = split_front_matter(content)?;
    let mut found = false;
    let kept: String = yaml
        .split_inclusive('\n')
        .filter(|line| {
            let is_marker = !found && line.trim_end() == "mcp_draft: true";
            found |= is_marker;
            !is_marker
        })
        .collect();
    found.then(|| format!("---\n{kept}{rest}"))
}

/// Whether an entry's front matter carries an `mcp_audit` block (R33).
fn is_audit_entry(content: &str) -> bool {
    split_front_matter(content)
        .is_some_and(|(yaml, _)| yaml.lines().any(|line| line.starts_with("mcp_audit:")))
}

/// Approve a draft: strip `mcp_draft: true`, stage, and commit. The human
/// approver's identity is the git committer. Any pending audit drafts (R33)
/// are committed in the same commit, so the audit trail for an approved
/// machine action is preserved alongside the content it describes.
///
/// Only an uncommitted entry marked as a draft can be approved: anything
/// already in the record is refused, because approval rewrites the file and
/// journal entries are append-only (ADR-0002). If staging or committing
/// fails, every file is restored to its draft form and unstaged, so the
/// drafts are still pending and can be approved or rejected again.
pub fn approve_mcp_draft(repo_path: &Path, filename: &str) -> Result<()> {
    let (filename, path) = draft_path(repo_path, filename)?;
    if !path.is_file() {
        anyhow::bail!("Draft not found: journal/{filename}");
    }
    let relative = format!("journal/{filename}");
    if is_committed(repo_path, &filename)? {
        anyhow::bail!("{relative} is already committed to the record; refusing to modify it");
    }
    let original = fs::read_to_string(&path)?;
    let parsed = parse_journal_file(&path)?;
    let approved = clear_draft_marker(&original).filter(|_| parsed.metadata.mcp_draft);
    let Some(approved) = approved else {
        anyhow::bail!("{relative} is not an unapproved MCP draft; refusing to approve it");
    };

    // Rewrites to apply: (repo-relative path, draft text, approved text).
    let mut rewrites = vec![(relative, original, approved)];

    // Commit pending audit drafts in the same commit so the audit trail
    // travels with the content it describes.
    let mut audit_names = Vec::new();
    for entry in fs::read_dir(repo_path.join("journal"))? {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if name != filename && is_journal_entry_file(&name) && !entry.file_type()?.is_symlink() {
            audit_names.push(name);
        }
    }
    audit_names.sort();
    for name in audit_names {
        let audit_path = format!("journal/{name}");
        let Ok(content) = fs::read_to_string(repo_path.join(&audit_path)) else {
            continue;
        };
        if !is_audit_entry(&content) || is_committed(repo_path, &name)? {
            continue;
        }
        if let Some(cleared) = clear_draft_marker(&content) {
            rewrites.push((audit_path, content, cleared));
        }
    }

    let paths: Vec<&str> = rewrites.iter().map(|(p, _, _)| p.as_str()).collect();
    let mut written = 0;
    let result = rewrites
        .iter()
        .try_for_each(|(p, _, approved)| {
            // Counted before writing, so a write that fails part-way is
            // restored too.
            written += 1;
            fs::write(repo_path.join(p), approved)
                .with_context(|| format!("Failed to approve {p}"))?;
            git::git_add_in(repo_path, p)
        })
        .and_then(|()| {
            git::git_commit_paths_in(
                repo_path,
                &format!("Journal entry (approved MCP draft): {}", paths[0]),
                &paths,
            )
        });
    let Err(error) = result else {
        return Ok(());
    };

    // Nothing was committed: put every file back as a pending draft.
    let mut failures = Vec::new();
    if let Err(unstage_error) = git::git_unstage_new_paths_in(repo_path, &paths[..written]) {
        failures.push(format!("unstaging failed: {unstage_error}"));
    }
    for (p, original, _) in &rewrites[..written] {
        if let Err(restore_error) = fs::write(repo_path.join(p), original) {
            failures.push(format!("restoring {p} failed: {restore_error}"));
        }
    }
    if failures.is_empty() {
        Err(error)
    } else {
        Err(anyhow::anyhow!(
            "{error}\nRollback incomplete: {}",
            failures.join("; ")
        ))
    }
}

/// Reject a draft by deleting the file. The record only grows (ADR-0002): an
/// unapproved draft never entered the record, so deleting it loses nothing.
pub fn reject_mcp_draft(repo_path: &Path, filename: &str) -> Result<()> {
    let (filename, path) = draft_path(repo_path, filename)?;
    if !path.is_file() {
        anyhow::bail!("Draft not found: journal/{filename}");
    }
    if is_committed(repo_path, &filename)? {
        anyhow::bail!(
            "journal/{filename} is already committed to the record; refusing to delete it"
        );
    }
    let parsed = parse_journal_file(&path)?;
    if !parsed.metadata.mcp_draft {
        anyhow::bail!("journal/{filename} is not an unapproved MCP draft; refusing to delete it");
    }
    fs::remove_file(&path)?;
    Ok(())
}
