# Safety

Clinical software is regulated in most healthcare jurisdictions. This page explains how GitEHR’s design helps people check and recover records, and what the design cannot guarantee. The [Turva project](https://github.com/pacharanero/turva) holds the evidence, hazard log and work on meeting safety standards.

!!! warning "Status: early"
    This page is a starting point. The Turva safety case is a work in progress.

## The safety argument in one line

Keeping the authoritative record in ordinary files lets a reviewer inspect it and its history without relying on the original software supplier’s database.

## Why this matters

The [UK Post Office scandal](https://en.wikipedia.org/wiki/British_Post_Office_scandal) showed how difficult it can be to challenge a system when the organisation and supplier also control the evidence. The same risk applies to health records. Keeping a copy of the record and its history gives clinicians and patients evidence they can examine outside the original system.

## How the architecture supports clinical safety

### Tamper-evident provenance

GitEHR saves each added journal entry as a Git commit. Git identifies each commit and stored file version by a fingerprint of its contents. This helps detect damage or changes to a known history without relying on a central server. `git fsck` checks the integrity of the stored Git objects. Rules to block changes to existing entries and require authorised authors are planned. See [Tamper resistance](../design/redundancy.md#tamper-resistance) and [Provenance](../design/provenance.md).

### Separation of record from app

The record is stored separately from the app. If the original app is no longer available or usable, another app can read the files. An external assessor can also read the files directly, without needing access to the supplier’s internal database. See [No lock-in](../design/no-lock-in.md) and [Longevity](../design/longevity.md).

### Append-mostly journal

Overwriting an entry can hide what was recorded and when. To correct an entry in GitEHR, add a new, dated entry that identifies the original and explains the correction. Each committed entry carries ordinary Git author information. Git alone does not prove who wrote it or prevent a writer from rewriting history. Signing and enforcement remain planned (roadmap R40/R41/R69).

### Redundancy across organisations

Organisations caring for a patient can keep their own copies. If one copy is lost or damaged, the record can be recovered from another one, provided it is intact. See [Redundancy](../design/redundancy.md).

### Offline-safe operation

A clinician with a local copy can read it and add entries while the network is down. Copies can be synchronised when the connection returns.

## Controls that ship today

See [Safety controls in practice](controls-in-practice.md) for checks you can run today and what they cannot tell you.

The [voice transcription prototype](../cli/voice.md) is for synthetic testing only. It can mishear medicines, doses and negatives even when confidence is high. Review and explicit confirmation are required before the plugin adds a note; they do not establish that the feature is safe for clinical use.

## Turva

[Turva](https://github.com/pacharanero/turva) is the in-progress clinical safety case for GitEHR. It will cover hazard analysis, conformance against the relevant safety standards (DCB0129 / DCB0160 in England, ISO 14971), and the safety case argument structure.

The Turva repository is where we track the hazards and outstanding work.

## Out of scope

Some things this page deliberately does not claim:

- That GitEHR is a medical device. It is a file format and a set of tools; whether a specific deployment is a medical device depends on the intended purpose of the deployment, not on GitEHR itself.
- That cryptographic provenance is a substitute for clinical governance. It supports governance by making the audit trail trustworthy; it does not replace the governance process.
- That the architecture eliminates the possibility of unsafe entries. A correctly recorded but clinically wrong note is still a clinically wrong note. The architecture makes such a note traceable and correctable, not impossible.
