// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A closed output pipe must end `gitehr-clincalc` quietly, not panic (R89).

#![cfg(unix)]

use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};

#[test]
fn closed_stdout_pipe_exits_quietly() {
    // Close the read end before the child starts, so its first write to
    // stdout always meets a closed pipe.
    let (reader, writer) = std::io::pipe().expect("create pipe");
    drop(reader);

    let output = Command::new(env!("CARGO_BIN_EXE_gitehr-clincalc"))
        .arg("version")
        .stdout(Stdio::from(writer))
        .stderr(Stdio::piped())
        .output()
        .expect("run gitehr-clincalc version");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("panicked") && !stderr.contains("Broken pipe"),
        "closed pipe produced an error: {stderr}"
    );
    assert_eq!(
        output.status.signal(),
        Some(libc::SIGPIPE),
        "gitehr-clincalc should be ended by SIGPIPE, got {:?}",
        output.status
    );
}
