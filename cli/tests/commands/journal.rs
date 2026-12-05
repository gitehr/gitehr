// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::Result;
use chrono::Utc;
use regex::Regex;
use serial_test::serial;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

use gitehr::commands::journal::{
    approve_mcp_draft, create_journal_entry, create_mcp_draft_entry, mcp_drafts, parsed_entries,
    reject_mcp_draft, sorted_entries,
};

fn setup_with_git() -> Result<tempfile::TempDir> {
    let temp_dir = tempdir()?;
    std::env::set_current_dir(&temp_dir)?;
    fs::create_dir("journal")?;
    // Initialize git repository
    std::process::Command::new("git").args(["init"]).output()?;
    std::process::Command::new("git")
        .args(["config", "user.name", "Test User"])
        .output()?;
    std::process::Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .output()?;
    std::process::Command::new("git")
        .args(["config", "commit.gpgsign", "false"])
        .output()?;
    Ok(temp_dir)
}

#[test]
#[serial]
fn test_create_journal_entry() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let content = "Test entry";
    create_journal_entry(content)?;

    let entries: Vec<_> = fs::read_dir("journal")?.collect();
    assert_eq!(entries.len(), 1, "Expected one journal entry");

    let mut entries: Vec<_> = entries.into_iter().map(|e| e.unwrap()).collect();
    entries.sort_by_key(|e| e.file_name());
    let entry = &entries[0];
    let file_type = entry.file_type()?;
    assert!(file_type.is_file(), "Journal entry should be a file");
    let entry_path = entry.path();
    let filename = entry_path.file_name().unwrap().to_string_lossy();

    let re = Regex::new(r"^\d{8}T\d{6}\.\d{3}Z-[0-9a-f-]{36}\.md$").unwrap();
    assert!(
        re.is_match(&filename),
        "Filename should match expected format"
    );

    let file_content = fs::read_to_string(&entry_path)?;

    let yaml_content = file_content
        .split("---")
        .nth(1)
        .expect("No YAML front matter found");
    let entry: gitehr::commands::journal::JournalEntry = serde_yaml_ng::from_str(yaml_content)?;

    assert!(
        entry.timestamp <= Utc::now(),
        "Timestamp should be in the past"
    );
    assert!(file_content.contains(content), "Entry content not found");

    Ok(())
}

#[test]
#[serial]
fn journal_commit_leaves_unrelated_staged_changes_alone() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    fs::write("unrelated.txt", "keep staged")?;
    Command::new("git")
        .args(["add", "unrelated.txt"])
        .output()?;

    create_journal_entry("A journal entry")?;

    let committed = Command::new("git")
        .args(["show", "--format=", "--name-only", "HEAD"])
        .output()?;
    assert!(committed.status.success());
    let committed = String::from_utf8_lossy(&committed.stdout);
    assert!(committed.starts_with("journal/"));
    assert!(!committed.contains("unrelated.txt"));

    let staged = Command::new("git")
        .args(["diff", "--cached", "--name-only"])
        .output()?;
    assert!(staged.status.success());
    assert_eq!(
        String::from_utf8_lossy(&staged.stdout).trim(),
        "unrelated.txt"
    );
    Ok(())
}

#[test]
#[serial]
fn test_entries_sorted_newest_first() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    create_journal_entry("First entry")?;
    std::thread::sleep(std::time::Duration::from_millis(10));
    create_journal_entry("Second entry")?;

    let sorted = sorted_entries()?;
    assert_eq!(sorted.len(), 2, "Expected two entries");

    // sorted_entries returns newest-first, so the most recent is index 0.
    let newest_path = std::path::Path::new("journal").join(&sorted[0]);
    let newest_content = fs::read_to_string(&newest_path)?;
    assert!(
        newest_content.contains("Second entry"),
        "Newest entry should be the most recently created"
    );

    let oldest_path = std::path::Path::new("journal").join(&sorted[1]);
    let oldest_content = fs::read_to_string(&oldest_path)?;
    assert!(
        oldest_content.contains("First entry"),
        "Oldest entry should be the first created"
    );

    Ok(())
}

