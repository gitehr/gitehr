---
author: Dr Marcus Baw
reviewers: Dr Anchit Chandran
---

# Redundancy

In the GitEHR model, organisations with access can each keep a complete copy of the patient’s record and keep it up to date. Health records are relatively small compared with what modern storage can hold. If one organisation’s copy is lost or damaged, another copy can still be available.

## Tamper resistance

GitEHR commits each journal entry to Git when it is added. Git identifies each commit and stored file version by a fingerprint of its contents. That lets you detect damage or changes when you can compare against a known history. The technical name for this linked structure is a [Merkle DAG](https://en.wikipedia.org/wiki/Merkle_tree).

`git fsck` checks object integrity, but Git alone cannot distinguish a valid rewritten history from the expected one. Enforcing GitEHR's higher-level invariants - that the journal only ever grows, and that entries come from authorised contributors - is the role of a planned policy checker and server-side guardian.
