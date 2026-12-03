# gitehr vaccinations

Manage recorded vaccinations and immunisations in `state/vaccinations.md`.

This is typed state for current clinical summaries, GUI display, automation, and
future FHIR export. Mutations update the state file and create a journal entry
in the same isolated commit, leaving unrelated staged work untouched. The command
refuses to overwrite a state file with uncommitted changes, and restores the
previous state if the commit fails.
Use `gitehr immunisations` or `gitehr immunizations` as aliases if that spelling
is more natural.

If a stored vaccination id is blank, has leading or trailing whitespace, or is
used twice (for example after a hand edit), every subcommand refuses the file
rather than risk changing the wrong record. Fix the id in
`state/vaccinations.md` and retry.

## gitehr vaccinations list

```bash
gitehr vaccinations list [--json] [--all]
```

Lists completed vaccination entries by default. Use `--all` to include entries
marked `entered-in-error`. Use `--json` for GUI/automation output.

## gitehr vaccinations add

```bash
gitehr vaccinations add --vaccine <name> --date <YYYY-MM-DD> [OPTIONS]
```

Records a vaccination.

Common options:

| Option | Description |
|---|---|
| `--vaccine <name>` | Vaccine or immunisation display name |
| `--date <YYYY-MM-DD>` | Administration date, as a valid calendar date in exact, zero-padded `YYYY-MM-DD` format |
| `--dose-sequence <n>` | Dose sequence number |
| `--target-disease <text>` | Target disease; repeatable |
| `--site <text>` | Anatomical site, e.g. `left deltoid` |
| `--route <text>` | Administration route |
| `--product <text>` | Exact product administered |
| `--manufacturer <text>` | Manufacturer |
| `--batch-number <text>` | Batch or lot number |
| `--performer <text>` | Person or organisation administering |
| `--fhir-json <path>` | FHIR R4 `Immunization` JSON resource to embed |
| `--note <text>` | Optional journal narrative |
| `--source-type <type>` | Provenance: `self-reported`, `clinician-asserted`, `portal-extracted`, `sar`, `paper-transcribed`, `device`, or `inferred` |
| `--source-detail <text>` | Provenance: controller, portal, device or citation |
| `--acquired-via <id>` | Provenance: acquisition id (see `gitehr acquisitions`) |
| `--document-ref <path>` | Provenance: regular-file or manifest-backed directory Document under `documents/` or `imaging/`; its SHA-256 is recorded |
| `--evidence-level <level>` | Provenance: `documented`, `inferred`, or `assumed` |
| `--confidence <level>` | Provenance: `high`, `medium`, or `low` |

`--source-type` is required when any other provenance option is given. The `provenance` block is omitted when none is supplied.

Example:

```bash
gitehr vaccinations add \
  --vaccine MMR \
  --date 2026-06-30 \
  --dose-sequence 1 \
  --target-disease measles \
  --target-disease mumps \
  --target-disease rubella \
  --site "left deltoid" \
  --route intramuscular \
  --product Priorix \
  --manufacturer GSK \
  --batch-number ABC123
```

## gitehr vaccinations entered-in-error

```bash
gitehr vaccinations entered-in-error <id> [--reason <text>]
```

Marks a vaccination entry as `entered-in-error` without deleting it. The entry is
hidden from the default list but remains visible with `--all` and remains in Git
history and the journal audit trail. An entry already marked `entered-in-error` is refused, so its
original `entered_in_error_at` and `entered_in_error_reason` are kept.

The journal entry for each mutation names the vaccine, date and id, followed by
any non-blank `--note` or `--reason` as a `Note:` or `Reason:` line.
