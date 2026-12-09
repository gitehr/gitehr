// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::Result;
use serial_test::serial;
use std::fs;

use gitehr::commands::journal::parsed_entries;
use gitehr::commands::vaccinations::{
    VaccinationInput, VaccinationStatus, add, entered_in_error, list,
};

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

fn vaccination_input() -> VaccinationInput {
    VaccinationInput {
        vaccine: "MMR".to_string(),
        date: "2026-06-30".to_string(),
        dose_sequence: Some(1),
        target_disease: vec![
            "measles".to_string(),
            "mumps".to_string(),
            "rubella".to_string(),
        ],
        anatomical_site: Some("left deltoid".to_string()),
        route: Some("intramuscular".to_string()),
        product: Some("Priorix".to_string()),
        manufacturer: Some("GSK".to_string()),
        batch_number: Some("ABC123".to_string()),
        performer: Some("Nurse Example".to_string()),
        fhir_json: None,
        note: None,
        provenance: None,
    }
}

#[test]
#[serial]
fn vaccination_add_writes_state_and_journal_entry() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let vaccination = add(vaccination_input())?;
    assert!(vaccination.id.starts_with("VAC-"));

    let current = list(false)?;
    assert_eq!(current.len(), 1);
    assert_eq!(current[0].vaccine, "MMR");
    assert_eq!(current[0].date, "2026-06-30");
    assert_eq!(current[0].dose_sequence, Some(1));
    assert_eq!(current[0].anatomical_site.as_deref(), Some("left deltoid"));
    assert_eq!(current[0].product.as_deref(), Some("Priorix"));
    assert_eq!(current[0].batch_number.as_deref(), Some("ABC123"));
    assert_eq!(current[0].status, VaccinationStatus::Completed);

    let entries = parsed_entries()?;
    assert_eq!(entries.len(), 1);
    assert!(entries[0].content.contains("Recorded vaccination: MMR"));

    Ok(())
}

#[test]
#[serial]
fn vaccination_can_embed_fhir_r4_immunization_json() -> Result<()> {
    let temp_dir = setup_with_git()?;
    let fhir_path = temp_dir.path().join("mmr.fhir.json");
    fs::write(
        &fhir_path,
        r#"{
  "resourceType": "Immunization",
  "status": "completed",
  "vaccineCode": {
    "text": "MMR"
  },
  "occurrenceDateTime": "2026-06-30"
}
"#,
    )?;

    let mut input = vaccination_input();
    input.fhir_json = Some(fhir_path);
    let vaccination = add(input)?;

    assert_eq!(
        vaccination
            .fhir_r4
            .as_ref()
            .and_then(|value| value.get("resourceType"))
            .and_then(|value| value.as_str()),
        Some("Immunization")
    );

    Ok(())
}

#[test]
#[serial]
fn vaccination_entered_in_error_hides_from_default_list() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let vaccination = add(vaccination_input())?;
    entered_in_error(&vaccination.id, Some("Wrong patient"))?;

    assert!(list(false)?.is_empty());
    let all = list(true)?;
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].status, VaccinationStatus::EnteredInError);
    assert_eq!(
        all[0].entered_in_error_reason.as_deref(),
        Some("Wrong patient")
    );

    let entries = parsed_entries()?;
    assert_eq!(entries.len(), 2);

    Ok(())
}

#[test]
#[serial]
fn vaccination_add_records_provenance_only_when_supplied() -> Result<()> {
    use gitehr::commands::typed_state::{EvidenceLevel, Provenance, SourceType};

    let _temp_dir = setup_with_git()?;

    let plain = add(vaccination_input())?;
    assert!(plain.provenance.is_none());

    let provenance = Provenance::from_parts(
        Some(SourceType::PortalExtracted),
        Some("NHS App"),
        Some("ACQ-1"),
        None,
        Some(EvidenceLevel::Documented),
        None,
    )?;
    let mut input = vaccination_input();
    input.vaccine = "Influenza".to_string();
    input.provenance = provenance;
    let sourced = add(input)?;

    let state = fs::read_to_string("state/vaccinations.md")?;
    assert!(state.contains("source_type: portal-extracted"));
    let reloaded = list(false)?;
    let found = reloaded.iter().find(|v| v.id == sourced.id).unwrap();
    assert_eq!(found.provenance, sourced.provenance);
    let plain_found = reloaded.iter().find(|v| v.id == plain.id).unwrap();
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
fn vaccination_mutations_commit_state_with_journal_entry() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let vaccination = add(vaccination_input())?;
    assert_committed_with_journal_entry("state/vaccinations.md")?;
    entered_in_error(&vaccination.id, Some("Wrong patient"))?;
    assert_committed_with_journal_entry("state/vaccinations.md")?;

    Ok(())
}

