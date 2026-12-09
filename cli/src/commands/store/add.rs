// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::{Result, bail};
use std::path::Path;

use super::{MpiIdentifier, MpiPatient, identifier_holder, load_mpi, save_mpi};
use crate::commands::scaffold;

/// Create a new subject repo and register it in the Store's MPI.
pub fn run(name: Option<&str>, identifiers: Vec<(String, String)>) -> Result<()> {
    let mut mpi = load_mpi()?;

    // Check every identifier before the repo is scaffolded, so a refusal
    // leaves nothing behind. `link` enforces the same rule one at a time.
    for (i, (id_type, value)) in identifiers.iter().enumerate() {
        if identifiers[..i]
            .iter()
            .any(|(t, v)| t == id_type && v == value)
        {
            bail!("Identifier {id_type}:{value} is given more than once");
        }
        if let Some(holder) = identifier_holder(&mpi, id_type, value) {
            bail!(
                "Identifier {id_type}:{value} is already linked to subject '{}' - unlink it first",
                holder.patient_id
            );
        }
    }

    let (dir, id) = scaffold::create_subject_repo(Path::new("."), name)?;

    let now = chrono::Utc::now().to_rfc3339();
    mpi.patients.push(MpiPatient {
        patient_id: id.clone(),
        repo_path: dir.clone(),
        status: "active".to_string(),
        merged_into: None,
        updated_at: now.clone(),
        identifiers: identifiers
            .into_iter()
            .map(|(id_type, value)| MpiIdentifier {
                id_type,
                value,
                extra: Default::default(),
            })
            .collect(),
        extra: Default::default(),
    });
    mpi.updated_at = now;
    save_mpi(&mpi)?;

    println!("Added subject '{dir}' ({id}).");
    Ok(())
}
