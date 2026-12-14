# CLI overview

!!! note "Developer tool"
    Use the command line to automate tasks, test GitEHR or connect it to other software. If you’re a clinician or patient exploring the preview, start with the [desktop app](../gui/gui.md).

## Basics

- Running `gitehr` with no arguments prints the version followed by a list of subcommands.
- Most commands require a GitEHR repository in the current directory (presence of `.gitehr/`). Exceptions are listed on each command page.
- Add `--help` to any subcommand to see its exact syntax (`gitehr journal --help`, `gitehr journal add --help`).

## Command pages

Each command has its own page. Subcommands are sections within the parent command's page.

| Command | Purpose |
|---|---|
| [`gitehr store`](store.md) | Manage the Store - subjects + MPI (`init`, `add`, `remove`, `list`, `search`, `link`, `unlink`, `merge`, `path`) |
| [`gitehr config`](config.md) | Set local machine config such as the default Store path |
| [`gitehr journal`](journal.md) | Append-only clinical journal (`add`, `list-entry`, `show`, `drafts`) |
| [`gitehr document`](document.md) | Attach immutable source documents - PDFs, scans, imaging - referenced from journal entries |
| [`gitehr import`](import.md) | Import journal entries or documents from a file or directory |
| [`gitehr state`](state.md) | Mutable current state files (`list`, `get`, `set`) |
| [`gitehr demographics`](demographics.md) | Typed patient demographics state for headers and automation |
| [`gitehr acquisitions`](acquisitions.md) | Record-acquisition register (SARs, portal pulls, paper) and SAR letters |
| [`gitehr allergies`](allergies.md) | Typed allergy/adverse-reaction state for clinical warning displays |
| [`gitehr conditions`](conditions.md) | Typed condition and problem-list state for clinical summaries |
| [`gitehr family-history`](family-history.md) | Typed family-history state (relative, condition, onset age) for summaries and risk calculators |
| [`gitehr medications`](medications.md) | Typed medication state for prescribing and PHR display |
| [`gitehr observations`](observations.md) | Typed observation state (vitals, labs) for clinical summaries |
| [`gitehr vaccinations`](vaccinations.md) | Typed vaccination/immunisation state with optional FHIR R4 payloads |
| [`gitehr user`](user.md) | Manage contributors and the active author |
| [`gitehr remote`](remote.md) | Named remote repositories for sync |
| [`gitehr status`](status.md) | Summarise the repository |
| [`gitehr verify`](verify.md) | Check the Git history keeps the journal append-only and Documents write-once |
| [`gitehr encrypt`](encrypt.md) / [`gitehr decrypt`](decrypt.md) | Encryption-at-rest status and legacy-marker removal |
| [`gitehr transport`](transport.md) | Bundle and unbundle the repository as a single archive |
| [`gitehr gui`](gui.md) | Launch the bundled or system GUI |
| [`gitehr upgrade`](upgrade.md) / [`gitehr upgrade-binary`](upgrade.md#gitehr-upgrade-binary) | Upgrade the repository and bundled binary, or refresh only the bundled binary |
| [`gitehr version`](version.md) | Print the CLI and Git versions |
| [`gitehr completions`](completions.md) | Generate shell completion scripts |
| [`gitehr plugins`](plugins.md) | List installed `gitehr-*` plugins (Git-style `$PATH` extensibility) |

## Developer-facing pages

- [Developer workflow](developer-workflow.md) - typical local dev loop, version bump policy, manual testing recipes.
- [MCP usage](mcp-usage.md) - integrating the MCP server with LLM clients.

## End-to-end demo

The shortest useful demonstration of the CLI:

```bash
mkdir patient-record && cd patient-record
gitehr store init

gitehr user add me "Dr Marcus Baw" --role gp
gitehr user activate me

gitehr journal add "Initial consultation. Patient reports 3 weeks of breathlessness on exertion."
gitehr journal add "Echo arranged. Started furosemide 40mg OD."
gitehr journal add "Follow-up: symptoms improved. EF 35%. Started ramipril and bisoprolol."

gitehr journal show LATEST   # read back the latest entry
```
