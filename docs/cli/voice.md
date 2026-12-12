<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# gitehr voice

!!! note "External plugin, in development"
    `gitehr voice` is provided by the `gitehr-voice` plugin. Build it from source (see below). The GUI dictation button is still planned ([R96](https://github.com/gitehr/gitehr/blob/main/spec/roadmap.md)). Use synthetic speech and sample records only.

`gitehr voice transcribe` turns a WAV recording into text on this device. GitEHR does not copy, upload or delete the source recording. Use synthetic recordings to test it, not real patient audio.

!!! warning "Read every word"
    A model can be confident and still be wrong. In testing, one heard “ramipril” as “from April”. Review the whole transcript, especially drug names, doses and negatives such as “no chest pain”. Don’t rely on the low-confidence flags alone.

## The shape

```text
gitehr voice models list                    # available models, and which are installed
gitehr voice models download <id>           # download a model, checked against its pinned SHA-256
gitehr voice models download <id> --from <archive>   # install an archive copied in by hand
gitehr voice models verify <id>             # check the installed files
gitehr voice models remove <id>
gitehr voice dictate                      # record from the default microphone, then print the text
gitehr voice dictate --add                # review, then optionally add the text to the journal
gitehr voice transcribe <file.wav>          # print the transcript
gitehr voice transcribe <file.wav> --add    # edit the transcript, then add it as a journal entry
gitehr voice transcribe <file.wav> --format json   # words, timings and confidence
gitehr voice version
```

## Models

Models are downloaded on request, never bundled. Each one is pinned to a single upstream archive by size and SHA-256, so a truncated or altered download is refused and nothing is installed.

| Id | Size | Licence | Notes |
| --- | --- | --- | --- |
| `parakeet-tdt-0.6b-v3` (default) | 488 MB | CC-BY-4.0 | NVIDIA Parakeet TDT 0.6B v3. 25 European languages, detected automatically. Reports per-word confidence. |
| `moonshine-tiny-en` | 30 MB | MIT | Moonshine Tiny, English only. Fast, less accurate, no confidence scores. |

```console
$ gitehr voice models download parakeet-tdt-0.6b-v3
Downloading parakeet-tdt-0.6b-v3 (488 MB) from https://github.com/k2-fsa/sherpa-onnx/releases/...
Installed parakeet-tdt-0.6b-v3 in /home/you/.local/share/gitehr/voice/models/parakeet-tdt-0.6b-v3
Model licence: CC-BY-4.0. Parakeet TDT 0.6B v3 by NVIDIA, CC-BY-4.0; ONNX export by the sherpa-onnx project
```

Models live in `$XDG_DATA_HOME/gitehr/voice/models` (by default `~/.local/share/gitehr/voice/models`; `%LOCALAPPDATA%\gitehr\voice\models` on Windows). Use `--models-dir <dir>` or `GITEHR_VOICE_MODELS` to choose another directory.

For a machine with no internet access, download the archive elsewhere (the URL is in `gitehr voice models list --format json`), copy it across, and install it with `--from`. The same checksum check applies.

## Dictate a sample note

With a model installed, run this from an interactive terminal:

```sh
gitehr voice dictate --model moonshine-tiny-en
```

Press Enter at the first prompt to open the default microphone. Once you see `Recording`, say a sample sentence such as “No chest pain today. The sample dose was five milligrams.” Press Enter to close the microphone and transcribe, or Ctrl-C to cancel. Reaching 60 seconds or losing the input device discards the clip rather than transcribing a partial note. Select a different microphone in your system sound settings before starting if needed.

The plugin keeps the captured audio in memory only and releases it after transcription. It prints the text by default and does not need a GitEHR Store for this. Add `--format json` for timings and confidence where the model reports them. To test adding an entry, use `--add` from a sample record and try declining the final confirmation first.

## Transcribe a recording

```console
$ gitehr voice transcribe note.wav
Patient reports no chest pain. Start from April 5 milligrams, once daily. Review in two weeks.
Check these words: Start, milligrams
Review the whole transcript before it enters the record; --add opens it in your editor first.
```

The transcript goes to stdout; everything else goes to stderr. Use a PCM WAV file, for example `ffmpeg -i note.m4a -ac 1 -ar 16000 note.wav`. The size and duration limits are intended for short dictation clips, not consultation recordings.

`--format json` gives the model id, the duration, and each word with its start time and confidence where the model reports them.

## Add it to the record

`--add` opens the transcript in a temporary file in your editor (`$EDITOR`, then `$VISUAL`, then `vi`). Correct it, save and close, then confirm the addition in the terminal. Closing the editor alone never adds an entry. Use a local editor that does not upload files or retain backups outside the temporary directory.

```console
$ gitehr voice transcribe note.wav --add
Check these words: Start, milligrams
Add the reviewed text to the current record? [y/N] y
Created journal entry: journal/20261211T142512.382Z-5f930e32-af42-440a-8198-9f8ac6188a86.md
```

The plugin passes the reviewed text to `gitehr journal add --file -` and never writes to the repository itself.

## Build from source

From the repository root, fetch the native [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) runtime (Apache-2.0). The script checks it against a pinned SHA-256. On Linux you also need `pkg-config` and ALSA development files (`libasound2-dev` on Debian/Ubuntu, `alsa-lib` on Arch). Build and automated tests have run on Linux x86-64; physical microphone and other platform checks are still pending.

```sh
s/fetch-sherpa-onnx
cargo install --path gitehr-voice --locked
```

`s/test-voice` runs the voice crates' lints and tests, including transcription with a real model.
