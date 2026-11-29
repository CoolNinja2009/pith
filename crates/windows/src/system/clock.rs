use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::GetLocalTime;

pub fn local_time() -> SYSTEMTIME {
    unsafe { GetLocalTime() }
}
