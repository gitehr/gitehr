<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Open Product Queries

This file records product decisions that block or constrain roadmap work. A resolved query should link its decision record or ADR and update the affected roadmap item and specification in the same change.

## Q1 - MCP state-change drafts

**Blocks:** [R30](roadmap.md#r30-add-mcp-tool-handlers)

ADR-0007 requires MCP-driven clinical mutations to remain proposed until a human approves them. `update_state` currently writes live `state/` files directly, so it does not meet that requirement.

Decide where a proposed state change lives and how it is reviewed:

- A dedicated, untracked draft area such as `.gitehr/mcp-drafts/`.
- Versioned draft files that every ordinary reader, search, export, and GUI path explicitly excludes.
- Another design that preserves the same boundary.

The decision must define the draft format, whether it represents a replacement or a patch, approval and rejection semantics, audit linkage, and how drafts remain invisible to ordinary clinical readers until approved. A future single-user relaxation must be explicit per-Store configuration, never repository-controlled, as required by ADR-0007.

## Q2 - Acquisition due-date basis

**Blocks:** [R87](roadmap.md#r87-align-the-acquisition-due-date-model)

The shipped command calculates `due_date` one calendar month after `date_sent`, because receipt is ordinarily unobservable and the register should chase unanswered requests. The original acquisition proposal describes the statutory clock as starting from receipt and identity verification, while the previous roadmap text incorrectly said it started from `ack_date`.

Decide whether the enduring model should retain the conservative `date_sent` default, represent receipt and identity-completion dates separately, or use another explicit rule. The decision must state the resulting field model, automatic calculation, override semantics, overdue filtering, and migration behaviour for existing acquisition records.

## Q3 - Initial commit and genesis entry on `store init`

**Blocks:** [R83](roadmap.md#r83-demonstrate-complete-offline-record-recovery), [R70](roadmap.md#r70-anchor-the-genesis-record-externally)

`gitehr store init` scaffolds a subject repository but makes no commit. Commands then commit only the paths they write, so `.gitehr/`, the `state/` templates, the READMEs and the template folders stay untracked indefinitely. Verified 2026-11-30: after `store init` and one `journal add`, `git ls-files` lists only that journal entry, and a `git clone` of the subject contains only `journal/`. Without `.gitehr/` the clone is not a GitEHR repository, so recovery from Git alone fails.

The genesis journal entry was removed deliberately in `0f1bdd0` ("Removed genesis entry creation on gitehr init.", 2026-06-19). `spec/spec.md` and `docs/cli/developer-workflow.md` still describe it.

Decide whether `store init` should make an initial commit of the scaffold, and whether that commit carries a genesis entry (and later the R70 genesis seed). The decision must cover the Git identity needed at init, existing repositories whose scaffold was never committed, and how the typed-state "pristine template" acceptance changes once templates are tracked. Then align `spec/spec.md` and the developer-workflow doc.

## Q4 - Where typed-state provenance is displayed

**Blocks:** [R43](roadmap.md#r43-keep-command-documentation-aligned-with-runtime-behaviour), [R63](roadmap.md#r63-complete-the-five-screen-clinical-gui-mvp)

The conditions, observations and medications specs say consumers must display provenance, so a documented fact can be told apart from an inference. `conditions show` and `observations show` now print it. Medications, allergies, vaccinations and family history record the same provenance block but have no `show` view and leave it out of their `list` rows, so it is visible only through `--json` or the state file. The GUI state cards do not show it either.

Decide how provenance reaches a human reader: a `show` view for each typed-state family, a compact marker on `list` rows (for example `[sar, documented]`), both, or another form. Decide the same for the GUI, including how an inference is visually distinguished from a documented fact.

## Q5 - Typed-state lifecycle dates

**Blocks:** [R43](roadmap.md#r43-keep-command-documentation-aligned-with-runtime-behaviour)

Two related gaps, both verified 2026-12-02:

- `conditions add --status resolved` records a resolved condition with no `abatement` date, and `conditions resolve` refuses it as already resolved, so that date can never be recorded. `add` could take a resolution date, or `resolve` could fill a missing date on an already-resolved condition.
- No typed-state date option rejects a future date: `medications add --started` and `stop --date`, `conditions resolve --date`, `vaccinations add --date` and `demographics set --date-of-birth` all accept one. Some may be legitimate (a planned stop date); a future date of birth or vaccination date is not.

Decide the rule for each date field: past or today only, future allowed, or allowed with a warning.

## Q6 - Observations added with status `corrected`

**Blocks:** [R43](roadmap.md#r43-keep-command-documentation-aligned-with-runtime-behaviour)

`gitehr observations add --status corrected` records an observation whose status claims a correction, but with no `previous_value` or other correction history. `gitehr observations correct` refuses any `corrected` observation, so if the value on that record was itself mistyped it can never be corrected through the CLI. Verified 2026-12-03. This is the same shape as the resolved-at-add condition in [Q5](#q5-typed-state-lifecycle-dates): a record added in a terminal status cannot then pass through the lifecycle command, so the two are best decided together.

A source record (for example a portal lab result) may genuinely carry FHIR status `corrected` without GitEHR holding the earlier value, so simply refusing the status on `add` could lose source fidelity. Decide whether `add` should refuse `corrected` (and perhaps `amended`), whether `correct` should accept a `corrected` record that has no correction history, or whether the source status should be held separately from GitEHR's own correction lifecycle.

## Q7 - Meaning of `GITEHR_MPI_PATH`

**Blocks:** [R43](roadmap.md#r43-keep-command-documentation-aligned-with-runtime-behaviour)

`GITEHR_MPI_PATH` was documented as placing or reading the MPI "elsewhere" for every `gitehr store` command. In practice every subcommand except `init` first changes into a Store root found by walking up to a `gitehr-mpi.json` (or from the configured Store) and only then reads the variable, so it is ignored outside a Store and a relative value resolves against the Store root. `store add` always scaffolds the new repo at that Store root, wherever the MPI lives. Verified 2026-12-04; the docs now describe this behaviour.

Decide whether the variable should also locate the Store (its parent directory becoming the Store root), resolve relative values against the invocation directory, or be narrowed to a test-only override and dropped from the user docs.

## Q8 - Pending MCP drafts in journal readers

**Blocks:** [R43](roadmap.md#r43-keep-command-documentation-aligned-with-runtime-behaviour), [R30](roadmap.md#r30-add-mcp-tool-handlers)

ADR-0007 says MCP drafts are not part of the record until a human approves them, and the journal spec said entry references resolve against committed entries. In practice every reader works from the files in `journal/`: `journal list` lists pending drafts and audit drafts, `LATEST` can resolve to one, and `document` reference lookups read their front matter. Nothing marks them as drafts in that output. Verified 2026-12-05; the docs now describe this behaviour.

Decide whether ordinary readers (`journal list`, entry references, `journal show`, Document reference lookups, MCP read resources, the GUI) should skip entries marked `mcp_draft: true`, show them flagged as pending, or keep the current behaviour with `journal drafts` as the only place they are distinguished.

## Q9 - Repository template in the crates.io package

**Blocks:** [R90](roadmap.md#r90-let-installed-binaries-scaffold-repositories)

`gitehr store init` and `store add` now scaffold from a copy of `folder-structure/` embedded at build time, so release binaries work. The crates.io package of the `gitehr` crate cannot include `folder-structure/`, which sits at the workspace root outside the crate, so `cargo install gitehr` builds a binary that refuses to create repositories (it says so and points to the release binaries). Verified 2026-12-08 with `cargo publish --dry-run`, which warns that the template is missing.

Options:

- Move `folder-structure/` into `cli/`, so the crate owns its template and packages it. One-time path change in nine files (`build.rs`, three tests, two specs, `spec/agents.md`, the developer-workflow doc, the roadmap); the published crate stays identical to the tagged source.
- Copy the template into the crate during the publish job. No layout change, but the published crate then differs from the tagged source and needs `--allow-dirty`.
- Treat `cargo install` as unsupported for creating repositories and say so in the install docs.

The first is the most conventional and keeps builds reproducible.

## Q10 - Ambient recording: consent and audio retention

**Blocks:** [R97](roadmap.md#r97-add-ambient-transcription-with-speaker-labels)

Ambient transcription records a whole consultation, including other people (patients, relatives, colleagues). See [`voice-transcription.md`](voice-transcription.md).

Decide how consent is obtained and recorded for each person present, how the recording is announced, and whether the audio is kept. If it is kept: where (a Document in the record makes it write-once and part of every copy of the record; a separate store does not), for how long, and whether it waits for encryption at rest (R67, R68). If it is discarded after transcription, the transcript becomes the only source and cannot be checked against the audio later.

## Q11 - Sending transcripts to a cloud language model

**Blocks:** [R98](roadmap.md#r98-draft-entries-from-transcripts-with-a-language-model)

Turning a transcript into a structured entry may need a stronger model than runs on-device today. Sending a consultation transcript to a cloud service discloses patient data to a third party. See [`voice-transcription.md`](voice-transcription.md).

Decide whether cloud processing is allowed at all, and if so: which providers and terms are acceptable (data retention, training use, location of processing), whether it is opt-in per Store or per transcript, how the person sending it confirms consent, and how the disclosure is recorded in the journal. The output is a draft under ADR-0007 in every case.
