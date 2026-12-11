# gitehr verify

```text
gitehr verify
```

Walks the repository's Git history and checks that the journal is append-only ([ADR-0002](https://github.com/gitehr/gitehr/blob/main/spec/adr/0002-record-only-grows.md)): no commit may modify, delete, or rename a file under `journal/`. It also checks that Documents are write-once: no commit may change the content of a file already committed under `documents/` or `imaging/`, including a file inside a directory Document. Adding Documents is allowed, and removing one is not reported, because whether a Document may leave the working tree is still undecided (its bytes stay in history either way). The template `README.md` at the top of each directory is not a Document and is not checked. Each offending commit is reported on stderr and the command exits non-zero. Adding entries is always allowed, but only in time order: an entry whose filename timestamp is earlier than one an earlier commit already added (a backdated entry) is reported as out of order. Merge commits are checked against their first parent, so entries merged in from a concurrent writer can be reported too; review those findings rather than assuming tampering.

This is an advisory client-side audit; it cannot stop another writer. It also compares the current branch with its upstream and fails if the two have diverged or if the upstream's remote-tracking ref was ever force-updated (a likely history rewrite); a branch with no upstream skips this check. It does not check object integrity (use `git fsck`) or authorship. See [`spec/repository-verification.md`](https://github.com/gitehr/gitehr/blob/main/spec/repository-verification.md) (roadmap item R40).
