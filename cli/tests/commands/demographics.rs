// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::Result;
use serial_test::serial;
use std::fs;

use gitehr::commands::demographics::{DemographicsUpdate, Identifier, load, update};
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
fn demographics_update_writes_state_and_journal_entry() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    update(DemographicsUpdate {
        title: Some("Mr".to_string()),
        full_name: Some("Alex Smith".to_string()),
        preferred_name: Some("Alex".to_string()),
        date_of_birth: Some("1970-01-01".to_string()),
        nhs_number: Some("1234567890".to_string()),
        note: Some("Updated patient demographics from registration form.".to_string()),
        ..DemographicsUpdate::default()
    })?;

    let demographics = load()?;
    assert_eq!(demographics.title.as_deref(), Some("Mr"));
    assert_eq!(demographics.full_name.as_deref(), Some("Alex Smith"));
    assert_eq!(demographics.date_of_birth.as_deref(), Some("1970-01-01"));
    assert_eq!(demographics.nhs_number.as_deref(), Some("1234567890"));
    assert!(
        demographics
            .identifiers
            .iter()
            .any(|id| id.id_type == "NHS" && id.value == "1234567890")
    );

    let entries = parsed_entries()?;
    assert_eq!(entries.len(), 1);
    // The note adds to the generated narrative rather than replacing it.
    assert_eq!(
        entries[0].content,
        "Updated demographics: Alex Smith (title, full name, preferred name, date of birth, NHS number)\n\nNote: Updated patient demographics from registration form."
    );

    Ok(())
}

#[test]
#[serial]
fn demographics_update_rejects_invalid_date() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let result = update(DemographicsUpdate {
        date_of_birth: Some("01/01/1970".to_string()),
        ..DemographicsUpdate::default()
    });

    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("YYYY-MM-DD"));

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
fn demographics_update_commits_state_with_journal_entry() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    update(DemographicsUpdate {
        full_name: Some("Alex Smith".to_string()),
        ..DemographicsUpdate::default()
    })?;
    assert_committed_with_journal_entry("state/demographics.md")?;

    Ok(())
}

#[test]
#[serial]
fn demographics_update_accepts_pristine_scaffold_template() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    fs::write(
        "state/demographics.md",
        "---\ntitle:\nfull_name:\npreferred_name:\naddress:\ndate_of_birth:\nnhs_number:\nidentifiers: []\n---\n",
    )?;

    update(DemographicsUpdate {
        full_name: Some("Alex Smith".to_string()),
        ..DemographicsUpdate::default()
    })?;
    assert_committed_with_journal_entry("state/demographics.md")?;

    Ok(())
}

#[test]
#[serial]
fn demographics_update_refuses_uncommitted_state_changes() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    fs::write(
        "state/demographics.md",
        "---\nfull_name: Hand edited\n---\n",
    )?;

    let error = update(DemographicsUpdate {
        full_name: Some("Alex Smith".to_string()),
        ..DemographicsUpdate::default()
    })
    .unwrap_err();
    assert!(error.to_string().contains("uncommitted changes"), "{error}");
    assert_eq!(
        fs::read_to_string("state/demographics.md")?,
        "---\nfull_name: Hand edited\n---\n"
    );

    Ok(())
}

#[test]
#[serial]
fn demographics_update_ignores_a_blank_note() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    update(DemographicsUpdate {
        address: Some("1 High Street".to_string()),
        note: Some("   ".to_string()),
        ..DemographicsUpdate::default()
    })?;

    let entries = parsed_entries()?;
    assert_eq!(entries[0].content, "Updated demographics (address)");
    Ok(())
}

#[test]
#[serial]
fn demographics_update_with_only_blank_fields_writes_nothing() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let error = update(DemographicsUpdate {
        title: Some("  ".to_string()),
        note: Some("Nothing actually changed".to_string()),
        ..DemographicsUpdate::default()
    })
    .unwrap_err()
    .to_string();

    assert!(error.contains("No demographic fields supplied"), "{error}");
    assert!(parsed_entries()?.is_empty());
    Ok(())
}

