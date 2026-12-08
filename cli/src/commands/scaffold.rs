// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Shared repo-scaffolding for the Store-first model (see spec/adr/0005).
//!
//! Every subject (a patient, a family member, a pet) is a GitEHR repo. Each gets
//! a stable canonical id - a UUIDv7 (time-ordered) encoded in Crockford base32 -
//! that lives in the MPI and inside the repo (`.gitehr/ID`). The on-disk
//! directory is a friendly slug when a name is given, else the canonical id, so a
//! lone self-hoster gets `rex/` while a 400k-patient store needs no human naming.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use uuid::Uuid;

use super::git;

// The repository template (`folder-structure/`), embedded at build time by
// `build.rs` so an installed binary can scaffold without its source tree.
include!(concat!(env!("OUT_DIR"), "/template.rs"));

/// Refuse to scaffold from a build that has no embedded template (a build from
/// the crates.io package, which does not contain `folder-structure/`).
fn ensure_template() -> Result<()> {
    if TEMPLATE.is_empty() {
        anyhow::bail!(
            "This gitehr build does not include the repository template, so it cannot create repositories.\n\
             Install a release binary (https://gitehr.org/install/cli/) or build from a GitEHR source checkout."
        );
    }
    Ok(())
}

/// Write the embedded template into the current directory. Each file must not
/// already exist: scaffolding has just written `.gitehr/ID` and friends, and a
/// template file of the same name must fail loudly rather than replace them.
fn write_template() -> Result<()> {
    use std::io::Write;

    for (relative, contents) in TEMPLATE {
        let target = Path::new(relative);
        if let Some(parent) = target.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create {}", parent.display()))?;
        }
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(target)
            .and_then(|mut file| file.write_all(contents))
            .with_context(|| format!("Failed to write {}", target.display()))?;
    }
    Ok(())
}

/// Mint a new canonical subject id: a UUIDv7 in Crockford base32 (26 chars,
/// sortable, no ambiguous characters).
pub fn new_subject_id() -> String {
    crockford_encode(Uuid::now_v7().as_bytes())
}

/// Create a new subject repo under `parent`. With a `name`, the directory is a
/// de-duplicated slug of it; without one, it is the canonical id. Returns the
/// chosen directory name and the canonical id.
pub fn create_subject_repo(parent: &Path, name: Option<&str>) -> Result<(String, String)> {
    ensure_template()?;
    let canonical_id = new_subject_id();
    let dir_name = match name {
        Some(n) => unique_dir(parent, &slugify(n)),
        None => canonical_id.clone(),
    };
    let repo_dir = parent.join(&dir_name);
    std::fs::create_dir(&repo_dir)
        .with_context(|| format!("Failed to create subject directory {}", repo_dir.display()))?;

    // Scaffold reuses the cwd-relative logic; cd in, build, then restore cwd so
    // the caller (e.g. `store init`) keeps writing the MPI at the Store root.
    let prev = std::env::current_dir()?;
    std::env::set_current_dir(&repo_dir)?;
    let result = scaffold_cwd(&canonical_id);
    std::env::set_current_dir(&prev)?;
    result?;

    Ok((dir_name, canonical_id))
}

/// Scaffold a GitEHR repo in the current directory: `.gitehr/` (with the bundled
/// binary, version, and canonical id), a git repo, and the template folders. The
/// primitive behind [`create_subject_repo`]; also used directly by tests.
pub fn scaffold_cwd(canonical_id: &str) -> Result<()> {
    let gitehr_dir = PathBuf::from(".gitehr");
    if gitehr_dir.exists() {
        anyhow::bail!("GitEHR repository already exists in this directory");
    }

    ensure_template()?;

    std::fs::create_dir(".gitehr")?;
    git::git_init()?;
    std::fs::write(".gitehr/GITEHR_VERSION", env!("CARGO_PKG_VERSION"))?;
    std::fs::write(".gitehr/ID", canonical_id)?;
    copy_binary_to_repo()?;

    write_template()?;

    Ok(())
}

fn copy_binary_to_repo() -> Result<()> {
    let source = std::env::current_exe()
        .map_err(|e| anyhow::anyhow!("Failed to get current executable path: {}", e))?;
    let dest = PathBuf::from(".gitehr/gitehr");
    std::fs::copy(&source, &dest)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&dest)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&dest, perms)?;
    }
    Ok(())
}

/// Turn a user-supplied name into a filesystem-safe slug (lowercase, ASCII
/// alphanumerics, single hyphens between runs).
fn slugify(name: &str) -> String {
    let mut slug = String::with_capacity(name.len());
    let mut pending_dash = false;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            slug.push(c.to_ascii_lowercase());
        } else {
            pending_dash = true;
        }
    }
    if slug.is_empty() {
        slug.push_str("subject");
    }
    slug
}

/// First free `base`, `base-2`, `base-3`, ... under `parent`.
fn unique_dir(parent: &Path, base: &str) -> String {
    if !parent.join(base).exists() {
        return base.to_string();
    }
    let mut n = 2u32;
    loop {
        let candidate = format!("{base}-{n}");
        if !parent.join(&candidate).exists() {
            return candidate;
        }
        n += 1;
    }
}

/// Crockford base32 (no I/L/O/U) of a byte slice; 16 bytes -> 26 chars.
fn crockford_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let mut out = String::with_capacity(bytes.len() * 8 / 5 + 1);
    let mut buffer: u64 = 0;
    let mut bits: u8 = 0;
    for &byte in bytes {
        buffer = (buffer << 8) | byte as u64;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((buffer >> bits) & 0x1f) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((buffer << (5 - bits)) & 0x1f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every file under `folder-structure/`, as `/`-separated relative paths.
    fn template_files_on_disk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                template_files_on_disk(root, &path, out);
            } else {
                let relative = path.strip_prefix(root).unwrap();
                out.push(
                    relative
                        .components()
                        .map(|c| c.as_os_str().to_str().unwrap())
                        .collect::<Vec<_>>()
                        .join("/"),
                );
            }
        }
    }

    #[test]
    fn embedded_template_matches_folder_structure() {
        // The template is embedded at build time, so scaffolding must not
        // depend on the source tree existing where the binary runs.
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("folder-structure");
        let mut on_disk = Vec::new();
        template_files_on_disk(&root, &root, &mut on_disk);
        on_disk.sort();

        let embedded: Vec<String> = TEMPLATE.iter().map(|(p, _)| p.to_string()).collect();
        assert_eq!(embedded, on_disk);
        assert!(embedded.contains(&".gitehr/README.md".to_string()));
        for (relative, contents) in TEMPLATE {
            assert_eq!(
                *contents,
                std::fs::read(root.join(relative)).unwrap().as_slice(),
                "embedded {relative} differs from folder-structure"
            );
        }
    }

    #[test]
    fn slugify_handles_names_and_pets() {
        assert_eq!(slugify("Rex"), "rex");
        assert_eq!(slugify("Mrs Smith"), "mrs-smith");
        assert_eq!(slugify("Fluffy the Cat!"), "fluffy-the-cat");
        assert_eq!(slugify("  --  "), "subject");
    }

    #[test]
    fn subject_ids_are_unique_26_char_crockford() {
        let a = new_subject_id();
        let b = new_subject_id();
        assert_ne!(a, b);
        assert_eq!(a.len(), 26);
        assert!(
            a.bytes()
                .all(|c| b"0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(&c))
        );
    }
}
