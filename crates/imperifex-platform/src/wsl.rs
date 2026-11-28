//! Whether WSL has a Linux to run: Windows keeps each distribution in a key of
//! its own in the user's registry. `wsl.exe` alone says nothing: Windows brings
//! it also where WSL is not installed. It only reads.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryInfoKeyW, HKEY, HKEY_CURRENT_USER, KEY_READ,
};

const DISTRIBUTIONS: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Lxss");

/// A key open to be read, closed when dropped.
struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: only a key that was opened is ever held, and it is closed once.
        let _ = unsafe { RegCloseKey(self.0) };
    }
}

/// How many keys the key of the user at `path` holds; none if it is not there.
fn keys_under(path: PCWSTR) -> Result<u32, String> {
    let mut opened = HKEY::default();
    // SAFETY: a constant path, and the key is written to a local.
    let result = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, path, None, KEY_READ, &mut opened) };
    if result == ERROR_FILE_NOT_FOUND {
        return Ok(0);
    }
    if result != ERROR_SUCCESS {
        return Err(format!("RegOpenKeyExW: error {}", result.0));
    }
    let key = Key(opened);
    let mut count = 0u32;
    // SAFETY: the key is open, only the number of keys is asked for, and it is
    // written to a local that lives through the call.
    let result = unsafe {
        RegQueryInfoKeyW(
            key.0,
            None,
            None,
            None,
            Some(&mut count),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        )
    };
    result.ok().map_err(|e| format!("RegQueryInfoKeyW: {e}"))?;
    Ok(count)
}

pub fn has_distribution() -> Result<bool, String> {
    keys_under(DISTRIBUTIONS).map(|count| count > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_under_one_are_counted_and_one_that_is_not_there_has_none() {
        // Every user has this one, with others inside.
        assert!(keys_under(w!(r"Software\Microsoft")).expect("read") > 0);
        let nowhere = w!(r"Software\Imperifex-test-no-such-key");
        assert_eq!(keys_under(nowhere), Ok(0));
        assert!(has_distribution().is_ok());
    }
}
