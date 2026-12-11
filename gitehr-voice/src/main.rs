// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::Result;

/// Restore the default SIGPIPE action on Unix, so a closed output pipe ends
/// the process silently instead of making the next `println!` panic. Kept
/// separate from the core CLI's copy because plugins do not depend on GitEHR
/// internals.
#[cfg(unix)]
fn reset_sigpipe() {
    // SAFETY: called once at the start of `main`, before any other thread
    // exists; setting a signal disposition to `SIG_DFL` has no other effect.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}

#[cfg(not(unix))]
fn reset_sigpipe() {}

fn main() -> Result<()> {
    reset_sigpipe();
    gitehr_voice::run()
}
