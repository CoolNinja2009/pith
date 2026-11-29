use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    IDYES, MB_DEFBUTTON2, MB_ICONWARNING, MB_YESNO, MessageBoxW,
};
use windows::core::PCWSTR;

pub fn confirm_warning(owner: Option<HWND>, title: PCWSTR, text: PCWSTR) -> bool {
    let answer = unsafe {
        MessageBoxW(
            owner,
            text,
            title,
            MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
        )
    };
    answer == IDYES
}
