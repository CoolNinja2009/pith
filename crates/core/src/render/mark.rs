use crate::{CHANNEL_MAX, Rgb};

pub const MARK_GRID: f32 = 64.0;
pub const PAUSED_GREY: Rgb = Rgb(0x8C8680);
const TILE_RADIUS: f32 = 14.0;
const STEM: RoundedRect = RoundedRect::capsule(16.0, 13.0, 9.0, 40.0);
const BOWL: Ring = Ring {
    x: 34.0,
    y: 27.0,
    radius: 10.0,
    width: 8.0,
};
const BARE_FILL: f32 = 0.9;
const SAMPLES: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundedRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub radius: f32,
}

impl RoundedRect {
    const fn capsule(x: f32, y: f32, width: f32, height: f32) -> Self {
        let radius = if width < height { width } else { height } / 2.0;
        Self {
            x,
            y,
            width,
            height,
            radius,
        }
    }

    fn square(size: f32, radius: f32) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: size,
            height: size,
            radius,
        }
    }

    fn mapped(self, frame: Frame) -> Self {
        Self {
            x: frame.origin.0 + self.x * frame.scale,
            y: frame.origin.1 + self.y * frame.scale,
            width: self.width * frame.scale,
            height: self.height * frame.scale,
            radius: self.radius * frame.scale,
        }
    }

    fn pixel_snapped(self) -> Self {
        let left = self.x.round();
        let right = (self.x + self.width).round().max(left + 1.0);
        let width = right - left;
        Self {
            x: left,
            width,
            radius: self.radius.min(width / 2.0),
            ..self
        }
    }

    fn contains(&self, (px, py): (f32, f32)) -> bool {
        let half = (self.width / 2.0, self.height / 2.0);
        let dx = (px - self.x - half.0).abs() - (half.0 - self.radius);
        let dy = (py - self.y - half.1).abs() - (half.1 - self.radius);
        dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) <= self.radius
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub width: f32,
}

impl Ring {
    fn mapped(self, frame: Frame) -> Self {
        Self {
            x: frame.origin.0 + self.x * frame.scale,
            y: frame.origin.1 + self.y * frame.scale,
            radius: self.radius * frame.scale,
            width: self.width * frame.scale,
        }
    }

    fn contains(&self, (px, py): (f32, f32)) -> bool {
        ((px - self.x).hypot(py - self.y) - self.radius).abs() <= self.width / 2.0
    }
}

#[derive(Clone, Copy, Debug)]
struct Frame {
    scale: f32,
    origin: (f32, f32),
}

impl Frame {
    fn fitting(size: f32, region: RoundedRect, fill: f32) -> Self {
        let scale = size * fill / region.width.max(region.height);
        let origin = (
            (size - region.width * scale) / 2.0 - region.x * scale,
            (size - region.height * scale) / 2.0 - region.y * scale,
        );
        Self { scale, origin }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    pub tile: RoundedRect,
    pub stem: RoundedRect,
    pub bowl: Ring,
}

impl Geometry {
    pub fn tile(size: f32) -> Self {
        let grid = RoundedRect::square(MARK_GRID, TILE_RADIUS);
        Self::framed(size, Frame::fitting(size, grid, 1.0))
    }

    fn bare(size: f32) -> Self {
        let right = BOWL.x + BOWL.radius + BOWL.width / 2.0;
        let bounds = RoundedRect {
            width: right - STEM.x,
            ..STEM
        };
        Self::framed(size, Frame::fitting(size, bounds, BARE_FILL))
    }

    fn framed(size: f32, frame: Frame) -> Self {
        Self {
            tile: RoundedRect::square(size, TILE_RADIUS * size / MARK_GRID),
            stem: STEM.mapped(frame).pixel_snapped(),
            bowl: BOWL.mapped(frame),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub plate: Option<Rgb>,
    pub stem: Rgb,
    pub bowl: Rgb,
}

impl Look {
    pub const fn tile(plate: Rgb, stem: Rgb, bowl: Rgb) -> Self {
        Self {
            plate: Some(plate),
            stem,
            bowl,
        }
    }

    pub const fn bare(stem: Rgb, bowl: Rgb) -> Self {
        Self {
            plate: None,
            stem,
            bowl,
        }
    }

    fn geometry(&self, size: f32) -> Geometry {
        match self.plate {
            Some(_) => Geometry::tile(size),
            None => Geometry::bare(size),
        }
    }

    fn shade(&self, geometry: &Geometry, point: (f32, f32)) -> Option<Rgb> {
        if geometry.stem.contains(point) {
            return Some(self.stem);
        }
        if geometry.bowl.contains(point) {
            return Some(self.bowl);
        }
        self.plate.filter(|_| geometry.tile.contains(point))
    }
}

fn coverage(look: &Look, geometry: &Geometry, column: u32, row: u32) -> [u8; 4] {
    let mut total = [0.0f32; 4];
    for sample_y in 0..SAMPLES {
        for sample_x in 0..SAMPLES {
            let point = (
                column as f32 + (sample_x as f32 + 0.5) / SAMPLES as f32,
                row as f32 + (sample_y as f32 + 0.5) / SAMPLES as f32,
            );
            if let Some(color) = look.shade(geometry, point) {
                let [r, g, b] = color.unit_channels();
                for (sum, value) in total.iter_mut().zip([r, g, b, 1.0]) {
                    *sum += value;
                }
            }
        }
    }
    let [r, g, b, a] = total.map(|sum| sum / (SAMPLES * SAMPLES) as f32);
    if a <= 0.0 {
        return [0; 4];
    }
    [r / a, g / a, b / a, a].map(|channel| (channel * CHANNEL_MAX as f32).round() as u8)
}

pub fn render_mark(size: u32, look: &Look) -> Vec<u8> {
    let geometry = look.geometry(size as f32);
    (0..size)
        .flat_map(|row| (0..size).map(move |column| (column, row)))
        .flat_map(|(column, row)| coverage(look, &geometry, column, row))
        .collect()
}
