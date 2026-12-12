// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A short microphone capture into bounded, in-memory mono audio.

use crate::audio::{Audio, MAX_SAMPLE_RATE};
use anyhow::{Context, Result, anyhow, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Maximum time the calling surface should allow for one dictation.
pub const LIMIT: Duration = Duration::from_secs(60);

/// A live input stream. Drop it to cancel, or consume it with [`Self::finish`]
/// to close the stream and take the audio. The caller must call one of these
/// by the deadline, and can poll [`Self::remaining`] for errors and expiry.
pub struct Capture {
    stream: cpal::Stream,
    buffer: Arc<Mutex<Buffer>>,
    deadline: Instant,
}

impl Capture {
    /// Start the system's default input after the user explicitly starts recording.
    pub fn start() -> Result<Self> {
        let device = cpal::default_host().default_input_device().context(
            "No default microphone found. Select an input in your system sound settings.",
        )?;
        let supported = device
            .default_input_config()
            .context("Could not read the default microphone settings")?;
        let config = supported.config();
        let (channels, sample_rate) = (usize::from(config.channels), config.sample_rate);
        if !(1..=8).contains(&channels) || !(1..=MAX_SAMPLE_RATE).contains(&sample_rate) {
            bail!("Unsupported microphone settings: {channels} channels at {sample_rate} Hz");
        }

        let max_frames = sample_rate as usize * LIMIT.as_secs() as usize;
        let buffer = Arc::new(Mutex::new(Buffer::new(channels, sample_rate, max_frames)));
        let stream = match supported.sample_format() {
            SampleFormat::F32 => open_stream::<f32>(&device, config, &buffer),
            SampleFormat::I16 => open_stream::<i16>(&device, config, &buffer),
            SampleFormat::I32 => open_stream::<i32>(&device, config, &buffer),
            SampleFormat::I24 => open_stream::<cpal::I24>(&device, config, &buffer),
            SampleFormat::U16 => open_stream::<u16>(&device, config, &buffer),
            format => bail!("Unsupported microphone sample format: {format}"),
        }
        .context(
            "Could not open the microphone. Check the default input and microphone permissions",
        )?;
        let deadline = Instant::now() + LIMIT;
        stream.play().context("Could not start the microphone")?;
        Ok(Self {
            stream,
            buffer,
            deadline,
        })
    }

    /// Remaining capture time, or an error if the recording must be discarded.
    pub fn remaining(&self) -> Result<Duration> {
        let buffer = self
            .buffer
            .lock()
            .map_err(|_| anyhow!("Microphone capture failed"))?;
        buffer.check()?;
        remaining(self.deadline)
    }

    /// Close the microphone before returning audio. Never return a partial
    /// clip following a device error, invalid audio, or the recording limit.
    pub fn finish(self) -> Result<Audio> {
        let Self {
            stream,
            buffer,
            deadline,
        } = self;
        let time = remaining(deadline);
        drop(stream);
        time?;
        let mut buffer = buffer
            .lock()
            .map_err(|_| anyhow!("Microphone capture failed"))?;
        buffer.take_audio()
    }
}

fn remaining(deadline: Instant) -> Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .with_context(limit_message)
}

fn limit_message() -> String {
    format!(
        "The {}-second dictation limit was reached; record a shorter clip",
        LIMIT.as_secs()
    )
}

fn open_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    buffer: &Arc<Mutex<Buffer>>,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let data_buffer = Arc::clone(buffer);
    let error_buffer = Arc::clone(buffer);
    device.build_input_stream::<T, _, _>(
        config,
        move |samples, _| {
            if let Ok(mut buffer) = data_buffer.lock() {
                buffer.push(samples);
            }
        },
        move |error| {
            if let Ok(mut buffer) = error_buffer.lock() {
                buffer.fail(format!("Microphone stream interrupted: {error}"));
            }
        },
        Some(Duration::from_secs(2)),
    )
}

