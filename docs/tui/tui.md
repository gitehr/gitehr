# TUI

!!! info "Planned"
    The terminal user interface (TUI) is planned. You can’t use it yet.

## Why a TUI

The desktop app needs a graphical session, a built-in browser engine and at least a few hundred megabytes of memory. A terminal interface could serve people who don’t have that setup:

- Field clinics in humanitarian or military contexts running over slow SSH on a satellite link.
- Refurbished or low-spec hardware in resource-limited settings.
- Sysadmins and clinical informaticians operating over SSH into a repo-hosting server.
- Emergency fallback when the GUI is unavailable but a record still needs to be added.

A terminal interface could run over SSH and fit on a small screen without a graphical desktop.

## Intended scope

The terminal interface would use the same command-line operations as the desktop app. It would not add operations of its own.

Likely first capabilities:

- Browse a patient record (journal timeline, state files).
- Read journal entries by entry ID or by search.
- Add a journal entry from a multi-line editor.
- View and edit state files.
- Show repository status and contributors.

## Technology

[Ratatui](https://ratatui.rs/), a Rust library for terminal interfaces, is the likely choice.

## Status

Not started. Tracked under the "GUI and UX" workstream of the [roadmap](https://github.com/gitehr/gitehr/blob/main/spec/roadmap.md). If you want to contribute, the right starting point is an issue describing the smallest useful TUI.
