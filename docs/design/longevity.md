---
author: Dr Marcus Baw
reviewers: Dr Anchit Chandran
---

# Longevity

A health record can begin before birth and still be needed after death. The software used to create it rarely lasts that long. When a supplier stops supporting an app, records tied to its private database can be hard to recover in a form people can use.

GitEHR keeps records in ordinary files and folders, separate from the app that reads them. A replacement app can work with those files without needing the original supplier’s software or database layout.

## Open formats outlive proprietary ones

Backups protect against disk failure. A separate risk is that nothing you can run still reads the format. Recovering a proprietary database from 2005 may require working out its format from scratch, while a text editor can still open plain text from decades earlier. The Digital Preservation Coalition and the Library of Congress recommend open formats for long-term preservation, such as text-based CSV or self-contained formats such as SQLite.

An open, maintained database can last too. The US Veterans Health Administration’s VistA kept veterans’ records in a documented, open-source MUMPS-based system for nearly forty years. Moving decades of data to a new system is still a separate job. With a file-based archive, a future reader can at least open the text without first migrating the database.
