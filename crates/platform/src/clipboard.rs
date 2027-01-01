//! Race-safe clipboard copy and conditional restoration helpers.

use arboard::Clipboard;
use std::thread;
use std::time::Duration;
use tiny_voices_core::{CoreError, Result};

/// Copies text directly to the system clipboard.
pub fn copy_text(text: &str) -> Result<()> {
    let mut cb = Clipboard::new()
        .map_err(|e| CoreError::Platform(format!("failed opening clipboard: {e}")))?;
    cb.set_text(text.to_string())
        .map_err(|e| CoreError::Platform(format!("failed writing clipboard: {e}")))
}

/// Executes a paste callback after placing `text` on the clipboard, optionally restoring
/// the user's prior text clipboard entry only if no newer clipboard change happened meanwhile.
pub fn paste_with_conditional_restore<F>(
    text: &str,
    preserve_clipboard: bool,
    trigger_paste: F,
) -> Result<()>
where
    F: FnOnce() -> Result<()>,
{
    let mut cb = Clipboard::new()
        .map_err(|e| CoreError::Platform(format!("failed opening clipboard: {e}")))?;
    let previous = if preserve_clipboard {
        cb.get_text().ok()
    } else {
        None
    };

    cb.set_text(text.to_string())
        .map_err(|e| CoreError::Platform(format!("failed setting paste clipboard: {e}")))?;
    drop(cb);

    trigger_paste()?;

    if let Some(prev_text) = previous {
        let inserted_copy = text.to_string();
        thread::Builder::new()
            .name("tv-clipboard-restore".into())
            .spawn(move || {
                thread::sleep(Duration::from_millis(240));
                if let Ok(mut cb_check) = Clipboard::new() {
                    // Only restore if the clipboard still holds our temporary inserted text.
                    if cb_check.get_text().ok().as_deref() == Some(inserted_copy.as_str()) {
                        let _ = cb_check.set_text(prev_text);
                    }
                }
            })
            .ok();
    }

    Ok(())
}
