// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::Result;
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value as YamlValue;
use std::collections::BTreeMap;

use super::typed_state;

const STATE_FILE: &str = "demographics.md";
const PRISTINE_STATE_FILES: &[&[u8]] = &[
    b"",
    b"---\ntitle:\nfull_name:\npreferred_name:\naddress:\ndate_of_birth:\nnhs_number:\nidentifiers: []\n---\n",
    b"---\r\ntitle:\r\nfull_name:\r\npreferred_name:\r\naddress:\r\ndate_of_birth:\r\nnhs_number:\r\nidentifiers: []\r\n---\r\n",
];

#[derive(Subcommand)]
pub enum DemographicsCommands {
    #[command(about = "Show current demographics")]
    Show {
        #[arg(long, help = "Emit JSON for GUI or automation callers")]
        json: bool,
    },
    #[command(about = "Update current demographics")]
    Set {
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        full_name: Option<String>,
        #[arg(long)]
        preferred_name: Option<String>,
        #[arg(long)]
        address: Option<String>,
        #[arg(long, help = "Date of birth in YYYY-MM-DD format")]
        date_of_birth: Option<String>,
        #[arg(long)]
        nhs_number: Option<String>,
        #[arg(
            long,
            help = "Additional identifier as type:value",
            value_name = "type:value"
        )]
        identifier: Vec<String>,
        #[arg(long, help = "Optional journal narrative for the state change")]
        note: Option<String>,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Demographics {
    pub title: Option<String>,
    pub full_name: Option<String>,
    pub preferred_name: Option<String>,
    pub address: Option<String>,
    pub date_of_birth: Option<String>,
    pub nhs_number: Option<String>,
    #[serde(default)]
    pub identifiers: Vec<Identifier>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, YamlValue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identifier {
    #[serde(rename = "type")]
    pub id_type: String,
    pub value: String,
    /// Fields this version does not model, kept so rewriting the file never
    /// erases identifier data written by a newer GitEHR (R93). Identifiers
    /// are matched by type alone in [`upsert_identifier`], never by derived
    /// equality, so these fields cannot affect de-duplication.
    #[serde(flatten)]
    pub extra: BTreeMap<String, YamlValue>,
}

#[derive(Debug, Default)]
pub struct DemographicsUpdate {
    pub title: Option<String>,
    pub full_name: Option<String>,
    pub preferred_name: Option<String>,
    pub address: Option<String>,
    pub date_of_birth: Option<String>,
    pub nhs_number: Option<String>,
    pub identifiers: Vec<Identifier>,
    pub note: Option<String>,
}

pub fn run(command: DemographicsCommands) -> Result<()> {
    match command {
        DemographicsCommands::Show { json } => {
            typed_state::ensure_gitehr_repository()?;
            let demographics = load()?;
            if json {
                println!("{}", serde_json::to_string_pretty(&demographics)?);
            } else {
                print_human(&demographics);
            }
            Ok(())
        }
        DemographicsCommands::Set {
            title,
            full_name,
            preferred_name,
            address,
            date_of_birth,
            nhs_number,
            identifier,
            note,
        } => {
            let identifiers = identifier
                .iter()
                .map(|raw| parse_identifier(raw))
                .collect::<Result<Vec<_>>>()?;
            update(DemographicsUpdate {
                title,
                full_name,
                preferred_name,
                address,
                date_of_birth,
                nhs_number,
                identifiers,
                note,
            })?;
            Ok(())
        }
    }
}

pub fn load() -> Result<Demographics> {
    typed_state::read_front_matter(STATE_FILE)
}

pub fn update(update: DemographicsUpdate) -> Result<Demographics> {
    typed_state::ensure_gitehr_repository()?;
    let fields = supplied_fields(&update);
    if fields.is_empty() {
        anyhow::bail!("No demographic fields supplied");
    }
    let note = cleaned(update.note.clone());

    if let Some(date) = update.date_of_birth.as_deref() {
        typed_state::validate_date(date, "--date-of-birth")?;
    }

    let mut demographics = load()?;
    apply(update, &mut demographics);
    // The narrative always says what changed; a note adds to it, never
    // replaces it.
    let mut body = format!(
        "{} ({})",
        state_change_body("Updated demographics", demographics.full_name.as_deref()),
        fields.join(", ")
    );
    if let Some(note) = note {
        body.push_str(&format!("\n\nNote: {note}"));
    }
    typed_state::write_with_journal(STATE_FILE, &demographics, &body, PRISTINE_STATE_FILES)?;
    println!("Updated demographics");
    Ok(demographics)
}

fn apply(update: DemographicsUpdate, demographics: &mut Demographics) {
    if let Some(value) = cleaned(update.title) {
        demographics.title = Some(value);
    }
    if let Some(value) = cleaned(update.full_name) {
        demographics.full_name = Some(value);
    }
    if let Some(value) = cleaned(update.preferred_name) {
        demographics.preferred_name = Some(value);
    }
    if let Some(value) = cleaned(update.address) {
        demographics.address = Some(value);
    }
    if let Some(value) = cleaned(update.date_of_birth) {
        demographics.date_of_birth = Some(value);
    }
    if let Some(value) = cleaned(update.nhs_number) {
        demographics.nhs_number = Some(value.clone());
        upsert_identifier(
            &mut demographics.identifiers,
            Identifier {
                id_type: "NHS".to_string(),
                value,
                extra: BTreeMap::new(),
            },
        );
    }
    for identifier in update.identifiers {
        upsert_identifier(&mut demographics.identifiers, identifier);
    }
}

fn parse_identifier(raw: &str) -> Result<Identifier> {
    let (id_type, value) = raw
        .split_once(':')
        .ok_or_else(|| anyhow::anyhow!("Identifier must be in type:value form"))?;
    let id_type = id_type.trim();
    let value = value.trim();
    if id_type.is_empty() || value.is_empty() {
        anyhow::bail!("Identifier type and value must not be empty");
    }
    Ok(Identifier {
        id_type: id_type.to_string(),
        value: value.to_string(),
        extra: BTreeMap::new(),
    })
}

/// Adds `identifier`, or replaces the stored one of the same type (matched
/// case-insensitively). Re-supplying the same value keeps the stored entry's
/// unrecognised fields, so restating an unchanged NHS number does not erase
/// them; a different value is a different identifier and replaces the entry.
fn upsert_identifier(identifiers: &mut Vec<Identifier>, mut identifier: Identifier) {
    if let Some(existing) = identifiers
        .iter_mut()
        .find(|existing| existing.id_type.eq_ignore_ascii_case(&identifier.id_type))
    {
        if existing.value == identifier.value {
            identifier.extra = std::mem::take(&mut existing.extra);
        }
        *existing = identifier;
    } else {
        identifiers.push(identifier);
    }
}

/// The fields an update would actually change. Blank values are ignored by
/// [`apply`], so they are not counted.
fn supplied_fields(update: &DemographicsUpdate) -> Vec<&'static str> {
    let present = |value: &Option<String>| value.as_deref().is_some_and(|v| !v.trim().is_empty());
    let mut fields = Vec::new();
    for (value, name) in [
        (&update.title, "title"),
        (&update.full_name, "full name"),
        (&update.preferred_name, "preferred name"),
        (&update.address, "address"),
        (&update.date_of_birth, "date of birth"),
        (&update.nhs_number, "NHS number"),
    ] {
        if present(value) {
            fields.push(name);
        }
    }
    if !update.identifiers.is_empty() {
        fields.push("identifiers");
    }
    fields
}

fn cleaned(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn print_human(demographics: &Demographics) {
    println!(
        "Name: {}",
        demographics.full_name.as_deref().unwrap_or("Not recorded")
    );
    println!(
        "Preferred name: {}",
        demographics
            .preferred_name
            .as_deref()
            .unwrap_or("Not recorded")
    );
    println!(
        "Date of birth: {}",
        demographics
            .date_of_birth
            .as_deref()
            .unwrap_or("Not recorded")
    );
    println!(
        "NHS number: {}",
        demographics.nhs_number.as_deref().unwrap_or("Not recorded")
    );
    for identifier in &demographics.identifiers {
        println!("Identifier: {}:{}", identifier.id_type, identifier.value);
    }
}

fn state_change_body(action: &str, subject: Option<&str>) -> String {
    match subject {
        Some(subject) => format!("{action}: {subject}"),
        None => action.to_string(),
    }
}
