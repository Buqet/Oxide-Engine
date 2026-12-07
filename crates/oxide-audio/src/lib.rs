use opus_pure::{MAX_PACKET_SAMPLES, OggOpusReader, Trim};
use std::io::Cursor;
use thiserror::Error;

mod mixer;

pub use mixer::{Mixer, VoiceId};

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("invalid Ogg Opus stream: {0}")]
    Opus(String),
    #[error("unsupported channel count: {0}")]
    UnsupportedChannels(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    pub sample_rate: u32,
    pub channels: u8,
}

#[derive(Debug, Clone)]
pub struct AudioClip {
    pub format: AudioFormat,
    /// Interleaved stereo/mono f32 samples in the range expected by the mixer.
    pub samples: Vec<f32>,
}

impl AudioClip {
    pub fn duration_seconds(&self) -> f32 {
        let channels = usize::from(self.format.channels);
        self.samples.len() as f32 / self.format.sample_rate as f32 / channels as f32
    }
}

/// Decode an Ogg Opus asset into interleaved f32 PCM.
///
/// Oxide intentionally accepts Opus only. The container is Ogg Opus (`.opus`),
/// and RFC 7845 pre-skip/end-trim are applied before the clip is returned.
pub fn decode_ogg_opus(bytes: &[u8]) -> Result<AudioClip, AudioError> {
    let mut reader = OggOpusReader::new(Cursor::new(bytes))
        .map_err(|error| AudioError::Opus(error.to_string()))?;
    let head = reader.head().clone();
    let channels = head.channel_count;

    if channels == 0 || channels > 2 {
        return Err(AudioError::UnsupportedChannels(channels));
    }

    let sample_rate: u32 = 48_000;
    let channel_count = usize::from(channels);
    let mut decoder = head
        .decoder(sample_rate as i32)
        .map_err(|error| AudioError::Opus(error.to_string()))?;
    let mut trim = Trim::new(&head, sample_rate as i32, channel_count)
        .map_err(|error| AudioError::Opus(error.to_string()))?;
    let mut block = vec![0.0f32; MAX_PACKET_SAMPLES * channel_count];
    let mut samples = Vec::new();

    for packet in reader.packets() {
        let packet = packet.map_err(|error| AudioError::Opus(error.to_string()))?;
        let frame_samples = decoder
            .decode(&packet.data, MAX_PACKET_SAMPLES, &mut block)
            .map_err(|error| AudioError::Opus(error.to_string()))?;
        samples.extend_from_slice(trim.keep(&packet, &block[..frame_samples * channel_count]));
    }

    Ok(AudioClip {
        format: AudioFormat {
            sample_rate,
            channels,
        },
        samples,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_is_rejected() {
        assert!(decode_ogg_opus(&[]).is_err());
    }
}
