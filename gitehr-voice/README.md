<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# gitehr-voice

`gitehr-voice` is the GitEHR plugin for on-device dictation. It provides `gitehr voice`: download pinned speech models, transcribe WAV recordings, and add a reviewed transcript as a journal entry.

```console
$ gitehr voice models download parakeet-tdt-0.6b-v3
$ gitehr voice transcribe note.wav --add
```

Transcription runs locally through [`voice-engine`](../voice-engine), a leaf crate on the sherpa-onnx runtime. The plugin does not copy or retain the source audio. `--add` opens the transcript in your editor and requires confirmation before passing the reviewed text to `gitehr journal add --file -`. Use synthetic recordings only while this feature is in development.

Build it after fetching the verified native runtime:

```sh
s/fetch-sherpa-onnx
cargo install --path gitehr-voice --locked
```

Documentation: [gitehr.org/cli/voice](https://gitehr.org/cli/voice/). Design: [`spec/voice-transcription.md`](../spec/voice-transcription.md).

Code is licensed under AGPL-3.0-or-later. Documentation is licensed under CC-BY-SA-4.0. Model weights carry their own licences, shown by `gitehr voice models list`.
