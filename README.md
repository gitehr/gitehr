<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/images/gitehr-wordmark-v2-dark.svg">
    <img src="assets/images/gitehr-wordmark-v2.svg" alt="GitEHR" height="64">
  </picture>
</h1>

A Git-based, decentralised, multi-contributor Electronic Health Record system.

[![CI](https://github.com/gitehr/gitehr/actions/workflows/ci.yml/badge.svg)](https://github.com/gitehr/gitehr/actions/workflows/ci.yml)
[![Licence: AGPL-3.0](https://img.shields.io/badge/Licence-AGPL--3.0-blue.svg)](LICENSE)
[![Latest release](https://img.shields.io/github/v/release/gitehr/gitehr)](https://github.com/gitehr/gitehr/releases)

> [!WARNING]
> **Developer preview.** Use sample records only. Do not store real patient data in GitEHR yet: encryption at rest and digital signatures are not implemented, and the [safety controls](https://gitehr.org/safety/controls-in-practice/) needed before real-patient use are still open.

GitEHR keeps each patient's record in its own Git repository: an append-only journal of clinical entries, plus current-state files such as medications and allergies. Anyone who holds a copy holds the whole record and its history. It is for clinicians, patients and developers who want a health record that is portable, works offline and can be checked for tampering.

## Quick start

Install a released CLI on macOS or Linux (the script verifies the release checksum and installs to `~/.local/bin`):

```sh
curl -LsSf https://github.com/gitehr/gitehr/releases/latest/download/gitehr-installer.sh | sh
```

Homebrew, Scoop, the Windows MSI and standalone archives are listed in [Install the CLI](https://gitehr.org/install/cli/). Git must also be installed. `cargo install gitehr` is not recommended yet: the 0.6.0 crate cannot create new records.

Create a synthetic record, add an entry and read it back:

```sh
mkdir sample-store && cd sample-store
gitehr store init
gitehr user add demo "Dr Example" --role gp
gitehr user activate demo
gitehr journal add "Synthetic entry: three days of cough, no fever."
gitehr journal show LATEST
gitehr verify
```

`gitehr verify` reports whether any committed journal entry has been changed or deleted. To use the desktop app instead, see the [desktop quick start](https://gitehr.org/gui/quick-start/).

## Documentation

The documentation is at [gitehr.org](https://gitehr.org/), with the Markdown sources in [`docs/`](docs/). Start with the [CLI overview](https://gitehr.org/cli/cli/) or the [desktop app](https://gitehr.org/gui/gui/). The [roadmap](spec/roadmap.md) and [CHANGELOG](CHANGELOG.md) track what is done and what is planned.

## Design

1. **Git-based storage**

   - Leverages Git's distributed nature and version control
   - Each change is tracked and auditable
   - Multiple contributors can work on the same record
   - Full history is preserved

2. **Immutable journal structure**

    - Clinical entries are stored in chronological order
    - Each entry is committed to Git as a chronological history
    - Git content-addresses commits and file blobs, making stored objects tamper-evident
    - A planned policy checker will enforce GitEHR-specific append-only and authorship rules

3. **Clear data organisation**

   - `/journal` - Immutable chronological entries
   - `/state` - Current clinical state that may be updated
   - `/imaging` - Medical imaging and related data
   - `/.gitehr` - Configuration and internal data

4. **Security**

   - A known Git history is tamper-evident through content-addressed hashing; authorship and rewrite protection require future controls
   - Encryption at rest is planned, not yet implemented (roadmap R67/R68)
   - Digital signatures are planned, not yet implemented (roadmap R41/R69)
   - Transport format for secure data movement

5. **Two-part architecture**
   - Core CLI tool for data operations (`gitehr`)
   - Reference GUI for clinical use (`gitehr gui`)

This repository is a monorepo combining the core CLI, the desktop GUI, plugins, documentation and the repository template.

## Contributing

See the [developer workflow](docs/cli/developer-workflow.md) for building, testing and the local development loop, and [`CONTRIBUTING.md`](CONTRIBUTING.md) for the code of conduct. Run `s/lint` and `s/test` before opening a pull request.

## Licence

Code is licensed under [AGPL-3.0](LICENSE). GitEHR concepts, documentation and data formats are licensed under [CC-BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Copyright © 2022-26 Baw Medical Ltd.
