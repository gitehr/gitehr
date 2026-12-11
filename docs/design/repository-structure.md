# Repository Structure

GitEHR keeps each patient record in its own folder. Here’s where to find notes, documents and current clinical information.

## Top-level layout

```
.
├── .gitehr/
├── documents/
├── imaging/
├── journal/
└── state/
```

## .gitehr

Internal configuration and metadata used by the CLI and GUI.

Common files include:

- `GITEHR_VERSION` - repository version string
- `gitehr` - bundled CLI binary
- `contributors.json` - contributor roster and active author
- `remotes.json` - named remotes
- `ENCRYPTED` - legacy stale marker from an earlier placeholder; no longer written (encryption not implemented)

## journal/

Append-only clinical entries in markdown.

Entry naming:

```
journal/YYYYMMDDTHHMMSS.mmmZ-<UUID>.md
```

Each file contains YAML front matter followed by the clinical note body.

Typical metadata fields:

- `timestamp`
- `author` (optional)
- `documents` (optional) - references to Documents this entry relates to:

```yaml
documents:
  - path: documents/2026-06-07-ct-head-report-7f3a9c1b.pdf
    sha256: 7f3a9c...
```

## state/

Clinical information that can change over time. Examples:

- `allergies.md`
- `conditions.md`
- `medications.md`
- `observations.md` - recorded measurements, including historical readings; not just the latest value
- `demographics.md`
- `about-me.md`

State files are expected to change over time and are designed to be easy to read.

## documents/

This folder holds source Documents such as PDFs, scanned letters and care plans. To update a Document, add a new one rather than replacing the original. Journal entries that refer to a Document record its SHA-256 fingerprint so you can check whether the file has changed (see ADR-0001 and ADR-0002).

On add, the CLI names each Document:

```
documents/YYYY-MM-DD-<descriptive-slug>-<first-8-hex-of-sha256>.<ext>
```

The journal entry keeps the original filename. The fingerprint suffix helps distinguish files that contributors may have named the same way while working offline.

## imaging/

Imaging Documents: DICOM studies, scans, and photographs, stored in full. A multi-file study is a directory Document named with the same date-slug-hash scheme, containing a manifest that lists the SHA-256 of every file within it; journal entries reference the directory path plus the manifest's hash (see ADR-0003).

## Notes on portability

Because the record is a normal directory, it can be synced and transported using standard tools. The CLI also provides `gitehr transport create` and `gitehr transport extract` for packaging and transfer.