struct Buffer {
    channels: usize,
    sample_rate: u32,
    max_frames: usize,
    samples: Vec<f32>,
    error: Option<String>,
}

impl Buffer {
    fn new(channels: usize, sample_rate: u32, max_frames: usize) -> Self {
        Self {
            channels,
            sample_rate,
            max_frames,
            samples: Vec::with_capacity(max_frames),
            error: None,
        }
    }

    fn check(&self) -> Result<()> {
        if let Some(error) = &self.error {
            bail!("{error}");
        }
        Ok(())
    }

    fn fail(&mut self, error: impl Into<String>) {
        if self.error.is_none() {
            self.error = Some(error.into());
            self.samples.clear();
        }
    }

    fn push<T: Sample>(&mut self, samples: &[T])
    where
        f32: FromSample<T>,
    {
        if self.error.is_some() {
            return;
        }
        let frames = samples.chunks_exact(self.channels);
        if !frames.remainder().is_empty() {
            self.fail("The microphone returned an incomplete audio frame");
            return;
        }
        if frames.len() >= self.max_frames - self.samples.len() {
            self.fail(limit_message());
            return;
        }
        for frame in frames {
            let mut sum = 0.0;
            for &sample in frame {
                let value = sample.to_sample::<f32>();
                if !value.is_finite() {
                    self.fail("The microphone returned a non-finite sample");
                    return;
                }
                sum += value.clamp(-1.0, 1.0);
            }
            self.samples.push(sum / self.channels as f32);
        }
    }

    fn take_audio(&mut self) -> Result<Audio> {
        self.check()?;
        if self.samples.is_empty() {
            bail!("No audio was captured. Check the microphone and try again.");
        }
        Ok(Audio {
            samples: std::mem::take(&mut self.samples),
            sample_rate: self.sample_rate,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_integer_input_and_averages_channels_across_callbacks() {
        let mut buffer = Buffer::new(2, 48_000, 10);
        buffer.push(&[16_384_i16, 0]);
        buffer.push(&[i16::MIN, 16_384, 0, i16::MIN]);
        let audio = buffer.take_audio().unwrap();
        assert_eq!(audio.sample_rate, 48_000);
        assert_eq!(audio.samples, [0.25, -0.25, -0.5]);
    }

    #[test]
    fn clamps_finite_float_input() {
        let mut buffer = Buffer::new(1, 16_000, 10);
        buffer.push(&[1.5_f32, -2.0]);
        assert_eq!(buffer.take_audio().unwrap().samples, [1.0, -1.0]);
    }

    #[test]
    fn malformed_or_nonfinite_audio_discards_the_entire_clip() {
        for invalid in [&[0.0_f32][..], &[0.0, f32::NAN], &[f32::INFINITY, 0.0]] {
            let mut buffer = Buffer::new(2, 48_000, 10);
            buffer.push(&[0.25_f32, 0.5]);
            buffer.push(invalid);
            buffer.push(&[0.25_f32, 0.5]);
            assert!(buffer.take_audio().is_err());
            assert!(buffer.samples.is_empty());
        }
    }

    #[test]
    fn limit_and_device_errors_never_return_partial_audio() {
        let mut buffer = Buffer::new(1, 48_000, 3);
        assert!(buffer.take_audio().is_err());
        buffer.push(&[0.1_f32, 0.2]);
        buffer.push(&[0.3_f32, 0.4]);
        assert!(
            buffer
                .take_audio()
                .unwrap_err()
                .to_string()
                .contains("limit")
        );
        let mut buffer = Buffer::new(1, 48_000, 10);
        buffer.push(&[0.1_f32, 0.2]);
        buffer.fail("Microphone disconnected");
        assert_eq!(
            buffer.take_audio().unwrap_err().to_string(),
            "Microphone disconnected"
        );
        assert!(remaining(Instant::now() - Duration::from_secs(1)).is_err());
    }
}