#[test]
#[serial]
fn vaccination_journal_entries_identify_the_record_and_keep_blank_notes_out() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let mut input = vaccination_input();
    input.note = Some("   ".to_string());
    let vaccination = add(input)?;
    entered_in_error(&vaccination.id, Some("Wrong patient"))?;

    let entries = parsed_entries()?;
    assert_eq!(entries.len(), 2);
    assert!(entries[0].content.contains(&format!(
        "Recorded vaccination: MMR on 2026-06-30 ({})",
        vaccination.id
    )));
    assert!(!entries[0].content.contains("Note:"));
    assert!(entries[1].content.contains(&format!(
        "Marked vaccination entered in error: MMR on 2026-06-30 ({})",
        vaccination.id
    )));
    assert!(entries[1].content.contains("Reason: Wrong patient"));

    Ok(())
}

#[test]
#[serial]
fn vaccination_entered_in_error_refuses_a_record_already_marked() -> Result<()> {
    let _temp_dir = setup_with_git()?;

    let vaccination = add(vaccination_input())?;
    let first = entered_in_error(&vaccination.id, Some("Wrong patient"))?;
    let error = entered_in_error(&vaccination.id, None)
        .unwrap_err()
        .to_string();
    assert!(error.contains("already marked entered in error"), "{error}");

    let all = list(true)?;
    assert_eq!(all[0].entered_in_error_at, first.entered_in_error_at);
    assert_eq!(
        all[0].entered_in_error_reason.as_deref(),
        Some("Wrong patient")
    );
    assert_eq!(parsed_entries()?.len(), 2);

    Ok(())
}

/// A non-canonical date chrono would accept must not be stored verbatim (R43).
#[test]
#[serial]
fn vaccination_add_rejects_noncanonical_dates() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    for date in ["2026-6-30", " 2026-06-30", "+2026-06-30", "2026-06-30 "] {
        let mut input = vaccination_input();
        input.date = date.to_string();
        let error = add(input).unwrap_err();
        assert!(error.to_string().contains("YYYY-MM-DD"), "{date}: {error}");
    }
    assert!(list(true)?.is_empty());
    assert!(parsed_entries()?.is_empty());
    Ok(())
}

#[test]
#[serial]
fn vaccination_mutations_refuse_duplicate_stored_ids() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    let first = add(vaccination_input())?;
    let second = add(vaccination_input())?;
    super::assert_duplicate_ids_refused("vaccinations.md", &first.id, &second.id, || {
        entered_in_error(&first.id, None).map(|_| ())
    })
}

/// R91: a field this CLI does not recognise, whether on a record or at the top
/// of the front matter, must survive the next write instead of being erased.
#[test]
#[serial]
fn vaccination_rewrite_preserves_unrecognised_fields() -> Result<()> {
    let _temp_dir = setup_with_git()?;
    add(vaccination_input())?;
    let path = "state/vaccinations.md";
    let seeded = fs::read_to_string(path)?
        .replacen("---\n", "---\nfuture_top_level: kept\n", 1)
        .replacen("- id: ", "- future_record_field: kept\n  id: ", 1);
    assert!(seeded.contains("future_record_field"), "{seeded}");
    fs::write(path, &seeded)?;
    std::process::Command::new("git")
        .args(["commit", "-am", "Hand-edit state"])
        .output()?;

    add(vaccination_input())?;

    let content = fs::read_to_string(path)?;
    assert!(content.contains("future_top_level: kept"), "{content}");
    assert!(content.contains("future_record_field: kept"), "{content}");
    Ok(())
}
