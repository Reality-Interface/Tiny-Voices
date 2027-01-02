//! Windows 10, Windows 11, and future Windows native integration.
//!
//! Uses documented Win32/WASAPI/UI Automation APIs (`SendInput` UTF-16 Unicode events,
//! UIPI elevation inspection, `IUIAutomation` `IsPassword`, `WS_EX_NOACTIVATE`) without
//! ever requesting elevation or bypassing OS security boundaries.

use crate::clipboard::{copy_text, paste_with_conditional_restore};
use crate::{InsertionOutcome, PlatformBackend};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::Path;
use std::thread;
use std::time::Duration;
use tiny_voices_core::{CoreError, ForegroundContext, PermissionStatus, Result};
use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM, MAX_PATH, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, SendInput,
    VIRTUAL_KEY, VK_CONTROL, VK_V, VK_Z,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetCursorPos, GetForegroundWindow, GetWindowLongW, GetWindowTextW,
    GetWindowThreadProcessId, IsWindowVisible, SetForegroundWindow, SetWindowLongW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};
use windows::core::w;

/// Native Windows 10/11+ integration backend.
pub struct WindowsPlatform;

impl PlatformBackend for WindowsPlatform {
    fn permission_status(&self) -> PermissionStatus {
        let mic = query_windows_mic_privacy();
        PermissionStatus {
            microphone: mic,
            accessibility: "not_required".into(),
            platform: "windows".into(),
            arch: std::env::consts::ARCH.into(),
            os_version: read_windows_version(),
        }
    }

    fn active_foreground(&self) -> Result<ForegroundContext> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() {
                return Ok(ForegroundContext {
                    app_identifier: String::new(),
                    app_name: "Unknown".into(),
                    window_title: String::new(),
                    process_id: 0,
                    is_elevated: false,
                    is_protected_field: false,
                });
            }

            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let window_title = read_window_title(hwnd);
            let exe_path = read_process_exe(pid);
            let app_identifier = Path::new(&exe_path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown.exe")
                .to_string();
            let app_name = app_identifier
                .strip_suffix(".exe")
                .or_else(|| app_identifier.strip_suffix(".EXE"))
                .unwrap_or(&app_identifier)
                .to_string();

            let target_elevated = is_process_elevated(pid);
            let self_elevated = is_current_process_elevated();
            let blocked_by_uipi = target_elevated && !self_elevated;
            let is_protected = check_focused_password_uia();

            Ok(ForegroundContext {
                app_identifier,
                app_name,
                window_title,
                process_id: pid,
                is_elevated: blocked_by_uipi,
                is_protected_field: is_protected,
            })
        }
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
                "Protected password field detected; automatic insertion blocked".into(),
            ));
        }

        if current.is_elevated {
            copy_text(text)?;
            return Ok(InsertionOutcome::BlockedProtectedOrElevated(format!(
                "{} is running elevated (Administrator); copied transcript to clipboard cleanly without bypassing UIPI",
                current.app_name
            )));
        }

        // Prefer Unicode `SendInput` for short/medium single-line dictation; use clipboard paste for
        // long multi-line blocks so editors don't reorder rapid virtual keystrokes.
        if text.chars().count() <= 160 && !text.contains('\n') {
            send_unicode_text(text)?;
            Ok(InsertionOutcome::InsertedViaKeystrokes)
        } else {
            paste_with_conditional_restore(text, preserve_clipboard, send_ctrl_v)?;
            Ok(InsertionOutcome::InsertedViaClipboardPaste)
        }
    }

    fn undo_last_insertion(&self) -> Result<()> {
        send_ctrl_combo(VK_Z)
    }

    unsafe fn configure_overlay_window(&self, raw_handle: isize) -> Result<()> {
        unsafe { self.set_overlay_focusable(raw_handle, false) }
    }

    unsafe fn set_overlay_focusable(&self, raw_handle: isize, focusable: bool) -> Result<()> {
        let hwnd = HWND(raw_handle as *mut _);
        if hwnd.0.is_null() {
            return Err(CoreError::Platform("null HWND for overlay window".into()));
        }
        unsafe {
            let ex = GetWindowLongW(hwnd, GWL_EXSTYLE);
            let keep = (WS_EX_TOOLWINDOW | WS_EX_TOPMOST).0 as i32;
            let no_act = WS_EX_NOACTIVATE.0 as i32;
            let next = if focusable {
                (ex | keep) & !no_act
            } else {
                ex | keep | no_act
            };
            if next != ex {
                SetWindowLongW(hwnd, GWL_EXSTYLE, next);
            }
            if focusable {
                let _ = SetForegroundWindow(hwnd);
            }
        }
        Ok(())
    }

    fn focus_target_process(&self, target: &ForegroundContext) -> Result<()> {
        if target.process_id == 0 {
            return Ok(());
        }
        struct SearchState {
            pid: u32,
            found: isize,
        }
        unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let st = unsafe { &mut *(lparam.0 as *mut SearchState) };
            unsafe {
                if !IsWindowVisible(hwnd).as_bool() {
                    return BOOL(1);
                }
                let mut win_pid = 0u32;
                GetWindowThreadProcessId(hwnd, Some(&mut win_pid));
                if win_pid == st.pid {
                    st.found = hwnd.0 as isize;
                    return BOOL(0);
                }
            }
            BOOL(1)
        }
        let mut st = SearchState {
            pid: target.process_id,
            found: 0,
        };
        unsafe {
            let _ = EnumWindows(
                Some(enum_proc),
                LPARAM((&mut st as *mut SearchState) as isize),
            );
            if st.found != 0 {
                let _ = SetForegroundWindow(HWND(st.found as *mut _));
            }
        }
        Ok(())
    }

    fn default_overlay_position(&self, width: i32, height: i32) -> (i32, i32) {
        unsafe {
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                rcMonitor: RECT::default(),
                rcWork: RECT::default(),
                dwFlags: 0,
            };
            if GetMonitorInfoW(hmon, &mut info).as_bool() {
                let work = info.rcWork;
                let x = work.left + ((work.right - work.left) - width) / 2;
                let y = work.bottom - height - 18;
                return (x, y);
            }
        }
        (400, 600)
    }
}

