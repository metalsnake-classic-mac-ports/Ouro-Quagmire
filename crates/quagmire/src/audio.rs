//! Sound like the original's Sound Tool: two channels, a new sound takes a
//! free one or replaces the one playing the lower priority (seg1:0x286a).
//! The Mac played at 22254.5 Hz; the sounds (11127 Hz) are repeated sample
//! by sample up to that.

use std::collections::BTreeMap;

use anyhow::Result;
use sdl3::audio::{AudioFormat, AudioSpec, AudioStreamOwner};

const OUTPUT_RATE: u32 = 22254;
/// Frames the audio device buffers: 256 (about 6 ms) instead of SDL's
/// default 1024 (23 ms), so sounds start with the picture.
const DEVICE_FRAMES: &str = "256";
const SILENCE: u8 = 0x80;

/// A sound of the pack: its rate and 8-bit unsigned samples.
pub struct Sample {
    rate: u32,
    samples: Vec<u8>,
}

/// The pack's `sounds/ID.wav` (8-bit unsigned mono, 44-byte header as
/// `quagmire_data::pack::encode_wav` writes it).
pub fn load(files: &BTreeMap<String, Vec<u8>>) -> BTreeMap<i16, Sample> {
    let mut out = BTreeMap::new();
    for (name, data) in files {
        let Some(id) = name.strip_prefix("sounds/").and_then(|f| f.strip_suffix(".wav")).and_then(|s| s.parse().ok()) else {
            continue;
        };
        if data.len() < 44 || &data[..4] != b"RIFF" {
            continue;
        }
        let rate = u32::from_le_bytes([data[24], data[25], data[26], data[27]]);
        let len = u32::from_le_bytes([data[40], data[41], data[42], data[43]]) as usize;
        let samples = data[44..(44 + len).min(data.len())].to_vec();
        out.insert(id, Sample { rate, samples });
    }
    out
}

struct Channel {
    stream: AudioStreamOwner,
    priority: i16,
}

impl Channel {
    fn busy(&self) -> bool {
        self.stream.queued_bytes().unwrap_or(0) > 0
    }
}

pub struct Audio {
    channels: Vec<Channel>,
    sounds: BTreeMap<i16, Sample>,
    /// Sound on (`-0xe1c`, the Sound menu command)
    pub on: bool,
}

impl Audio {
    /// Open two streams on the default output; without one the game is
    /// silent.
    pub fn open(sdl: &sdl3::Sdl, sounds: BTreeMap<i16, Sample>) -> Audio {
        sdl3::hint::set("SDL_AUDIO_DEVICE_SAMPLE_FRAMES", DEVICE_FRAMES);
        let open = || -> Result<Vec<Channel>> {
            let spec = AudioSpec { freq: Some(OUTPUT_RATE as i32), channels: Some(1), format: Some(AudioFormat::U8) };
            let audio = sdl.audio()?;
            let mut v = Vec::new();
            for _ in 0..2 {
                let stream = audio.default_playback_device().open_device_stream(Some(&spec))?;
                stream.resume()?;
                v.push(Channel { stream, priority: -1 });
            }
            Ok(v)
        };
        let channels = open().unwrap_or_else(|e| {
            eprintln!("no sound: {e}");
            Vec::new()
        });
        Audio { channels, sounds, on: true }
    }

    /// The priorities the channels play now, -1 for an idle one (the
    /// Sound Tool's `ChannelStatus`, what the game asks).
    pub fn status(&self) -> [i16; 2] {
        let mut s = [-1; 2];
        for (k, c) in self.channels.iter().enumerate() {
            if c.busy() {
                s[k] = c.priority;
            }
        }
        s
    }

    /// seg1:0x4a90 → seg1:0x286a: channel 1 if idle, else channel 2 if
    /// idle, else the channel with the lower priority (channel 2 when
    /// equal) if the new sound's priority is at least its.
    pub fn play(&mut self, id: i16, priority: i16) {
        if !self.on || self.channels.len() < 2 {
            return;
        }
        let Some(sound) = self.sounds.get(&id) else { return };
        if sound.samples.is_empty() {
            return;
        }
        let [a, b] = self.status();
        let k = if a == -1 {
            0
        } else if b == -1 {
            1
        } else if a < b {
            if priority < a {
                return;
            }
            0
        } else {
            if priority < b {
                return;
            }
            1
        };
        let repeat = (OUTPUT_RATE as f32 / sound.rate as f32).round().max(1.0) as usize;
        let samples: Vec<u8> =
            sound.samples.iter().flat_map(|&s| std::iter::repeat_n(s, repeat)).chain(std::iter::once(SILENCE)).collect();
        let c = &mut self.channels[k];
        c.priority = priority;
        let _ = c.stream.clear();
        let _ = c.stream.put_data(&samples);
        // without this the stream keeps the last samples for its resampler
        // and never becomes empty: the channel would look busy for ever
        let _ = c.stream.flush();
    }

    pub fn pause(&self) {
        for c in &self.channels {
            let _ = c.stream.pause();
        }
    }

    pub fn resume(&self) {
        for c in &self.channels {
            let _ = c.stream.resume();
        }
    }
}
