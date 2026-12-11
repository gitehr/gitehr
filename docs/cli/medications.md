<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# gitehr medications

Manage current and past medications, including supplements, in `state/medications.md`.

The desktop app, personal health record apps and automated tools can read this file. Each update saves the state file and a journal entry in the same Git commit without including unrelated staged changes. GitEHR won’t overwrite a state file that has uncommitted changes. If the commit fails, it restores the previous state.

State updates use atomic file replacement and preserve Unix mode bits. File-specific ACLs, extended attributes, and Windows file attributes are not preserved. Configure required ACLs on the `state/` directory so replacement files inherit them; other per-file metadata is unsupported.

If a stored medication id is blank, has leading or trailing whitespace, or is used twice (for example after a hand edit), every subcommand refuses the file rather than risk changing the wrong record. Fix the id in `state/medications.md` and retry.

## gitehr medications list

```text
gitehr medications list [--json] [--all]
```

Lists active medications by default. Use `--all` to include stopped entries and `--json` for GUI/automation output.

## gitehr medications add

```text
gitehr medications add --name <name> [--dose <dose>] [--route <route>] [--frequency <frequency>] [--indication <text>] [--prescriber <name>] [--started <YYYY-MM-DD>] [--supplement] [--note <text>] [--source-type <type>] [--source-detail <text>] [--acquired-via <acquisition-id>] [--document-ref <path>] [--evidence-level <level>] [--confidence <level>]
```

`--supplement` marks the entry as a supplement rather than a prescribed medication, so PHR/GUI views can distinguish the two. `--started`, when given, must be a valid calendar date in exact, zero-padded `YYYY-MM-DD` format. An optional note is appended to the generated audit narrative; it does not replace the action and medication identity.

The optional `--source-type` (`self-reported`, `clinician-asserted`, `portal-extracted`, `sar`, `paper-transcribed`, `device`, `inferred`), `--source-detail`, `--acquired-via`, `--document-ref`, `--evidence-level` (`documented`, `inferred`, `assumed`) and `--confidence` (`high`, `medium`, `low`) flags record a `provenance` block on the entry, so a documented fact can be told apart from an inference. `--source-type` is required when supplying any other provenance flag. The block is omitted entirely when none of these flags is given. `--document-ref <path>` names an existing Document under `documents/` or `imaging/` (a regular file or manifest-backed directory, with no traversal or symlinks) and records its path and SHA-256 as `document_ref`.

## gitehr medications stop

```text
gitehr medications stop <id> [--date <YYYY-MM-DD>] [--reason <text>]
```

Marks an active medication stopped without deleting it. `--date` defaults to today, must be a valid calendar date in exact, zero-padded `YYYY-MM-DD` format, and cannot precede the medication's start date. A stopped medication cannot be stopped again because that would overwrite its original cessation details. An optional reason is appended to the generated audit narrative.

Example:

```bash
gitehr medications add --name Atorvastatin --dose 20mg --route oral --frequency "once daily at night" --indication Hypercholesterolaemia --started 2026-01-15
gitehr medications list --json
gitehr medications stop MED-20260115T090000Z-1a2b3c4d --reason "Statin intolerance"
```
