# gitehr version

```text
gitehr version
gitehr --version
gitehr -V
```

Alias: `v`.

Prints the current GitEHR CLI version followed by the underlying Git version, if Git is on `$PATH`.

If Git is not found, the second line reads `Git (not found or not installed)`.

The standard `--version` and `-V` flags print only `gitehr <version>`. If you're using the v0.6.0 release or earlier, use the `version` subcommand instead. None of these forms needs a Store.

Example output:

```
GitEHR: 0.1.8
Git 2.51.0
```
