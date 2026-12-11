// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Client-side policy check over Git history (R40, see
//! `spec/repository-verification.md`). Asserts three invariants: no commit
//! ever modified, deleted, or renamed a committed journal entry (ADR-0002, the
//! record only grows), no commit ever changed the content of a committed
//! Document under `documents/` or `imaging/` (Documents are write-once), and
//! journal entries are added in timestamp order
//! (a new entry is never named earlier than one already in the record). It
//! also flags likely history rewrites against the branch's upstream:
//! divergence from it, or a forced update of its remote-tracking ref. Object
//! integrity is left to `git fsck`.

use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Output};

#[derive(Debug, PartialEq, Eq)]
pub struct Violation {
    pub commit: String,
    pub change: char,
    pub path: String,
}

/// The Document a path under `documents/` or `imaging/` belongs to: its first
/// path component below the root, which is either a single-file Document or a
/// directory Document (ADR-0003). `None` for other paths and for each root's
/// top-level `README.md`, which comes from the repository template.
fn document_of(path: &[u8]) -> Option<&[u8]> {
    let root_len = if path.starts_with(b"documents/") {
        "documents/".len()
    } else if path.starts_with(b"imaging/") {
        "imaging/".len()
    } else {
        return None;
    };
    let rest = &path[root_len..];
    if rest == b"README.md" {
        return None;
    }
    let name_len = rest
        .iter()
        .position(|byte| *byte == b'/')
        .unwrap_or(rest.len());
    Some(&path[..root_len + name_len])
}

/// One commit's changes, as (status letter, path) pairs.
struct CommitChanges {
    commit: String,
    changes: Vec<(char, Vec<u8>)>,
}

/// Parse NUL-delimited `git log --name-status --no-renames` output into
/// commits. `-z` preserves unusual pathnames instead of Git's quoted display
/// form, so a pathname cannot evade the check.
fn parse_commits(log: &[u8]) -> Vec<CommitChanges> {
    let mut commits: Vec<CommitChanges> = Vec::new();
    let mut pending_change = None;
    for field in log.split(|byte| *byte == b'\0') {
        if let Some(change) = pending_change.take() {
            if let Some(current) = commits.last_mut() {
                current.changes.push((change, field.to_vec()));
            }
            continue;
        }
        if let Some(hash) = field.strip_prefix(b"\x01") {
            commits.push(CommitChanges {
                commit: String::from_utf8_lossy(hash).trim().to_string(),
                changes: Vec::new(),
            });
            continue;
        }
        if field.is_empty() {
            continue;
        }
        pending_change = field
            .iter()
            .copied()
            .find(|byte| !byte.is_ascii_whitespace())
            .map(char::from);
    }
    commits
}

/// A Document's state while walking history, oldest commit first.
enum DocumentState {
    /// Committed, with the files it was committed with.
    Present(BTreeSet<Vec<u8>>),
    /// Removed in full from the working tree; its name cannot be reused.
    Removed,
}

