<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# `gitehr version`

Aliases: `v`

Prints the GitEHR CLI version (`GitEHR: <version>`) followed by the Git version found on `$PATH` (`Git <version>`), or `Git (not found or not installed)` if Git is unavailable. See [cli/src/commands/version.rs](../../cli/src/commands/version.rs).

The standard flags `gitehr --version` and `gitehr -V` print the CLI version alone (`gitehr <version>`), without looking up Git. Neither the flags nor the subcommand open a Store, so all three work from any directory. Covered by [cli/tests/version.rs](../../cli/tests/version.rs).
