// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::{Context, Result};
use chrono::Utc;
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use serde_yaml_ng::Value as YamlValue;
use std::collections::BTreeMap;
use std::path::PathBuf;
use uuid::Uuid;

use super::typed_state::{Confidence, EvidenceLevel, Provenance, SourceType};
use super::{contributor, typed_state};

const STATE_FILE: &str = "vaccinations.md";
const PRISTINE_STATE_FILES: &[&[u8]] = &[
    b"",
    b"---\nvaccinations: []\n---\n",
    b"---\r\nvaccinations: []\r\n---\r\n",
];

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub enum VaccinationCommands {
    #[command(about = "List recorded vaccinations")]
    List {
        #[arg(long, help = "Emit JSON for GUI or automation callers")]
        json: bool,
        #[arg(long, help = "Include entries marked entered-in-error")]
        all: bool,
    },
    #[command(about = "Record a vaccination or immunisation")]
    Add {
        #[arg(long, help = "Vaccine or immunisation display name")]
        vaccine: String,
        #[arg(long, help = "Administration date in YYYY-MM-DD format")]
        date: String,
        #[arg(long, help = "Dose sequence number, e.g. 1, 2, 3")]
        dose_sequence: Option<u32>,
        #[arg(long, help = "Target disease; repeatable")]
        target_disease: Vec<String>,
        #[arg(long, help = "Anatomical administration site")]
        site: Option<String>,
        #[arg(long, help = "Administration route")]
        route: Option<String>,
        #[arg(long, help = "Exact product administered")]
        product: Option<String>,
        #[arg(long)]
        manufacturer: Option<String>,
        #[arg(long)]
        batch_number: Option<String>,
        #[arg(long)]
        performer: Option<String>,
        #[arg(long, value_name = "PATH", help = "FHIR R4 Immunization JSON file")]
        fhir_json: Option<PathBuf>,
        #[arg(long, help = "Optional clinical note")]
        note: Option<String>,
        #[arg(long, value_enum, help = "Provenance: where this assertion came from")]
        source_type: Option<SourceType>,
        #[arg(long, help = "Provenance: controller, portal, device or citation")]
        source_detail: Option<String>,
        #[arg(long, help = "Provenance: acquisition id (see `gitehr acquisitions`)")]
        acquired_via: Option<String>,
        #[arg(
            long,
            help = "Provenance: existing Document under documents/ or imaging/ that substantiates this (its sha256 is recorded)"
        )]
        document_ref: Option<String>,
        #[arg(long, value_enum, help = "Provenance: strength of evidence")]
        evidence_level: Option<EvidenceLevel>,
        #[arg(long, value_enum, help = "Provenance: confidence in the assertion")]
        confidence: Option<Confidence>,
    },
    #[command(about = "Mark a vaccination entry as entered in error")]
    EnteredInError {
        #[arg(help = "Vaccination id")]
        id: String,
        #[arg(long)]
        reason: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VaccinationStatus {
    Completed,
    EnteredInError,
}

impl std::fmt::Display for VaccinationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            VaccinationStatus::Completed => "completed",
            VaccinationStatus::EnteredInError => "entered-in-error",
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vaccination {
    pub id: String,
    pub status: VaccinationStatus,
    pub vaccine: String,
    pub date: String,
    pub dose_sequence: Option<u32>,
    #[serde(default)]
    pub target_disease: Vec<String>,
    pub anatomical_site: Option<String>,
    pub route: Option<String>,
    pub product: Option<String>,
    pub manufacturer: Option<String>,
    pub batch_number: Option<String>,
    pub performer: Option<String>,
    pub recorded_at: String,
    pub recorded_by: Option<String>,
    pub entered_in_error_at: Option<String>,
    pub entered_in_error_reason: Option<String>,
    pub note: Option<String>,
    pub fhir_r4: Option<JsonValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<Provenance>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, YamlValue>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VaccinationsState {
    #[serde(default)]
    pub vaccinations: Vec<Vaccination>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, YamlValue>,
}

#[derive(Debug, Clone)]
pub struct VaccinationInput {
    pub vaccine: String,
    pub date: String,
    pub dose_sequence: Option<u32>,
    pub target_disease: Vec<String>,
    pub anatomical_site: Option<String>,
    pub route: Option<String>,
    pub product: Option<String>,
    pub manufacturer: Option<String>,
    pub batch_number: Option<String>,
    pub performer: Option<String>,
    pub fhir_json: Option<PathBuf>,
    pub note: Option<String>,
    pub provenance: Option<Provenance>,
}

pub fn run(command: VaccinationCommands) -> Result<()> {
    match command {
        VaccinationCommands::List { json, all } => {
            typed_state::ensure_gitehr_repository()?;
            let vaccinations = list(all)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&vaccinations)?);
            } else {
                print_human(&vaccinations);
            }
            Ok(())
        }
        VaccinationCommands::Add {
            vaccine,
            date,
            dose_sequence,
            target_disease,
            site,
            route,
            product,
            manufacturer,
            batch_number,
            performer,
            fhir_json,
            note,
            source_type,
            source_detail,
            acquired_via,
            document_ref,
            evidence_level,
            confidence,
        } => {
            let provenance = Provenance::from_parts(
                source_type,
                source_detail.as_deref(),
                acquired_via.as_deref(),
                document_ref.as_deref(),
                evidence_level,
                confidence,
            )?;
            add(VaccinationInput {
                vaccine,
                date,
                dose_sequence,
                target_disease,
                anatomical_site: site,
                route,
                product,
                manufacturer,
                batch_number,
                performer,
                fhir_json,
                note,
                provenance,
            })?;
            Ok(())
        }
        VaccinationCommands::EnteredInError { id, reason } => {
            entered_in_error(&id, reason.as_deref())?;
            Ok(())
        }
    }
}

