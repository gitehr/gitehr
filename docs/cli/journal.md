# gitehr journal

Use the journal to read and add clinical entries. To correct an entry, add a new one rather than editing the original. GitEHR saves each entry in `journal/<timestamp>-<uuid>.md` with a YAML header and a Markdown body, then records it in its own Git commit. Git history shows the order in which files were added and helps detect changes to earlier entries.

Run these commands from the subject’s record folder. If the Store contains only one subject, you can also run them from the Store folder; GitEHR selects that record for you.

## gitehr journal add

```text
gitehr journal add [<text>] [--file <path>]
```

Add an entry. The body comes from, in order of precedence: `--file <path>` (or `--file -` for stdin), the inline `<text>` argument, piped stdin, or - on a terminal with none of those - your `$EDITOR`. An empty body aborts. The entry is written and git-committed immediately. If the commit fails (for example, a pre-commit hook rejects it), the entry is removed again rather than left in `journal/` uncommitted.

```bash
gitehr journal add "Patient reviewed; plan updated."   # inline
gitehr journal add --file note.md                       # from a file
cat note.md | gitehr journal add --file -               # explicit stdin
echo "Quick note" | gitehr journal add                  # piped stdin
gitehr journal add                                      # opens $EDITOR
```

Inline text and `--file` are mutually exclusive. The recorded `author` is the contributor set by `gitehr user activate <id>` (absent if none is active).

## gitehr journal list

```text
gitehr journal list
```

Aliases: `list-entry`, `ls`. Lists entry filenames, oldest first, with a `(N entries)` count.

## gitehr journal show

```text
gitehr journal show <entry> [--raw | --metadata | --structured]
```

Alias: `cat`. Prints a single entry: by default just the body, `--raw` the whole file (including front matter), `--metadata` only the front matter, `--structured` the Medical Markdown JSON (same as `journal extract`). `<entry>` is a filename or a relative reference (below). A filename must name a file inside `journal/` (a `journal/` prefix is accepted); a path that would reach outside it, such as `../.gitehr/<file>`, is refused. `journal extract` applies the same rule.

```bash
gitehr journal show LATEST            # body of the most recent entry
gitehr journal show LATEST^ --raw     # the previous entry, full file
```

## gitehr journal extract

```text
gitehr journal extract <entry>
```

Prints the [Medical Markdown](https://github.com/gitehr/gitehr/blob/main/spec/medical-markdown.md) structure of an entry as JSON: each top-level `CODE/` line becomes a key with its `notes`, indented sub-codes nest under it, and `_source_map` gives 1-based body line numbers. Read-only and derived from the body ([ADR-0004](https://github.com/gitehr/gitehr/blob/main/spec/adr/0004-medical-markdown-structured-data-is-derived.md)); the entry is never modified. Entries with no `CODE/` lines give an empty JSON object.

```bash
gitehr journal extract LATEST | jq '.PC.notes'
```

## gitehr journal drafts

```text
gitehr journal drafts [--approve <filename>] [--reject <filename>]
```

Reviews entries authored through MCP (e.g. by an LLM assistant). MCP write
tools produce **uncommitted drafts** marked `mcp_draft: true` in front matter -
they are not part of the record until a human approves them
([ADR-0007](https://github.com/gitehr/gitehr/blob/main/spec/adr/0007-mcp-writes-are-drafts-until-approved.md)).

With no flags, lists pending drafts with author and first line. `--approve`
strips the draft marker, stages the entry (plus any pending MCP audit-trail
drafts, so the audit trail travels with the content it describes), and commits
it - you are the committer. `--reject` deletes the uncommitted draft; the
record is unchanged (the record only grows, ADR-0002 - a rejected draft never
entered it).

Approval only removes the `mcp_draft: true` line from the front matter; the rest of the file, including an audit entry's `mcp_audit` block, is committed exactly as written. `--approve` refuses an entry that is already committed, or one that is not marked as a draft, because approving rewrites the file and committed entries are append-only. If the commit fails (for example, a pre-commit hook rejects it), every file is restored to its draft form and unstaged, so the drafts stay pending. An entry already committed to the record is never treated as a pending draft, even if its front matter still says `mcp_draft: true` (for example, because it was committed with plain `git commit`): it is not listed, and `--approve` and `--reject` both refuse it.

Pending drafts sit in `journal/`, so `journal list` and `LATEST` references currently include them alongside committed entries ([Q8](https://github.com/gitehr/gitehr/blob/main/spec/queries.md#q8-pending-mcp-drafts-in-journal-readers)).

```bash
gitehr journal drafts                              # what's pending?
gitehr journal drafts --approve 20260904T162345.583Z-….md
gitehr journal drafts --reject 20260904T162345.583Z-….md
```

## Entry references

Anywhere an entry is named, you can use a relative reference instead of a full `<timestamp>-<uuid>.md` filename:

| Expression | Meaning |
|---|---|
| `LATEST` | the most recent entry |
| `LATEST^`, `LATEST^^^` | N carets = N entries older than the most recent |
| `LATEST~N` | N entries older than the most recent |
| `<filename>^`, `<filename>~N` | older than the named file |

The offset always moves toward **older** entries; `LATEST~3` equals `LATEST^^^`. A bare filename with no suffix is used as-is.

## Data model

Each entry is YAML front matter followed by a Markdown body. The front matter (`JournalEntry`) holds `timestamp` (UTC), optional `author`, and optional `documents` - references to [Documents](document.md), each with `path`, `sha256`, and optional `original_filename`. The `<timestamp>-<uuid>.md` filename sorts chronologically, so a filename sort reconstructs history. Tamper-evidence derives from Git history, not a per-entry front-matter chain.
