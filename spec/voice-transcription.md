<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Voice transcription

*Status: Phase 1 is in progress ([R96](roadmap.md#voice)). The CLI plugin supports WAV input and short microphone dictation in source builds for synthetic testing. Phase 2 (ambient transcription) is R97, blocked on [Q10](queries.md#q10-ambient-recording-consent-and-audio-retention). Phase 3 (drafting an entry from a transcript) is R98, blocked on [Q11](queries.md#q11-sending-transcripts-to-a-cloud-language-model).*

Speech-to-text models are now small and fast enough to run on an ordinary laptop's CPU, with a GPU as an optional speed-up. GitEHR should offer local transcription as a standard feature: it removes most of the typing from writing a journal entry, works offline, and keeps audio on the device.

## Modes

1. **Dictation (push-to-talk).** Hold a key or button while speaking; release to transcribe. The text is inserted into the entry being written, for the author to review and edit before adding it. This is the everyday mode, and it is largely standalone: it needs no product decisions beyond those in this document.
2. **Ambient transcription.** Record a whole consultation, then show a diarised transcript (who said what). The transcript is source material for an entry, not the entry itself.
3. **Drafting an entry from a transcript.** A language model turns a transcript into a structured journal entry. This needs a stronger model than runs comfortably on-device today, so it may happen later, with a cloud model when connectivity is available. The result is always a draft that a human approves.

## Principles

- **Local by default.** Audio and transcription stay on the device. The only network access in phases 1 and 2 is downloading a model, which the user starts explicitly.
- **Nothing is committed without review.** Transcribed text goes into the composer or a draft, never straight into the record. The author reads, corrects and adds it as they would typed text.
- **Audio is not kept by default.** Dictation audio is discarded once transcribed. Whether and how ambient audio is kept is Q10.
- **Model-generated content follows the draft rules.** Phase 3 output is a draft under [ADR-0007](adr/0007-mcp-writes-are-drafts-until-approved.md), reviewed with `gitehr journal drafts --approve` or `--reject`, like MCP-written drafts.
- **No model weights in the repository or the release binaries.** Models are downloaded on first use, checked against a pinned SHA-256, and stored in the user's data directory. They can be copied in by hand for offline installs.

## Architecture

Following the project's plugin boundary and the house library-extraction standard:

- **A leaf engine crate** (working name `voice-engine`), with no GitEHR dependency: audio capture, voice-activity detection, transcription and diarisation behind one small API (`transcribe(audio) -> Transcript`, with segments, timings, speaker labels and per-word confidence). It starts as a path crate in this workspace and can be extracted later, as `clincalc` was.
- **A CLI plugin, `gitehr-voice`** (`gitehr voice ...`), that composes GitEHR through its public commands only, chiefly `gitehr journal add --file -`.
- **The GUI** uses the engine directly to add a dictation button to the journal composer, and later an ambient-recording view.

### Engine choice

[sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) (Apache-2.0) is the proposed runtime. It runs both candidate model families offline on CPU or GPU, provides voice-activity detection and speaker diarisation, and has official Rust bindings. A single runtime covering all three needs keeps the dependency count low.

Candidate models, chosen per language and hardware, with the choice recorded in each transcript:

| Model | Licence | Strength |
| --- | --- | --- |
| NVIDIA Parakeet TDT 0.6B v3 | CC-BY-4.0 (attribution needed in the app) | Fast and accurate; 25 European languages, auto-detected |
| OpenAI Whisper (for example large-v3-turbo) | MIT | Wider language coverage, useful for documents and consultations in other languages |

Defaults are chosen by measurement, not argument: phase 1 includes a short benchmark on typical target hardware (CPU-only laptop, Apple Silicon, a mid-range GPU) for speed and word error rate on clinical dictation, including drug names, doses and negation.

### Audio capture

Capture uses [CPAL 0.18.2](https://github.com/RustAudio/cpal/releases/tag/v0.18.2) (Apache-2.0), behind the engine's `microphone` feature, to avoid separate device code for ALSA, Core Audio and WASAPI. No optional CPAL backend features are enabled. The wrapper returns the engine's existing `Audio` type, so the recorder can be replaced without changing transcription or review. Linux needs the ALSA development library. Platform builds and physical devices still need testing beyond the Linux build and synthetic checks.

The capture handle owns the device and only keeps bounded mono samples in memory. A caller starts it after explicit activation, checks for an error or deadline, and drops it to cancel. Finishing closes the device before returning samples. An expired, interrupted or malformed clip is discarded. The future GUI should use this backend rather than webview media APIs.

## Phase 1: dictation (R96)

- **GUI:** a microphone button in the journal composer, plus a configurable push-to-talk shortcut. While held, it shows a recording indicator; on release, it transcribes and inserts the text at the cursor. Low-confidence words are highlighted for checking.
- **CLI:** `gitehr voice dictate` waits for Enter before opening the default microphone. Enter stops recording and Ctrl-C cancels. The limit is 60 seconds; a timed-out recording is discarded. The command prints the text by default; `--add` opens the shared review and confirmation flow. `gitehr voice transcribe <audio-file>` transcribes an existing recording and gives CI a microphone-free test path.
- **Models:** `gitehr voice models` lists, downloads, verifies and removes models.
- **Vocabulary:** where the model supports prompting (Whisper), a short clinical vocabulary prompt (drug names, abbreviations) improves accuracy.

Done when a clinician can dictate a journal entry in the GUI with no network connection, on a CPU-only laptop, with acceptable speed shown by the benchmark.

### Progress

The plugin transcribes WAV files and microphone clips offline and prints text or JSON. `--add` opens a temporary text draft and requires a separate confirmation before passing the edited text to `gitehr journal add --file -`. WAV input files are unchanged; microphone audio is never written to disk by the plugin. GUI push-to-talk, benchmarking and release packaging remain.

An end-to-end Linux check fed the synthetic fixture through virtual ALSA to the pinned Moonshine model. Declining confirmation left a sample journal unchanged; approving added only the edited text, and `gitehr verify` passed. The transcript still misheard words. This checks the capture and review path, not physical device compatibility or transcription accuracy.

The prototype uses NVIDIA Parakeet TDT 0.6B v3 (CC-BY-4.0) and the smaller English-only Moonshine Tiny (MIT). Parakeet is the provisional default; Moonshine makes a smaller test dependency and provides no confidence scores. Whisper is still a candidate. Neither prototype model has been validated for clinical use. On the synthetic fixture, Parakeet heard “ramipril” as “from April” above the warning threshold, and Moonshine heard “no chest pain” as “snow chest pain”. Do not assume that confidence flags catch these errors. A small vocabulary-biasing experiment corrected “ramipril” at some weights but inserted the drug name repeatedly at a higher weight; keep biasing off until evaluated on a wider test set, including clips where the word is absent.

The official sherpa-onnx 2.0.4 Rust bindings (Apache-2.0) link a native runtime. Upstream's build script can download that runtime without checking its digest; GitEHR's repository build instead points it at a local archive verified by `s/fetch-sherpa-onnx`. The two crates are outside the default workspace build and release packaging. `s/test-voice` checks the engine and plugin with a pinned model on Linux. Model downloads are opt-in and checked against pinned archive digests before extraction. The model directory is trusted local storage, not intended for shared or untrusted files.

## Phase 2: ambient transcription (R97)

- Record a consultation with a visible recording indicator and an explicit start and stop.
- Produce a diarised transcript: segments labelled by speaker, which the user can rename (for example "Clinician", "Patient", "Relative").
- Save the transcript as a Document, linked from a journal entry, so it is hashed and write-once like any other source material.
- Whether audio is kept, consent, and how the recording is announced are Q10. Diarisation accuracy varies with microphones and overlapping speech, so labels are presented as suggestions to check.

## Phase 3: drafting an entry from a transcript (R98)

- A language model turns a transcript into a proposed entry (for example a SOAP note), using the existing MCP prompt templates (R31) where they fit.
- The output is a draft entry marked `mcp_draft: true`, linked to the transcript Document, and reviewed through the draft workflow.
- Whether a cloud model may receive transcripts, and under what controls, is Q11. A sufficiently capable local model removes that question, and the design should allow one.

## Clinical safety

Transcription errors are clinically significant: a misheard drug name or dose, a dropped "no" ("no chest pain"), or a wrong speaker attribution. Controls:

- the review step in every mode;
- highlighting of low-confidence words;
- a clear distinction between source (transcript) and accepted content (the entry the clinician adds);
- hazard-log entries for mis-transcription, mis-attribution, and recording without consent, before any use with real patients.

Whether an entry should record that it was dictated is an open question, tied to journal-entry provenance (outstanding under R60).

## Testing

- Engine tests against fixed audio files with known transcripts, with no microphone needed.
- A clinical dictation test set (synthetic, recorded by the team) covering drug names, doses, negation and British English, used for the phase 1 benchmark and to catch regressions when models change.
- GUI tests drive the composer with a recorded clip injected in place of the microphone.

## Open questions

- Default model per platform and language, settled by the phase 1 benchmark.
- Whether entries record that they were dictated (R60).
- Q10 and Q11, which block phases 2 and 3.
