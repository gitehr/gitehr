<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# OMOP research export

*Status: proposal, not implemented. Tracked as [R92](roadmap.md). Depends on coded clinical data (R63, R66) and the FHIR export (R5).*

This document describes how a patient could share a deliberately small, research-ready extract of their GitEHR record in the [OMOP Common Data Model](https://ohdsi.github.io/CommonDataModel/) (CDM v5.4), the most widely used model for observational health research. The governing principle is data minimisation: a researcher receives the minimum information their study needs, and never a whole record.

## Position

OMOP is an export target, never GitEHR's storage model.

- **Licensing rules it out for care.** OMOP data only means something through the OHDSI Standardized Vocabularies, which include SNOMED CT under an agreement limited to OHDSI research use. The vocabularies are documented as not for individual patient healthcare ([HL7 terminology entry](https://terminology.hl7.org/en/NamingSystem-OMOP.html)). The CDM specification itself is Apache-2.0.
- **It conflicts with GitEHR's design.** OMOP is a rebuildable analytic projection: rows are replaced by re-running an ETL, there is no correction history or per-fact authorship, and source data is normalised into standard concepts by design. GitEHR's record only grows ([ADR-0002](adr/0002-record-only-grows.md)), and its structured data is derived from canonical files ([ADR-0004](adr/0004-medical-markdown-structured-data-is-derived.md)).
- **An export is still worth having.** It lets a patient contribute to research in a form researchers can use directly, with an explicit record of what was shared, with whom, and why. This is the purpose-scoped sharing described in [`long-term-ideas.md`](long-term-ideas.md).

## Principles

1. **Minimum necessary.** Every data item in an export must be named in a research request, with a stated reason. Nothing is exported by default.
2. **Request-driven, never "export my record".** There is no command that exports a whole record, or a whole domain, to OMOP.
3. **The patient decides, after seeing exactly what leaves.** Export happens only after a preview of the actual rows and an explicit confirmation by the patient. It is never automatic, scheduled, or triggered by another party.
4. **Documented facts only.** Facts recorded as inferred or assumed (provenance `evidence_level`) are never exported, so an inference cannot reach a research dataset as a recorded fact. Entered-in-error, refuted and pending draft entries are never exported.
5. **Some data never leaves.** Direct identifiers, free text, Documents, imaging, journal narrative, contributor names and provenance document references are excluded from every export.
6. **Every disclosure is recorded.** Each export writes a journal entry to the patient's own record, so the record shows what was shared, with whom, for what purpose, and when.
7. **Read-only on the record.** Apart from that disclosure entry, the export changes nothing in the repository.

## Architecture

The export is an independently installed plugin, `gitehr-omop`, invoked as `gitehr omop ...` through the existing plugin dispatch. Under the project's plugin boundary it composes GitEHR only through public interfaces and never depends on `cli/src`:

```text
GitEHR repository
  -> gitehr export --format fhir          (R5, public interface)
  -> gitehr-omop: validate request, apply guardrails, select matching resources
  -> FHIR-to-OMOP mapping                  (HL7 FHIR to OMOP IG patterns)
  -> OMOP CDM v5.4 tables + manifest       (local directory)
  -> gitehr journal add                    (disclosure record, public interface)
```

Going through FHIR means GitEHR maintains one structured interchange format, and the OMOP step reuses the published [HL7 FHIR to OMOP Implementation Guide](https://hl7.org/fhir/uv/omop/) (v1.0.0, Informative, targeting CDM v5.4) rather than a GitEHR-specific mapping. Where the guide has no mapping, the plugin documents its own (FamilyMemberHistory is outside the guide's IPA-based scope).

The plugin does not bundle the OMOP vocabularies. See [Vocabulary and concept mapping](#vocabulary-and-concept-mapping).

## The research request

A researcher supplies a request file. The plugin parses it strictly: unknown fields, missing required fields and malformed values are rejected rather than defaulted, so a request cannot widen itself through a typo or an unrecognised option. The request schema is versioned and published as a JSON Schema.

```yaml
request_version: 1
id: REQ-2027-0042
study:
  title: Statin use and later diabetes diagnosis
  sponsor: Example University
  ethics_reference: "REC 27/NW/0123"
  purpose: >
    Estimate whether statin exposure precedes a type 2 diabetes
    diagnosis in adults with a cardiovascular history.
recipient:
  organisation: Example University Clinical Research Unit
  contact: research@example.ac.uk
  retention_until: 2032-12-31
time_window:
  start: 2010-01-01
  end: 2026-12-31
date_precision: shifted-day        # year | month | shifted-day | exact
person:
  year_of_birth: true
  sex: true
items:
  - domain: drug_exposure
    justification: Statin exposure is the study's exposure variable.
    codes:
      - { system: dm+d, code: "<VMP code>", display: Simvastatin 40mg tablets }
      # ...explicit list, no hierarchy wildcards
  - domain: condition_occurrence
    justification: Type 2 diabetes diagnosis is the study's outcome.
    codes:
      - { system: SNOMED CT, code: "44054006", display: Type 2 diabetes mellitus }
```

Each item names one OMOP domain, a justification, and an explicit list of source codes. The patient's side never expands code hierarchies: the researcher expands their concept set before sending it, so matching needs no vocabulary and the patient sees every code requested.

## Guardrails

### Refused outright

The plugin refuses a request, before reading any clinical data, if it:

- names no items, or an item with no codes;
- uses a wildcard, hierarchy root, or "all" in place of a code list, or an item whose code list exceeds the per-item ceiling;
- asks for free text (the OMOP `NOTE` table), Documents, imaging, direct identifiers, location, care site or provider details;
- has no time window, or no ethics reference, purpose, recipient or retention date;
- names a domain the plugin does not map.

At preview time it also refuses a request whose matching rows would exceed a hard ceiling on the share of the patient's coded record (proposed: half of all coded facts). Very broad requests are refused, not merely discouraged.

### Escalated confirmation

Below the hard ceiling, broad requests need a deliberate second confirmation. The patient must type the request id after reading a plain-language warning such as "This request would share about 30% of your coded record, covering 16 years, across 4 types of information." Triggers (thresholds are open questions):

- share of coded record above a soft threshold;
- more than a set number of domains or items;
- a time window longer than a set number of years;
- `date_precision: exact`, which requires its own justification.

### Identifiability

A single-patient extract is identifiable whatever is removed, through dates and rare conditions. The plugin reduces the risk and says plainly that it remains.

- `person_id` is random for each export, so two studies cannot link their extracts. A study that needs follow-up exports asks for a study-scoped pseudonym, which needs escalated confirmation.
- Dates follow the requested precision. `shifted-day` moves every date by one random offset per export, keeping intervals between events, as MIMIC does.
- Only year of birth is shared by default; full date of birth is never shared.
- The `LOCATION`, `CARE_SITE` and `PROVIDER` tables are always empty.

## Patient flow

```text
gitehr omop check   <request.yaml>                 # validate the request; reads no patient data
gitehr omop preview <request.yaml>                 # show the exact rows that would leave, in plain terms
gitehr omop export  <request.yaml> --output <dir>  # write the package after explicit confirmation
gitehr omop disclosures                            # list past exports from the journal
```

- `check` explains every refusal and every escalation trigger in plain language, so a patient can send a broad request back to the researcher before opening their record to it.
- `preview` shows each row as the patient would recognise it ("Simvastatin 40mg tablets, started March 2014"), alongside the justification for its item, and reports what was excluded and why (for example, an uncoded medication, or a condition with only an approximate onset date).
- `export` requires an interactive confirmation, or `--confirm <request-id>` for a request already previewed. It writes the package to a local directory. Sending it to the researcher is the patient's action, through the researcher's own secure route.
- None of these commands is exposed as an MCP tool. An AI client may help a patient read or question a request, but it can never release data.

## Output package

```text
<dir>/
  manifest.json            request id, plugin and CDM versions, date precision,
                           row counts per table, exclusions with reasons,
                           SHA-256 of every file
  person.csv
  observation_period.csv
  condition_occurrence.csv
  drug_exposure.csv
  measurement.csv
  observation.csv
```

Only tables the request touches are written, plus `person` and `observation_period`, which every OMOP dataset needs. The package is plain CSV following the CDM v5.4 column definitions, so it loads with standard OHDSI tooling.

The disclosure entry written to the patient's journal records the request id, study title, recipient, retention date, the items and row counts shared, the date precision, and the manifest's SHA-256. It never repeats the clinical data.

## Mapping

| GitEHR source | FHIR (R5 export) | OMOP CDM v5.4 |
| --- | --- | --- |
| Demographics | Patient | `PERSON` (year of birth, sex) |
| Conditions | Condition | `CONDITION_OCCURRENCE` |
| Medications | MedicationStatement | `DRUG_EXPOSURE` |
| Vaccinations | Immunization | `DRUG_EXPOSURE` |
| Observations | Observation | `MEASUREMENT` or `OBSERVATION`, by concept domain |
| Allergies | AllergyIntolerance | `OBSERVATION` |
| Family history | FamilyMemberHistory | `OBSERVATION` (GitEHR-defined mapping) |
| Acquisition register | (not exported) | used to derive `OBSERVATION_PERIOD` |
| Provenance `source_type` | Provenance | `*_type_concept_id` |

Rows that OMOP cannot represent faithfully are excluded and counted in the manifest rather than approximated. A condition whose onset is free text ("childhood") has no usable start date, so it is not exported.

### Observation periods

OMOP assumes events are fully captured within each observation period. A record a patient assembles from several sources breaks that assumption, so the plugin derives periods from evidence: the acquisition register records what was requested, what was received, and what a controller confirmed destroyed. Periods cover only spans the register shows as acquired; known gaps stay gaps. The exact rule is an open question.

### Vocabulary and concept mapping

OMOP rows carry two kinds of code: the original source code (`*_source_value`, `*_source_concept_id`) and a standard concept (`*_concept_id`). The plugin always fills the source fields from GitEHR's own codes (SNOMED CT UK, dm+d, LOINC). It does not ship the OMOP vocabularies, because their licence restricts SNOMED CT to OHDSI research use and forbids redistribution. Standard concept mapping is done either by the receiving research environment under its own Athena vocabulary licence, or locally by a patient who has downloaded the vocabulary themselves. Which is the default is an open question.

UK medicines map less cleanly than conditions or measurements, because OMOP's standard drug vocabulary is RxNorm and dm+d appears as a source vocabulary mapped into RxNorm Extension.

## Prerequisites

- **Coded data (R63, R66).** A request matches explicit codes, so uncoded entries can never match and are never exported. Without coded capture, an export would be almost empty. Coded entry is therefore the real prerequisite, and it is needed for care in any case.
- **FHIR export (R5) and the FHIR definitions decision (R11).**
- **Exact dates where dates matter (Q5).** Free-text dates cannot be exported.

## Testing

- Requests: a conformance set of valid, refused and escalated requests, each with its expected outcome, run against `check` without any patient data.
- Exports: synthetic records (Synthea), never real patient data, exported and loaded into a scratch OMOP instance, then checked with the OHDSI Data Quality Dashboard.
- Guardrails as regression tests: a whole-record request, a wildcard request, a free-text request and an over-ceiling request must each be refused, and each refusal must leave the repository unchanged.

## Out of scope

- Federated analysis, in which a study's query runs against the patient's record locally and only aggregate results leave. This discloses less than any extract and may be a better long-term model (see federated learning in [`long-term-ideas.md`](long-term-ideas.md)), but it needs a separate design.
- Encrypting the output package, which waits for R68.
- Revocation. Once sent, data is under the recipient's control. GitEHR records the disclosure and its retention date, but cannot enforce deletion.

## Open questions

- Values for the hard ceiling and escalation thresholds (share of coded record, number of domains and items, time window, per-item code list size).
- Whether standard concept mapping happens at the research site by default, or locally when the patient has the vocabulary.
- The rule for deriving observation periods from the acquisition register.
- Whether `exact` date precision should be permitted at all.
- How the patient checks a request's ethics reference, and whether GitEHR should keep a list of trusted research requesters.
