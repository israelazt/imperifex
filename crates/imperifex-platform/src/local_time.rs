//! The time on the wall, from Windows.

use imperifex_domain::ports::LocalTime;
use windows::Win32::System::SystemInformation::GetLocalTime;

pub struct WindowsLocalTime;

impl LocalTime for WindowsLocalTime {
    fn now(&self) -> (u8, u8) {
        // SAFETY: it only gives the time.
        let time = unsafe { GetLocalTime() };
        let small = |value: u16| u8::try_from(value).unwrap_or(0);
        (small(time.wHour), small(time.wMinute))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_a_time_of_a_day() {
        let (hour, minute) = WindowsLocalTime.now();
        assert!(hour < 24 && minute < 60);
    }
}
