use pith_core::{Look, PAUSED_GREY, Rgb, Scheme};

use super::theme::Taskbar;

const TILE_INK: Rgb = Rgb(0x1C1814);
const TILE_BOWL: Rgb = Rgb(0xA39A8E);

pub const APP: Look = Look::tile(TILE_INK, Scheme::DARK.accent, TILE_BOWL);

pub fn tray(taskbar: Taskbar, active: bool) -> Look {
    let (caret, trail) = taskbar.glyph();
    match (active, taskbar) {
        (true, _) => Look::bare(caret, trail),
        (false, Taskbar::Contrast { dim, .. }) => Look::bare(dim, dim),
        (false, _) => Look::bare(PAUSED_GREY, PAUSED_GREY),
    }
}
