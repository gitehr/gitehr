<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/images/gitehr-wordmark-v2-dark.svg">
    <img src="assets/images/gitehr-wordmark-v2.svg" alt="GitEHR" height="64">
  </picture>
</h1>

An open-source health record that works offline.

[![CI](https://github.com/gitehr/gitehr/actions/workflows/ci.yml/badge.svg)](https://github.com/gitehr/gitehr/actions/workflows/ci.yml)
[![Licence: AGPL-3.0](https://img.shields.io/badge/Licence-AGPL--3.0-blue.svg)](LICENSE)
[![Latest release](https://img.shields.io/github/v/release/gitehr/gitehr)](https://github.com/gitehr/gitehr/releases)

> [!WARNING]
> **Developer preview.** Use sample records only. GitEHR does not yet encrypt stored records or sign journal entries. See the [current safety controls and limits](https://gitehr.org/safety/controls-in-practice/).

GitEHR is designed for small private clinics, individuals and families, expedition medics and aeromedical repatriation teams. Keep notes, medications and documents together in a record you can take with you. Dedicated repatriation workflows are planned.

## Quick start

Install [Git](https://git-scm.com/install) first. On macOS or Linux, install the released CLI. The script verifies the release checksum and installs to `~/.local/bin`:

```sh
curl -LsSf https://github.com/gitehr/gitehr/releases/latest/download/gitehr-installer.sh | sh
```

For Homebrew, Scoop, Windows MSI or standalone archives, see [Install the CLI](https://gitehr.org/install/cli/). Use a prebuilt release or build from a full checkout for this example: the published `gitehr` 0.6.0 crate cannot create new records.

Create a sample Store and enter its first record. The Git settings apply only to this sample repository:

```sh
mkdir sample-store && cd sample-store
gitehr store init sample-patient
cd sample-patient
git config --local user.name "GitEHR Demo"
git config --local user.email "demo@example.invalid"
git config --local commit.gpgsign false
gitehr journal add "Synthetic entry: three days of cough, no fever."
gitehr journal show LATEST
gitehr verify
```

[`gitehr verify`](https://gitehr.org/cli/verify/) checks the available history for policy violations, such as edits to a committed journal entry. To use the desktop app instead, see the [desktop quick start](https://gitehr.org/gui/quick-start/).

## Documentation

The documentation is at [gitehr.org](https://gitehr.org/), with the Markdown sources in [`docs/`](docs/). Start with the [CLI overview](https://gitehr.org/cli/cli/) or the [desktop app](https://gitehr.org/gui/gui/). The [roadmap](spec/roadmap.md) and [CHANGELOG](CHANGELOG.md) track what is done and what is planned.

## Contributing

See the [developer workflow](docs/cli/developer-workflow.md) for building and testing, and [`CONTRIBUTING.md`](CONTRIBUTING.md) for the code of conduct. Run `s/lint` and `s/test` before opening a pull request.

## Licence

Code is licensed under [AGPL-3.0](LICENSE). GitEHR concepts, documentation and data formats are licensed under [CC-BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Copyright © 2022-26 Baw Medical Ltd.

## Design

1. **Git-based storage**

   - Leverages Git's distributed nature and version control
   - Each change is tracked and auditable
   - Multiple contributors can work on the same record
   - A full folder copy includes the working files and the saved Git history

2. **Immutable journal structure**

    - Clinical entries are stored in chronological order
    - Each entry is committed to Git as a chronological history
    - Git content-addresses commits and file blobs, making stored objects tamper-evident
    - `gitehr verify` checks GitEHR's append-only rules. Authorised authorship checks and enforcement on a server are planned.

3. **Clear data organisation**

   - `/journal` - Immutable chronological entries
   - `/state` - Current clinical state that may be updated
   - `/imaging` - Medical imaging and related data
   - `/.gitehr` - Configuration and internal data

4. **Security**

   - A known Git history is tamper-evident through content-addressed hashing; authorship and rewrite protection require future controls
   - Encryption at rest is planned, not yet implemented (roadmap R67/R68)
   - Digital signatures are planned, not yet implemented (roadmap R41/R69)
   - Transport archives are unencrypted snapshots, not full backups

5. **Two-part architecture**
   - Core CLI tool for data operations (`gitehr`)
   - Desktop GUI for trying the sample workflows (`gitehr gui`)

This repository is a monorepo combining the core CLI, the desktop GUI, plugins, documentation and the repository template.
