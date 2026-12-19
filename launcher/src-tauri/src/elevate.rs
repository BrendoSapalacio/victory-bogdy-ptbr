// SPDX-License-Identifier: GPL-3.0-or-later
//! Runs a program as administrator (used to install Microsoft's VC++ runtime).

use std::path::Path;

/// Runs the program with those arguments as administrator (Windows asks the player), hidden,
/// and waits: `Err("cancelled")` when the player says no.
#[cfg(not(launcher_windows))]
pub fn run_elevated(_exe: &Path, _args: &str) -> Result<(), String> {
    Err("administrator rights are a Windows feature: not used on Linux".into())
}

#[cfg(launcher_windows)]
pub fn run_elevated(exe: &Path, args: &str) -> Result<(), String> {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SEE_MASK_NO_CONSOLE, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    let (verb, file, params) = (HSTRING::from("runas"), HSTRING::from(exe.as_os_str()), HSTRING::from(args));
    let dir = HSTRING::from(exe.parent().map(Path::as_os_str).unwrap_or_default());
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NO_CONSOLE,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        lpDirectory: PCWSTR(dir.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: the structure and the strings it points at live through the call; the process
    // handle it returns is ours, waited on and closed here.
    unsafe {
        if let Err(e) = ShellExecuteExW(&mut info) {
            return Err(if e.code() == ERROR_CANCELLED.to_hresult() { "cancelled".into() } else { e.message() });
        }
        if info.hProcess.is_invalid() {
            return Err("the program did not start".into());
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 1u32;
        let got = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        got.map_err(|e| e.message())?;
        if code == 0 {
            Ok(())
        } else {
            Err(format!("the program ended with code {code}"))
        }
    }
}
