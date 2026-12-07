// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! MCP Tool Handlers
//!
//! Tools expose repository operations to MCP clients.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::commands::{contributor, journal};

use super::audit;
use super::config::McpConfig;
use super::security::ensure_not_encrypted;

/// MCP Tool definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    #[serde(rename = "inputSchema")]
    pub input_schema: serde_json::Value,
}

/// Tool call result
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolResult {
    pub content: Vec<ToolContent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ToolContent {
    #[serde(rename = "text")]
    Text { text: String },
}

/// List tools response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsList {
    pub tools: Vec<Tool>,
}

/// Name for the temporary file a state write goes to before it is renamed
/// over `filename`.
fn temp_name(filename: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!(".{filename}.{}-{nanos}.tmp", std::process::id())
}

/// Write `content` to `state/filename` under `repo` without following a
/// symlink at either `state/` or the target (R74).
///
/// On Unix the repository root is opened once and `state/` is opened relative
/// to it with `O_NOFOLLOW | O_DIRECTORY`; every later step (creating the
/// temporary file with `O_CREAT | O_EXCL | O_NOFOLLOW`, then `renameat` over
/// the target) is relative to that held descriptor. A `state/` swapped for a
/// symlink after the caller's metadata check therefore makes the write fail
/// instead of redirecting it outside the repository. The rename replaces a
/// symlink or hard link at the target rather than writing through it.
#[cfg(unix)]
fn write_state_file(repo: &std::path::Path, filename: &str, content: &str) -> anyhow::Result<()> {
    use std::ffi::CString;
    use std::io::Write;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;

    fn check(ret: libc::c_int, what: &str) -> anyhow::Result<libc::c_int> {
        if ret < 0 {
            let err = std::io::Error::last_os_error();
            if err.raw_os_error() == Some(libc::ELOOP) || err.raw_os_error() == Some(libc::ENOTDIR)
            {
                return Err(anyhow::anyhow!(
                    "Refusing to write {what}: it is a symlink or not a directory, which could point outside the repository."
                ));
            }
            return Err(anyhow::anyhow!("Failed to write {what}: {err}"));
        }
        Ok(ret)
    }

    let repo_c = CString::new(repo.as_os_str().as_bytes())?;
    let state_c = CString::new("state")?;
    let name_c = CString::new(filename)?;
    let tmp_c = CString::new(temp_name(filename))?;

    // SAFETY: each call gets valid NUL-terminated paths and descriptors that
    // stay owned (and so open) for the duration of the call.
    let repo_fd = unsafe {
        OwnedFd::from_raw_fd(check(
            libc::open(
                repo_c.as_ptr(),
                libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC,
            ),
            "the repository",
        )?)
    };
    let dir_flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    let mut state_raw = unsafe { libc::openat(repo_fd.as_raw_fd(), state_c.as_ptr(), dir_flags) };
    if state_raw < 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ENOENT) {
        let made = unsafe { libc::mkdirat(repo_fd.as_raw_fd(), state_c.as_ptr(), 0o755) };
        if made < 0 && std::io::Error::last_os_error().raw_os_error() != Some(libc::EEXIST) {
            check(made, "the state directory")?;
        }
        state_raw = unsafe { libc::openat(repo_fd.as_raw_fd(), state_c.as_ptr(), dir_flags) };
    }
    let state_fd = unsafe { OwnedFd::from_raw_fd(check(state_raw, "the state directory")?) };

    let file_raw = unsafe {
        libc::openat(
            state_fd.as_raw_fd(),
            tmp_c.as_ptr(),
            libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            0o644 as libc::c_uint,
        )
    };
    let mut file = unsafe { std::fs::File::from_raw_fd(check(file_raw, "the state file")?) };

    let result = (|| -> anyhow::Result<()> {
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        let renamed = unsafe {
            libc::renameat(
                state_fd.as_raw_fd(),
                tmp_c.as_ptr(),
                state_fd.as_raw_fd(),
                name_c.as_ptr(),
            )
        };
        check(renamed, "the state file")?;
        Ok(())
    })();
    if result.is_err() {
        unsafe { libc::unlinkat(state_fd.as_raw_fd(), tmp_c.as_ptr(), 0) };
    }
    result
}