/// Find every change that breaks the record's write-once rules, given
/// `--name-status` log output in oldest-first order.
///
/// - `journal/`: any change other than an addition (ADR-0002).
/// - Documents under `documents/` and `imaging/` are written once
///   (ADR-0003). A Document arrives as additions; afterwards, adding to it,
///   changing a file in it, deleting part of it, or re-adding its name after
///   removal is a violation. Removing a whole Document in one commit is not
///   reported, since whether that is allowed is still an open question in
///   `spec/repository-verification.md`.
fn parse_violations(log: &[u8]) -> Vec<Violation> {
    let mut violations = Vec::new();
    let mut documents: BTreeMap<Vec<u8>, DocumentState> = BTreeMap::new();
    for CommitChanges { commit, changes } in parse_commits(log) {
        let mut violation = |change: char, path: &[u8]| {
            violations.push(Violation {
                commit: commit.clone(),
                change,
                path: String::from_utf8_lossy(path).into_owned(),
            });
        };

        // A Document deleted in full by this commit is a whole removal, which
        // is not reported; any other deletion inside one is a partial change.
        let mut deleted: BTreeMap<&[u8], BTreeSet<&[u8]>> = BTreeMap::new();
        for (change, path) in &changes {
            if let (Some(document), 'D') = (document_of(path), change) {
                deleted.entry(document).or_default().insert(path);
            }
        }
        let removed_whole = |document: &[u8]| match documents.get(document) {
            Some(DocumentState::Present(files)) => deleted.get(document).is_some_and(|gone| {
                gone.len() == files.len() && files.iter().all(|f| gone.contains(f.as_slice()))
            }),
            _ => false,
        };

        let mut created: BTreeMap<&[u8], BTreeSet<Vec<u8>>> = BTreeMap::new();
        let mut removed: BTreeSet<&[u8]> = BTreeSet::new();
        for (change, path) in &changes {
            let change = *change;
            if path.starts_with(b"journal/") {
                if change != 'A' {
                    violation(change, path);
                }
                continue;
            }
            let Some(document) = document_of(path) else {
                continue;
            };
            match documents.get(document) {
                // A new Document arrives as additions. History cannot change
                // what it has not yet seen added (except in a shallow clone),
                // so a modification here is still reported.
                None => match change {
                    'A' => {
                        created.entry(document).or_default().insert(path.clone());
                    }
                    'M' | 'T' => violation(change, path),
                    _ => {}
                },
                Some(DocumentState::Present(_)) if change == 'D' && removed_whole(document) => {
                    removed.insert(document);
                }
                Some(_) => violation(change, path),
            }
        }
        for (document, files) in created {
            documents.insert(document.to_vec(), DocumentState::Present(files));
        }
        for document in removed {
            documents.insert(document.to_vec(), DocumentState::Removed);
        }
    }
    violations
}

/// Walk the whole history and return every change that breaks the write-once
/// rules for journal entries and Documents.
pub fn check_append_only(dir: &Path) -> Result<Vec<Violation>> {
    let output = Command::new("git")
        .current_dir(dir)
        .args([
            "log",
            "--reverse",
            "--no-renames",
            "--name-status",
            "-z",
            "--format=%x01%H%x00",
            "--",
            "journal",
            "documents",
            "imaging",
        ])
        .output()
        .context("Failed to run git")?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        // A repository with no commits yet has nothing to violate.
        if stderr.contains("does not have any commits") {
            return Ok(Vec::new());
        }
        anyhow::bail!("git log failed: {}", stderr.trim());
    }
    Ok(parse_violations(&output.stdout))
}

#[derive(Debug, PartialEq, Eq)]
pub struct OrderViolation {
    pub commit: String,
    pub path: String,
    pub latest_earlier: String,
}

/// The fixed-width UTC timestamp a journal filename starts with
/// (`%Y%m%dT%H%M%S%.3fZ-<uuid>.md`), or `None` for any other name.
fn entry_timestamp(name: &str) -> Option<&str> {
    let ts = name.split('-').next()?;
    (ts.len() == 20 && ts.ends_with('Z') && ts.as_bytes()[8] == b'T').then_some(ts)
}

/// Parse NUL-delimited `git log --name-only` output (oldest first) and report
/// each added entry whose timestamp precedes one added by an earlier commit.
/// Entries added by the same commit are not compared with each other.
fn parse_order_violations(log: &[u8]) -> Vec<OrderViolation> {
    let mut violations = Vec::new();
    let mut commit = String::new();
    let mut latest = String::new(); // newest timestamp from earlier commits
    let mut latest_in_commit = String::new();
    for field in log.split(|byte| *byte == b'\0') {
        if let Some(hash) = field.strip_prefix(b"\x01") {
            if latest_in_commit > latest {
                latest = std::mem::take(&mut latest_in_commit);
            }
            latest_in_commit.clear();
            commit = String::from_utf8_lossy(hash).trim().to_string();
            continue;
        }
        let field = field.strip_prefix(b"\n").unwrap_or(field);
        let Some(name) = field.strip_prefix(b"journal/") else {
            continue;
        };
        let name = String::from_utf8_lossy(name);
        let Some(ts) = entry_timestamp(&name) else {
            continue;
        };
        if ts < latest.as_str() {
            violations.push(OrderViolation {
                commit: commit.clone(),
                path: format!("journal/{name}"),
                latest_earlier: latest.clone(),
            });
        }
        if ts > latest_in_commit.as_str() {
            latest_in_commit = ts.to_string();
        }
    }
    violations
}

