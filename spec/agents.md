# GitEHR Agents / LLMs Instructions

* When setting versions of dependencies do not rely on training data 'memory' for latest versions as these will be out of date. Always look up the latest versions from official sources.


## Big picture
- Monorepo with three main surfaces: Rust CLI (`cli/`), documentation site (`docs/` + `mkdocs.yml`), and GUI app (`gui/`, Tauri + React/Mantine).
- CLI manages on-disk EHR repos: a `.gitehr` marker + template folder structure from `folder-structure/` copied by `gitehr store init`.
- Journal is append-only: entries live in `journal/` with YAML front matter (`timestamp`, optional `author`, optional `documents`) and one Git commit per entry. Integrity derives from Git's own history, not a per-entry hash chain (see `cli/src/commands/journal/`, and `spec/repository-verification.md` for the planned policy checker / server-side guardian).

## Key paths & patterns
- CLI entrypoint: `src/main.rs` (clap subcommands). No-args prints version and help.
- Init flow: `cli/src/commands/scaffold.rs` copies the template and creates the first journal entry.
- Journal format: `journal/<YYYYMMDDTHHMMSS.mmmZ>-<UUID>.md` and YAML front matter delimited by `---`.
- YAML serialization: uses `serde_yaml_ng` (a maintained fork of the now-deprecated `serde_yaml`; we previously used `serde_yml`, which was withdrawn under RUSTSEC-2025-0068). Keep this consistent.
- GUI layout: Mantine `AppShell` in `gui/src/App.tsx` with styling in `App.css`.

## Dev workflows (project-specific)
- CLI build: `cargo build` from repo root; install via `cargo install --path .` (see `docs/developers/developers.md`).
- Manual CLI tests: create a throwaway repo, run `gitehr store init`, then `gitehr journal add "..."` (see `docs/developers/developers.md`).
- GUI dev: `cd gui && npm install && npm run tauri dev` (requires Tauri system deps; documented in developers guide).
- Docs: `docker compose up` runs Zensical on :8766 (see `docker-compose.yml`). Or locally: `pip install -r requirements.txt && zensical serve`.

## Conventions
- Repository template lives under `folder-structure/` and is copied verbatim on `gitehr store init`; update both template + CLI logic when needed.
- Use SHA-256 hashes for journal chain verification (`sha2` crate); verify scans all entries and maps hash -> filename.
- Keep command specs aligned with current CLI behavior.

## Integration points
- Docs theming is in `mkdocs.yml` + `docs/stylesheets/extra.css`.
- GUI uses Mantine components; visual tweaks typically go in `App.css` rather than inline styles.

## Testing

- All CLI commands should have unit tests.
- Typical GitEHR workflows should have integration tests.

## Overnight agents - task queue

When an agent session is left to pick up "suitable" work (e.g. overnight runs), start from these tasks, in this order. Each is self-contained, has an existing proven pattern or spec to follow, and needs no product decisions:

1. ~~**#84 - Complete the family-history typed-state primitive.**~~ Shipped as `gitehr family-history` (R88), and shown in the GUI since #268. Medications and immunisations were already shipped (`gitehr medications`; `gitehr vaccinations` with `immunisations` and `immunizations` aliases). Follow the `allergies`/`vaccinations` typed-state pattern exactly: typed state file, subcommands, journal entry per mutation, integration tests, and updated command/docs specifications. FHIR mappings are in the issue.
2. **R96 - Voice dictation, first slice.** Follow [`voice-transcription.md`](voice-transcription.md). Add the leaf engine crate (working name `voice-engine`, no GitEHR dependency) wrapping sherpa-onnx, and the `gitehr-voice` plugin with `gitehr voice models` (download with a pinned SHA-256, list, remove; models in the user data directory, never in the repo) and `gitehr voice transcribe <audio-file>`, which offers to add the transcript with `gitehr journal add --file -`. Test against committed audio fixtures with known transcripts; no microphone. Check each new dependency's current version and licence first. Microphone capture, `gitehr voice dictate`, the GUI button and the benchmark are later slices.
Do NOT start these without Marcus: #86 (provenance - needs evidence-level vocabulary decisions), #88/#87 (depend on #85 primitives), #94 (external collaborator mid-experiment), #29 (typed-error architecture decision pending).

Distribution blockers for Marcus, not agents: R54 needs an APT hosting decision (GitHub Pages vs Hetzner) plus a GPG signing key; R55 needs the `gitehr` package created in the AUR under his account (the release job is wired and will fail loudly at `git clone` until then); R56 signing needs Apple Developer + Microsoft EV accounts.

Rules of engagement for such runs: commit straight to main per repo convention, `s/lint` + `s/test` green before every push, conventional commits, and never claim a file was reviewed unless its contents actually arrived in your tool results (see memory: ACP tool results unreliable - trust `git diff` over narration).