#[test]
#[serial]
fn test_parsed_entries_reads_back_content() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    create_journal_entry("First entry")?;
    std::thread::sleep(std::time::Duration::from_millis(10));
    create_journal_entry("Second entry")?;

    // parsed_entries returns oldest-first.
    let parsed = parsed_entries()?;
    assert_eq!(parsed.len(), 2, "Expected two parsed entries");
    assert_eq!(parsed[0].content, "First entry");
    assert_eq!(parsed[1].content, "Second entry");

    // Timestamps are recorded and ordered.
    assert!(
        parsed[0].metadata.timestamp <= parsed[1].metadata.timestamp,
        "Entries parsed oldest-first should have non-decreasing timestamps"
    );

    Ok(())
}

#[test]
#[serial]
fn test_timestamp_uniqueness_and_ordering() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    for i in 0..5 {
        create_journal_entry(&format!("Entry {}", i))?;
        std::thread::sleep(std::time::Duration::from_millis(2));
    }

    let mut timestamps = Vec::new();
    for entry in fs::read_dir("journal")? {
        let filename = entry?.file_name().into_string().unwrap();
        let timestamp = filename.split('-').next().unwrap();
        timestamps.push(timestamp.to_string());
    }

    assert_eq!(timestamps.len(), 5, "Should have exactly 5 entries");

    let unique_timestamps: std::collections::HashSet<_> = timestamps.iter().cloned().collect();
    assert_eq!(
        timestamps.len(),
        unique_timestamps.len(),
        "All timestamps should be unique"
    );

    Ok(())
}

#[test]
#[serial]
fn journal_extracts_medical_markdown_as_json() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    fs::create_dir(".gitehr")?;
    fs::write(
        "journal/entry.md",
        "---\ntimestamp: 2026-10-17T00:00:00Z\n---\nPC/ chest pain\nOE/ alert\n    RS/ clear\n",
    )?;

    let output = Command::new(env!("CARGO_BIN_EXE_gitehr"))
        .args(["journal", "extract", "entry.md"])
        .output()?;
    assert!(output.status.success());

    let extracted: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(extracted["PC"]["notes"], "chest pain");
    assert_eq!(extracted["OE"]["RS"], "clear");
    assert_eq!(extracted["_source_map"]["OE.RS"], 3);
    Ok(())
}

#[test]
#[serial]
fn journal_show_structured_matches_extract() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    fs::create_dir(".gitehr")?;
    fs::write(
        "journal/entry.md",
        "---\ntimestamp: 2026-10-17T00:00:00Z\n---\nPC/ chest pain\n",
    )?;
    let original = fs::read("journal/entry.md")?;

    let shown = Command::new(env!("CARGO_BIN_EXE_gitehr"))
        .args(["journal", "show", "entry.md", "--structured"])
        .output()?;
    assert!(shown.status.success());
    let extracted = Command::new(env!("CARGO_BIN_EXE_gitehr"))
        .args(["journal", "extract", "entry.md"])
        .output()?;
    assert_eq!(shown.stdout, extracted.stdout);
    assert_eq!(fs::read("journal/entry.md")?, original);

    let conflict = Command::new(env!("CARGO_BIN_EXE_gitehr"))
        .args(["journal", "show", "entry.md", "--structured", "--raw"])
        .output()?;
    assert!(!conflict.status.success());
    Ok(())
}

// ── ADR-0007: MCP drafts ──────────────────────────────────────────────────────

