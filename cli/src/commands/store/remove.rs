// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::{Result, bail};

use super::{load_mpi, save_mpi};

/// Remove a subject from the MPI by canonical id or friendly name. Does not
/// delete the subject's repository files - the record only grows (ADR-0002).
/// Refuses to remove a subject that another subject was merged into.
pub fn run(subject: &str) -> Result<()> {
    let mut mpi = load_mpi()?;

    let Some(found) = super::find_subject(&mpi, subject) else {
        bail!("Subject '{subject}' not found in the MPI (tried both id and name)");
    };
    let removed_id = found.patient_id.clone();
    // A merged subject points at its target by id; removing the target would
    // leave that pointer dangling, losing where the merged identifiers went.
    if let Some(source) = mpi
        .patients
        .iter()
        .find(|p| p.merged_into.as_deref() == Some(removed_id.as_str()))
    {
        bail!(
            "Subject '{subject}' cannot be removed: subject '{}' was merged into it",
            source.patient_id
        );
    }

    mpi.patients.retain(|p| p.patient_id != removed_id);

    mpi.updated_at = chrono::Utc::now().to_rfc3339();
    save_mpi(&mpi)?;

    println!("✓ Removed subject '{subject}' from the MPI.");
    println!("  Note: the subject's repository files were not deleted.");
    Ok(())
}
