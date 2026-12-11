# Forensics and Medicolegal Integrity

GitEHR keeps earlier versions of the committed record so reviewers can inspect the information it contained at a given point. The design goal is to preserve both that information and the evidence needed to check it.

## Complete historical fidelity

* Git preserves committed versions. Reviewers can open an earlier version without relying on the current database or editing the live record.
* The desktop app’s source is also versioned. Where the historical app version and its environment can be reproduced, a reviewer can investigate how it displayed the data. The record alone does not show which version a clinician used or what they saw on screen.

## Evidence you can trust

* Git fingerprints help detect changes to a known copy of the history. They do not establish who wrote an entry or whether it was clinically correct. Contributor signing is planned.
* Reviewers can compare the information in committed versions. That evidence can help patients and clinicians understand what was recorded and when, but it cannot establish what was available or actually viewed at the point of care on its own.
