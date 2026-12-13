<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Safety controls in practice

These are the checks and review steps you can use today. For why GitEHR is designed this way, see the [safety overview](safety.md).

## Check the journal is append-only: `gitehr verify`

```text
gitehr verify
```

This checks Git history and reports:

- Changes to existing `journal/` files, including deletions and renames.
- Changes to a saved Document under `documents/` or `imaging/`, including changes to its files or reuse of its name after removal.
- Journal entries added out of date order, based on the timestamps in their filenames.
- A difference from the upstream branch’s history, including force-updates to its remote-tracking reference.

If the check reports any findings, it returns a non-zero exit code so scheduled jobs and CI can detect them.

What it does not do:

- It reports problems but cannot stop another writer. A server-side check is planned (R40).
- It does not check Git object integrity. Run `git fsck` for that.
- It does not report a whole Document removed in one commit, only a changed one. Whether a Document may be removed from the working tree is undecided.
- It does not check authorship. Signing is planned work (R41, R69).
- Merge commits are checked against their first parent, so entries merged from a concurrent writer can be reported. Review those findings rather than assuming tampering.
- It does not establish that a later entry is an adequate clinical correction of an earlier one.

See [`gitehr verify`](../cli/verify.md).

## Journal drafts require human approval

The MCP `add_journal_entry` tool writes an uncommitted, unstaged journal draft. It is not part of the record until a human approves it.

```text
gitehr journal drafts                      # list pending drafts
gitehr journal drafts --approve <filename> # commit it; you are the committer
gitehr journal drafts --reject <filename>  # delete the uncommitted draft
```

Approval commits the entry together with its pending MCP audit drafts. Rejection leaves the committed record unchanged. See [`gitehr journal`](../cli/journal.md) and [MCP usage](../cli/mcp-usage.md).

### Known exception: `update_state`

`update_state` writes to a State file directly, so the change can be seen before anyone reviews it. Keep it disabled in `.gitehr/mcp.json` until State changes require approval (R30, ADR-0007).

```json
{
  "tools": {
    "update_state": { "enabled": false }
  }
}
```

## MCP audit drafts

After a successful write, the MCP server tries to create a separate audit draft. It sets the author to `mcp-server` and puts the audit details in the `mcp_audit` field. Read-only tools do not create drafts. If the audit write fails, the server reports it on standard error; the original write still stands. The audit draft does not yet identify the client or session.

## Correcting a record

To correct a clinical statement, add a journal entry that names the earlier entry and explains the correction. Do not edit the original ([ADR-0002](https://github.com/gitehr/gitehr/blob/main/spec/adr/0002-record-only-grows.md)). There is no special field to link a correction to the earlier entry. `gitehr verify` can check that the original was not edited, but it cannot assess whether the correction is clinically sound.

## Voice dictation prototype

Test [voice dictation](../cli/voice.md) with synthetic speech and sample records only. The microphone opens after a deliberate start and closes before transcription. Capture is bounded and the plugin does not save the audio. An interrupted or overlong clip is discarded, not offered as a partial note. A model can mishear a drug, dose or negative even when it reports high confidence. Review every word and confirm separately before adding any text to the journal.

## Suggested routine

| When | Action |
| --- | --- |
| After every sync or pull | `gitehr verify` |
| Before approving an MCP draft | Read it in full and check it against the source |
| Per Store, before enabling MCP | Disable `update_state` in `.gitehr/mcp.json` |
| Periodically, per Store | `git fsck` for object integrity |

## Still planned

Cryptographic signing and hardware-backed credentials, a server-side append-only guardian, approval-gated MCP State changes, encryption at rest, and external anchoring of the genesis record are tracked in the [roadmap](https://github.com/gitehr/gitehr/blob/main/spec/roadmap.md) (R30, R40, R41, R67-R70). Hazard analysis and the formal safety case are developed under [Turva](https://github.com/pacharanero/turva).
