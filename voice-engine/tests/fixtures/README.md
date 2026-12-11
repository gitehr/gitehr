<!-- SPDX-License-Identifier: CC-BY-SA-4.0 -->

# Audio fixtures

Synthetic speech only: no real patient, clinician or consultation is recorded here.

## `clinic-dictation.wav`

A short synthetic dictation, 7.4 seconds, 16 kHz mono 16-bit PCM. Its text is:

> Patient reports no chest pain. Start ramipril five milligrams once daily. Review in two weeks.

Generated with eSpeak NG 1.52.0 and SoX:

```sh
espeak-ng -v en-gb -s 150 -w raw.wav "Patient reports no chest pain. Start ramipril five milligrams once daily. Review in two weeks."
sox raw.wav -r 16000 -c 1 -b 16 clinic-dictation.wav
```

The robotic voice makes it harder than a real speaker, which is useful: Parakeet TDT 0.6B v3 hears "ramipril" as "from April" with confidence above the low-confidence threshold, and Moonshine Tiny hears "no chest pain" as "snow chest pain". Tests assert only on phrases each model gets right, and the drug-name miss is recorded in `spec/voice-transcription.md`.
