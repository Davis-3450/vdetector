use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

// Battery detection
// https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-system_power_status

#[derive(Debug)]
pub struct Battery {
    pub percent: u8,  // kinda useless, nice to have
    pub exists: bool, //
}

pub fn check_battery() -> Battery {
    let mut power_status = SYSTEM_POWER_STATUS::default();
    let result = unsafe { GetSystemPowerStatus(&mut power_status) };
    if result.is_err() {
        return Battery {
            percent: 0,
            exists: false,
        };
    }
    // high chance of not having a battery
    if power_status.BatteryLifePercent == 255
        || power_status.BatteryLifePercent == 128
        || power_status.BatteryFlag == 128
        || power_status.BatteryFlag == 255
    {
        return Battery {
            percent: 0,
            exists: false,
        };
    } else {
        return Battery {
            percent: power_status.BatteryLifePercent,
            exists: true,
        };
    };
}
