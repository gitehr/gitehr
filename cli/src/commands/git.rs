// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::Result;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::{Command, Output};

/// Execute a git command with the given arguments in `dir`. Callers that
/// operate on the process's own working directory (the common case) pass
/// `.`; callers given an explicit repository path (like the MCP server,
/// which may run with a different cwd) pass that path instead, so the
/// command always targets the intended repository.
fn git_output_in(dir: &Path, args: &[&str]) -> Result<Output> {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                anyhow::anyhow!("Git binary not found. Please install git to use this feature.")
            } else {
                anyhow::anyhow!("Failed to execute git command: {}", e)
            }
        })?;

    Ok(output)
}

fn run_git_command_in(dir: &Path, args: &[&str]) -> Result<()> {
    let output = git_output_in(dir, args)?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Git command failed: {}", stderr.trim());
    }

    Ok(())
}

/// Initialize a new git repository
pub fn git_init() -> Result<()> {
    run_git_command_in(Path::new("."), &["init"])
}

/// Stage a file for commit, relative to the process's current directory.
pub fn git_add(file_path: &str) -> Result<()> {
    git_add_in(Path::new("."), file_path)
}

/// Stage a file for commit in a specific repository directory.
pub fn git_add_in(repo_path: &Path, file_path: &str) -> Result<()> {
    // `--` stops git parsing a path that begins with `-` as an option.
    run_git_command_in(repo_path, &["add", "--", file_path])
}

/// Return the porcelain status for one path, or an empty string when clean.
pub(crate) fn git_path_status(file_path: &str) -> Result<String> {
    let output = git_output_in(
        Path::new("."),
        &[
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--",
            file_path,
        ],
    )?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Git command failed: {}", stderr.trim());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Commit only the named paths, leaving unrelated staged work untouched.
pub(crate) fn git_commit_paths(message: &str, file_paths: &[&str]) -> Result<()> {
    git_commit_paths_in(Path::new("."), message, file_paths)
}

/// Commit only the named paths in a specific repository, leaving unrelated
/// staged work untouched.
pub(crate) fn git_commit_paths_in(
    repo_path: &Path,
    message: &str,
    file_paths: &[&str],
) -> Result<()> {
    let mut args = vec!["commit", "--only", "-m", message, "--"];
    args.extend_from_slice(file_paths);
    run_git_command_in(repo_path, &args)
}

/// Remove named paths from the index while preserving their working-tree files.
/// This also works in a newly initialised repository with no `HEAD` commit.
pub(crate) fn git_unstage_paths(file_paths: &[&str]) -> Result<()> {
    let has_head = git_output_in(Path::new("."), &["rev-parse", "--verify", "HEAD"])?
        .status
        .success();
    let mut args = if has_head {
        vec!["restore", "--staged", "--"]
    } else {
        vec!["rm", "--cached", "--quiet", "--ignore-unmatch", "--"]
    };
    args.extend_from_slice(file_paths);
    run_git_command_in(Path::new("."), &args)
}

/// Remove paths that are not in `HEAD` from the index, keeping their
/// working-tree files. Paths that were never staged are ignored.
pub(crate) fn git_unstage_new_paths_in(repo_path: &Path, file_paths: &[&str]) -> Result<()> {
    if file_paths.is_empty() {
        return Ok(());
    }
    let mut args = vec!["rm", "--cached", "--quiet", "--ignore-unmatch", "--"];
    args.extend_from_slice(file_paths);
    run_git_command_in(repo_path, &args)
}

/// Whether `file_path` (repository-relative) is part of the `HEAD` commit.
/// False in a repository with no commits yet.
pub(crate) fn git_path_committed_in(repo_path: &Path, file_path: &str) -> Result<bool> {
    let object = format!("HEAD:{file_path}");
    Ok(git_output_in(repo_path, &["cat-file", "-e", &object])?
        .status
        .success())
}

/// Undo a failed write by removing `paths` from the index and the working
/// tree, then return `error`, noting any part of the rollback that failed.
///
/// Only pass paths the failed operation itself created: anything that existed
/// beforehand would be deleted. Paths that were never staged, or never
/// written, are fine.
pub(crate) fn roll_back_new_paths_in(
    repo_path: &Path,
    paths: &[&str],
    error: anyhow::Error,
) -> anyhow::Error {
    if paths.is_empty() {
        return error;
    }
    let mut failures = Vec::new();
    let mut args = vec!["rm", "--cached", "-r", "--quiet", "--ignore-unmatch", "--"];
    args.extend_from_slice(paths);
    if let Err(unstage_error) = run_git_command_in(repo_path, &args) {
        failures.push(format!("unstaging failed: {unstage_error}"));
    }
    for path in paths {
        let full_path = repo_path.join(path);
        let removed = match fs::symlink_metadata(&full_path) {
            Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(&full_path),
            Ok(_) => fs::remove_file(&full_path),
            Err(missing) if missing.kind() == ErrorKind::NotFound => Ok(()),
            Err(other) => Err(other),
        };
        if let Err(remove_error) = removed {
            failures.push(format!("removing {path} failed: {remove_error}"));
        }
    }
    if failures.is_empty() {
        error
    } else {
        anyhow::anyhow!("{error}\nRollback incomplete: {}", failures.join("; "))
    }
}

/// [`roll_back_new_paths_in`] for the process's current directory.
pub(crate) fn roll_back_new_paths(paths: &[&str], error: anyhow::Error) -> anyhow::Error {
    roll_back_new_paths_in(Path::new("."), paths, error)
}

/// Get the installed git version string
pub fn get_git_version() -> Option<String> {
    use std::process::Command;
    let output = Command::new("git").arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Some(stdout.trim().to_string())
}
