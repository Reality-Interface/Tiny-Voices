//! macOS Apple Silicon & Intel native integration (CoreGraphics, Accessibility, AppKit, NSPasteboard).

#![allow(unexpected_cfgs)] // `objc` 0.2 `msg_send!`/`class!` macros emit `cfg(feature = "cargo-clippy")`.

use crate::clipboard::{copy_text, paste_with_conditional_restore};
use crate::{InsertionOutcome, PlatformBackend};
use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::display::CGDisplay;
use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation, CGKeyCode};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use objc::rc::autoreleasepool;
use objc::runtime::{Class, NO, Object};
use objc::{class, msg_send, sel, sel_impl};
use std::ffi::{CStr, c_void};
use tiny_voices_core::{CoreError, ForegroundContext, PermissionStatus, Result};

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXUIElementCreateSystemWide() -> *mut c_void;
    fn AXUIElementCopyAttributeValue(
        element: *mut c_void,
        attribute: CFStringRef,
        value: *mut CFTypeRef,
    ) -> i32;
}

#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {
    static AVMediaTypeAudio: *mut Object;
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn IsSecureEventInputEnabled() -> bool;
}

/// Native macOS integration backend supporting both `aarch64-apple-darwin` and `x86_64-apple-darwin`.
pub struct MacOsPlatform;

impl PlatformBackend for MacOsPlatform {
    fn permission_status(&self) -> PermissionStatus {
        autoreleasepool(|| {
            let ax_ok = unsafe { AXIsProcessTrusted() };
            PermissionStatus {
                microphone: query_macos_mic_permission(),
                accessibility: if ax_ok { "granted" } else { "denied" }.into(),
                platform: "macos".into(),
                arch: std::env::consts::ARCH.into(),
                os_version: read_macos_version(),
            }
        })
    }

    fn active_foreground(&self) -> Result<ForegroundContext> {
        autoreleasepool(|| unsafe {
            let ws: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
            let app: *mut Object = msg_send![ws, frontmostApplication];
            if app.is_null() {
                return Ok(ForegroundContext {
                    app_identifier: String::new(),
                    app_name: "Unknown".into(),
                    window_title: String::new(),
                    process_id: 0,
                    is_elevated: false,
                    is_protected_field: IsSecureEventInputEnabled(),
                });
            }

            let pid: i32 = msg_send![app, processIdentifier];
            let bundle_obj: *mut Object = msg_send![app, bundleIdentifier];
            let name_obj: *mut Object = msg_send![app, localizedName];
            let app_identifier = nsstring_to_rust(bundle_obj);
            let app_name = nsstring_to_rust(name_obj);
            let protected = IsSecureEventInputEnabled() || is_ax_secure_text_field();

            Ok(ForegroundContext {
                app_identifier,
                app_name,
                window_title: String::new(),
                process_id: pid.max(0) as u32,
                is_elevated: false,
                is_protected_field: protected,
            })
        })
    }

    fn insert_text(
        &self,
        text: &str,
        expected_target: Option<&ForegroundContext>,
        preserve_clipboard: bool,
        copy_only: bool,
    ) -> Result<InsertionOutcome> {
        if copy_only {
            copy_text(text)?;
            return Ok(InsertionOutcome::CopiedOnly);
        }

        if unsafe { !AXIsProcessTrusted() } {
            copy_text(text)?;
            return Ok(InsertionOutcome::MissingAccessibilityPermission);
        }

        let current = self.active_foreground()?;
        if let Some(expected) = expected_target
            && expected.process_id != 0
            && current.process_id != expected.process_id
        {
            copy_text(text)?;
            return Ok(InsertionOutcome::DivertedFocusChanged(format!(
                "Focus changed from {} to {}; transcript kept for manual copy",
                expected.app_name, current.app_name
            )));
        }

        if current.is_protected_field {
            return Ok(InsertionOutcome::BlockedProtectedOrElevated(
                "macOS Secure Input or password field active; insertion blocked".into(),
            ));
        }

        if text.chars().count() <= 160 && !text.contains('\n') {
            post_unicode_string(text)?;
            Ok(InsertionOutcome::InsertedViaKeystrokes)
        } else {
            paste_with_conditional_restore(text, preserve_clipboard, send_cmd_v)?;
            Ok(InsertionOutcome::InsertedViaClipboardPaste)
        }
    }

    fn undo_last_insertion(&self) -> Result<()> {
        send_cmd_key(6) // ANSI 'Z' keycode = 6
    }

    unsafe fn configure_overlay_window(&self, raw_handle: isize) -> Result<()> {
        let ns_window = raw_handle as *mut Object;
        if ns_window.is_null() {
            return Err(CoreError::Platform("null NSWindow pointer".into()));
        }
        unsafe {
            // Keep overlay floating cleanly across Spaces/fullscreen without stealing app activation.
            let _: () = msg_send![ns_window, setLevel: 25isize];
            let _: () = msg_send![ns_window, setHidesOnDeactivate: NO];
            let _: () = msg_send![ns_window, setCanHide: NO];
            let _: () = msg_send![ns_window, setCollectionBehavior: (1usize << 0) | (1usize << 8)];
        }
        Ok(())
    }

    unsafe fn set_overlay_focusable(&self, raw_handle: isize, focusable: bool) -> Result<()> {
        autoreleasepool(|| {
            let ns_window = raw_handle as *mut Object;
            if ns_window.is_null() {
                return Err(CoreError::Platform("null NSWindow pointer".into()));
            }
            unsafe {
                let _: () = msg_send![ns_window, setLevel: 25isize];
                if focusable {
                    let _: () =
                        msg_send![ns_window, makeKeyAndOrderFront: std::ptr::null_mut::<Object>()];
                }
            }
            Ok(())
        })
    }