#[test]
#[serial]
fn mcp_draft_full_lifecycle() -> Result<()> {
    let temp = tempdir().unwrap();
    std::env::set_current_dir(&temp)?;

    fs::create_dir_all("journal")?;
    fs::create_dir_all(".gitehr")?;
    fs::write(
        ".gitehr/contributors.json",
        r#"{"contributors":{},"current_contributor":null}"#,
    )?;
    Command::new("git").args(["init"]).output()?;
    Command::new("git")
        .args(["config", "user.name", "Dr Jones"])
        .output()?;
    Command::new("git")
        .args(["config", "user.email", "jones@example.org"])
        .output()?;
    Command::new("git")
        .args(["config", "commit.gpgsign", "false"])
        .output()?;

    // Write a draft (as the MCP tool would).
    let filename = create_mcp_draft_entry(
        Path::new("."),
        "AI-drafted note",
        Some("assistant-x".into()),
    )?;

    // Draft exists, is marked, and nothing is committed.
    let drafts = mcp_drafts(Path::new("."))?;
    assert_eq!(drafts.len(), 1, "one pending draft");
    assert!(fs::read_to_string(&filename)?.contains("mcp_draft: true"));
    let log = Command::new("git").args(["log", "--oneline"]).output()?;
    assert_eq!(
        String::from_utf8_lossy(&log.stdout).lines().count(),
        0,
        "draft must not be committed"
    );

    // Approve: marker stripped, staged, committed, committer is the human.
    approve_mcp_draft(Path::new("."), &filename)?;
    let committed = fs::read_to_string(&filename)?;
    assert!(
        !committed.contains("mcp_draft"),
        "approval strips the marker"
    );
    let log = Command::new("git").args(["log", "--oneline"]).output()?;
    assert_eq!(
        String::from_utf8_lossy(&log.stdout).lines().count(),
        1,
        "approval commits"
    );
    assert!(mcp_drafts(Path::new("."))?.is_empty(), "no drafts remain");

    Ok(())
}

#[test]
#[serial]
fn mcp_draft_reject_deletes_the_file() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    fs::create_dir_all(".gitehr")?;

    let filename = create_mcp_draft_entry(Path::new("."), "bad draft", None)?;
    reject_mcp_draft(Path::new("."), &filename)?;

    assert!(!Path::new(&filename).exists());
    assert!(mcp_drafts(Path::new("."))?.is_empty());

    // Refusing to delete a committed entry: write a normal entry, then reject it.
    create_journal_entry("real entry")?;
    let entries = parsed_entries()?;
    let committed_name = &entries[0].filename;
    assert!(
        reject_mcp_draft(Path::new("."), committed_name).is_err(),
        "reject must refuse non-draft entries"
    );
    assert!(Path::new("journal").join(committed_name).exists());
    Ok(())
}

#[test]
fn mcp_draft_review_refuses_traversal_filenames() -> Result<()> {
    let repo = tempdir()?;
    let outside = repo.path().join("victim.md");
    fs::create_dir(repo.path().join("journal"))?;
    fs::write(&outside, "---\nmcp_draft: true\n---\nkeep me")?;

    for bad in [
        "../victim.md",
        "journal/../victim.md",
        "sub/2026-01-01T00-00-00.md",
        "..\\victim.md",
        "notes.md",
    ] {
        assert!(
            approve_mcp_draft(repo.path(), bad).is_err(),
            "approve {bad}"
        );
        assert!(reject_mcp_draft(repo.path(), bad).is_err(), "reject {bad}");
    }
    assert!(outside.exists());
    assert!(fs::read_to_string(&outside)?.contains("keep me"));
    Ok(())
}