/// A non-canonical date of birth chrono would accept must not be stored
/// verbatim (R43).
#[test]
#[serial]
fn demographics_update_rejects_noncanonical_date_of_birth() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    for date in ["1970-1-1", " 1970-01-01", "+1970-01-01", "1970-01-01 "] {
        let error = update(DemographicsUpdate {
            date_of_birth: Some(date.to_string()),
            ..DemographicsUpdate::default()
        })
        .unwrap_err();
        assert!(error.to_string().contains("YYYY-MM-DD"), "{date}: {error}");
    }
    assert!(parsed_entries()?.is_empty());
    Ok(())
}

/// R91: a field this CLI does not recognise must survive the next write
/// instead of being erased.
#[test]
#[serial]
fn demographics_rewrite_preserves_unrecognised_fields() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    update(DemographicsUpdate {
        full_name: Some("Alex Smith".to_string()),
        ..DemographicsUpdate::default()
    })?;
    let path = "state/demographics.md";
    let seeded = fs::read_to_string(path)?.replacen("---\n", "---\nfuture_top_level: kept\n", 1);
    fs::write(path, &seeded)?;
    std::process::Command::new("git")
        .args(["commit", "-am", "Hand-edit state"])
        .output()?;

    update(DemographicsUpdate {
        preferred_name: Some("Alex".to_string()),
        ..DemographicsUpdate::default()
    })?;

    let content = fs::read_to_string(path)?;
    assert!(content.contains("future_top_level: kept"), "{content}");
    assert_eq!(load()?.extra["future_top_level"].as_str(), Some("kept"));
    Ok(())
}

/// R93: a field this CLI does not recognise inside an `identifiers` entry must
/// survive the next write, including restating the same value, and must not
/// stop the entry being matched by type when its value changes.
#[test]
#[serial]
fn demographics_rewrite_preserves_unrecognised_identifier_fields() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    update(DemographicsUpdate {
        nhs_number: Some("1234567890".to_string()),
        identifiers: vec![Identifier {
            id_type: "MRN".to_string(),
            value: "A1".to_string(),
            extra: Default::default(),
        }],
        ..DemographicsUpdate::default()
    })?;
    let path = "state/demographics.md";
    let original = fs::read_to_string(path)?;
    let seeded = original
        .replacen(
            "- type: NHS\n",
            "- type: NHS\n  future_nhs_field: kept\n",
            1,
        )
        .replacen(
            "- type: MRN\n",
            "- type: MRN\n  future_mrn_field: kept\n",
            1,
        );
    assert!(seeded.contains("future_nhs_field"), "{original}");
    assert!(seeded.contains("future_mrn_field"), "{original}");
    fs::write(path, &seeded)?;
    std::process::Command::new("git")
        .args(["commit", "-am", "Hand-edit state"])
        .output()?;

    // Restating the same NHS number keeps the entry's unrecognised fields.
    update(DemographicsUpdate {
        nhs_number: Some("1234567890".to_string()),
        ..DemographicsUpdate::default()
    })?;
    let content = fs::read_to_string(path)?;
    assert!(content.contains("future_nhs_field: kept"), "{content}");
    assert!(content.contains("future_mrn_field: kept"), "{content}");

    // A different MRN still replaces the entry of that type rather than adding
    // a second one; the fields described the old identifier, so they go with it.
    update(DemographicsUpdate {
        identifiers: vec![Identifier {
            id_type: "mrn".to_string(),
            value: "B2".to_string(),
            extra: Default::default(),
        }],
        ..DemographicsUpdate::default()
    })?;
    let demographics = load()?;
    assert_eq!(demographics.identifiers.len(), 2);
    let nhs = &demographics.identifiers[0];
    assert_eq!(nhs.extra["future_nhs_field"].as_str(), Some("kept"));
    let mrn = &demographics.identifiers[1];
    assert_eq!(mrn.value, "B2");
    assert!(mrn.extra.is_empty());
    Ok(())
}
