# gitehr family-history

Record conditions in blood relatives in `state/family-history.md`. Include the relative’s age when the condition began, if known.

Record one condition per entry. If a relative has two conditions, add two entries. The structured information can be used in clinical summaries, the desktop app, risk calculators such as QRISK3 and FRAX, and automated tools. FHIR export is planned.

Each update saves the state file and a journal entry in the same Git commit, leaving unrelated staged changes alone. GitEHR won’t overwrite a state file that has uncommitted changes. If the commit fails, it restores the previous state.

The relative's name is not recorded.

If a stored family-history id is blank, has leading or trailing whitespace, or
is used twice (for example after a hand edit), every subcommand refuses the file
rather than risk changing the wrong record. Fix the id in
`state/family-history.md` and retry.

## gitehr family-history list

```bash
gitehr family-history list [--json] [--all]
```

Lists family-history entries by default. Use `--all` to include entries marked
`entered-in-error`. Use `--json` for GUI/automation output.

## gitehr family-history add

```bash
gitehr family-history add --relationship <text> --condition <text> [OPTIONS]
```

Records a condition in a relative.

| Option | Description |
|---|---|
| `--relationship <text>` | Relationship to the patient, e.g. `mother`, `brother`, `maternal grandmother` |
| `--condition <text>` | Condition display name |
| `--onset-age <years>` | Relative's age in whole years when the condition began (`0`-`130`) |
| `--contributed-to-death` | The condition contributed to the relative's death |
| `--fhir-json <path>` | FHIR R4 `FamilyMemberHistory` JSON resource to embed |
| `--note <text>` | Optional journal narrative |
| `--source-type <type>` | Provenance: `self-reported`, `clinician-asserted`, `portal-extracted`, `sar`, `paper-transcribed`, `device`, or `inferred` |
| `--source-detail <text>` | Provenance: controller, portal, device or citation |
| `--acquired-via <id>` | Provenance: acquisition id (see `gitehr acquisitions`) |
| `--document-ref <path>` | Provenance: regular-file or manifest-backed directory Document under `documents/` or `imaging/`; its SHA-256 is recorded |
| `--evidence-level <level>` | Provenance: `documented`, `inferred`, or `assumed` |
| `--confidence <level>` | Provenance: `high`, `medium`, or `low` |

`--relationship` and `--condition` must not be blank. `--source-type` is required
when any other provenance option is given. The `provenance` block is omitted
when none is supplied.

Example:

```bash
gitehr family-history add \
  --relationship father \
  --condition "Myocardial infarction" \
  --onset-age 54 \
  --source-type self-reported
```

## gitehr family-history entered-in-error

```bash
gitehr family-history entered-in-error <id> [--reason <text>]
```

Marks an entry as `entered-in-error` without deleting it. The entry is hidden
from the default list but remains visible with `--all` and remains in Git
history and the journal audit trail. An entry already marked `entered-in-error` is refused, so its
original `entered_in_error_at` and `entered_in_error_reason` are kept.

The journal entry for each mutation names the relationship, condition and id, followed by
any non-blank `--note` or `--reason` as a `Note:` or `Reason:` line.