    fn focus_target_process(&self, target: &ForegroundContext) -> Result<()> {
        if target.process_id == 0 {
            return Ok(());
        }
        autoreleasepool(|| unsafe {
            let Some(cls) = Class::get("NSRunningApplication") else {
                return Ok(());
            };
            let app: *mut Object =
                msg_send![cls, runningApplicationWithProcessIdentifier: target.process_id as i32];
            if !app.is_null() {
                // NSApplicationActivateIgnoringOtherApps = 1 << 1
                let _: bool = msg_send![app, activateWithOptions: 2usize];
            }
            Ok(())
        })
    }

    fn default_overlay_position(&self, width: i32, height: i32) -> (i32, i32) {
        let bounds = CGDisplay::main().bounds();
        let screen_w = (bounds.size.width as i32).max(width);
        let screen_h = (bounds.size.height as i32).max(height + 96);
        let x = (bounds.origin.x as i32) + (screen_w - width) / 2;
        let y = (bounds.origin.y as i32) + screen_h - height - 76;
        (x, y)
    }
}

unsafe fn nsstring_to_rust(ns_str: *mut Object) -> String {
    if ns_str.is_null() {
        return String::new();
    }
    let ptr: *const std::os::raw::c_char = unsafe { msg_send![ns_str, UTF8String] };
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
}

fn query_macos_mic_permission() -> String {
    unsafe {
        let Some(cls) = Class::get("AVCaptureDevice") else {
            return "prompt".into();
        };
        let status: isize = msg_send![cls, authorizationStatusForMediaType: AVMediaTypeAudio];
        match status {
            0 => "prompt".into(),
            1 | 2 => "denied".into(),
            3 => "granted".into(),
            _ => "prompt".into(),
        }
    }
}

fn read_macos_version() -> String {
    unsafe {
        let Some(cls) = Class::get("NSProcessInfo") else {
            return "macOS 13+".into();
        };
        let info: *mut Object = msg_send![cls, processInfo];
        if info.is_null() {
            return "macOS 13+".into();
        }
        let ver_obj: *mut Object = msg_send![info, operatingSystemVersionString];
        let raw = nsstring_to_rust(ver_obj);
        if raw.trim().is_empty() {
            "macOS 13+".into()
        } else {
            format!("macOS {raw}")
        }
    }
}

unsafe fn is_ax_secure_text_field() -> bool {
    let sys = unsafe { AXUIElementCreateSystemWide() };
    if sys.is_null() {
        return false;
    }
    let focused_attr = CFString::new("AXFocusedUIElement");
    let mut focused_ref: CFTypeRef = std::ptr::null();
    let err = unsafe {
        AXUIElementCopyAttributeValue(sys, focused_attr.as_concrete_TypeRef(), &mut focused_ref)
    };
    unsafe { CFRelease(sys as *const c_void) };
    if err != 0 || focused_ref.is_null() {
        return false;
    }
    let subrole_attr = CFString::new("AXSubrole");
    let mut subrole_ref: CFTypeRef = std::ptr::null();
    let err2 = unsafe {
        AXUIElementCopyAttributeValue(
            focused_ref as *mut c_void,
            subrole_attr.as_concrete_TypeRef(),
            &mut subrole_ref,
        )
    };
    unsafe { CFRelease(focused_ref) };
    if err2 != 0 || subrole_ref.is_null() {
        return false;
    }
    let cf_str = unsafe { CFString::wrap_under_create_rule(subrole_ref as CFStringRef) };
    cf_str == "AXSecureTextField"
}

fn post_unicode_string(text: &str) -> Result<()> {
    let src = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)
        .map_err(|_| CoreError::Platform("failed creating CGEventSource".into()))?;
    let utf16: Vec<u16> = text.encode_utf16().collect();
    for chunk in utf16.chunks(20) {
        let down = CGEvent::new_keyboard_event(src.clone(), 0, true)
            .map_err(|_| CoreError::Platform("failed creating CGEvent keydown".into()))?;
        down.set_string_from_utf16_unchecked(chunk);
        down.post(CGEventTapLocation::HID);

        let up = CGEvent::new_keyboard_event(src.clone(), 0, false)
            .map_err(|_| CoreError::Platform("failed creating CGEvent keyup".into()))?;
        up.post(CGEventTapLocation::HID);
    }
    Ok(())
}

fn send_cmd_v() -> Result<()> {
    send_cmd_key(9) // ANSI 'V' keycode = 9
}

fn send_cmd_key(keycode: CGKeyCode) -> Result<()> {
    let src = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)
        .map_err(|_| CoreError::Platform("failed creating CGEventSource".into()))?;
    let down = CGEvent::new_keyboard_event(src.clone(), keycode, true)
        .map_err(|_| CoreError::Platform("failed creating Cmd keydown".into()))?;
    down.set_flags(CGEventFlags::CGEventFlagCommand);
    down.post(CGEventTapLocation::HID);

    let up = CGEvent::new_keyboard_event(src, keycode, false)
        .map_err(|_| CoreError::Platform("failed creating Cmd keyup".into()))?;
    up.set_flags(CGEventFlags::CGEventFlagCommand);
    up.post(CGEventTapLocation::HID);
    Ok(())
}