/// Non-Unix fallback: path-based, relying on the caller's symlink checks.
/// The bytes go to a `create_new` temporary file renamed over the target, so a
/// link swapped in at the target is replaced rather than written through.
#[cfg(not(unix))]
fn write_state_file(repo: &std::path::Path, filename: &str, content: &str) -> anyhow::Result<()> {
    use std::io::Write;

    let dir = repo.join("state");
    std::fs::create_dir_all(&dir)?;
    let tmp_path = dir.join(temp_name(filename));
    let result = (|| -> anyhow::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&tmp_path, dir.join(filename))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp_path);
    }
    result
}

/// Tool handler for GitEHR repositories
pub struct ToolHandler {
    repo_path: PathBuf,
    config: McpConfig,
}

impl ToolHandler {
    pub fn new(repo_path: PathBuf, config: McpConfig) -> Self {
        Self { repo_path, config }
    }

    /// List all available tools, omitting any tool disabled in
    /// `.gitehr/mcp.json` (R35).
    pub fn list_tools(&self) -> anyhow::Result<ToolsList> {
        ensure_not_encrypted(&self.repo_path)?;

        let candidates = [
            Tool {
                name: "add_journal_entry".to_string(),
                description: "Create a new clinical journal entry".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "content": {
                            "type": "string",
                            "description": "Markdown content of the journal entry"
                        },
                        "author": {
                            "type": "string",
                            "description": "Optional contributor ID (defaults to the active contributor)"
                        }
                    },
                    "required": ["content"]
                }),
            },
            Tool {
                name: "update_state".to_string(),
                description: "Update a state file in the repository".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "filename": {
                            "type": "string",
                            "description": "Name of the state file"
                        },
                        "content": {
                            "type": "string",
                            "description": "Content to write to the state file"
                        }
                    },
                    "required": ["filename", "content"]
                }),
            },
            Tool {
                name: "search_repository".to_string(),
                description: "Search journal and state files for a query string".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "Search query string"
                        }
                    },
                    "required": ["query"]
                }),
            },
            Tool {
                name: "check_repository_policy".to_string(),
                description: "Read-only check of the repository history against the append-only record policy (equivalent to `gitehr verify`)".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {}
                }),
            },
            Tool {
                name: "extract_journal_entry".to_string(),
                description: "Read-only structured extraction of a journal entry's Medical Markdown shorthand as JSON (equivalent to `gitehr journal extract`). The entry on disk is never modified".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "filename": {
                            "type": "string",
                            "description": "Journal entry filename (bare filename, e.g. 2026-01-01T10-00-00.000Z-abc.md)"
                        }
                    },
                    "required": ["filename"]
                }),
            },
        ];

        let tools = candidates
            .into_iter()
            .filter(|tool| self.config.is_tool_enabled(&tool.name))
            .collect();

        Ok(ToolsList { tools })
    }

    /// Execute a tool by name
    pub fn call_tool(
        &self,
        name: &str,
        arguments: serde_json::Value,
    ) -> anyhow::Result<ToolResult> {
        ensure_not_encrypted(&self.repo_path)?;

        if !self.config.is_tool_enabled(name) {
            return Err(anyhow::anyhow!(
                "Tool '{}' is disabled by .gitehr/mcp.json",
                name
            ));
        }

        let result = match name {
            "add_journal_entry" => self.add_journal_entry(arguments),
            "update_state" => self.update_state(arguments),
            "search_repository" => self.search_repository(arguments),
            "check_repository_policy" => self.check_repository_policy(),
            "extract_journal_entry" => self.extract_journal_entry(arguments),
            _ => return Err(anyhow::anyhow!("Unknown tool: {}", name)),
        };

        // Mutation calls are auditable drafts (R33). Read-only tools must not
        // dirty the repository merely by inspecting it.
        if let Ok(ok_result) = &result
            && matches!(name, "add_journal_entry" | "update_state")
        {
            let detail = ok_result
                .content
                .iter()
                .map(|ToolContent::Text { text }| text.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            audit::record_tool_call(&self.repo_path, name, &detail);
        }

        result
    }

    fn add_journal_entry(&self, arguments: serde_json::Value) -> anyhow::Result<ToolResult> {
        let content = arguments
            .get("content")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'content' parameter"))?;
        let content = content.trim();
        if content.is_empty() {
            return Err(anyhow::anyhow!("'content' must not be empty"));
        }

        let journal_dir = self.repo_path.join("journal");
        if !journal_dir.exists() {
            return Err(anyhow::anyhow!("Journal directory not found"));
        }

        let author = arguments
            .get("author")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .or_else(|| contributor::get_current_contributor_at(&self.repo_path));

        // ADR-0007: MCP writes are drafts only - no stage, no commit. A human
        // must approve the draft (gitehr journal drafts) before it enters the
        // record's custody layer.
        let filename = journal::create_mcp_draft_entry(&self.repo_path, content, author)?;

        Ok(ToolResult {
            content: vec![ToolContent::Text {
                text: format!(
                    "Draft journal entry written to {filename}. It is pending human approval (gitehr journal drafts) and is not part of the record until approved."
                ),
            }],
            is_error: Some(false),
        })
    }

    fn update_state(&self, arguments: serde_json::Value) -> anyhow::Result<ToolResult> {
        let filename = arguments
            .get("filename")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'filename' parameter"))?;
        let filename = super::resources::safe_filename(filename)?;

        let content = arguments
            .get("content")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'content' parameter"))?;

        // R74: an untrusted repository must not be able to redirect this
        // write outside itself via a symlinked (live or dangling) `state/`
        // directory or target file.
        let state_dir = self.repo_path.join("state");
        // These checks give a clear error up front; `write_state_file` then
        // holds `state/` by descriptor so a swap after them cannot redirect
        // the write.
        super::resources::reject_symlink_for(&state_dir, "the state directory", "write")?;
        let file_path = state_dir.join(filename);
        super::resources::reject_symlink_for(&file_path, "the state file", "write")?;
        write_state_file(&self.repo_path, filename, content)?;

        Ok(ToolResult {
            content: vec![ToolContent::Text {
                text: format!("Updated state file: state/{}", filename),
            }],
            is_error: Some(false),
        })
    }

    fn extract_journal_entry(&self, arguments: serde_json::Value) -> anyhow::Result<ToolResult> {
        let filename = arguments
            .get("filename")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'filename' parameter"))?;
        let filename = super::resources::safe_filename(filename)?;

        let journal_dir = self.repo_path.join("journal");
        super::resources::reject_symlink(&journal_dir, "the journal directory")?;
        let path = journal_dir.join(filename);
        super::resources::reject_symlink(&path, "the journal entry")?;
        if !path.is_file() {
            return Err(anyhow::anyhow!("Journal entry not found: {filename}"));
        }

        let parsed = journal::parse_journal_file(&path)?;
        let structured = journal::medmd::extract(&parsed.content);

        Ok(ToolResult {
            content: vec![ToolContent::Text {
                text: serde_json::to_string_pretty(&structured)?,
            }],
            is_error: Some(false),
        })
    }

    fn check_repository_policy(&self) -> anyhow::Result<ToolResult> {
        let findings = crate::commands::verify::findings(&self.repo_path)?;
        let (text, is_error) = if findings.is_empty() {
            (
                "OK: no committed journal entry has been modified or deleted, and entries are in order."
                    .to_string(),
                false,
            )
        } else {
            (
                format!(
                    "{} policy finding(s):\n{}",
                    findings.len(),
                    findings.join("\n")
                ),
                true,
            )
        };
        Ok(ToolResult {
            content: vec![ToolContent::Text { text }],
            is_error: Some(is_error),
        })
    }

    fn search_repository(&self, arguments: serde_json::Value) -> anyhow::Result<ToolResult> {
        let query = arguments
            .get("query")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'query' parameter"))?;

        let mut results = vec![];

        // Search journal
        let journal_dir = self.repo_path.join("journal");
        if journal_dir.exists() {
            for entry in std::fs::read_dir(&journal_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("md")
                    && let Ok(content) = std::fs::read_to_string(&path)
                    && content.to_lowercase().contains(&query.to_lowercase())
                    && let Some(filename) = path.file_name().and_then(|s| s.to_str())
                {
                    results.push(format!("journal/{}", filename));
                }
            }
        }

        // Search state
        let state_dir = self.repo_path.join("state");
        if state_dir.exists() {
            for entry in std::fs::read_dir(&state_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_file()
                    && let Ok(content) = std::fs::read_to_string(&path)
                    && content.to_lowercase().contains(&query.to_lowercase())
                    && let Some(filename) = path.file_name().and_then(|s| s.to_str())
                {
                    results.push(format!("state/{}", filename));
                }
            }
        }

        let result_text = if results.is_empty() {
            format!("No results found for query: {}", query)
        } else {
            format!(
                "Found {} results for query '{}':\n{}",
                results.len(),
                query,
                results.join("\n")
            )
        };

        Ok(ToolResult {
            content: vec![ToolContent::Text { text: result_text }],
            is_error: Some(false),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_serialization() {
        let tool = Tool {
            name: "test_tool".to_string(),
            description: "Test tool".to_string(),
            input_schema: serde_json::json!({"type": "object"}),
        };

        let json = serde_json::to_string(&tool).unwrap();
        let parsed: Tool = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed.name, "test_tool");
    }

    #[test]
    fn test_unknown_tool_is_transport_error() {
        let handler = ToolHandler::new(PathBuf::from("."), McpConfig::default());
        let err = handler
            .call_tool("clincalc_nonesuch", serde_json::json!({}))
            .unwrap_err();
        assert!(err.to_string().contains("Unknown tool"));
    }

    #[test]
    fn test_call_tool_refuses_on_encrypted_repository() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".gitehr")).unwrap();
        std::fs::write(dir.path().join(".gitehr/ENCRYPTED"), "").unwrap();

        let handler = ToolHandler::new(dir.path().to_path_buf(), McpConfig::default());
        let err = handler
            .call_tool("search_repository", serde_json::json!({"query": "x"}))
            .unwrap_err();
        assert!(err.to_string().contains("Repository encrypted"));
    }

    #[test]
    fn test_list_tools_refuses_on_encrypted_repository() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".gitehr")).unwrap();
        std::fs::write(dir.path().join(".gitehr/ENCRYPTED"), "").unwrap();

        let handler = ToolHandler::new(dir.path().to_path_buf(), McpConfig::default());
        let err = handler.list_tools().unwrap_err();
        assert!(err.to_string().contains("Repository encrypted"));
    }

    #[test]
    fn test_update_state_rejects_traversal() {
        let handler = ToolHandler::new(PathBuf::from("."), McpConfig::default());
        for filename in ["../evil.txt", "/tmp/evil.txt", "a/b.txt", "..", "c\\d.txt"] {
            let err = handler
                .call_tool(
                    "update_state",
                    serde_json::json!({"filename": filename, "content": "x"}),
                )
                .unwrap_err();
            assert!(
                err.to_string().contains("Invalid filename"),
                "expected rejection for {filename:?}"
            );
        }
    }

    fn init_git_repo(dir: &std::path::Path) {
        for args in [
            vec!["init"],
            vec!["config", "user.name", "Test User"],
            vec!["config", "user.email", "test@example.com"],
            vec!["config", "commit.gpgsign", "false"],
        ] {
            std::process::Command::new("git")
                .current_dir(dir)
                .args(&args)
                .output()
                .unwrap();
        }
    }

    fn git(dir: &std::path::Path, args: &[&str]) {
        let out = std::process::Command::new("git")
            .current_dir(dir)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?} failed");
    }

    #[test]
    fn test_check_repository_policy_reports_ok_then_modification() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("journal")).unwrap();
        init_git_repo(dir.path());
        let entry = dir.path().join("journal/20260101T000000.000Z-aaaa.md");
        std::fs::write(&entry, "one").unwrap();
        git(dir.path(), &["add", "-A"]);
        git(dir.path(), &["commit", "-m", "add", "--no-gpg-sign"]);

        let handler = ToolHandler::new(dir.path().to_path_buf(), McpConfig::default());
        let result = handler
            .call_tool("check_repository_policy", serde_json::json!({}))
            .unwrap();
        assert_eq!(result.is_error, Some(false));
        assert_eq!(
            std::fs::read_dir(dir.path().join("journal"))
                .unwrap()
                .count(),
            1
        );

        std::fs::write(&entry, "two").unwrap();
        git(dir.path(), &["commit", "-am", "edit", "--no-gpg-sign"]);
        let result = handler
            .call_tool("check_repository_policy", serde_json::json!({}))
            .unwrap();
        assert_eq!(result.is_error, Some(true));
        let ToolContent::Text { text } = &result.content[0];
        assert!(text.contains("modified"), "got: {text}");
        assert_eq!(
            std::fs::read_dir(dir.path().join("journal"))
                .unwrap()
                .count(),
            1
        );
    }

    #[test]
    fn test_add_journal_entry_rejects_missing_content() {
        let handler = ToolHandler::new(PathBuf::from("."), McpConfig::default());
        let err = handler
            .call_tool("add_journal_entry", serde_json::json!({}))
            .unwrap_err();
        assert!(err.to_string().contains("Missing 'content'"));
    }

    #[test]
    fn test_add_journal_entry_rejects_empty_content() {
        let handler = ToolHandler::new(PathBuf::from("."), McpConfig::default());
        let err = handler
            .call_tool("add_journal_entry", serde_json::json!({"content": "   "}))
            .unwrap_err();
        assert!(err.to_string().contains("must not be empty"));
    }

    #[test]
    fn test_add_journal_entry_writes_and_commits_at_repo_path() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("journal")).unwrap();
        init_git_repo(dir.path());

        let handler = ToolHandler::new(dir.path().to_path_buf(), McpConfig::default());
        let result = handler
            .call_tool(
                "add_journal_entry",
                serde_json::json!({"content": "Test entry"}),
            )
            .unwrap();

        let ToolContent::Text { text } = &result.content[0];
        assert!(
            text.contains("pending human approval"),
            "the tool must report the draft is uncommitted (ADR-0007), got: {text}"
        );

        // ADR-0007: the draft lands on disk but nothing is committed - the
        // record's custody layer stays free of machine-authored content. Two
        // uncommitted files: the content draft plus the R33 audit draft.
        let entries: Vec<_> = std::fs::read_dir(dir.path().join("journal"))
            .unwrap()
            .collect();
        assert_eq!(
            entries.len(),
            2,
            "expected the content draft plus the audit draft on disk"
        );
        for e in &entries {
            let content = std::fs::read_to_string(e.as_ref().unwrap().path()).unwrap();
            assert!(content.contains("mcp_draft: true"), "draft must be marked");
        }
        let log = std::process::Command::new("git")
            .current_dir(dir.path())
            .args(["log", "--oneline"])
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&log.stdout).lines().count(),
            0,
            "no draft may be committed"
        );
    }

    #[test]
    fn test_add_journal_entry_defaults_author_from_repo_contributors() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("journal")).unwrap();
        std::fs::create_dir(dir.path().join(".gitehr")).unwrap();
        std::fs::write(
            dir.path().join(".gitehr/contributors.json"),
            r#"{"contributors":{},"current_contributor":"dr-jones"}"#,
        )
        .unwrap();
        init_git_repo(dir.path());

        let handler = ToolHandler::new(dir.path().to_path_buf(), McpConfig::default());
        handler
            .call_tool(
                "add_journal_entry",
                serde_json::json!({"content": "Test entry"}),
            )
            .unwrap();

        // Two files now land in journal/: the entry itself and its audit
        // entry (R33). Find the actual content entry rather than assuming
        // read_dir order, since the audit entry never mentions "dr-jones".
        let content_entry = std::fs::read_dir(dir.path().join("journal"))
            .unwrap()
            .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
            .find(|content| !content.contains("mcp_audit:"))
            .expect("expected a non-audit journal entry");
        assert!(content_entry.contains("dr-jones"));
    }

    #[test]
    fn test_add_journal_entry_missing_journal_dir_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let handler = ToolHandler::new(dir.path().to_path_buf(), McpConfig::default());
        let err = handler
            .call_tool(
                "add_journal_entry",
                serde_json::json!({"content": "Test entry"}),
            )
            .unwrap_err();
        assert!(err.to_string().contains("Journal directory not found"));
    }

    #[test]
    fn test_update_state_writes_an_audit_entry() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("journal")).unwrap();
        init_git_repo(dir.path());

        let handler = ToolHandler::new(dir.path().to_path_buf(), McpConfig::default());
        handler
            .call_tool(
                "update_state",
                serde_json::json!({"filename": "problems.md", "content": "x"}),
            )
            .unwrap();

        let audit_entries: Vec<_> = std::fs::read_dir(dir.path().join("journal"))
            .unwrap()
            .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
            .filter(|content| content.contains("mcp_audit:"))
            .collect();
        assert_eq!(audit_entries.len(), 1);
        assert!(audit_entries[0].contains("tool: update_state"));
    }

    #[test]
    fn test_search_repository_does_not_write_an_audit_entry() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("journal")).unwrap();
        init_git_repo(dir.path());

        let handler = ToolHandler::new(dir.path().to_path_buf(), McpConfig::default());
        handler
            .call_tool("search_repository", serde_json::json!({"query": "x"}))
            .unwrap();

        assert_eq!(
            std::fs::read_dir(dir.path().join("journal"))
                .unwrap()
                .count(),
            0
        );
    }

    #[test]
    fn test_tool_result() {
        let result = ToolResult {
            content: vec![ToolContent::Text {
                text: "Success".to_string(),
            }],
            is_error: Some(false),
        };

        let json = serde_json::to_value(&result).unwrap();
        assert_eq!(json["content"][0]["type"], "text");
        assert_eq!(json["isError"], false);
        assert!(json.get("is_error").is_none());
    }

    #[test]
    fn test_extract_journal_entry_is_read_only_and_rejects_traversal() {
        let dir = tempfile::tempdir().unwrap();
        let journal_dir = dir.path().join("journal");
        std::fs::create_dir_all(&journal_dir).unwrap();
        let entry = "---\ntimestamp: 2026-01-01T10:00:00Z\n---\n\nSeen today.\n";
        let path = journal_dir.join("2026-01-01T10-00-00.000Z-abc.md");
        std::fs::write(&path, entry).unwrap();

        let handler = ToolHandler::new(dir.path().to_path_buf(), McpConfig::default());
        let result = handler.call_tool(
            "extract_journal_entry",
            serde_json::json!({"filename": "2026-01-01T10-00-00.000Z-abc.md"}),
        );
        assert_eq!(result.unwrap().is_error, Some(false));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), entry);

        let err = handler
            .call_tool(
                "extract_journal_entry",
                serde_json::json!({"filename": "../state/x.md"}),
            )
            .unwrap_err();
        assert!(err.to_string().contains("Invalid filename"));
    }

    #[cfg(unix)]
    #[test]
    fn test_update_state_rejects_symlinked_state_file() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(repo.join("state")).unwrap();
        let outside = dir.path().join("outside.md");
        std::fs::write(&outside, "original").unwrap();
        symlink(&outside, repo.join("state/live.md")).unwrap();
        symlink(
            dir.path().join("missing.md"),
            repo.join("state/dangling.md"),
        )
        .unwrap();

        let handler = ToolHandler::new(repo.clone(), McpConfig::default());
        for filename in ["live.md", "dangling.md"] {
            let err = handler
                .call_tool(
                    "update_state",
                    serde_json::json!({"filename": filename, "content": "pwned"}),
                )
                .unwrap_err();
            assert!(
                err.to_string().contains("Refusing to write the state file"),
                "expected rejection for {filename:?}: {err}"
            );
        }
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "original");
        assert!(!dir.path().join("missing.md").exists());
    }

    #[cfg(unix)]
    #[test]
    fn test_update_state_rejects_symlinked_state_dir() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        let outside_dir = dir.path().join("outside");
        std::fs::create_dir(&outside_dir).unwrap();
        symlink(&outside_dir, repo.join("state")).unwrap();

        let handler = ToolHandler::new(repo.clone(), McpConfig::default());
        let err = handler
            .call_tool(
                "update_state",
                serde_json::json!({"filename": "problems.md", "content": "pwned"}),
            )
            .unwrap_err();
        assert!(
            err.to_string()
                .contains("Refusing to write the state directory")
        );
        assert_eq!(std::fs::read_dir(&outside_dir).unwrap().count(), 0);

        // A dangling `state` symlink must be refused rather than followed.
        let dangling_repo = dir.path().join("dangling-repo");
        std::fs::create_dir(&dangling_repo).unwrap();
        symlink(dir.path().join("nowhere"), dangling_repo.join("state")).unwrap();
        let handler = ToolHandler::new(dangling_repo, McpConfig::default());
        let err = handler
            .call_tool(
                "update_state",
                serde_json::json!({"filename": "problems.md", "content": "pwned"}),
            )
            .unwrap_err();
        assert!(
            err.to_string()
                .contains("Refusing to write the state directory")
        );
        assert!(!dir.path().join("nowhere").exists());
    }

    #[cfg(unix)]
    #[test]
    fn test_write_state_file_holds_state_dir_against_a_late_symlink_swap() {
        use std::os::unix::fs::symlink;

        // Calling the writer directly skips `update_state`'s up-front checks,
        // standing in for `state/` being swapped for a symlink after them.
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        let outside_dir = dir.path().join("outside");
        std::fs::create_dir(&outside_dir).unwrap();
        symlink(&outside_dir, repo.join("state")).unwrap();

        let err = write_state_file(&repo, "problems.md", "pwned").unwrap_err();
        assert!(
            err.to_string()
                .contains("Refusing to write the state directory"),
            "{err}"
        );
        assert_eq!(std::fs::read_dir(&outside_dir).unwrap().count(), 0);

        // A dangling symlink is not followed to create the directory either.
        let dangling_repo = dir.path().join("dangling-repo");
        std::fs::create_dir(&dangling_repo).unwrap();
        symlink(dir.path().join("nowhere"), dangling_repo.join("state")).unwrap();
        assert!(write_state_file(&dangling_repo, "problems.md", "pwned").is_err());
        assert!(!dir.path().join("nowhere").exists());
    }

    #[cfg(unix)]
    #[test]
    fn test_write_state_file_replaces_a_late_target_symlink() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(repo.join("state")).unwrap();
        let outside = dir.path().join("outside.md");
        std::fs::write(&outside, "original").unwrap();
        symlink(&outside, repo.join("state/live.md")).unwrap();

        write_state_file(&repo, "live.md", "new").unwrap();

        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "original");
        let target = repo.join("state/live.md");
        assert!(
            !std::fs::symlink_metadata(&target)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "new");
        // No temporary file is left behind.
        assert_eq!(std::fs::read_dir(repo.join("state")).unwrap().count(), 1);
    }

    #[test]
    fn test_write_state_file_creates_missing_state_dir() {
        let dir = tempfile::tempdir().unwrap();
        write_state_file(dir.path(), "problems.md", "content").unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.path().join("state/problems.md")).unwrap(),
            "content"
        );
    }

    #[cfg(unix)]
    #[test]
    fn test_update_state_does_not_write_through_a_hard_link() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        std::fs::create_dir_all(repo.join("state")).unwrap();
        let outside = dir.path().join("outside.md");
        std::fs::write(&outside, "original").unwrap();
        std::fs::hard_link(&outside, repo.join("state/problems.md")).unwrap();

        let handler = ToolHandler::new(repo.clone(), McpConfig::default());
        handler
            .call_tool(
                "update_state",
                serde_json::json!({"filename": "problems.md", "content": "updated"}),
            )
            .unwrap();

        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "original");
        assert_eq!(
            std::fs::read_to_string(repo.join("state/problems.md")).unwrap(),
            "updated"
        );
        let leftovers: Vec<_> = std::fs::read_dir(repo.join("state"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|name| name.ends_with(".tmp"))
            .collect();
        assert!(
            leftovers.is_empty(),
            "temporary file left behind: {leftovers:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn test_extract_journal_entry_rejects_symlinked_entry() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().unwrap();
        let journal_dir = dir.path().join("journal");
        std::fs::create_dir(&journal_dir).unwrap();
        let outside_entry = dir.path().join("outside.md");
        std::fs::write(
            &outside_entry,
            "---\ntimestamp: 2026-01-01T10:00:00Z\n---\n\nPC/ Chest pain\n",
        )
        .unwrap();
        symlink(&outside_entry, journal_dir.join("entry.md")).unwrap();

        let handler = ToolHandler::new(dir.path().to_path_buf(), McpConfig::default());
        let err = handler
            .call_tool(
                "extract_journal_entry",
                serde_json::json!({"filename": "entry.md"}),
            )
            .unwrap_err();

        assert!(err.to_string().contains("it is a symlink"));
    }
}
