// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::Result;
use serial_test::serial;
use std::fs;

use gitehr::commands::allergies::{AllergySeverity, AllergyStatus, add, inactive, list};
use gitehr::commands::journal::parsed_entries;

fn setup_with_git() -> Result<tempfile::TempDir> {
    let temp_dir = tempfile::tempdir()?;
    std::env::set_current_dir(&temp_dir)?;
    fs::create_dir(".gitehr")?;
    fs::create_dir("journal")?;
    fs::create_dir("state")?;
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
fn allergy_add_writes_active_state_and_journal_entry() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let allergy = add("Penicillin", "Rash", AllergySeverity::High, None, None)?;
    assert!(allergy.id.starts_with("ALG-"));

    let active = list(false)?;
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].agent, "Penicillin");
    assert_eq!(active[0].reaction, "Rash");
    assert_eq!(active[0].severity, AllergySeverity::High);
    assert_eq!(active[0].status, AllergyStatus::Active);

    let entries = parsed_entries()?;
    assert_eq!(entries.len(), 1);
    assert!(entries[0].content.contains("Added allergy: Penicillin"));

    Ok(())
}

#[test]
#[serial]
fn allergy_inactive_hides_from_active_list_but_keeps_history() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let allergy = add("Penicillin", "Rash", AllergySeverity::High, None, None)?;
    inactive(&allergy.id, Some("Entered in error"))?;

    assert!(list(false)?.is_empty());
    let all = list(true)?;
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].status, AllergyStatus::Inactive);
    assert_eq!(all[0].inactive_reason.as_deref(), Some("Entered in error"));

    let entries = parsed_entries()?;
    assert_eq!(entries.len(), 2);

    Ok(())
}

#[test]
#[serial]
fn allergy_add_records_provenance_only_when_supplied() -> Result<()> {
    use gitehr::commands::typed_state::{EvidenceLevel, Provenance, SourceType};

    let _temp_dir = setup_with_git()?;

    let plain = add("Penicillin", "Rash", AllergySeverity::High, None, None)?;
    assert!(plain.provenance.is_none());

    let provenance = Provenance::from_parts(
        Some(SourceType::Sar),
        Some("Example GP Practice"),
        Some("ACQ-1"),
        None,
        Some(EvidenceLevel::Documented),
        None,
    )?;
    let sourced = add("Latex", "Hives", AllergySeverity::Low, None, provenance)?;
    let state = std::fs::read_to_string("state/allergies.md")?;
    assert!(state.contains("source_type: sar"));
    let reloaded = list(false)?;
    let found = reloaded.iter().find(|a| a.id == sourced.id).unwrap();
    assert_eq!(found.provenance, sourced.provenance);
    let plain_found = reloaded.iter().find(|a| a.id == plain.id).unwrap();
    assert!(plain_found.provenance.is_none());
    Ok(())
}

/// The state file and its journal entry must land in the same commit, with
/// nothing left staged (regression: the state file used to stay staged).
fn assert_committed_with_journal_entry(state_path: &str) -> Result<()> {
    let status = std::process::Command::new("git")
        .args(["status", "--porcelain", "--", state_path, "journal"])
        .output()?;
    assert!(
        status.stdout.is_empty(),
        "uncommitted after mutation: {}",
        String::from_utf8_lossy(&status.stdout)
    );
    let head = std::process::Command::new("git")
        .args(["show", "--name-only", "--format=", "HEAD"])
        .output()?;
    let files = String::from_utf8_lossy(&head.stdout);
    assert!(files.lines().any(|line| line == state_path), "{files}");
    assert!(
        files.lines().any(|line| line.starts_with("journal/")),
        "{files}"
    );
    Ok(())
}

#[test]
#[serial]
fn allergy_mutations_commit_state_with_journal_entry() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let allergy = add("Penicillin", "Rash", AllergySeverity::High, None, None)?;
    assert_committed_with_journal_entry("state/allergies.md")?;
    inactive(&allergy.id, Some("Tolerated rechallenge"))?;
    assert_committed_with_journal_entry("state/allergies.md")?;

    Ok(())
}

