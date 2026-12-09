// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::{Result, bail};

use super::{
    MpiIdentifier, ensure_not_merged, find_subject, identifier_holder, load_mpi, save_mpi,
};

/// Link an identifier (type:value) to a subject. Fails if the identifier is
/// already linked to a different subject - an identifier must resolve to at
/// most one subject. Also fails for a merged subject, whose identifiers now
/// belong to the subject it was merged into.
pub fn run(subject: &str, id_type: String, value: &str) -> Result<()> {
    let mut mpi = load_mpi()?;

    if let Some(holder) = identifier_holder(&mpi, &id_type, value) {
        if holder.patient_id == subject || holder.repo_path == subject {
            println!("Identifier {id_type}:{value} is already linked to this subject.");
            return Ok(());
        }
        bail!(
            "Identifier {id_type}:{value} is already linked to subject '{}' - unlink it first",
            holder.patient_id
        );
    }

    let found = find_subject(&mpi, subject).ok_or_else(|| {
        anyhow::anyhow!("Subject '{subject}' not found in the MPI (tried both id and name)")
    })?;
    ensure_not_merged(found, subject)?;
    let target_id = found.patient_id.clone();

    let target = mpi
        .patients
        .iter_mut()
        .find(|p| p.patient_id == target_id)
        .expect("subject found above");

    target.identifiers.push(MpiIdentifier {
        id_type: id_type.clone(),
        value: value.to_string(),
        extra: Default::default(),
    });
    target.updated_at = chrono::Utc::now().to_rfc3339();
    mpi.updated_at = chrono::Utc::now().to_rfc3339();
    save_mpi(&mpi)?;

    println!("Linked {id_type}:{value} to subject.");
    Ok(())
}