#[cfg(unix)]
#[test]
fn mcp_draft_review_refuses_symlinks() -> Result<()> {
    use std::os::unix::fs::symlink;

    let repo = tempdir()?;
    let target = tempdir()?;
    let victim = target.path().join("victim.md");
    fs::write(&victim, "---\nmcp_draft: true\n---\nkeep me")?;
    let name = "2026-01-01T00-00-00.md";

    // Live and dangling file symlinks inside journal/.
    fs::create_dir(repo.path().join("journal"))?;
    let link = repo.path().join("journal").join(name);
    symlink(&victim, &link)?;
    assert!(approve_mcp_draft(repo.path(), name).is_err());
    assert!(reject_mcp_draft(repo.path(), name).is_err());
    assert!(mcp_drafts(repo.path())?.is_empty(), "symlink is not listed");
    fs::remove_file(&link)?;
    symlink(target.path().join("missing.md"), &link)?;
    assert!(approve_mcp_draft(repo.path(), name).is_err());
    assert!(reject_mcp_draft(repo.path(), name).is_err());
    assert!(victim.exists());
    assert!(fs::read_to_string(&victim)?.contains("keep me"));

    // Live and dangling journal/ directory symlinks.
    let other = tempdir()?;
    fs::write(
        other.path().join(name),
        "---\nmcp_draft: true\n---\nkeep me",
    )?;
    for dir_target in [other.path().to_path_buf(), other.path().join("missing")] {
        let repo2 = tempdir()?;
        symlink(&dir_target, repo2.path().join("journal"))?;
        assert!(mcp_drafts(repo2.path()).is_err());
        assert!(approve_mcp_draft(repo2.path(), name).is_err());
        assert!(reject_mcp_draft(repo2.path(), name).is_err());
    }
    assert!(other.path().join(name).exists());
    Ok(())
}

#[cfg(unix)]
#[test]
fn journal_writes_refuse_live_and_dangling_directory_symlinks() -> Result<()> {
    use gitehr::commands::journal::create_journal_entry_at;
    use std::os::unix::fs::symlink;
    for dangling in [false, true] {
        let temp = tempdir()?;
        let outside = temp.path().join("outside");
        if !dangling {
            fs::create_dir(&outside)?;
        }
        symlink(&outside, temp.path().join("journal"))?;
        let error = create_mcp_draft_entry(temp.path(), "draft", None).unwrap_err();
        assert!(error.to_string().contains("symlink"));
        let error =
            create_journal_entry_at(temp.path(), "entry", Vec::new(), None, &[]).unwrap_err();
        assert!(error.to_string().contains("symlink"));
        if !dangling {
            assert_eq!(fs::read_dir(&outside)?.count(), 0);
        } else {
            assert!(!outside.exists());
        }
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn journal_atomic_publication_preserves_normal_creation_permissions() -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempdir()?;
    fs::create_dir(temp.path().join("journal"))?;
    let reference = temp.path().join("journal/reference.txt");
    fs::write(&reference, "reference")?;
    let filename = create_mcp_draft_entry(temp.path(), "draft", None)?;
    assert_eq!(
        fs::metadata(temp.path().join(filename))?
            .permissions()
            .mode(),
        fs::metadata(reference)?.permissions().mode()
    );
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
#[serial]
fn journal_partial_write_failure_leaves_no_entry_or_temporary_file() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    fs::create_dir(".gitehr")?;
    // Limit only the child and ignore SIGXFSZ so write_all gets EFBIG after a prefix.
    let output = Command::new("bash")
        .args([
            "-c",
            "trap '' XFSZ; ulimit -f 1; exec \"$@\"",
            "journal-write-test",
        ])
        .args([env!("CARGO_BIN_EXE_gitehr"), "journal", "add"])
        .arg("Clinical narrative. ".repeat(1024))
        .output()?;
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Failed to write journal entry"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("File too large"));
    assert_eq!(fs::read_dir("journal")?.count(), 0);
    let staged = Command::new("git").args(["ls-files", "--stage"]).output()?;
    assert!(staged.status.success());
    assert!(staged.stdout.is_empty());
    Ok(())
}

#[test]
#[serial]
fn journal_failed_commit_leaves_no_entry_behind() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    super::fail_later_commits()?;

    let error = create_journal_entry("Never committed")
        .unwrap_err()
        .to_string();

    // Readers work from the working tree, so an uncommitted entry left in
    // journal/ would be shown as part of the record.
    assert!(!error.contains("Rollback incomplete"), "{error}");
    assert!(fs::read_dir("journal")?.next().is_none());
    let status = Command::new("git")
        .args(["status", "--porcelain", "--untracked-files=all"])
        .output()?;
    assert_eq!(String::from_utf8(status.stdout)?, "");
    Ok(())
}