fn read_window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

fn read_process_exe(pid: u32) -> String {
    if pid == 0 {
        return String::new();
    }
    unsafe {
        let Ok(proc_h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; MAX_PATH as usize];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            proc_h,
            windows::Win32::System::Threading::PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut size,
        )
        .is_ok();
        let _ = CloseHandle(proc_h);
        if ok {
            OsString::from_wide(&buf[..size as usize])
                .to_string_lossy()
                .into_owned()
        } else {
            String::new()
        }
    }
}

fn is_process_elevated(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    unsafe {
        let Ok(proc_h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            // If OpenProcess fails with access denied on an elevated/protected process, treat as elevated.
            return true;
        };
        let mut token = Default::default();
        let mut elevated = false;
        if OpenProcessToken(proc_h, TOKEN_QUERY, &mut token).is_ok() {
            let mut info = TOKEN_ELEVATION::default();
            let mut ret_len = 0u32;
            if GetTokenInformation(
                token,
                TokenElevation,
                Some((&mut info as *mut TOKEN_ELEVATION).cast()),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            )
            .is_ok()
            {
                elevated = info.TokenIsElevated != 0;
            }
            let _ = CloseHandle(token);
        }
        let _ = CloseHandle(proc_h);
        elevated
    }
}

fn is_current_process_elevated() -> bool {
    unsafe {
        let mut token = Default::default();
        let mut elevated = false;
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_ok() {
            let mut info = TOKEN_ELEVATION::default();
            let mut ret_len = 0u32;
            if GetTokenInformation(
                token,
                TokenElevation,
                Some((&mut info as *mut TOKEN_ELEVATION).cast()),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            )
            .is_ok()
            {
                elevated = info.TokenIsElevated != 0;
            }
            let _ = CloseHandle(token);
        }
        elevated
    }
}

struct ComApartmentGuard(bool);

impl Drop for ComApartmentGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

fn check_focused_password_uia() -> bool {
    unsafe {
        let should_uninit = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let _guard = ComApartmentGuard(should_uninit);
        let Ok(uia) =
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        else {
            return false;
        };
        let Ok(focused) = uia.GetFocusedElement() else {
            return false;
        };
        focused
            .CurrentIsPassword()
            .map(|b| b.as_bool())
            .unwrap_or(false)
    }
}

fn send_unicode_text(text: &str) -> Result<()> {
    let mut events: Vec<INPUT> = Vec::with_capacity(text.len() * 2);
    let mut buf = [0u16; 2];

    for ch in text.chars() {
        for &mut unit in ch.encode_utf16(&mut buf) {
            events.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
            events.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
        }
    }

    if events.is_empty() {
        return Ok(());
    }
    for chunk in events.chunks(64) {
        let sent = unsafe { SendInput(chunk, std::mem::size_of::<INPUT>() as i32) };
        if sent == 0 {
            return Err(CoreError::Platform(
                "Win32 SendInput failed (blocked by UIPI or secure desktop)".into(),
            ));
        }
        thread::sleep(Duration::from_millis(2));
    }
    Ok(())
}

fn send_ctrl_v() -> Result<()> {
    send_ctrl_combo(VK_V)
}

fn send_ctrl_combo(key: VIRTUAL_KEY) -> Result<()> {
    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_CONTROL,
                    wScan: 0,
                    dwFlags: Default::default(),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    wScan: 0,
                    dwFlags: Default::default(),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_CONTROL,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    ];
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent == 0 {
        return Err(CoreError::Platform(
            "Win32 SendInput shortcut failed".into(),
        ));
    }
    Ok(())
}

fn read_reg_string(
    hive: HKEY,
    subkey: windows::core::PCWSTR,
    value: windows::core::PCWSTR,
) -> Option<String> {
    let mut buf = [0u16; 64];
    let mut size = (buf.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            hive,
            subkey,
            value,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if status.is_ok() && size >= 2 {
        let len = (size as usize / 2).saturating_sub(1);
        return Some(String::from_utf16_lossy(&buf[..len]));
    }
    None
}

fn query_windows_mic_privacy() -> String {
    let checks = [
        (
            HKEY_LOCAL_MACHINE,
            w!(
                "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\microphone"
            ),
        ),
        (
            HKEY_CURRENT_USER,
            w!(
                "Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\microphone"
            ),
        ),
        (
            HKEY_CURRENT_USER,
            w!(
                "Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\microphone\\NonPackaged"
            ),
        ),
    ];
    for (hive, subkey) in checks {
        if let Some(val) = read_reg_string(hive, subkey, w!("Value"))
            && val.eq_ignore_ascii_case("Deny")
        {
            return "denied".into();
        }
    }
    "granted".into()
}

fn read_windows_version() -> String {
    let mut buf = [0u16; 64];
    let mut size = (buf.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if status.is_ok() && size >= 2 {
        let len = (size as usize / 2).saturating_sub(1);
        let build_str = String::from_utf16_lossy(&buf[..len]);
        if let Ok(build_num) = build_str.trim().parse::<u32>() {
            let family = if build_num >= 22000 {
                "Windows 11+"
            } else {
                "Windows 10"
            };
            return format!("{family} (Build {build_num})");
        }
    }
    "Windows 10/11+".into()
}
