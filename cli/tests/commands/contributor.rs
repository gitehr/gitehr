// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::Result;
use serial_test::serial;
use std::fs;
use std::path::Path;
use tempfile::tempdir;

use gitehr::commands::contributor::{
    activate_contributor, add_contributor, deactivate_contributor, disable_contributor,
    enable_contributor, get_current_contributor, get_current_contributor_at,
};

fn setup() -> tempfile::TempDir {
    let temp_dir = tempdir().unwrap();
    let _ = std::env::set_current_dir(&temp_dir);
    fs::create_dir_all(".gitehr").ok();
    temp_dir
}

#[test]
#[serial]
fn test_add_contributor() -> Result<()> {
    let _temp_dir = setup();

    add_contributor(
        "doc001",
        "Dr. Smith",
        Some("Physician"),
        Some("smith@example.com"),
        None,
    )?;

    let config_path = Path::new(".gitehr/contributors.json");
    assert!(config_path.exists(), "contributors.json should be created");

    let content = fs::read_to_string(config_path)?;
    let config: serde_json::Value = serde_json::from_str(&content)?;

    assert!(
        config["contributors"]["doc001"].is_object(),
        "Contributor should exist"
    );
    assert_eq!(config["contributors"]["doc001"]["name"], "Dr. Smith");
    assert_eq!(config["contributors"]["doc001"]["role"], "Physician");
    assert_eq!(
        config["contributors"]["doc001"]["email"],
        "smith@example.com"
    );
    assert_eq!(config["contributors"]["doc001"]["enabled"], true);
    assert_eq!(config["contributors"]["doc001"]["active"], false);

    Ok(())
}

#[test]
#[serial]
fn test_add_contributor_with_minimal_info() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("nurse001", "Jane Doe", None, None, None)?;

    let content = fs::read_to_string(".gitehr/contributors.json")?;
    let config: serde_json::Value = serde_json::from_str(&content)?;

    assert!(config["contributors"]["nurse001"].is_object());
    assert_eq!(config["contributors"]["nurse001"]["name"], "Jane Doe");
    assert!(config["contributors"]["nurse001"]["role"].is_null());
    assert!(config["contributors"]["nurse001"]["email"].is_null());

    Ok(())
}

#[test]
#[serial]
fn test_add_duplicate_contributor_fails() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("doc001", "Dr. Smith", None, None, None)?;

    let result = add_contributor("doc001", "Different Name", None, None, None);
    assert!(result.is_err(), "Adding duplicate contributor should fail");

    Ok(())
}

#[test]
#[serial]
fn test_enable_contributor() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("doc001", "Dr. Smith", None, None, None)?;
    disable_contributor("doc001")?;

    let content = fs::read_to_string(".gitehr/contributors.json")?;
    let config: serde_json::Value = serde_json::from_str(&content)?;
    assert_eq!(config["contributors"]["doc001"]["enabled"], false);

    enable_contributor("doc001")?;

    let content = fs::read_to_string(".gitehr/contributors.json")?;
    let config: serde_json::Value = serde_json::from_str(&content)?;
    assert_eq!(config["contributors"]["doc001"]["enabled"], true);

    Ok(())
}

#[test]
#[serial]
fn test_disable_contributor() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("doc001", "Dr. Smith", None, None, None)?;
    disable_contributor("doc001")?;

    let content = fs::read_to_string(".gitehr/contributors.json")?;
    let config: serde_json::Value = serde_json::from_str(&content)?;

    assert_eq!(config["contributors"]["doc001"]["enabled"], false);
    assert_eq!(config["contributors"]["doc001"]["active"], false);

    Ok(())
}

#[test]
#[serial]
fn test_disable_deactivates_active_contributor() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("doc001", "Dr. Smith", None, None, None)?;
    activate_contributor("doc001")?;

    let content = fs::read_to_string(".gitehr/contributors.json")?;
    let config: serde_json::Value = serde_json::from_str(&content)?;
    assert_eq!(config["contributors"]["doc001"]["active"], true);

    disable_contributor("doc001")?;

    let content = fs::read_to_string(".gitehr/contributors.json")?;
    let config: serde_json::Value = serde_json::from_str(&content)?;
    assert_eq!(config["contributors"]["doc001"]["active"], false);
    assert!(
        config["current_contributor"].is_null(),
        "disabling the active contributor must clear current_contributor"
    );
    assert_eq!(
        get_current_contributor(),
        None,
        "a disabled contributor must not remain the author of new entries"
    );

    Ok(())
}

#[test]
#[serial]
fn test_disable_other_contributor_keeps_current() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("doc001", "Dr. Smith", None, None, None)?;
    add_contributor("doc002", "Dr. Jones", None, None, None)?;
    activate_contributor("doc001")?;
    disable_contributor("doc002")?;

    assert_eq!(get_current_contributor(), Some("doc001".to_string()));

    Ok(())
}

