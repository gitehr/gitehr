# gitehr allergies

Manage current allergies and adverse reactions in `state/allergies.md`.

The desktop app uses this file for allergy warnings. Other tools can read it too. Each update saves the state file and a journal entry in the same Git commit, leaving unrelated staged changes alone. GitEHR won’t overwrite a state file that has uncommitted changes. If the commit fails, it restores the previous state.

If a stored allergy id is blank, has leading or trailing whitespace, or is used twice (for example after a hand edit), every subcommand refuses the file rather than risk changing the wrong record. Fix the id in `state/allergies.md` and retry.

## gitehr allergies list

```text
gitehr allergies list [--json] [--all]
```

Lists active allergies by default. Use `--all` to include inactive entries and
`--json` for GUI/automation output.

## gitehr allergies add

```text
gitehr allergies add --agent <agent> --reaction <reaction> [--severity <severity>] [--note <text>] [--source-type <type>] [--source-detail <text>] [--acquired-via <acquisition-id>] [--document-ref <path>] [--evidence-level <level>] [--confidence <level>]
```

Severity is one of `low`, `moderate`, `high`, or `critical`; default is
`moderate`.

The optional `--source-type` (`self-reported`, `clinician-asserted`, `portal-extracted`, `sar`, `paper-transcribed`, `device`, `inferred`), `--source-detail`, `--acquired-via`, `--document-ref`, `--evidence-level` (`documented`, `inferred`, `assumed`) and `--confidence` (`high`, `medium`, `low`) flags record a `provenance` block on the entry. `--source-type` is required when supplying any other provenance flag. The block is omitted when none is given. `--document-ref <path>` names an existing Document under `documents/` or `imaging/` (a regular file or manifest-backed directory) and records its path and SHA-256 as `document_ref`.

## gitehr allergies inactive

```text
gitehr allergies inactive <id> [--reason <text>]
```

Marks an allergy inactive without deleting it. An allergy that is already inactive is refused, so its original `inactive_at` and `inactive_reason` are kept.

The journal entry for each mutation names the allergy and its id, followed by any non-blank `--note` or `--reason` as a `Note:` or `Reason:` line.

Example:

```bash
gitehr allergies add --agent Penicillin --reaction Rash --severity high
gitehr allergies list --json
```
