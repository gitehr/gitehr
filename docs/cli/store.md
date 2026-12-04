# gitehr store

A GitEHR install is always a **Store**: a directory holding one or more subject **repos** (each a complete record) plus a small `gitehr-mpi.json` index, the Main Patient Index (MPI). One model fits everyone - a single self-hoster, a family (yourself, your children, an elderly parent you care for), a **pet owner** keeping vet records, or a clinic of any size. See [the repository structure](../design/repository-structure.md).

```text
gitehr store init [name]              Create a Store + MPI + the first subject's repo
gitehr store add [name]               Create and register another subject's repo
gitehr store remove <id|name>         De-register a subject (its files are kept)
gitehr store list                     List the subjects in the Store
gitehr store search <query>           Find subjects by identifier, id, or name
gitehr store link <id|name> <type:value>          Link an identifier to a subject
gitehr store unlink <type:value>                  Remove an identifier link
gitehr store merge <from> <into>      Merge one subject into another
gitehr store path <id|name>           Print the repository path for a subject
```

Each subject gets a stable canonical id - a time-ordered UUIDv7 in Crockford base32 - recorded in the MPI and in the repo's `.gitehr/ID`. Its directory is a friendly slug when you give a name (`rex/`, `mum/`), or the canonical id when you don't, so a self-hoster gets readable folders while a large store needs no manual naming.

## gitehr store init

```text
gitehr store init [name]
```

Run in an empty directory to make it a Store. Creates `gitehr-mpi.json` and the first subject's repo - scaffolded with `.gitehr/` (the bundled binary, version, and canonical id), the template folders, and a git repo. With no `name`, it prompts on a terminal, or uses an auto-generated id when scripted.

```bash
mkdir my-records && cd my-records
gitehr store init rex          # a Store whose first subject is "rex"
```

## gitehr store add

```text
gitehr store add [name] [--identifier type:value]...
```

Creates and registers another subject. Run from anywhere inside the Store. `--identifier` records a real-world identifier (NHS number, microchip, MRN) against the subject in the MPI; repeatable. Identifiers follow the same rules as `link`: an identifier already linked to another subject, or given twice, is refused before the subject's repo is created.

```bash
gitehr store add mum
gitehr store add fluffy --identifier microchip:985112000000000
gitehr store add               # auto-id subject (no friendly name)
```

## gitehr store remove

```text
gitehr store remove <id-or-name>
```

De-registers a subject from the MPI by canonical id or friendly name. The subject's repository files are **not** deleted - removal only unlinks it from the index. A subject that another subject was merged into cannot be removed, because the merged entry would then point at nothing.

## gitehr store list

```text
gitehr store list
```

Lists the subjects: friendly name (or id), canonical id, and any recorded identifiers.

## Identifier operations

The MPI answers "which record is this person?" - the identifier operations search and maintain those links:

```bash
gitehr store link rex NHS:1234567890     # record rex's NHS number
gitehr store search 1234567890           # find a subject by identifier or name
gitehr store search NHS:1234567890       # exact identifier lookup
gitehr store path rex                    # print rex's repo directory
gitehr store unlink NHS:1234567890       # remove a wrong or stale link
```

`link` refuses to attach an identifier that is already linked to a different subject, so an identifier always resolves to at most one subject. It also refuses a merged subject (link the identifier to the subject it was merged into), and an identifier whose type or value is blank or has spaces around it. Types and values are matched exactly, including case, so `NHS:1234567890` and `nhs:1234567890` are different identifiers. `unlink` accepts any `type:value`, so a malformed link recorded by an earlier version can still be removed.

## Merging subjects

If two subject entries turn out to be the same person, `merge` folds the source entry into the target:

```bash
gitehr store merge duplicate-rex rex
```

The source is marked `merged` with a pointer to the target, and its identifiers move across - unless an identifier already exists on the target, which blocks the merge rather than silently dropping data. The target must not itself be merged. Repository files are never deleted (the record only grows, ADR-0002).

## MPI location

The MPI lives at the Store root as `gitehr-mpi.json`. Set `GITEHR_MPI_PATH` to read and write a different MPI file (for example, a scripted fixture); every `gitehr store` command except `init` honours it. The Store itself is still located first, by walking up to a `gitehr-mpi.json` or from the configured Store, so the variable does not work outside a Store, and a relative path is resolved against the Store root, not the directory you ran the command from. New subject repos are always created at the Store root.

## Working inside a subject

Repo-level commands (`journal`, `document`, `status`, ...) run inside a subject's repo - like git, you `cd` into the record you want:

```bash
cd rex
gitehr journal add "Annual booster vaccination."
```

When a Store has exactly one subject, repo commands **auto-target** it, so a lone self-hoster can skip the `cd`:

```bash
gitehr store init me      # a Store of one
gitehr journal add "..."  # runs inside "me" automatically
```

## Default Store config

For a local machine, set a default Store so the CLI and GUI can find it even when launched from elsewhere:

```bash
gitehr config set-store ~/gitehr-store
```

The current directory still wins when you are already inside a subject repo or Store. Outside those directories, GitEHR falls back to `GITEHR_STORE_PATH`, then `store_path` in the config file. See [`gitehr config`](config.md).
