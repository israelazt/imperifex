//! Whether Windows wants things still, and the colours of its high contrast.

use std::ffi::c_void;

use imperifex_domain::theme::{Rgb, SystemColors};
use windows::core::BOOL;
use windows::Win32::Graphics::Gdi::{
    GetSysColor, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_HOTLIGHT,
    COLOR_WINDOW, COLOR_WINDOWTEXT, SYS_COLOR_INDEX,
};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST,
    SYSTEM_PARAMETERS_INFO_ACTION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

/// Asks Windows to write the setting `which` into `into`.
///
/// # Safety
/// `into` must be what `which` writes, and `size` what it asks to be told.
unsafe fn ask(
    which: SYSTEM_PARAMETERS_INFO_ACTION,
    size: u32,
    into: *mut c_void,
) -> Result<(), String> {
    let unchanged = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0);
    // SAFETY: what the caller promises; nothing is changed by asking.
    unsafe { SystemParametersInfoW(which, size, Some(into), unchanged) }
        .map_err(|e| format!("SystemParametersInfoW {}: {e}", which.0))
}

pub fn reduced_motion() -> Result<bool, String> {
    let mut animates = BOOL::default();
    let into: *mut BOOL = &mut animates;
    // SAFETY: this setting writes one `BOOL`, which `into` points to.
    unsafe { ask(SPI_GETCLIENTAREAANIMATION, 0, into.cast()) }?;
    Ok(!animates.as_bool())
}

pub fn high_contrast() -> Result<Option<SystemColors>, String> {
    let size = u32::try_from(size_of::<HIGHCONTRASTW>()).map_err(|e| e.to_string())?;
    let mut found = HIGHCONTRASTW {
        cbSize: size,
        ..HIGHCONTRASTW::default()
    };
    let into: *mut HIGHCONTRASTW = &mut found;
    // SAFETY: this setting writes a `HIGHCONTRASTW` that says its size.
    unsafe { ask(SPI_GETHIGHCONTRAST, size, into.cast()) }?;
    if !found.dwFlags.contains(HCF_HIGHCONTRASTON) {
        return Ok(None);
    }
    Ok(Some(SystemColors {
        window: colour(COLOR_WINDOW),
        window_text: colour(COLOR_WINDOWTEXT),
        highlight: colour(COLOR_HIGHLIGHT),
        highlight_text: colour(COLOR_HIGHLIGHTTEXT),
        gray_text: colour(COLOR_GRAYTEXT),
        link: colour(COLOR_HOTLIGHT),
    }))
}

fn colour(which: SYS_COLOR_INDEX) -> Rgb {
    // SAFETY: it only takes which colour.
    let value = unsafe { GetSysColor(which) };
    // Written as `0x00BBGGRR`.
    let [red, green, blue, _] = value.to_le_bytes();
    Rgb(red, green, blue)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_answers_both_questions() {
        assert!(reduced_motion().is_ok());
        assert!(high_contrast().is_ok());
    }
}