/// Write a pending MCP audit draft (R33) the way the MCP server does, with a
/// body that mentions the draft marker.
fn write_audit_draft(name: &str) -> Result<String> {
    let path = format!("journal/{name}");
    fs::write(
        &path,
        "---\ntimestamp: 2026-01-01T00:00:00Z\nauthor: mcp-server\nmcp_draft: true\nmcp_audit:\n  method: tools/call\n  tool: add_journal_entry\n  result: success\n---\n\n# MCP Audit Log\n\n**Detail**: wrote mcp_draft: true\n",
    )?;
    Ok(path)
}

fn porcelain_status() -> Result<String> {
    let status = Command::new("git")
        .args(["status", "--porcelain", "--untracked-files=all"])
        .output()?;
    Ok(String::from_utf8(status.stdout)?)
}

#[test]
#[serial]
fn mcp_draft_approve_refuses_entries_already_in_the_record() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    fs::create_dir_all(".gitehr")?;

    create_journal_entry("real entry")?;
    let name = parsed_entries()?[0].filename.clone();
    let path = Path::new("journal").join(&name);
    let before = fs::read_to_string(&path)?;

    // A committed entry is append-only, even if its front matter claims to
    // be a draft: approval would rewrite and recommit it.
    let error = approve_mcp_draft(Path::new("."), &name).unwrap_err();
    assert!(error.to_string().contains("already committed"), "{error}");
    fs::write(&path, before.replacen("---\n", "---\nmcp_draft: true\n", 1))?;
    let error = approve_mcp_draft(Path::new("."), &name).unwrap_err();
    assert!(error.to_string().contains("already committed"), "{error}");
    fs::write(&path, &before)?;

    // An uncommitted entry that is not a draft is refused too.
    let stray = "journal/20260101T000000.000Z-stray.md";
    fs::write(
        stray,
        "---\ntimestamp: 2026-01-01T00:00:00Z\n---\n\nhand-written\n",
    )?;
    let error = approve_mcp_draft(Path::new("."), stray).unwrap_err();
    assert!(
        error.to_string().contains("not an unapproved MCP draft"),
        "{error}"
    );

    let log = Command::new("git").args(["log", "--oneline"]).output()?;
    assert_eq!(String::from_utf8_lossy(&log.stdout).lines().count(), 1);
    assert_eq!(fs::read_to_string(&path)?, before);
    Ok(())
}

#[test]
#[serial]
fn mcp_draft_approval_keeps_audit_front_matter_and_bodies() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    fs::create_dir_all(".gitehr")?;

    let draft = create_mcp_draft_entry(Path::new("."), "note quoting mcp_draft: true", None)?;
    let audit = write_audit_draft("20260101T000000.000Z-audit.md")?;
    approve_mcp_draft(Path::new("."), &draft)?;

    let approved = fs::read_to_string(&draft)?;
    assert!(
        approved.ends_with("note quoting mcp_draft: true"),
        "{approved}"
    );
    assert!(!approved.contains("\nmcp_draft"), "{approved}");
    let audit_text = fs::read_to_string(&audit)?;
    assert!(
        audit_text.contains("mcp_audit:\n  method: tools/call"),
        "{audit_text}"
    );
    assert!(audit_text.contains("wrote mcp_draft: true"), "{audit_text}");
    assert!(!audit_text.contains("\nmcp_draft"), "{audit_text}");
    assert_eq!(porcelain_status()?, "", "both committed together");
    assert!(mcp_drafts(Path::new("."))?.is_empty());

    // Approving an audit draft directly keeps its audit block as well.
    let audit = write_audit_draft("20260101T000001.000Z-audit.md")?;
    approve_mcp_draft(Path::new("."), &audit)?;
    let audit_text = fs::read_to_string(&audit)?;
    assert!(
        audit_text.contains("mcp_audit:\n  method: tools/call"),
        "{audit_text}"
    );
    Ok(())
}

