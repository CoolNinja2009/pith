use pith_core::{Geometry, Look, Ring, RoundedRect};
use windows::Win32::Foundation::{HINSTANCE, RECT};
use windows::Win32::UI::WindowsAndMessaging::{HICON, LoadIconW};
use windows::core::PCWSTR;

use super::brand;
use super::canvas::{Canvas, Text};
use super::metrics::{Role, Scale, height, rect};
use super::shape::Shape;
use super::theme::Theme;

const APP_ICON_ID: usize = 1;
const WORDMARK: &str = "pith";
const MARK_SIZE: i32 = 28;
const MARK_GAP: i32 = 10;

fn pixels(value: f32) -> i32 {
    value.round() as i32
}

fn block(origin: (i32, i32), part: RoundedRect) -> Shape {
    Shape {
        bounds: rect(
            origin.0 + pixels(part.x),
            origin.1 + pixels(part.y),
            pixels(part.width),
            pixels(part.height),
        ),
        radius: part.radius,
    }
}

fn circle(origin: (i32, i32), ring: Ring) -> Shape {
    let outer = ring.radius + ring.width / 2.0;
    let diameter = pixels(outer * 2.0);
    Shape {
        bounds: rect(
            origin.0 + pixels(ring.x - outer),
            origin.1 + pixels(ring.y - outer),
            diameter,
            diameter,
        ),
        radius: diameter as f32 / 2.0,
    }
}

fn look(theme: &Theme) -> Look {
    if theme.is_contrast() {
        return Look::bare(theme.palette.accent.base, theme.palette.text);
    }
    brand::APP
}

fn paint_mark(canvas: &Canvas, origin: (i32, i32), size: i32, look: Look) {
    let geometry = Geometry::tile(size as f32);
    if let Some(plate) = look.plate {
        canvas.fill_shape(block(origin, geometry.tile), plate);
    }
    let bowl = circle(origin, geometry.bowl);
    canvas.stroke_shape(bowl, look.bowl, pixels(geometry.bowl.width));
    canvas.fill_shape(block(origin, geometry.stem), look.stem);
}

pub fn paint_wordmark(canvas: &Canvas, scale: Scale, bounds: RECT, theme: &Theme) {
    let size = scale.px(MARK_SIZE);
    let origin = (bounds.left, bounds.top + (height(bounds) - size) / 2);
    paint_mark(canvas, origin, size, look(theme));
    let text = RECT {
        left: origin.0 + size + scale.px(MARK_GAP),
        ..bounds
    };
    canvas.text(
        text,
        WORDMARK,
        Text::new(Role::Wordmark, theme.palette.text),
    );
}

pub fn app_icon(instance: HINSTANCE) -> HICON {
    unsafe { LoadIconW(Some(instance), PCWSTR(APP_ICON_ID as *const u16)) }.unwrap_or_default()
}