#[test]
#[serial]
fn test_stale_current_pointing_at_disabled_contributor_is_ignored() -> Result<()> {
    let temp_dir = setup();

    // The shape older `user disable` left behind: the contributor is
    // disabled but `current_contributor` still names it.
    fs::write(
        ".gitehr/contributors.json",
        r#"{
  "contributors": {
    "doc001": {
      "id": "doc001",
      "name": "Dr. Smith",
      "role": null,
      "email": null,
      "public_key": null,
      "enabled": false,
      "active": false,
      "added_at": "2026-01-01T00:00:00Z"
    }
  },
  "current_contributor": "doc001"
}"#,
    )?;

    assert_eq!(get_current_contributor(), None);
    assert_eq!(get_current_contributor_at(temp_dir.path()), None);

    Ok(())
}

#[test]
#[serial]
fn test_activate_contributor() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("doc001", "Dr. Smith", None, None, None)?;
    activate_contributor("doc001")?;

    let content = fs::read_to_string(".gitehr/contributors.json")?;
    let config: serde_json::Value = serde_json::from_str(&content)?;

    assert_eq!(config["contributors"]["doc001"]["active"], true);
    assert_eq!(config["current_contributor"], "doc001");

    Ok(())
}

#[test]
#[serial]
fn test_activate_disabled_contributor_fails() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("doc001", "Dr. Smith", None, None, None)?;
    disable_contributor("doc001")?;

    let result = activate_contributor("doc001");
    assert!(
        result.is_err(),
        "Activating disabled contributor should fail"
    );

    Ok(())
}

#[test]
#[serial]
fn test_activate_replaces_current_contributor() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("doc001", "Dr. Smith", None, None, None)?;
    add_contributor("doc002", "Dr. Jones", None, None, None)?;

    activate_contributor("doc001")?;

    let content = fs::read_to_string(".gitehr/contributors.json")?;
    let config: serde_json::Value = serde_json::from_str(&content)?;
    assert_eq!(config["contributors"]["doc001"]["active"], true);
    assert_eq!(config["contributors"]["doc002"]["active"], false);

    activate_contributor("doc002")?;

    let content = fs::read_to_string(".gitehr/contributors.json")?;
    let config: serde_json::Value = serde_json::from_str(&content)?;
    assert_eq!(config["contributors"]["doc001"]["active"], false);
    assert_eq!(config["contributors"]["doc002"]["active"], true);
    assert_eq!(config["current_contributor"], "doc002");

    Ok(())
}

#[test]
#[serial]
fn test_deactivate_contributor() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("doc001", "Dr. Smith", None, None, None)?;
    activate_contributor("doc001")?;
    deactivate_contributor()?;

    let content = fs::read_to_string(".gitehr/contributors.json")?;
    let config: serde_json::Value = serde_json::from_str(&content)?;

    assert_eq!(config["contributors"]["doc001"]["active"], false);
    assert!(config["current_contributor"].is_null());

    Ok(())
}

#[test]
#[serial]
fn test_get_current_contributor() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("doc001", "Dr. Smith", None, None, None)?;

    let current = get_current_contributor();
    assert!(current.is_none(), "No active contributor initially");

    activate_contributor("doc001")?;

    let current = get_current_contributor();
    assert_eq!(current, Some("doc001".to_string()));

    Ok(())
}

#[test]
#[serial]
fn test_contributor_has_timestamp() -> Result<()> {
    let _temp_dir = setup();

    add_contributor("doc001", "Dr. Smith", None, None, None)?;

    let content = fs::read_to_string(".gitehr/contributors.json")?;
    let config: serde_json::Value = serde_json::from_str(&content)?;

    let added_at = &config["contributors"]["doc001"]["added_at"];
    assert!(!added_at.is_null(), "added_at should be present");

    let time_str = added_at.as_str().unwrap();
    assert!(time_str.contains("T"), "Should be ISO 8601 format");
    assert!(time_str.contains("Z"), "Should be in UTC");

    Ok(())
}

#[test]
#[serial]
fn test_contributor_operations_fail_without_gitehr() -> Result<()> {
    let temp_dir = tempdir()?;
    std::env::set_current_dir(&temp_dir)?;

    let result = add_contributor("doc001", "Dr. Smith", None, None, None);
    assert!(result.is_err(), "Should fail without .gitehr directory");

    Ok(())
}

#[test]
#[serial]
fn contributor_rewrites_keep_unrecognised_fields() -> Result<()> {
    let _temp_dir = setup();
    add_contributor("alice", "Alice", None, None, None)?;

    // Fields a newer GitEHR might write, at the top level and on a contributor.
    let path = ".gitehr/contributors.json";
    let mut config: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    config["signing_policy"] = serde_json::json!("required");
    config["contributors"]["alice"]["gmc_number"] = serde_json::json!("1234567");
    fs::write(path, config.to_string())?;

    // Any rewrite by this version must keep them.
    add_contributor("bob", "Bob", None, None, None)?;
    activate_contributor("alice")?;

    let config: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    assert_eq!(config["signing_policy"], "required");
    assert_eq!(config["contributors"]["alice"]["gmc_number"], "1234567");
    Ok(())
}
