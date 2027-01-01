//! Pure-Rust local audio file decoding via Symphonia (WAV, MP3, FLAC, OGG, M4A/AAC).
//! No external FFmpeg binary or Python runtime is required.

use crate::resample::resample_mono_batch;
use std::fs::File;
use std::path::Path;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CODEC_TYPE_NULL, DecoderOptions};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use tiny_voices_core::{CoreError, Result};

/// Decoded 16 kHz mono audio payload ready for `tinyasr::Transcription` and `tinylid`.
#[derive(Debug, Clone)]
pub struct DecodedAudio {
    pub samples_16khz: Vec<f32>,
    pub source_sample_rate: u32,
    pub source_channels: usize,
    pub duration_ms: u64,
}

/// Decodes a local audio file into mono 16 kHz `f32` samples in `[-1.0, 1.0]`.
pub fn decode_audio_file(path: &Path) -> Result<DecodedAudio> {
    let file = File::open(path).map_err(|e| {
        CoreError::AudioDevice(format!(
            "unable to open audio file '{}': {e}",
            path.display()
        ))
    })?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| CoreError::AudioDevice(format!("unsupported or corrupt audio file: {e}")))?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| CoreError::AudioDevice("no decodable audio track found".into()))?;

    let track_id = track.id;
    let source_sample_rate = track.codec_params.sample_rate.unwrap_or(16_000);
    let source_channels = track.codec_params.channels.map_or(1, |c| c.count()).max(1);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| CoreError::AudioDevice(format!("unsupported audio codec: {e}")))?;

    let mut mono_raw = Vec::<f32>::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(ref e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(SymphoniaError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(e) => {
                return Err(CoreError::AudioDevice(format!("audio read error: {e}")));
            }
        };

        if packet.track_id() != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(decoded) => {
                let spec = *decoded.spec();
                let ch_count = spec.channels.count().max(1);
                let buf = sample_buf.get_or_insert_with(|| {
                    SampleBuffer::<f32>::new(decoded.capacity() as u64, spec)
                });
                if buf.capacity() < decoded.frames() * ch_count {
                    *buf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
                }
                buf.copy_interleaved_ref(decoded);
                let interleaved = buf.samples();
                if ch_count == 1 {
                    mono_raw.extend(interleaved.iter().map(|&s| s.clamp(-1.0, 1.0)));
                } else {
                    let inv = 1.0 / ch_count as f32;
                    for frame in interleaved.chunks_exact(ch_count) {
                        let avg = frame.iter().sum::<f32>() * inv;
                        mono_raw.push(avg.clamp(-1.0, 1.0));
                    }
                }
            }
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(SymphoniaError::IoError(_)) => break,
            Err(e) => {
                return Err(CoreError::AudioDevice(format!("audio decode failure: {e}")));
            }
        }
    }

    let samples_16khz = resample_mono_batch(&mono_raw, source_sample_rate)?;
    let duration_ms = ((samples_16khz.len() as u64) * 1000) / 16_000;

    Ok(DecodedAudio {
        samples_16khz,
        source_sample_rate,
        source_channels,
        duration_ms,
    })
}

/// Computes audio duration in milliseconds without keeping the decoded buffer.
pub fn read_audio_duration_ms(path: &Path) -> Result<u64> {
    Ok(decode_audio_file(path)?.duration_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_and_resamples_generated_wav() {
        let dir = std::env::temp_dir();
        let wav_path = dir.join("tv_audio_engine_test.wav");
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 44_100,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&wav_path, spec).unwrap();
        for i in 0..44_100 {
            let s = ((i as f32 * 440.0 * 2.0 * std::f32::consts::PI / 44_100.0).sin() * 10_000.0)
                as i16;
            writer.write_sample(s).unwrap();
            writer.write_sample(s).unwrap();
        }
        writer.finalize().unwrap();

        let decoded = decode_audio_file(&wav_path).unwrap();
        let _ = std::fs::remove_file(&wav_path);
        assert_eq!(decoded.source_sample_rate, 44_100);
        assert_eq!(decoded.source_channels, 2);
        assert!((decoded.duration_ms as i64 - 1000).abs() < 60);
    }
}