#[test]
#[serial]
fn allergy_journal_entries_identify_the_allergy_and_keep_blank_notes_out() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let allergy = add(
        "Penicillin",
        "Rash",
        AllergySeverity::Moderate,
        Some("   "),
        None,
    )?;
    inactive(&allergy.id, Some("Tolerated amoxicillin"))?;

    let entries = parsed_entries()?;
    assert_eq!(entries.len(), 2);
    assert!(entries[0].content.contains(&format!(
        "Added allergy: Penicillin - Rash, moderate ({})",
        allergy.id
    )));
    assert!(!entries[0].content.contains("Note:"));
    assert!(entries[1].content.contains(&format!(
        "Marked allergy inactive: Penicillin ({})",
        allergy.id
    )));
    assert!(entries[1].content.contains("Reason: Tolerated amoxicillin"));

    Ok(())
}

#[test]
#[serial]
fn allergy_inactive_refuses_an_allergy_already_inactive() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let allergy = add("Penicillin", "Rash", AllergySeverity::Moderate, None, None)?;
    let first = inactive(&allergy.id, Some("Tolerated amoxicillin"))?;
    let error = inactive(&allergy.id, None).unwrap_err().to_string();
    assert!(error.contains("already inactive"), "{error}");

    let all = list(true)?;
    assert_eq!(all[0].inactive_at, first.inactive_at);
    assert_eq!(
        all[0].inactive_reason.as_deref(),
        Some("Tolerated amoxicillin")
    );
    assert_eq!(parsed_entries()?.len(), 2);

    Ok(())
}

#[test]
#[serial]
fn allergy_mutations_refuse_duplicate_stored_ids() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    let first = add("Penicillin", "rash", AllergySeverity::Low, None, None)?;
    let second = add("Latex", "urticaria", AllergySeverity::Low, None, None)?;
    super::assert_duplicate_ids_refused("allergies.md", &first.id, &second.id, || {
        inactive(&first.id, None).map(|_| ())
    })
}

/// R91: a field this CLI does not recognise, whether on a record or at the top
/// of the front matter, must survive the next write instead of being erased.
#[test]
#[serial]
fn allergy_rewrite_preserves_unrecognised_fields() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    add("Penicillin", "Rash", AllergySeverity::High, None, None)?;
    let path = "state/allergies.md";
    let seeded = fs::read_to_string(path)?
        .replacen("---\n", "---\nfuture_top_level: kept\n", 1)
        .replacen("- id: ", "- future_record_field: kept\n  id: ", 1);
    assert!(seeded.contains("future_record_field"), "{seeded}");
    fs::write(path, &seeded)?;
    std::process::Command::new("git")
        .args(["commit", "-am", "Hand-edit state"])
        .output()?;

    add("Penicillin", "Rash", AllergySeverity::High, None, None)?;

    let content = fs::read_to_string(path)?;
    assert!(content.contains("future_top_level: kept"), "{content}");
    assert!(content.contains("future_record_field: kept"), "{content}");
    Ok(())
}

/// R93: a field this CLI does not recognise inside a nested `provenance` block
/// must survive the next write instead of being erased. `Provenance` is shared
/// by every typed-state family, so one family covers them all.
#[test]
#[serial]
fn allergy_rewrite_preserves_unrecognised_provenance_fields() -> Result<()> {
    use gitehr::commands::typed_state::{Provenance, SourceType};

    let _temp_dir = setup_with_git()?;
    let provenance = Provenance::from_parts(Some(SourceType::Sar), None, None, None, None, None)?;
    add(
        "Penicillin",
        "Rash",
        AllergySeverity::High,
        None,
        provenance,
    )?;
    let path = "state/allergies.md";
    let original = fs::read_to_string(path)?;
    let line = original
        .lines()
        .find(|line| line.trim_start() == "source_type: sar")
        .expect("provenance written");
    let indent = &line[..line.len() - line.trim_start().len()];
    let seeded = original.replacen(
        line,
        &format!("{line}\n{indent}future_provenance_field: kept"),
        1,
    );
    fs::write(path, &seeded)?;
    std::process::Command::new("git")
        .args(["commit", "-am", "Hand-edit state"])
        .output()?;

    add("Latex", "Hives", AllergySeverity::Low, None, None)?;

    let content = fs::read_to_string(path)?;
    assert!(
        content.contains("future_provenance_field: kept"),
        "{content}"
    );
    let stored = list(true)?;
    let sourced = stored.iter().find(|a| a.agent == "Penicillin").unwrap();
    let extra = &sourced.provenance.as_ref().unwrap().extra;
    assert_eq!(extra["future_provenance_field"].as_str(), Some("kept"));
    Ok(())
}