pub fn load() -> Result<VaccinationsState> {
    let state: VaccinationsState = typed_state::read_front_matter(STATE_FILE)?;
    typed_state::validate_record_ids(
        state.vaccinations.iter().map(|record| record.id.as_str()),
        "vaccination",
        STATE_FILE,
    )?;
    Ok(state)
}

pub fn list(include_entered_in_error: bool) -> Result<Vec<Vaccination>> {
    let state = load()?;
    Ok(state
        .vaccinations
        .into_iter()
        .filter(|vaccination| {
            include_entered_in_error || vaccination.status == VaccinationStatus::Completed
        })
        .collect())
}

pub fn add(input: VaccinationInput) -> Result<Vaccination> {
    typed_state::ensure_gitehr_repository()?;
    let vaccine = require_text(&input.vaccine, "--vaccine")?;
    typed_state::validate_date(&input.date, "--date")?;
    let target_disease = input
        .target_disease
        .iter()
        .filter_map(|value| cleaned_str(value))
        .collect::<Vec<_>>();
    let fhir_r4 = match input.fhir_json.as_ref() {
        Some(path) => Some(read_fhir_json(path)?),
        None => None,
    };

    let now = Utc::now();
    let vaccination = Vaccination {
        id: format!(
            "VAC-{}-{}",
            now.format("%Y%m%dT%H%M%SZ"),
            Uuid::new_v4()
                .to_string()
                .chars()
                .take(8)
                .collect::<String>()
        ),
        status: VaccinationStatus::Completed,
        vaccine: vaccine.to_string(),
        date: input.date,
        dose_sequence: input.dose_sequence,
        target_disease,
        anatomical_site: input.anatomical_site.as_deref().and_then(cleaned_str),
        route: input.route.as_deref().and_then(cleaned_str),
        product: input.product.as_deref().and_then(cleaned_str),
        manufacturer: input.manufacturer.as_deref().and_then(cleaned_str),
        batch_number: input.batch_number.as_deref().and_then(cleaned_str),
        performer: input.performer.as_deref().and_then(cleaned_str),
        recorded_at: now.to_rfc3339(),
        recorded_by: contributor::get_current_contributor(),
        entered_in_error_at: None,
        entered_in_error_reason: None,
        note: input.note.as_deref().and_then(cleaned_str),
        fhir_r4,
        provenance: input.provenance,
        extra: BTreeMap::new(),
    };

    let mut state = load()?;
    state.vaccinations.push(vaccination.clone());
    let mut journal_body = format!(
        "Recorded vaccination: {} on {} ({})",
        vaccination.vaccine, vaccination.date, vaccination.id
    );
    if let Some(note) = vaccination.note.as_deref() {
        journal_body.push_str(&format!("\n\nNote: {note}"));
    }
    persist_with_journal(&state, &journal_body)?;
    println!("Recorded vaccination: {}", vaccination.id);
    Ok(vaccination)
}

pub fn entered_in_error(id: &str, reason: Option<&str>) -> Result<Vaccination> {
    typed_state::ensure_gitehr_repository()?;
    let mut state = load()?;
    let vaccination = state
        .vaccinations
        .iter_mut()
        .find(|vaccination| vaccination.id == id)
        .ok_or_else(|| anyhow::anyhow!("Vaccination not found: {}", id))?;

    if vaccination.status == VaccinationStatus::EnteredInError {
        anyhow::bail!("Vaccination is already marked entered in error: {id}");
    }
    vaccination.status = VaccinationStatus::EnteredInError;
    vaccination.entered_in_error_at = Some(Utc::now().to_rfc3339());
    vaccination.entered_in_error_reason = reason.and_then(cleaned_str);
    let changed = vaccination.clone();

    let mut journal_body = format!(
        "Marked vaccination entered in error: {} on {} ({})",
        changed.vaccine, changed.date, changed.id
    );
    if let Some(reason) = changed.entered_in_error_reason.as_deref() {
        journal_body.push_str(&format!("\n\nReason: {reason}"));
    }
    persist_with_journal(&state, &journal_body)?;
    println!("Marked vaccination entered in error: {}", changed.id);
    Ok(changed)
}

fn persist_with_journal(state: &VaccinationsState, journal_body: &str) -> Result<()> {
    typed_state::write_with_journal(STATE_FILE, state, journal_body, PRISTINE_STATE_FILES)
}

fn read_fhir_json(path: &PathBuf) -> Result<JsonValue> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read FHIR JSON {}", path.display()))?;
    let value: JsonValue = serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse FHIR JSON {}", path.display()))?;
    let resource_type = value
        .get("resourceType")
        .and_then(|resource_type| resource_type.as_str());
    if resource_type != Some("Immunization") {
        anyhow::bail!("--fhir-json must contain a FHIR R4 Immunization resource");
    }
    Ok(value)
}

fn require_text<'a>(value: &'a str, label: &str) -> Result<&'a str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        anyhow::bail!("{} must not be empty", label);
    }
    Ok(trimmed)
}

fn cleaned_str(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn print_human(vaccinations: &[Vaccination]) {
    if vaccinations.is_empty() {
        println!("No vaccinations recorded.");
        return;
    }

    for vaccination in vaccinations {
        let dose = vaccination
            .dose_sequence
            .map(|dose| format!(" dose {}", dose))
            .unwrap_or_default();
        println!(
            "{}  {}{} on {} ({})",
            vaccination.id, vaccination.vaccine, dose, vaccination.date, vaccination.status
        );
    }
}
