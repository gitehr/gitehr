<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Repository structure

A **Store** holds one or more records. Each record has its own folder and Git history. If you’re looking for a patient’s notes, documents or clinical summary, open their record folder rather than the Store folder.

## Top-level layout

```text
sample-store/
├── gitehr-mpi.json
├── sample-patient/
│   ├── .git/
│   ├── .gitehr/
│   ├── documents/
│   ├── fhir/
│   ├── imaging/
│   ├── journal/
│   ├── openehr/
│   ├── state/
│   └── README.md
└── second-sample/
```

[`gitehr store init`](../cli/store.md) creates the Store and its first record. `gitehr store add` creates another record. The Main Patient Index (`gitehr-mpi.json`) links each subject’s GitEHR ID and any recorded identifiers, such as an NHS number, to the record folder. It is an index, not a copy of the clinical records.

`.git/` holds the saved history for one record. A new record starts with files on disk but no initial commit. Until the relevant files are committed, they are not part of that Git history and won’t be included in a Git clone.

## .gitehr

GitEHR uses `.gitehr/` to recognise a record folder. It contains the record’s ID and other settings, not its clinical notes.

- `ID` - the subject’s GitEHR ID, also recorded in the Store index.
- `GITEHR_VERSION` - the GitEHR version recorded for this repository.
- `gitehr` - the command-line executable copied in when the record is created. Use your installed GitEHR for records you receive; don’t run executables bundled in an untrusted record.
- `contributors.json` - the list of contributors and the active author, once configured.
- `remotes.json` - named GitEHR remotes, if configured. These are separate from `git remote` settings.

An older record may contain an `ENCRYPTED` marker. It does **not** mean the files are encrypted. GitEHR does not yet encrypt records at rest.

## journal/

Each [journal entry](../cli/journal.md) is a Markdown file. Its name starts with the date and time in UTC, followed by a unique ID:

```
journal/YYYYMMDDTHHMMSS.mmmZ-<UUID>.md
```

Each file starts with a YAML header containing a `timestamp` and, where available, an `author`. A `documents` list can link to source files. Each reference records a `path` and `sha256`, and may include the `original_filename`. The note text follows the header.

For example, this entry header links to a sample letter:

```yaml
timestamp: 2026-12-11T18:31:40.809978179Z
documents:
  - path: documents/2026-12-11-sample-letter-d3216e44.txt
    sha256: d3216e44b533240a3f6628c957551b8792b72cf48fbdf2be058fffa07c5f086e
    original_filename: sample-letter.txt
```

To correct a clinical note, add a new entry that identifies the original and explains the correction. Do not edit the original file.

## state/

Clinical information that can change over time. Examples:

- `allergies.md`
- `conditions.md`
- `family-history.md`
- `medications.md`
- `observations.md` - recorded measurements, including historical readings; not just the latest value
- `vaccinations.md`
- `demographics.md`
- `about-me.md`

Use the relevant command, such as [`gitehr medications`](../cli/medications.md), to update structured clinical information. These commands save the updated state and a journal entry together. The general [`gitehr state`](../cli/state.md) command works directly with files and does not add a journal entry.

## documents/

This folder holds source Documents such as PDFs, scanned letters and care plans. To update a Document, add a new one rather than replacing the original. A journal entry that refers to a Document records its SHA-256 fingerprint so you can check whether the file has changed with [`gitehr document verify`](../cli/document.md#gitehr-document-verify).

On add, the CLI names each Document:

```
documents/YYYY-MM-DD-<descriptive-slug>-<first-8-hex-of-sha256>.<ext>
```

The journal entry keeps the original filename. The fingerprint suffix helps distinguish files that contributors may have named the same way while working offline.

## imaging/

This folder holds imaging Documents such as DICOM studies, scans and clinical photographs. Add them with `gitehr document add --imaging`. GitEHR stores all the files in a multi-file study together, not just a link to another system. The study folder contains a `manifest.json` listing a fingerprint for every source file. The journal entry records the study folder’s path and the fingerprint of the manifest.

## fhir/ and openehr/

New records include folders for planned FHIR and openEHR support. The templates describe the intended layout; the presence of these folders does not mean native FHIR or openEHR import and export are available.

## Notes on portability

A complete folder copy includes `.git/` and the files currently on disk. A regular Git clone includes saved history but not uncommitted files. Neither includes the parent Store’s index when you copy or clone only one patient record.

[`gitehr transport`](../cli/transport.md) packages the files currently in the record’s data folders, without `.git/`. It is a snapshot, not a full backup: it cannot restore earlier versions or removed files. The archive is not encrypted.
