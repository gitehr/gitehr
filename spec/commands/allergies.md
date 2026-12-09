<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# `gitehr allergies`

Manages the current allergy and adverse-reaction summary stored in
`state/allergies.md`. This is typed state for GUI headers, clinical warning
strips, and automation. The journal remains the audit trail for why the current
state changed.

All subcommands require the current directory to be a GitEHR repository.

Every subcommand refuses a state file whose stored allergy ids are blank, have
leading or trailing whitespace, or are duplicated, before listing or changing
anything. Commands match ids exactly and change the first match, so such an id
could never be addressed, or a command could change the wrong `allergies` entry.

Unrecognised YAML fields, on a record or at the top level of the front matter, are preserved when a command rewrites the file, so fields written by a newer GitEHR version survive. They appear in `--json` output. Fields inside a nested `provenance` block are not yet preserved (R93).

### `gitehr allergies list [--json] [--all]`

Lists active allergies by default. With `--all`, includes inactive entries.
With `--json`, emits a stable JSON array for GUI and automation callers.

The JSON shape for each allergy is:

```json
{
  "id": "ALG-20260629T120000Z-4f2a9c1b",
  "agent": "Penicillin",
  "reaction": "Rash",
  "severity": "high",
  "status": "active",
  "recorded_at": "2026-06-29T12:00:00Z",
  "recorded_by": "dr-smith",
  "inactive_at": null,
  "inactive_reason": null,
  "note": "Patient reports childhood reaction."
}
```

Severity values are `low`, `moderate`, `high`, and `critical`.
Status values are `active` and `inactive`.

### `gitehr allergies add --agent <agent> --reaction <reaction> [OPTIONS]`

Adds an active allergy or adverse reaction.

**Options:**

| Option | Description |
|---|---|
| `--agent <agent>` | Allergen or causative agent |
| `--reaction <reaction>` | Reaction text |
| `--severity <severity>` | `low`, `moderate`, `high`, or `critical` (default `moderate`) |
| `--note <text>` | Optional clinical note |
| `--source-type <type>` | Provenance: `self-reported`, `clinician-asserted`, `portal-extracted`, `sar`, `paper-transcribed`, `device`, or `inferred` |
| `--source-detail <text>` | Provenance: controller, portal, device or citation |
| `--acquired-via <id>` | Provenance: acquisition id (see `gitehr acquisitions`) |
| `--document-ref <path>` | Provenance: file under `documents/` or `imaging/` substantiating this; its SHA-256 is recorded |
| `--evidence-level <level>` | Provenance: `documented`, `inferred`, or `assumed` |
| `--confidence <level>` | Provenance: `high`, `medium`, or `low` |

`--source-type` is required when any other provenance option is given. The `provenance` block is optional and omitted from the entry (and from JSON output) when no provenance option is supplied. See [`record-provenance-and-acquisition.md`](../record-provenance-and-acquisition.md).

Behavior:

- Appends a new active entry to `state/allergies.md`.
- Generates a stable allergy id.
- Stages `state/allergies.md`, writes a journal entry describing the addition
  (agent, reaction, severity and id, then any non-blank `--note` as a `Note:`
  line), and commits both together.

### `gitehr allergies inactive <id> [--reason <text>]`

Marks an allergy inactive without deleting it.

Behavior:

- Finds the matching allergy id in `state/allergies.md`, and refuses an allergy
  that is already inactive rather than overwriting its inactivation metadata.
- Sets `status: inactive`, `inactive_at`, and optional `inactive_reason`.
- Stages `state/allergies.md`, writes a journal entry describing the inactivation
  (agent and id, then any non-blank `--reason` as a `Reason:` line), and commits
  both together.

Mutation commits contain only `state/allergies.md` and the generated journal
entry, leaving unrelated staged work untouched. A mutation refuses a dirty state
file (an untracked, unmodified scaffold template is accepted) and restores the
prior file and index state if writing or committing fails.

Examples:

```bash
gitehr allergies add --agent Penicillin --reaction Rash --severity high
gitehr allergies list --json
gitehr allergies inactive ALG-20260629T120000Z-4f2a9c1b --reason "Entered in error."
```
