---
author: Dr Marcus Baw
reviewers: Dr Anchit Chandran
---

<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Files, not databases

A GitEHR record is a folder of files for one patient. Notes are plain text. Care teams can keep a local copy, work offline and use Git to keep a history of changes when they synchronise copies. If one app is discontinued or one copy is lost, the record need not go with it.

!!! quote "File over app"
    *"File over app is a philosophy: if you want to create digital artifacts that last, they must be files you can control, in formats that are easy to retrieve and read."* - Steph Ango, Obsidian CEO, 2023

## Why this is not a radical idea

Outside healthcare, the rest of software has been steadily abandoning databases as the substrate for portable, long-lived data:

- **Source code.** With Git, developers can keep a local copy of the files and their history, work on them independently and share changes later.
- **Analytics.** The lakehouse architecture ([Apache Iceberg](https://iceberg.apache.org/), Delta Lake, Apache Hudi over Parquet files on object storage) has become the default for modern data platforms. Snowflake, Databricks, DuckDB, Trino and Spark all read the same files because the files, not any single database, are the source of truth.
- **Knowledge work.** Obsidian, Logseq, and the wider "file over app" movement store notes as plain markdown files on disk, on the explicit principle that apps are ephemeral and files outlast them.
- **Imaging.** [DICOM](https://en.wikipedia.org/wiki/DICOM) gives imaging systems a shared format. Hospitals can send studies on disc when the network is unavailable.
- **Email.** SMTP and IMAP federate across every provider on earth because the unit of exchange is a self-describing [RFC 5322](https://datatracker.ietf.org/doc/html/rfc5322) file, not a database row. Maildir stores one message per file.
- **Archival.** SQLite, despite the name, is marketed by its creator as ["a better-than-fopen() file format"](https://www.sqlite.org/affcase1.html), and is one of the Library of Congress's [recommended formats for long-term archival storage](https://www.loc.gov/preservation/resources/rfs/data.html).

GitEHR applies the same principle to the full patient record: keep it in a format that different systems can read.

## Healthcare records are an archival problem

Personal medical and hospital records must often survive for a patient's lifetime, and sometimes longer for family and population health research. The [Digital Preservation Coalition's Bit List entry for Electronic Hospital and Medical Records](https://www.dpconline.org/index.php?option=com_content&view=article&id=4519:bitlist-electronic-hospital-medical-records&catid=127:bitlist-endangered&Itemid=989) identifies them as endangered material requiring immediate action. It warns that loss is made more likely by lost context and integrity, poor migration planning, weak records management, and an over-reliance on unsuitable paper-era processes for digital records.

The DPC also observes that there is little evidence of the medical profession participating in the digital-preservation community. That is a serious gap: healthcare has unusually long retention obligations and high consequences of loss, yet its records remain bound to short-lived software products and opaque databases.

GitEHR keeps notes as readable text and gives structured data, documents, images, source information and history a known place in the record folder. A future reader can inspect the files without the original app or database. Organisations still need to manage copies, storage, access, retention, migration and disposal. See [Common objections](common-objections.md#does-a-file-format-solve-digital-preservation) and [Longevity](longevity.md).

## Why database-to-database interoperability does not work

When each pair of organisations needs its own database integration, the number of connections grows much faster than the number of organisations. This is often called an N-squared problem.

| Organisations | Pairwise database integrations |
|---|---|
| 5 | 10 |
| 50 | 1,225 |
| 500 | 124,750 |

Each organisation has to maintain its own connections as database layouts change. With a shared file format, each organisation implements the format once rather than writing a different translator for every partner.

![Five organisations need ten pairwise database integrations, compared with five implementations of one shared file format.](../assets/images/n-squared-interoperability.svg)

A shared format still takes work to implement locally. The difference is that adding another organisation adds one implementation rather than a new connection to every existing organisation.

![A patient, GP practice, hospital, and pharmacy each hold an independent complete copy of the patient's GitEHR repository.](../assets/images/patient-repository-topology.svg)

### Where DB-to-DB interop appears to work, it is files underneath

Where database-to-database interoperability appears to work at scale in other industries, almost every example reduces, on inspection, to file-based exchange at the wire level:

- **DNS.** The "great distributed database". The interchange format is a [zone file](https://en.wikipedia.org/wiki/Zone_file). The protocol ships zone files in a serialised form. One very narrow schema (name to record).
- **LDAP.** Same pattern. Interchange format is [LDIF](https://en.wikipedia.org/wiki/LDAP_Data_Interchange_Format), which is a file. Narrow schema.
- **SMTP, IMAP, email.** Looks like a federated database. Is actually message-passing of [RFC 5322](https://datatracker.ietf.org/doc/html/rfc5322) documents, which are files.
- **SWIFT, ACH, SEPA, ISO 20022.** Banks have wildly different internal databases. Inter-organisation interop is entirely message-based, on a standardised file schema.
- **DICOM.** Famously good cross-vendor interop in medical imaging, because DICOM is a file format with a wire protocol on top, not the other way around.
- **Salesforce, HubSpot, Workday, ServiceNow.** The canonical enterprise "DB-to-DB" interop story is in fact an entire industry of 1:1 connectors (Mulesoft, Boomi, Workato, Fivetran, Zapier). When it really has to work, the fallback is always CSV export.
- **Database replication.** Within-vendor or near-vendor only. None of it crosses to a different database engine without ETL.
- **Federated query (Trino, Presto, Postgres FDW).** Solves "query data where it lives", but requires per-source connectors. Federation of access, not interop of data.

Database integrations have to account for local choices such as data types, identity, transactions, rules for missing values and time zones. A shared file format defines what must match at the point of exchange without requiring the systems to work the same way internally.

### The health interop history fits this pattern exactly

The healthcare interoperability projects of the last thirty years - HL7v2, HL7v3, CDA, FHIR, IHE profiles - have been attempts to make databases agree on a worldview. The actual things that move clinical information between UK organisations in 2026 are PDFs in MESH messages, DICOM CDs in the post, and discharge summaries copy-pasted into the receiving system.

## The lakehouse is the industry quietly conceding the argument

A [lakehouse](https://en.wikipedia.org/wiki/Data_lakehouse) keeps your data in cheap object storage as files (the "lake" part) and adds a metadata layer on top that gives database-like semantics: ACID transactions, schema enforcement, time travel, SQL queries (the "warehouse" part). The term was coined by Databricks around 2020.

Mechanically:

- Actual data is Parquet files on S3, GCS, Azure Blob, MinIO, or any other object store.
- A metadata layer, also stored as files, tracks which Parquet files belong to which table at which point in time, what the schema is, what the partitioning is, and the full transaction log.
- Any compute engine that understands the table format can read and write it. Spark, Trino, DuckDB, ClickHouse, Snowflake, Databricks, Athena, Flink all support Apache Iceberg now.
- You get ACID transactions, schema evolution, and partition evolution, all from the metadata layer.

Apache Iceberg, Delta Lake and Apache Hudi are the dominant table formats. Snowflake adopting Iceberg as a first-class citizen and Databricks acquiring Tabular (the Iceberg company founded by its original creators) are the big moves of the last 18 months.

The lakehouse illustrates how open files let several database engines work with the same underlying data. The files remain available if an organisation changes engines.

GitEHR is the same shape applied to health records: canonical patient data lives in plain files in a Git repository; organisation-level derived databases sit on top for population queries and operational workflows; applications sit on top of those.

![Applications use organisation-specific derived databases, which are rebuilt from canonical per-patient GitEHR repositories.](../assets/images/lakehouse-stack.svg)

## What about cross-patient queries?

To run population health reports, find research cohorts or build dashboards, use a database built from the records. That database is a view for querying. It does not replace the original record files:

- The canonical clinical record is a per-patient Git repository.
- An organisation that needs to answer cross-patient queries (a hospital, a research network, a regulator) builds a derived database from its own clone of the patients it cares for.
- The derived database can be rebuilt at any time from the canonical files, on a different schema, in a different engine, by a different vendor.
- If the derived database is lost, the clinical record is not lost.

When one system is the only place to keep records and run reports, losing it can mean losing both. Keeping the files separately lets the reporting system be replaced.

For the other hard questions about concurrent edits, ACID guarantees, and the right to erasure, see [Common objections](common-objections.md).

## Files make records agent-readable

People and software agents can inspect the same files and history using directory listings, `grep`, `diff` and `git log`. They do not need a database-specific query language or API just to read the record.

For a per-patient question such as "what changed in this patient's medication list last month?", an agent can read the relevant state file, inspect the journal, and compare the exact historical versions in context. The evidence remains visible to the person reviewing the answer.

This does not replace the derived databases needed for population-scale research, reporting, or operational queries. It makes the canonical record more legible to the tools that increasingly help patients and clinicians work with it, without adding another proprietary interpretation layer between the record and its reader.

## But the relational model always wins in the end

The most serious version of the objection comes from database research itself. In [*What Goes Around Comes Around... And Around...*](https://db.cs.cmu.edu/papers/2024/whatgoesaround-sigmodrec2024.pdf) (2024), Michael Stonebraker and Andrew Pavlo survey sixty years of data models and conclude that the relational model and SQL keep winning: hierarchical, network, object, XML, document and graph stores all came around, faded, and had their good ideas absorbed into SQL. By that logic, "store the record as files" is just the next doomed alternative.

They are right - about the layer they are describing. That paper is about the **query and active-data-management layer**: the engine you reach for to run ad-hoc queries over large, mutable, multi-tenant datasets. GitEHR makes no claim there. Its claim is about a different layer: the **custody layer**, the durable, portable, patient-owned source of truth.

GitEHR concedes the query layer to exactly the technology Stonebraker champions. When you need to query across patients, you build a derived database - very possibly relational - on top of the canonical files, and rebuild it whenever you like. That is the lakehouse pattern again: files at the bottom, a relational engine on top. "The relational model keeps winning" can be entirely true at the query layer while saying nothing about how the record itself should be kept.

The storage layer has a different job. It keeps one patient’s record readable over decades, available offline and open to checks against a known history. A relational database is a good fit for a different task: querying large datasets across many patients. GitEHR uses content fingerprints today; contributor signing is planned.

Stonebraker and Pavlo argue that SQL endures by adopting useful ideas from other approaches. Mainstream databases do not offer the same distributed history of content-addressed files as Git. GitEHR uses that kind of history to keep the record independently of the tools that query it. The two approaches can coexist.

See [Common objections](common-objections.md) for the concurrent-edit, ACID/consistency, and GDPR right-to-erasure questions this page does not cover.

## Further reading

- [Local-first software](https://www.inkandswitch.com/local-first/) - Ink and Switch (Kleppmann, Wiggins, van Hardenberg, McGranaghan), 2019. The closest thing to a manifesto for this whole movement.
- [File over app](https://stephango.com/file-over-app) - Steph Ango (Obsidian CEO), 2023.
- [Immutability Changes Everything](https://queue.acm.org/detail.cfm?id=2884038) - Pat Helland, 2015. Make the case from inside the database world.
- [What Goes Around Comes Around... And Around...](https://db.cs.cmu.edu/papers/2024/whatgoesaround-sigmodrec2024.pdf) - Stonebraker and Pavlo, SIGMOD Record 2024. The serious counter-argument that the relational model endures; addressed above.
- [SQLite as an Application File Format](https://www.sqlite.org/affcase1.html) - Richard Hipp.
- [What is a Lakehouse?](https://www.databricks.com/glossary/data-lakehouse) - the original framing from Databricks.
- [Apache Iceberg](https://iceberg.apache.org/) - an open table format for the lakehouse pattern described above.
- [Electronic Hospital and Medical Records](https://www.dpconline.org/index.php?option=com_content&view=article&id=4519:bitlist-electronic-hospital-medical-records&catid=127:bitlist-endangered&Itemid=989) - Digital Preservation Coalition Bit List entry on the preservation risk facing medical records.
