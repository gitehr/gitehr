<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# `gitehr version`

Aliases: `v`

Prints the GitEHR CLI version (`GitEHR: <version>`) followed by the Git version found on `$PATH` (`Git <version>`), or `Git (not found or not installed)` if Git is unavailable. See [cli/src/commands/version.rs](../../cli/src/commands/version.rs).

The standard flags `gitehr --version` and `gitehr -V` print the CLI version alone (`gitehr <version>`), without looking up Git or discovering plugins. A lone `-v` or `-version` does the same. Neither the flags nor the subcommand open a Store. Covered by [cli/tests/version.rs](../../cli/tests/version.rs) and the Cargo install smoke test in [CI](../../.github/workflows/ci.yml).
