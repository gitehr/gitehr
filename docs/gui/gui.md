# GUI Walkthrough

The GitEHR desktop app is a developer preview. You can open a sample record, review the clinical summary and add notes and documents.

## Open a repository

If the app can’t find a record or a default Store, it offers to open one. Select the Store folder (which contains `gitehr-mpi.json`) or an individual record folder (which contains `.gitehr`).

## Patient Index

Open a Store to see the Patient Index. Search by name, ID, NHS number or medical record number (MRN). Select **Add Subject** to create another record. From an open record, select **Patient list** to go back.

## Main layout

- Header: patient details, identifiers and all allergies marked as active.
- Left sidebar: the **Patient list** button when a Store is open; otherwise empty.
- Right sidebar: empty in the current preview.
- Main area: read-only Problems, Medications, Observations, Vaccinations and Family history cards, then the Journal panel.

## Journal panel

The Journal panel lets you add and review entries.

- Use the text box to write an entry.
- Select **Add** to save the entry.
- Select **Document** to choose one or more local files. The app saves them and any text in the box as one journal entry.
- Recent entries show a short preview, the date and time, and the author.
- Images appear in the journal. PDFs open in a scrollable viewer on platforms that support PDF display inside the app.

## Header data

The record header reads typed state through Tauri commands backed by the CLI:

- `gitehr demographics show --json` for title, name, address, DOB, and identifiers.
- `gitehr allergies list --json` for active allergy warnings.

## Error handling

If the app can’t read the record folder, the error banner tells you how to check the folder path and whether the app can reach `gitehr`.
