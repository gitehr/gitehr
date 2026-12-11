---
author: Dr Marcus Baw
reviewers: Dr Anchit Chandran
---

# Overview

GitEHR defines how to store a clinical record separately from the software used to read and edit it. Clinicians work in an app; the app follows the format. Other apps can use the same format to support different clinical workflows.

# Design principles

## Audit trail

Git keeps a history of committed changes. [Safety controls in practice](../safety/controls-in-practice.md) explains how to check that history and what those checks cannot tell you.

## Longevity

Patient records often need to outlast the software used to create them. GitEHR keeps the record in ordinary files so that another app can read it even if the original one is no longer available. See [Longevity](longevity.md).

## No lock-in

Just as several word processors can open an `.odf` or `.docx` file, different apps can work with the same GitEHR record. A change of supplier need not start with recovering data from that supplier’s database. See [No vendor lock-in](no-lock-in.md).

## Patient-centricity

GitEHR organises records around the patient rather than around the organisation that provides care. See [Patient-centricity](patient-centricity.md).

## One patient, one record

Each clinical record is for one patient. Care teams can keep local copies without mixing that patient’s record with anyone else’s.

## Separation from organisational information

Several care teams can contribute to the same record. An organisation can build a separate database for work across many patients, such as reporting, without making that database the authoritative copy of each record.

## Portability

A record can travel with the patient or care team and be read and updated without a connection. Copies can be synchronised when a connection is available. See [Portability](portability.md) for examples and limits.

## Provenance

Provenance is the information that tells you where an entry came from and how it changed. Git can help detect changes to a known history. Signing entries to verify authorship is planned. See [Provenance](provenance.md).

## Existing audit trailing is broken

When the same organisation controls both a system and its audit trail, an independent reviewer may struggle to check what happened.

### The UK Post Office scandal

The [UK Post Office scandal](https://en.wikipedia.org/wiki/British_Post_Office_scandal) illustrates the consequences of trusting a system over the people reporting faults. A clinical parallel would be an app failing to show a recorded allergy. A reviewer needs evidence about what was in the record and what the app showed, rather than an assumption that the clinician or the software must have been right.

### Why GitEHR is different

An independent reviewer can inspect a copy of the committed record and its history using open tools. Corrections are added as new journal entries, so the earlier entry remains available. This does not prove who wrote an entry, what a clinician saw on screen or whether the entry was clinically correct.

## Redundancy

If authorised holders keep independent copies, losing one copy need not mean losing the record. See [Redundancy](redundancy.md).

## Tamper resistance

Git gives each saved version an identifier based on its contents. `git fsck` checks whether Git objects are intact. It cannot tell whether an internally valid history is the one you expected. Checks for new changes to old entries are available in [`gitehr verify`](../cli/verify.md); server-side enforcement and contributor signing are planned.

## Security

See [Safety controls in practice](../safety/controls-in-practice.md) for the controls available today and the work still planned.

## Simplicity

Clinical notes are plain text in ordinary files. An app can make them easier to read, but you can still open the text without it. See [Simplicity](simplicity.md).

## New entries are saved in a new file

A clinic visit can be recorded in one entry or in several linked entries.

## GitEHR entries are linkable

An entry in its own file has a reference that can point readers to a specific part of a long record.

## Structure

See [Repository structure](repository-structure.md) for where GitEHR keeps entries, current clinical information and documents.
