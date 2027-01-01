//! Subtle synthesized start/stop/error acoustic feedback cues using CPAL output.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// Acoustic cue event type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CueKind {
    Start,
    Stop,
    Error,
}

/// Plays a short, gentle synthesized tone asynchronously without blocking the caller.
pub fn play_cue_async(kind: CueKind) {
    std::thread::Builder::new()
        .name("tv-audio-cue".into())
        .spawn(move || {
            let _ = play_cue_blocking(kind);
        })
        .ok();
}

fn play_cue_blocking(kind: CueKind) -> Result<(), ()> {
    let host = cpal::default_host();
    let device = host.default_output_device().ok_or(())?;
    let cfg = device.default_output_config().map_err(|_| ())?;
    let rate = cfg.sample_rate().0 as f32;
    let channels = cfg.channels() as usize;
    let total_frames = ((rate * 0.085) as usize).max(1);
    let idx = AtomicUsize::new(0);

    let (f0, f1) = match kind {
        CueKind::Start => (587.33f32, 783.99f32), // D5 -> G5 soft chime
        CueKind::Stop => (659.25f32, 493.88f32),  // E5 -> B4 soft fall
        CueKind::Error => (330.0f32, 246.94f32),
    };

    let stream = device
        .build_output_stream(
            &cfg.into(),
            move |data: &mut [f32], _| {
                for frame in data.chunks_mut(channels.max(1)) {
                    let cur = idx.fetch_add(1, Ordering::Relaxed);
                    let sample = if cur < total_frames {
                        let t = cur as f32 / rate;
                        let prog = cur as f32 / total_frames as f32;
                        let freq = f0 + (f1 - f0) * prog;
                        let env = (prog * std::f32::consts::PI).sin();
                        (t * freq * 2.0 * std::f32::consts::PI).sin() * env * 0.08
                    } else {
                        0.0
                    };
                    for ch in frame {
                        *ch = sample;
                    }
                }
            },
            |_| {},
            None,
        )
        .map_err(|_| ())?;

    stream.play().map_err(|_| ())?;
    std::thread::sleep(Duration::from_millis(110));
    Ok(())
}
