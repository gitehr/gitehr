// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Audio as the engine takes it: mono samples in [-1, 1] at a known rate.

use crate::MAX_DURATION_SECONDS;
use anyhow::{Context, Result, bail};
use std::path::Path;

pub(crate) const MAX_SAMPLE_RATE: u32 = 192_000;
const MAX_FRAMES: usize = 48_000 * MAX_DURATION_SECONDS as usize;

/// Mono audio. Samples are in [-1.0, 1.0].
#[derive(Debug, Clone, PartialEq)]
pub struct Audio {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

impl Audio {
    pub fn duration_seconds(&self) -> f32 {
        if self.sample_rate == 0 {
            return 0.0;
        }
        self.samples.len() as f32 / self.sample_rate as f32
    }
}

/// Read a WAV file (PCM integer or float, any channel count), averaging the
/// channels down to mono.
pub fn read_wav(path: &Path) -> Result<Audio> {
    let mut reader = hound::WavReader::open(path).with_context(|| {
        format!(
            "Failed to read {} as a WAV file. Other formats can be converted first, \
             for example with `ffmpeg -i <input> -ac 1 -ar 16000 out.wav`.",
            path.display()
        )
    })?;
    let spec = reader.spec();
    let channels = usize::from(spec.channels);
    if !(1..=8).contains(&channels) || !(1..=MAX_SAMPLE_RATE).contains(&spec.sample_rate) {
        bail!(
            "Unsupported channel count or sample rate in {}",
            path.display()
        );
    }
    let frames = reader.duration() as usize;
    if frames > MAX_FRAMES || frames > spec.sample_rate as usize * MAX_DURATION_SECONDS as usize {
        bail!(
            "{} exceeds the dictation size or duration limit",
            path.display()
        );
    }

    let samples = match spec.sample_format {
        hound::SampleFormat::Float => downmix(reader.samples::<f32>(), channels, frames),
        hound::SampleFormat::Int => {
            let bits = u32::from(spec.bits_per_sample);
            if !(1..=32).contains(&bits) {
                bail!(
                    "{} has an unsupported sample size of {bits} bits",
                    path.display()
                );
            }
            let scale = (1u64 << (bits - 1)) as f32;
            downmix(
                reader.samples::<i32>().map(|s| s.map(|v| v as f32 / scale)),
                channels,
                frames,
            )
        }
    }
    .with_context(|| format!("Failed to decode {}", path.display()))?;

    Ok(Audio {
        samples,
        sample_rate: spec.sample_rate,
    })
}

fn downmix(
    mut samples: impl Iterator<Item = hound::Result<f32>>,
    channels: usize,
    frames: usize,
) -> Result<Vec<f32>> {
    let mut mono = Vec::new();
    for _ in 0..frames {
        let mut sum = 0.0;
        for _ in 0..channels {
            let sample = samples.next().context("Incomplete WAV frame")??;
            if !sample.is_finite() {
                bail!("WAV contains a non-finite sample");
            }
            sum += sample.clamp(-1.0, 1.0);
        }
        mono.push(sum / channels as f32);
    }
    if samples.next().is_some() {
        bail!("Incomplete WAV frame");
    }
    Ok(mono)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, spec: hound::WavSpec, frames: &[Vec<i32>]) {
        let mut w = hound::WavWriter::create(path, spec).unwrap();
        for frame in frames {
            for s in frame {
                w.write_sample(*s).unwrap();
            }
        }
        w.finalize().unwrap();
    }

    #[test]
    fn reads_16_bit_mono() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("a.wav");
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 16_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        write(&path, spec, &[vec![0], vec![16_384], vec![-32_768]]);

        let audio = read_wav(&path).unwrap();

        assert_eq!(audio.sample_rate, 16_000);
        assert_eq!(audio.samples, [0.0, 0.5, -1.0]);
    }

    #[test]
    fn averages_stereo_to_mono() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("a.wav");
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 44_100,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        write(&path, spec, &[vec![16_384, 0], vec![-16_384, -16_384]]);

        let audio = read_wav(&path).unwrap();

        assert_eq!(audio.sample_rate, 44_100);
        assert_eq!(audio.samples, [0.25, -0.5]);
        assert!((audio.duration_seconds() - 2.0 / 44_100.0).abs() < 1e-9);
    }

    #[test]
    fn explains_how_to_convert_a_file_that_is_not_wav() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("note.mp3");
        std::fs::write(&path, b"ID3 not a wav").unwrap();

        let err = format!("{:#}", read_wav(&path).unwrap_err());

        assert!(
            err.contains("as a WAV file") && err.contains("ffmpeg"),
            "{err}"
        );
    }

    #[test]
    fn rejects_invalid_float_samples_and_incomplete_frames() {
        assert!(downmix([Ok(f32::NAN)].into_iter(), 1, 1).is_err());
        assert!(downmix([Ok(0.0)].into_iter(), 2, 1).is_err());
        assert!(downmix([Ok(0.0)].into_iter(), 2, 0).is_err());
    }
}
