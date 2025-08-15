use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

struct Battery {
    percent: u8,
    exists: bool,
}
