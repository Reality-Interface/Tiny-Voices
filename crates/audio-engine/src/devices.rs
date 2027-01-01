//! Native input audio device discovery and selection via CPAL (WASAPI on Windows, CoreAudio on macOS).

use cpal::traits::{DeviceTrait, HostTrait};
use tiny_voices_core::{AudioDeviceInfo, CoreError, Result};

/// Enumerates all available microphone/line-in capture devices on the host.
pub fn list_input_devices() -> Result<Vec<AudioDeviceInfo>> {
    let host = cpal::default_host();
    let default_name = host.default_input_device().and_then(|d| d.name().ok());

    let devices = host
        .input_devices()
        .map_err(|e| CoreError::AudioDevice(format!("failed to list input devices: {e}")))?;

    let mut out = Vec::new();
    for (idx, dev) in devices.enumerate() {
        let name = dev
            .name()
            .unwrap_or_else(|_| format!("Microphone {}", idx + 1));
        let cfg = dev.default_input_config().ok();
        let is_default = default_name.as_deref() == Some(name.as_str());
        out.push(AudioDeviceInfo {
            id: name.clone(),
            name,
            is_default,
            sample_rate: cfg.as_ref().map_or(16_000, |c| c.sample_rate().0),
            channels: cfg.as_ref().map_or(1, |c| c.channels()),
        });
    }

    // Sort default device first for immediate UI clarity.
    out.sort_by(|a, b| b.is_default.cmp(&a.is_default).then(a.name.cmp(&b.name)));
    Ok(out)
}

/// Resolves the requested CPAL input device by ID/name, or falls back to the system default microphone.
pub fn find_input_device(device_id: Option<&str>) -> Result<cpal::Device> {
    let host = cpal::default_host();
    if let Some(target) = device_id.map(str::trim).filter(|s| !s.is_empty()) {
        if let Ok(mut devices) = host.input_devices()
            && let Some(found) = devices.find(|d| d.name().ok().as_deref() == Some(target))
        {
            return Ok(found);
        }
        return Err(CoreError::AudioDevice(format!(
            "selected microphone '{target}' is not connected"
        )));
    }

    host.default_input_device()
        .ok_or_else(|| CoreError::AudioDevice("no default system microphone found".to_string()))
}
