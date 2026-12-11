<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Aeromedical plugin (`gitehr-aeromed`)

*Status: exploratory note, not implemented. Tracked as [R94](roadmap.md). Written after a conversation with an aeromedical evacuation provider currently building case management in FileMaker Pro. The [discovery list](#discovery-list) below is for the next conversation; its answers should reshape this note before any build.*

## Why GitEHR fits

Aeromedical evacuation and repatriation move a patient between organisations, and often between countries: a sending hospital, the flight crew, the receiving hospital, and usually an insurer or assistance company. Several GitEHR properties match that directly:

- **The record travels with the patient.** A portable, plain-file record can be handed over complete, instead of being stranded in one organisation's database.
- **Offline first.** Aircraft and remote airfields have poor connectivity. Git works fully offline and synchronises later.
- **Document-heavy acquisition.** Discharge summaries in other languages, imaging, fitness-to-fly forms and payment guarantees fit write-once, hashed Documents, and requesting records from foreign hospitals fits the acquisition register.
- **Medicolegal audit.** The append-only journal, one commit per entry, and `gitehr verify` give a defensible account of who recorded what and when.
- **An organisation holding many patients** is a Store with many subjects ([ADR-0005](adr/0005-store-first-model.md)).

## What belongs in the plugin, and what does not

Following the project's plugin boundary, aeromedical rules live in an independently installed `gitehr-aeromed` plugin, invoked as `gitehr aeromed ...`. Like `gitehr-clincalc`, it changes a record only through GitEHR's public commands (`gitehr journal add`, `gitehr document add`, `gitehr observations add`, `gitehr state set --commit`, `gitehr store link`) and never writes repository files itself or depends on `cli/src`.

**Out of scope for GitEHR entirely:** aircraft, crew rostering, quoting, billing, and insurer authorisation workflows. These are operations, not clinical record. They stay in the provider's operations system, which links to the clinical record by a mission or case reference.

## Extensions

Each item names the core GitEHR feature it builds on.

### 1. Evacuation episode

A typed state file, `state/aeromed/episodes.md`, with one entry per evacuation: mission reference, mode (air ambulance, commercial airline escort, rotary), legs (origin and destination facility, planned and actual times), escorting clinicians, and status (requested, assessed, accepted, in transit, handed over, cancelled). Status changes write journal entries, following the typed-state pattern. The insurer or assistance company case number is recorded as a subject identifier with `gitehr store link <subject> <TYPE>:<value>`, so `gitehr store search` finds the patient by it.

### 2. Pre-flight assessment and fitness to fly

A structured assessment covering aviation-specific risks:

- oxygen requirement and expected need at cabin altitude, and whether a sea-level cabin is required;
- trapped-gas risks (recent surgery, pneumothorax, bowel obstruction, recent diving);
- haemoglobin and other thresholds;
- mobility and stretcher needs;
- infection control and isolation status;
- escort requirements.

The decision (fit, fit with conditions, unfit) and its reasoning are recorded as a journal entry. For airline escorts, the plugin can generate a pre-filled IATA Medical Information Form (MEDIF) as a read-only render, in the same way `gitehr acquisitions letter` renders a Subject Access Request.

### 3. Handovers

A handover event at each end of the journey: who handed over to whom, when, which Documents came with the patient, and the patient's condition at handover. Documents received at pickup are added with `gitehr document add`, so each is hashed and linked from the handover entry. A receiving clinician's acceptance is recorded as a contributor-attributed journal entry, which becomes a signed acceptance once contributor signing exists (R41, R69).

### 4. In-flight monitoring

Periodic vital signs are recorded with `gitehr observations add`, with provenance `source_type: device`. Continuous monitor output is not committed one reading at a time: the raw monitor export is stored as a Document, and the plugin derives a summary (for example, readings at fixed intervals plus every alarm) whose observations reference that Document through `--document-ref`. The raw data stays the canonical source, as with OCR text (R1).

### 5. In-flight events and interventions

A timeline of operational and clinical events: wheels up and down, deterioration, interventions, oxygen used, diversions. Each is a journal entry with a consistent structure that Medical Markdown or a later reader can extract.

**Gap in core GitEHR:** medicines *given* in flight are administrations, not current medications. `gitehr medications add` records what a patient takes, not a dose given at a time, so a medication-administration record is needed. It should probably be a core typed-state family rather than an aeromedical one, since hospitals and paramedics need it too.

### 6. Handover package for the receiving hospital

A selective export of the evacuation episode for the receiving clinicians, rather than the whole record. The natural format is the HL7 International Patient Summary (IPS), a FHIR document designed for cross-border care. This depends on the FHIR export (R5) and follows the minimum-necessary principle in [`omop-research-export.md`](omop-research-export.md). A printable summary is also needed, since many receiving units will expect paper.

### 7. Translated documents

A translation is a derived Document linked to its original, which stays canonical. Each translation records whether it was done by a professional, a clinician or a machine, so a machine translation can never pass for a verified one.

## Prerequisites in core GitEHR

These block use with real patients whether or not the plugin exists:

- **Encryption at rest (R67, R68).** Records on laptops and tablets crossing borders must be encrypted.
- **Contributor signing (R41, R69)** for clinician attestation and handover acceptance.
- **A complete clone ([Q3](queries.md#q3-initial-commit-and-genesis-entry-on-store-init)).** Today a clone does not carry `.gitehr/`, which breaks handing a record over through Git.
- **Multi-device synchronisation.** Two crew devices editing the same typed-state file offline will produce merge conflicts in YAML. GitEHR needs a defined merge strategy before more than one device writes to a record.
- **A crew-facing interface.** The clinical GUI (R63), or a simple tablet interface, usable with gloves on and in turbulence.
- **A clinical safety case** to the standard the provider's regulator expects.

## Data protection

The provider is the data controller for its own records, unlike GitEHR's patient-controlled default. The model is: the organisation holds the record in its Store, and the patient and receiving hospital receive a complete or episode-scoped copy. Cross-border transfers, retention periods and the lawful basis for sharing with insurers need the provider's data protection officer.

## Discovery list

Questions for the next conversation, grouped by theme.

**The organisation**

1. Which countries do you operate from and into, and which regulators apply (for example CQC in England, and the aviation authorities)?
2. Do you hold, or aim for, EURAMI or CAMTS accreditation? What do they require of clinical records?
3. How many missions a year, and what mix: air ambulance, commercial airline escort, rotary, repatriation versus emergency?
4. Who are the users: doctors, nurses, paramedics, coordinators, managers? How many of each?

**The current FileMaker system**

5. What does it do well that any replacement must keep?
6. What are its biggest frustrations?
7. How much data is in it, and would historical cases need migrating?
8. Which parts are clinical record, and which are operations (quotes, billing, crew)?

**Information coming in**

9. What arrives before a mission (referral, medical reports, imaging, insurer guarantee), from whom, and in what format (PDF, fax, email, phone, WhatsApp)?
10. Which languages, and who translates now?
11. How do you request records from foreign hospitals, and how often do they fail to arrive?

**The mission**

12. Who completes the fitness-to-fly assessment, and is there a standard form?
13. What monitoring equipment is used in flight, and can it export data (format, cable or wireless)?
14. What devices does the crew carry (tablets, laptops), and what connectivity is there on the ground and in the air?
15. What do you record during flight now, and on what (paper, tablet)?
16. How are drugs given in flight recorded, including controlled drugs?

**Handover and afterwards**

17. What does the receiving hospital expect to receive, in what form, and does it acknowledge receipt?
18. What does the insurer or assistance company need, and how is it sent?
19. Does the patient or family get a copy?
20. How long must records be kept, and who has asked for them later (complaints, litigation, regulators)?

**Governance**

21. Who is your data protection officer, and how are cross-border transfers handled today?
22. How are clinical incidents reported and reviewed?
23. Is there a clinical safety officer, or anyone responsible for clinical-system safety?

**Working together**

24. What would a successful pilot look like, and over what timescale?
25. Are you comfortable with an open-source tool and with self-hosting, and would you contribute to it?
26. Which other systems must it connect to (operations, accounting, insurer portals)?
