//! The processes running now, from a snapshot of Windows. It only reads.

use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

use imperifex_domain::ports::Processes;
use imperifex_domain::processes::Listed;
use windows::Win32::Foundation::{ERROR_NO_MORE_FILES, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};

pub struct WindowsProcesses;

fn name_of(units: &[u16]) -> String {
    let end = units.iter().position(|&unit| unit == 0);
    String::from_utf16_lossy(&units[..end.unwrap_or(units.len())])
}

impl Processes for WindowsProcesses {
    fn list(&self) -> Result<Vec<Listed>, String> {
        // SAFETY: no pointers; the handle goes to its owner.
        let handle = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }
            .map_err(|e| format!("CreateToolhelp32Snapshot: {e}"))?;
        // SAFETY: the call gave this handle to us, and nobody else closes it.
        let snapshot = unsafe { OwnedHandle::from_raw_handle(handle.0) };
        let handle = HANDLE(snapshot.as_raw_handle());
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = Vec::new();
        // SAFETY: the snapshot is alive and the entry says its size.
        let mut next = unsafe { Process32FirstW(handle, &mut entry) };
        while next.is_ok() {
            found.push(Listed {
                id: entry.th32ProcessID,
                parent: entry.th32ParentProcessID,
                name: name_of(&entry.szExeFile),
            });
            // SAFETY: the same snapshot and entry as above.
            next = unsafe { Process32NextW(handle, &mut entry) };
        }
        match next {
            Err(error) if error.code() != ERROR_NO_MORE_FILES.to_hresult() => {
                Err(format!("Process32NextW: {error}"))
            }
            _ => Ok(found),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_process_is_listed_with_its_name() {
        let own = std::process::id();
        let listed = WindowsProcesses.list().expect("a list");
        let found = listed.iter().find(|process| process.id == own);
        assert!(found.is_some_and(|process| !process.name.is_empty()));
    }
}