/// Walk the first-parent history and return every journal entry added with a
/// timestamp earlier than one already in the record. Merge commits are diffed
/// against their first parent, so entries brought in by a merge are checked
/// when they land; a genuinely concurrent writer can therefore be reported.
pub fn check_monotonic_order(dir: &Path) -> Result<Vec<OrderViolation>> {
    let output = git_output(
        dir,
        &[
            "log",
            "--first-parent",
            "-m",
            "--reverse",
            "--diff-filter=A",
            "--name-only",
            "-z",
            "--format=%x01%H%x00",
            "--",
            "journal",
        ],
    )?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("does not have any commits") {
            return Ok(Vec::new());
        }
        anyhow::bail!("git log failed: {}", stderr.trim());
    }
    Ok(parse_order_violations(&output.stdout))
}

fn git_output(dir: &Path, args: &[&str]) -> Result<Output> {
    Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .with_context(|| format!("Failed to run git {}", args.join(" ")))
}

fn git_stdout(dir: &Path, args: &[&str]) -> Result<String> {
    let output = git_output(dir, args)?;
    if !output.status.success() {
        anyhow::bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn upstream(dir: &Path) -> Result<Option<String>> {
    let output = git_output(dir, &["symbolic-ref", "--quiet", "--short", "HEAD"])?;
    if output.status.code() == Some(1) {
        return Ok(None);
    }
    if !output.status.success() {
        anyhow::bail!(
            "git symbolic-ref failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    let branch = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let upstream = git_stdout(
        dir,
        &[
            "for-each-ref",
            "--format=%(upstream:short)",
            &format!("refs/heads/{branch}"),
        ],
    )?;
    Ok((!upstream.is_empty()).then_some(upstream))
}

fn is_ancestor(dir: &Path, ancestor: &str, descendant: &str) -> Result<bool> {
    let output = git_output(dir, &["merge-base", "--is-ancestor", ancestor, descendant])?;
    match output.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => anyhow::bail!(
            "git merge-base failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ),
    }
}

/// Detect signs of a history rewrite relative to the current branch's
/// upstream. Returns one human-readable finding per problem; a branch with no
/// upstream (or a repository with no commits) has nothing to compare and
/// yields none.
pub fn check_history_rewrite(dir: &Path) -> Result<Vec<String>> {
    let mut findings = Vec::new();
    let Some(upstream) = upstream(dir)? else {
        return Ok(findings);
    };
    if !is_ancestor(dir, &upstream, "HEAD")? && !is_ancestor(dir, "HEAD", &upstream)? {
        findings.push(format!(
            "HEAD and {upstream} have diverged (history was rewritten or written concurrently)"
        ));
    }
    let reflog = git_stdout(dir, &["reflog", "show", "--format=%gs", &upstream])?;
    if reflog.lines().any(|l| l.contains("forced-update")) {
        findings.push(format!(
            "{upstream} was force-updated at some point (its reflog records a forced-update)"
        ));
    }
    Ok(findings)
}

fn describe(v: &Violation) -> String {
    let kind = match v.change {
        'M' => "modified",
        'D' => "deleted",
        'T' => "type-changed",
        'A' => "added under an already-committed Document",
        _ => "altered",
    };
    let short = &v.commit[..v.commit.len().min(12)];
    format!("{} {} in commit {}", v.path, kind, short)
}

/// Run every check against the repository at `dir` and return one
/// human-readable finding per problem; empty means the policy holds. Read-only.
pub fn findings(dir: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    out.extend(check_append_only(dir)?.iter().map(describe));
    for v in check_monotonic_order(dir)? {
        let short = &v.commit[..v.commit.len().min(12)];
        out.push(format!(
            "{} added out of order in commit {} (an entry stamped {} already exists)",
            v.path, short, v.latest_earlier
        ));
    }
    out.extend(check_history_rewrite(dir)?);
    Ok(out)
}

pub fn run() -> Result<()> {
    let dir = Path::new(".");
    let violations = check_append_only(dir)?;
    let rewrites = check_history_rewrite(dir)?;
    let misordered = check_monotonic_order(dir)?;
    for v in &misordered {
        let short = &v.commit[..v.commit.len().min(12)];
        eprintln!(
            "FAIL: {} added out of order in commit {} (an entry stamped {} already exists)",
            v.path, short, v.latest_earlier
        );
    }
    for finding in &rewrites {
        eprintln!("FAIL: {finding}");
    }
    if violations.is_empty() && rewrites.is_empty() && misordered.is_empty() {
        println!(
            "OK: no committed journal entry has been modified or deleted, no committed Document has been changed, and entries are in order."
        );
        return Ok(());
    }
    for v in &violations {
        eprintln!("FAIL: {}", describe(v));
    }
    anyhow::bail!(
        "{} append-only violation(s), {} history-rewrite finding(s) and {} ordering violation(s)",
        violations.len(),
        rewrites.len(),
        misordered.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_modify_and_delete_but_not_add() {
        let log = b"\x01aaa\0\0\nA\0journal/a.md\0\x01bbb\0\0\nM\0journal/a.md\0\nD\0journal/b.md\0\nM\0state/x.md\0";
        let v = parse_violations(log);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].change, 'M');
        assert_eq!(v[1].change, 'D');
        assert_eq!(v[1].commit, "bbb");
    }

    #[test]
    fn flags_changed_documents_but_not_added_or_deleted_ones() {
        let log = b"\x01aaa\0\0\nA\0documents/a.pdf\0\nA\0imaging/s/manifest.json\0\x01bbb\0\0\nM\0documents/a.pdf\0\nT\0imaging/s/manifest.json\0\nD\0documents/b.pdf\0\nM\0documents/README.md\0\nM\0imaging/README.md\0\nM\0documents/sub/README.md\0";
        let v = parse_violations(log);
        let paths: Vec<_> = v.iter().map(|v| (v.change, v.path.as_str())).collect();
        assert_eq!(
            paths,
            [
                ('M', "documents/a.pdf"),
                ('T', "imaging/s/manifest.json"),
                ('M', "documents/sub/README.md"),
            ]
        );
        assert!(v.iter().all(|v| v.commit == "bbb"));
    }

    #[test]
    fn flags_documents_altered_by_adding_reusing_or_partly_deleting() {
        let log = b"\x01aaa\0\0\nA\0documents/l.txt\0\nA\0imaging/s/1.dcm\0\nA\0imaging/s/2.dcm\0\nA\0imaging/t/1.dcm\0\nA\0imaging/t/2.dcm\0\
\x01bbb\0\0\nD\0documents/l.txt\0\nD\0imaging/t/1.dcm\0\nD\0imaging/t/2.dcm\0\
\x01ccc\0\0\nA\0documents/l.txt\0\
\x01ddd\0\0\nA\0imaging/s/3.dcm\0\
\x01eee\0\0\nD\0imaging/s/1.dcm\0";
        let v = parse_violations(log);
        let found: Vec<_> = v
            .iter()
            .map(|v| (v.commit.as_str(), v.change, v.path.as_str()))
            .collect();
        // Removing whole Documents (bbb) is not reported; re-adding a removed
        // Document's name, adding to a directory Document, and deleting part
        // of one all are.
        assert_eq!(
            found,
            [
                ("ccc", 'A', "documents/l.txt"),
                ("ddd", 'A', "imaging/s/3.dcm"),
                ("eee", 'D', "imaging/s/1.dcm"),
            ]
        );
    }

    const A: &str = "20260101T000000.000Z-aaaa.md";
    const B: &str = "20260102T000000.000Z-bbbb.md";

    #[test]
    fn accepts_entries_added_in_order() {
        let log = format!("\x01c1\0\0\njournal/{A}\0\x01c2\0\0\njournal/{B}\0");
        assert!(parse_order_violations(log.as_bytes()).is_empty());
    }

    #[test]
    fn flags_a_backdated_entry() {
        let log = format!("\x01c1\0\0\njournal/{B}\0\x01c2\0\0\njournal/{A}\0");
        let v = parse_order_violations(log.as_bytes());
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].commit, "c2");
        assert_eq!(v[0].path, format!("journal/{A}"));
        assert_eq!(v[0].latest_earlier, &B[..20]);
    }

    #[test]
    fn does_not_compare_entries_within_one_commit() {
        let log = format!("\x01c1\0\0\njournal/{B}\0journal/{A}\0");
        assert!(parse_order_violations(log.as_bytes()).is_empty());
    }

    #[test]
    fn flags_a_journal_path_with_a_newline() {
        let log = b"\x01aaa\0\0\nM\0journal/entry\nwith-newline.md\0";
        let v = parse_violations(log);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].path, "journal/entry\nwith-newline.md");
    }
}
