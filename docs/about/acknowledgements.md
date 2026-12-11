---
title: Acknowledgements
---

# Acknowledgements

## Prior art

### mdr-git - Amitai Burstein (Gizra)

[mdr-git](https://github.com/amitaibu/mdr-git) is a proof-of-concept for plain-text medical records with a Git backend, created by [Amitai Burstein](https://github.com/amitaibu) of [Gizra](https://www.gizra.com/), an Israeli software company.

The project grew out of Gizra’s work with [The Ihangane Project](https://www.theihanganeproject.com/), an HIV prevention programme in Rwanda. After visiting rural health centres, Amitai looked for a way to keep records that would work without a reliable internet connection. [Plain-text accounting with hledger](https://www.gizra.com/content/plain-text-accounting-hledger/) gave him the idea to store medical records as text files and use Git to keep a history and share changes.

The prototype stores patient data in readable YAML files. Git shares changes and keeps a history when several people work on the records. A local PHP/Symfony server gives readers an editing interface and can run on Android through [Termux](https://termux.com/). Amitai describes the design in a [January 2020 blog post](https://www.gizra.com/content/plain-text-medical-records/).

As far as we know, mdr-git was the first project to set out why Git could help teams keep medical records in settings with limited resources, and why readable files were worth keeping in their own right. It stayed a prototype, but the idea directly inspired GitEHR.

We are grateful to Amitai for sharing this idea openly.
