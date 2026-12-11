# Desktop quick start { #gui-quick-start }

Open a sample patient record in the GitEHR desktop app, check what it contains and add a note. See [Install the GUI](../install/gui.md) if you haven’t set up the app yet.

## Before You Begin

This is a developer preview. Use sample records only. The desktop app needs the `gitehr` command-line tool installed and on your `PATH`. It warns you if it can’t find the tool.

## 1. Open the GitEHR Application

Launch the app. If you’ve set a default Store, the app opens it automatically. A Store holds one or more records. To set the default:

```bash
gitehr config set-store ~/gitehr-store
```

## 2. Open or Create a Store

If nothing is detected, the **No GitEHR Repository Detected** screen appears:

1. To open existing data, select **Open Repository**. Choose the Store folder (which contains `gitehr-mpi.json`) or an individual record folder (which contains `.gitehr`).
2. To start fresh, enter a name in **First subject name**, select **Create New Store**, then choose an empty folder. A subject can be a person or a pet.

## 3. Choose a Subject

A Store opens on the **Patient Index**. Search by name, ID, NHS number or medical record number (MRN). To create another record, enter a name and select **Add Subject**. Open a record from the list, then select **Patient list** in the left sidebar to return to the index.

## 4. Verify the Record

Check the name, title, date of birth, address and identifiers in the header before using the record. The header lists all allergies marked as active. “None recorded” means the record contains no active allergies. It does not mean the patient has none.

## 5. Review the Current State

The app shows Problems, Medications, Observations, Vaccinations and Family history. You can read these sections in the app. To update them, use the command line, for example `gitehr medications add`.

## 6. Add a Journal Entry

The **Journal** lists notes in date order. You can add a new entry but can’t edit an existing one.

1. Type in the text box ("Write a new journal entry...").
2. Select **Add** to append it to the record.
3. To attach files, select **Document** and choose them. Any text in the box is saved with the files as a single entry.

Recent entries show when they were added and who wrote them.

## Next steps

- [GUI overview](gui.md) - the rest of the interface (search, status, activity feed).
- [Repository Structure](../design/repository-structure.md) - how the data is actually organised on disk.
