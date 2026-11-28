//! Opening a web address with the program Windows has for it, the browser.

use imperifex_domain::links::is_web;
use imperifex_domain::ports::LinkOpener;
use windows::core::{w, PCWSTR};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub struct WindowsLinks;

/// Above this, `ShellExecuteW` did what it was asked.
const DONE: usize = 32;

impl LinkOpener for WindowsLinks {
    fn open(&self, address: &str) -> Result<(), String> {
        // Asked again here: this is the call that could run something.
        if !is_web(address) {
            return Err("not a web address".into());
        }
        let wide: Vec<u16> = address.encode_utf16().chain([0]).collect();
        // SAFETY: both texts end in zero and live through the call, which takes
        // no other pointer.
        let result = unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                PCWSTR(wide.as_ptr()),
                None,
                None,
                SW_SHOWNORMAL,
            )
        };
        let code = result.0 as usize;
        if code > DONE {
            Ok(())
        } else {
            Err(format!("ShellExecuteW: {code}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_a_web_address_never_reaches_windows() {
        for no in ["calc.exe", "file:///C:/Windows/System32/calc.exe", ""] {
            assert!(WindowsLinks.open(no).is_err(), "{no}");
        }
    }
}
