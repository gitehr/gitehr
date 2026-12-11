# gitehr demographics

Manage the current patient demographic summary in `state/demographics.md`.

The desktop app reads this file to show the patient’s details in the record header. Automated tools can read it too. Each update saves the state file and a journal entry in the same Git commit without including unrelated staged changes. GitEHR won’t overwrite a state file that has uncommitted changes. If the commit fails, it restores the previous state.

## gitehr demographics show

```text
gitehr demographics show [--json]
```

Shows the current demographics. The human-readable view lists name, preferred
name, date of birth, NHS number and identifiers; use `--json` for every field,
including title and address.

## gitehr demographics set

```text
gitehr demographics set [OPTIONS]
```

Options:

- `--title <title>`
- `--full-name <name>`
- `--preferred-name <name>`
- `--address <address>`
- `--date-of-birth <YYYY-MM-DD>`
- `--nhs-number <number>`
- `--identifier <type:value>` repeatable
- `--note <text>` optional note, added to the journal entry after the generated summary of what changed (it never replaces that summary)

Only the fields you supply change; blank values are ignored, so a field cannot
be cleared with this command. `--nhs-number` also sets the `NHS` identifier, and
an `--identifier` replaces any existing identifier of the same type (matched
case-insensitively). If every value you supply is blank, the command fails with
`No demographic fields supplied` and writes nothing.

Example:

```bash
gitehr demographics set --title Mr --full-name "Alex Smith" --date-of-birth 1970-01-01 --nhs-number 1234567890
gitehr demographics show --json
```
