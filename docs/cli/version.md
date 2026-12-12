# gitehr version

```text
gitehr version
gitehr --version
gitehr -V
```

Alias: `v`.

Prints the current GitEHR CLI version followed by the underlying Git version, if Git is on `$PATH`.

If Git is not found, the second line reads `Git (not found or not installed)`.

The standard `--version` and `-V` flags print only the CLI version, as `gitehr 0.6.0`. None of these forms needs a Store, so they work from any directory.

Example output:

```
GitEHR: 0.1.8
Git 2.51.0
```