#[test]
#[serial]
fn mcp_draft_failed_approval_leaves_drafts_pending() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    fs::create_dir_all(".gitehr")?;

    let draft = create_mcp_draft_entry(Path::new("."), "AI-drafted note", None)?;
    let audit = write_audit_draft("20260101T000000.000Z-audit.md")?;
    let draft_before = fs::read_to_string(&draft)?;
    let audit_before = fs::read_to_string(&audit)?;
    super::fail_later_commits()?;

    let error = approve_mcp_draft(Path::new("."), &draft).unwrap_err();
    assert!(
        !error.to_string().contains("Rollback incomplete"),
        "{error}"
    );

    // Without the restore, the stripped draft would read as an ordinary
    // entry that is neither committed nor listed for review.
    assert_eq!(fs::read_to_string(&draft)?, draft_before);
    assert_eq!(fs::read_to_string(&audit)?, audit_before);
    assert_eq!(mcp_drafts(Path::new("."))?.len(), 2);
    assert!(
        porcelain_status()?
            .lines()
            .all(|line| line.starts_with("??")),
        "nothing left staged"
    );
    Ok(())
}

#[test]
#[serial]
fn mcp_draft_committed_with_plain_git_is_not_pending() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    fs::create_dir_all(".gitehr")?;

    // A draft committed outside the review flow (`git commit -a`, or a
    // received repository) still carries `mcp_draft: true`, but it is now
    // part of the record and append-only.
    let name = create_mcp_draft_entry(Path::new("."), "machine-written", None)?;
    Command::new("git").args(["add", "--", &name]).output()?;
    Command::new("git")
        .args(["commit", "-q", "-m", "committed without review"])
        .output()?;
    let filename = name.trim_start_matches("journal/");
    let before = fs::read_to_string(&name)?;

    assert!(mcp_drafts(Path::new("."))?.is_empty());
    let error = reject_mcp_draft(Path::new("."), filename).unwrap_err();
    assert!(error.to_string().contains("already committed"), "{error}");
    let error = approve_mcp_draft(Path::new("."), filename).unwrap_err();
    assert!(error.to_string().contains("already committed"), "{error}");
    assert_eq!(fs::read_to_string(&name)?, before);
    Ok(())
}

#[test]
#[serial]
fn journal_show_and_extract_stay_inside_the_journal() -> Result<()> {
    let temp_dir = setup_with_git()?;
    fs::create_dir(".gitehr")?;
    fs::write(
        ".gitehr/secret.md",
        "---\ntimestamp: 2026-01-01T00:00:00Z\n---\nsecret\n",
    )?;
    fs::write(
        "journal/entry.md",
        "---\ntimestamp: 2026-10-17T00:00:00Z\n---\nvisible\n",
    )?;
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_gitehr"))
            .args(args)
            .current_dir(temp_dir.path())
            .output()
    };

    for outside in [
        "../.gitehr/secret.md",
        "/etc/hostname",
        "journal/../.gitehr/secret.md",
    ] {
        for args in [
            vec!["journal", "show", outside, "--raw"],
            vec!["journal", "extract", outside],
        ] {
            let output = run(&args)?;
            assert!(!output.status.success(), "{args:?} succeeded");
            assert!(!String::from_utf8_lossy(&output.stdout).contains("secret"));
        }
    }

    // A bare name, or one with the `journal/` prefix, still works.
    for name in ["entry.md", "journal/entry.md"] {
        let output = run(&["journal", "show", name])?;
        assert!(output.status.success(), "{name}: {output:?}");
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "visible");
    }
    Ok(())
}
