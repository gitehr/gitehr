<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# voice-engine

On-device speech-to-text for clinical dictation, built on [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx). A leaf crate with no GitEHR dependency, so the CLI plugin, the GUI and any other host can share it.

- `models`: the registry of supported models, each pinned to one upstream archive by URL, size and SHA-256.
- `install`: verify an archive and install only the model files it needs, atomically.
- `audio`: read WAV files into mono samples.
- `Transcriber`: load a model and transcribe audio into a `Transcript` with per-word timing and confidence where the model reports them.

```rust,no_run
use std::path::Path;
use voice_engine::{Options, Transcriber, audio, models};

let root = Path::new("/path/to/models");
let spec = models::get(models::DEFAULT_MODEL).unwrap();
let transcriber = Transcriber::load(spec, root, &Options::default())?;
let transcript = transcriber.transcribe(&audio::read_wav(Path::new("note.wav"))?)?;
println!("{}", transcript.text);
# anyhow::Ok(())
```

The `sherpa-onnx-sys` build script downloads native libraries without checking them. In this repository, `.cargo/config.toml` points it at the archive that `s/fetch-sherpa-onnx` has verified, and the build fails if that archive is missing. Hosts elsewhere should do the same with `SHERPA_ONNX_ARCHIVE_DIR`.

Code is licensed under AGPL-3.0-or-later. Documentation is licensed under CC-BY-SA-4.0.
