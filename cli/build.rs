// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Embed the repository template (`folder-structure/`) into the binary.
//!
//! `gitehr store init` and `store add` copy this template into every new
//! subject repository. Reading it from the source tree at run time only worked
//! where the binary was built, so installed binaries could not scaffold a
//! repository at all. The build now generates `$OUT_DIR/template.rs`, a table
//! of `(relative path, bytes)` pairs that `include_bytes!` each template file.
//!
//! The template lives at the workspace root, outside the `gitehr` crate, so a
//! build from the crates.io package does not have it. That build still
//! succeeds with an empty table, and scaffolding refuses with a clear message
//! before writing anything.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let template_dir = manifest_dir.join("..").join("folder-structure");

    println!("cargo:rerun-if-changed=build.rs");

    let mut files = Vec::new();
    if template_dir.is_dir() {
        println!("cargo:rerun-if-changed={}", template_dir.display());
        collect(&template_dir, &template_dir, &mut files);
    } else {
        println!(
            "cargo:warning=repository template not found at {}; this build cannot scaffold repositories",
            template_dir.display()
        );
    }
    files.sort();

    let mut out = String::from("pub static TEMPLATE: &[(&str, &[u8])] = &[\n");
    for (relative, absolute) in &files {
        println!("cargo:rerun-if-changed={}", absolute.display());
        let absolute = absolute.to_str().expect("template path is not valid UTF-8");
        writeln!(out, "    ({relative:?}, include_bytes!({absolute:?})),").unwrap();
    }
    out.push_str("];\n");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("template.rs"), out).expect("write template.rs");
}

/// Collect every regular file under `dir` as a `/`-separated path relative to
/// `root`, paired with its absolute path. Symlinks are not followed, so the
/// template cannot pull in files from outside it.
fn collect(root: &Path, dir: &Path, files: &mut Vec<(String, PathBuf)>) {
    println!("cargo:rerun-if-changed={}", dir.display());
    for entry in fs::read_dir(dir).expect("read template directory") {
        let entry = entry.expect("read template entry");
        let path = entry.path();
        let file_type = entry.file_type().expect("template entry type");
        if file_type.is_dir() {
            collect(root, &path, files);
        } else if file_type.is_file() {
            let relative = path
                .strip_prefix(root)
                .expect("template entry under root")
                .components()
                .map(|c| {
                    c.as_os_str()
                        .to_str()
                        .expect("template path is not valid UTF-8")
                })
                .collect::<Vec<_>>()
                .join("/");
            files.push((relative, path));
        }
    }
}
