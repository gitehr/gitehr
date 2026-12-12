// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The CLI reports its version through `version`, `--version` and `-V`,
//! without needing a Store (HS-9).

use std::process::Command;

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Runs `gitehr` without a Store, Git, or plugins.
fn run(args: &[&str]) -> String {
    let dir = tempfile::tempdir().expect("create temp dir");
    let output = Command::new(env!("CARGO_BIN_EXE_gitehr"))
        .args(args)
        .current_dir(dir.path())
        .env("GITEHR_STORE_PATH", dir.path().join("missing-store"))
        .env("PATH", dir.path())
        .output()
        .expect("run gitehr");
    assert!(
        output.status.success(),
        "gitehr {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("utf-8 output")
}

#[test]
fn long_version_flag_prints_version() {
    assert_eq!(run(&["--version"]), format!("gitehr {VERSION}\n"));
}

#[test]
fn short_version_flag_prints_version() {
    assert_eq!(run(&["-V"]), format!("gitehr {VERSION}\n"));
}

#[test]
fn common_version_flag_misspellings_print_version() {
    for flag in ["-v", "-version"] {
        assert_eq!(run(&[flag]), format!("gitehr {VERSION}\n"), "{flag}");
    }
}

#[test]
fn version_subcommand_and_alias_work_without_git() {
    for command in ["version", "v"] {
        assert_eq!(
            run(&[command]),
            format!("GitEHR: {VERSION}\nGit (not found or not installed)\n"),
            "{command}"
        );
    }
}

#[test]
fn bare_invocation_banner_includes_version() {
    let out = run(&[]);
    assert!(out.starts_with(&format!("GitEHR {VERSION}\n")), "{out}");
}
