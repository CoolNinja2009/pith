use pith_core::Rect;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows::core::BOOL;

pub fn rect_of(raw: RECT) -> Rect {
    Rect {
        x: raw.left,
        y: raw.top,
        width: raw.right - raw.left,
        height: raw.bottom - raw.top,
    }
}

unsafe extern "system" fn collect_work_area(
    monitor: HMONITOR,
    _: HDC,
    _: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        unsafe { &mut *(data.0 as *mut Vec<Rect>) }.push(rect_of(info.rcWork));
    }
    BOOL(1)
}

pub fn work_areas() -> Vec<Rect> {
    let mut areas: Vec<Rect> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect_work_area),
            LPARAM(&mut areas as *mut Vec<Rect> as isize),
        );
    }
    areas
}
