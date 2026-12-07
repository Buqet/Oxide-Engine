use crate::AudioClip;
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VoiceId(u64);

impl VoiceId {
    pub fn raw(self) -> u64 {
        self.0
    }
}

#[derive(Debug)]
struct Voice {
    clip: Arc<AudioClip>,
    position: usize,
    volume: f32,
    looping: bool,
    paused: bool,
}

#[derive(Debug)]
pub struct Mixer {
    output_channels: usize,
    next_voice_id: u64,
    voices: BTreeMap<VoiceId, Voice>,
}

impl Mixer {
    pub fn new(output_channels: u8) -> Self {
        assert!(
            output_channels > 0,
            "mixer needs at least one output channel"
        );
        Self {
            output_channels: usize::from(output_channels),
            next_voice_id: 1,
            voices: BTreeMap::new(),
        }
    }

    pub fn play(&mut self, clip: Arc<AudioClip>, volume: f32, looping: bool) -> VoiceId {
        let id = VoiceId(self.next_voice_id);
        self.next_voice_id = self.next_voice_id.wrapping_add(1).max(1);
        self.voices.insert(
            id,
            Voice {
                clip,
                position: 0,
                volume: volume.max(0.0),
                looping,
                paused: false,
            },
        );
        id
    }

    pub fn stop(&mut self, id: VoiceId) -> bool {
        self.voices.remove(&id).is_some()
    }

    pub fn pause(&mut self, id: VoiceId) -> bool {
        self.voices
            .get_mut(&id)
            .map(|voice| voice.paused = true)
            .is_some()
    }

    pub fn resume(&mut self, id: VoiceId) -> bool {
        self.voices
            .get_mut(&id)
            .map(|voice| voice.paused = false)
            .is_some()
    }

    pub fn set_volume(&mut self, id: VoiceId, volume: f32) -> bool {
        self.voices
            .get_mut(&id)
            .map(|voice| voice.volume = volume.max(0.0))
            .is_some()
    }

    pub fn active_voice_count(&self) -> usize {
        self.voices.len()
    }

    /// Mix all active voices into an interleaved output buffer.
    ///
    /// The buffer is expected to be zeroed by the caller. Mono clips are
    /// duplicated to every output channel; stereo clips are down/up-mixed by
    /// selecting the corresponding source channel.
    pub fn render_into(&mut self, output: &mut [f32]) {
        assert_eq!(
            output.len() % self.output_channels,
            0,
            "output must contain complete interleaved frames"
        );

        let frame_count = output.len() / self.output_channels;
        let mut finished = Vec::new();

        for (&id, voice) in &mut self.voices {
            if voice.paused || voice.clip.samples.is_empty() {
                continue;
            }

            let source_channels = usize::from(voice.clip.format.channels);
            if source_channels == 0 {
                finished.push(id);
                continue;
            }

            for frame in 0..frame_count {
                if voice.position >= voice.clip.samples.len() / source_channels {
                    if voice.looping {
                        voice.position = 0;
                    } else {
                        finished.push(id);
                        break;
                    }
                }

                let source_frame = voice.position;
                voice.position += 1;

                for channel in 0..self.output_channels {
                    let source_channel = channel.min(source_channels - 1);
                    let source_index = source_frame * source_channels + source_channel;
                    output[frame * self.output_channels + channel] +=
                        voice.clip.samples[source_index] * voice.volume;
                }
            }

            if !voice.looping && voice.position >= voice.clip.samples.len() / source_channels {
                finished.push(id);
            }
        }

        finished.sort_unstable();
        finished.dedup();
        for id in finished {
            self.voices.remove(&id);
        }

        for sample in output {
            *sample = sample.clamp(-1.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AudioFormat;

    fn clip(channels: u8, samples: &[f32]) -> Arc<AudioClip> {
        Arc::new(AudioClip {
            format: AudioFormat {
                sample_rate: 48_000,
                channels,
            },
            samples: samples.to_vec(),
        })
    }

    #[test]
    fn mixes_mono_into_stereo_and_removes_finished_voice() {
        let mut mixer = Mixer::new(2);
        mixer.play(clip(1, &[0.25, 0.5]), 2.0, false);

        let mut output = [0.0; 4];
        mixer.render_into(&mut output);

        assert_eq!(output, [0.5, 0.5, 1.0, 1.0]);
        assert_eq!(mixer.active_voice_count(), 0);
    }

    #[test]
    fn loops_when_the_buffer_is_longer_than_the_clip() {
        let mut mixer = Mixer::new(1);
        mixer.play(clip(1, &[0.25, -0.25]), 1.0, true);

        let mut output = [0.0; 5];
        mixer.render_into(&mut output);

        assert_eq!(output, [0.25, -0.25, 0.25, -0.25, 0.25]);
        assert_eq!(mixer.active_voice_count(), 1);
    }
}
