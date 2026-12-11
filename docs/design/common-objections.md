---
author: Dr Marcus Baw
reviewers: Dr Anchit Chandran
---

<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Common objections

GitEHR keeps the clinical record separate from the software used to edit it, share it or run reports. Here is what that means in practice.

## How do you query across patients?

A hospital, research network or regulator can build a separate database from records it is entitled to hold. It can use that database to find groups of patients, run reports or support research.

The reporting database can be rebuilt from the original records with different software or a different layout. Losing it does not mean losing the records. Data engineers call a similar arrangement a lakehouse: keep the files, then build the tools for querying them separately.

## How can several people edit one record?

Healthcare already has concurrent editing: a GP, hospital clinician, pharmacy, and patient may all create information about the same person. A central database often hides that conflict behind last-writer-wins behaviour or local reconciliation rules.

Each contributor works from a copy, and Git keeps a history of their changes. When two changes affect the same clinical fact, an authorised person needs to review both and decide how to reconcile them. The record format keeps the evidence needed for that review. An app can help people compare the changes without changing how the record is stored.

## What about ACID transactions and consistency?

ACID is valuable when many people update a shared operational database. GitEHR does not reject that need. It assigns it to the operational and derived-data layers, where a database is the right tool.

At the custody layer, the unit of change is a patient's record. A Git commit captures an atomic, reviewable update to that record and its journal. Cross-patient reports and workflows can use transactional databases built from record copies, while the canonical files remain independent of any one database product. This avoids making the survival of a fifty-year record depend on the survival of a particular transaction engine.

## What about the GDPR right to erasure?

Keeping an unaltered history does not remove the duty to respond to an erasure request. The right is not absolute. There may be a legal duty to retain a health record or another lawful reason to keep using it. The answer depends on the jurisdiction, purpose and type of record.

Where erasure is required, every holder of the record must participate in an agreed disposal process. Git history makes deletion a governed, auditable operation rather than a quiet overwrite, but it also means that retention, replication, encryption, backup expiry, and access control need explicit policy. GitEHR is a record format, not a substitute for clinical records governance or legal advice.

## Does a file format solve digital preservation?

No. Preservation also requires responsible storage, managed copies, access control, retention decisions, integrity checking, migration planning, and sustained organisational investment.

The [Digital Preservation Coalition's Bit List entry for Electronic Hospital and Medical Records](https://www.dpconline.org/index.php?option=com_content&view=article&id=4519:bitlist-electronic-hospital-medical-records&catid=127:bitlist-endangered&Itemid=989) identifies medical records as endangered material requiring immediate action. It observes that records may need to survive a patient's lifetime or support intergenerational study, while there is little evidence of the medical profession participating in the digital-preservation community. The DPC also identifies loss of context and integrity, poor migration planning, and ad-hoc records management as conditions that make loss more likely.

GitEHR addresses the format part of that problem. A reviewer can inspect the notes, structured data, source information and history without a proprietary EHR or database. Organisations still need to manage and check the copies they keep. See [Longevity](longevity.md).
