---
author: Dr Marcus Baw
reviewers: Dr Anchit Chandran
---

# Provenance

Provenance tells you where information came from, who is listed as its author and how it changed. That matters when patients and several care teams contribute to the same record. GitEHR keeps the committed history with the record so it can be examined independently of the app.

## Existing audit trailing is broken

An electronic health record may save both clinical entries and an audit trail in a database. If the same organisation controls both, an outside reviewer may not be able to confirm what happened without relying on that organisation or its supplier.

### The UK Post Office scandal

In the [UK Post Office scandal](https://en.wikipedia.org/wiki/British_Post_Office_scandal), faults in the Horizon system produced apparent shortfalls. Investigators and managers trusted the system over the subpostmasters who reported problems, with devastating consequences.

A clinical example would be an app failing to display a severe allergy that was in the record. If a patient is harmed, a reviewer needs to check both the stored information and what the app did. Logs controlled by the same system or organisation do not always settle the question, especially if an administrator can change them.

### Why GitEHR is different

Git stores each committed version with a fingerprint calculated from its contents and a link to its parent. Changing an earlier version changes the fingerprints that follow. A reviewer with a known copy can check for differences. That is not the same as proving that no one has rewritten the history.

Correct a clinical entry by adding a new one that identifies the original and explains the change. The earlier entry remains available for review. GitEHR is open source, so reviewers can also inspect how it reads and writes the record.

Current entries carry ordinary Git author information. That does not prove who wrote them. Contributor signing is planned: a signature would let a reviewer check that an entry was signed with a particular credential, provided the credential was issued and kept securely. See [Safety controls in practice](../safety/controls-in-practice.md) for what is implemented today.
