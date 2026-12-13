// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::{Context, Result, bail};
use std::io::{self, BufRead, IsTerminal, Write};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;
use voice_engine::{
    audio::Audio,
    capture::{Capture, LIMIT},
};

pub(crate) fn require_terminal() -> Result<()> {
    if !io::stdin().is_terminal() || !io::stderr().is_terminal() {
        bail!("Microphone dictation needs an interactive terminal for input and recording prompts");
    }
    Ok(())
}

pub(crate) fn record() -> Result<Option<Audio>> {
    eprint!(
        "Synthetic speech only. Press Enter to start the default microphone, or Ctrl-C to cancel: "
    );
    io::stderr().flush()?;
    if !enter(io::stdin().lock())? {
        return Ok(None);
    }

    // Show the indicator before opening the device, then tell the author when
    // it is ready. Do not start recording while loading a speech model.
    eprintln!("Opening microphone…");
    let capture = Capture::start()?;
    eprintln!(
        "Recording (up to {} seconds). Press Enter to stop, Ctrl-C to cancel.",
        LIMIT.as_secs()
    );

    // A line read can block indefinitely. Watch the device and deadline on
    // the main thread so neither can keep the microphone open. On timeout or
    // device error the CLI exits, including any pending terminal read.
    let (send, stop) = mpsc::channel();
    std::thread::Builder::new()
        .name("dictation-stop-input".into())
        .spawn(move || {
            let _ = send.send(enter(io::stdin().lock()));
        })
        .context("Could not wait for the stop key")?;

    loop {
        let remaining = capture.remaining()?;
        match stop.recv_timeout(remaining.min(Duration::from_millis(100))) {
            Ok(result) => {
                break if result? {
                    capture.finish().map(Some)
                } else {
                    Ok(None)
                };
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => {
                bail!("Lost terminal input; recording discarded")
            }
        }
    }
}

fn enter(mut input: impl BufRead) -> io::Result<bool> {
    let mut line = String::new();
    input.read_line(&mut line)?;
    Ok(matches!(line.as_str(), "\n" | "\r\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bare_enter_accepts_the_prompt() {
        assert!(enter(&b"\n"[..]).unwrap());
        assert!(enter(&b"\r\n"[..]).unwrap());
        assert!(!enter(&b""[..]).unwrap());
        assert!(!enter(&b"cancel\n"[..]).unwrap());
    }
}
