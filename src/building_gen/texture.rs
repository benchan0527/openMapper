//! The made buildings' own textures, drawn here so they look like buildings without any art:
//! facades by use (a window bay of one storey; the ground floor two bays wide with its door or
//! shop window), roofs (tiles, metal, gravel) and concrete. Each is drawn once per look and
//! colour into the buildings' shared `texture` folder as a DXT1 DDS with its mipmaps, the same
//! bytes every time.

use std::cell::Cell;
use std::path::Path;

use image::{Rgba, RgbaImage};

/// The kind of facade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facade {
    House,
    Apartments,
    Commercial,
    Industrial,
    Public,
    Garage,
    Church,
}

impl Facade {
    fn code(self) -> &'static str {
        match self {
            Facade::House => "house",
            Facade::Apartments => "flats",
            Facade::Commercial => "shop",
            Facade::Industrial => "works",
            Facade::Public => "public",
            Facade::Garage => "garage",
            Facade::Church => "church",
        }
    }

    /// How wide one window bay is (metres): the facade picture's width, half the ground
    /// floor's.
    pub fn bay(self) -> f64 {
        match self {
            Facade::House => 3.0,
            Facade::Apartments => 3.2,
            Facade::Commercial => 4.0,
            Facade::Industrial => 6.0,
            Facade::Public => 3.6,
            Facade::Garage => 3.0,
            Facade::Church => 4.5,
        }
    }

    /// The colours walls of this kind are, where OSM does not say.
    pub fn palette(self) -> &'static [[u8; 3]] {
        match self {
            Facade::House => &[[226, 214, 190], [238, 232, 218], [214, 190, 160], [200, 170, 140], [232, 220, 170]],
            Facade::Apartments => &[[222, 216, 204], [205, 196, 180], [232, 214, 180], [190, 186, 180], [214, 190, 170]],
            Facade::Commercial => &[[210, 210, 206], [190, 196, 200], [226, 220, 210], [176, 170, 164]],
            Facade::Industrial => &[[170, 174, 176], [150, 158, 166], [190, 186, 176], [140, 120, 100]],
            Facade::Public => &[[226, 218, 196], [214, 200, 176], [200, 204, 206]],
            Facade::Garage => &[[180, 178, 172], [160, 156, 150], [196, 188, 172]],
            Facade::Church => &[[232, 226, 212], [214, 206, 190], [180, 150, 120]],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RoofLook {
    Tiles,
    Metal,
    Gravel,
}

impl RoofLook {
    fn code(self) -> &'static str {
        match self {
            RoofLook::Tiles => "tiles",
            RoofLook::Metal => "metal",
            RoofLook::Gravel => "gravel",
        }
    }

    /// From OSM's `roof:material`.
    pub fn from_osm(s: &str) -> Option<RoofLook> {
        Some(match s.trim() {
            "roof_tiles" | "tiles" | "tile" | "slate" | "stone" | "thatch" | "wood" => RoofLook::Tiles,
            "metal" | "metal_sheet" | "copper" | "tin" | "zinc" | "aluminium" | "steel" | "glass" => RoofLook::Metal,
            "gravel" | "concrete" | "asphalt" | "tar_paper" | "plants" | "grass" | "pebblestone" | "eternit" => RoofLook::Gravel,
            _ => return None,
        })
    }

    /// How many metres of roof one picture covers.
    pub fn size(self) -> f64 {
        match self {
            RoofLook::Tiles => 3.0,
            RoofLook::Metal => 4.0,
            RoofLook::Gravel => 6.0,
        }
    }

    pub fn palette(self) -> &'static [[u8; 3]] {
        match self {
            RoofLook::Tiles => &[[150, 70, 50], [120, 60, 45], [90, 80, 78], [165, 90, 60]],
            RoofLook::Metal => &[[120, 124, 128], [90, 100, 96], [70, 74, 80], [110, 60, 50]],
            RoofLook::Gravel => &[[128, 126, 122], [110, 108, 104], [140, 136, 128]],
        }
    }
}

/// One texture of the made buildings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tex {
    /// A storey's window bay.
    Upper(Facade, [u8; 3]),
    /// The ground floor, two bays: a door and a window (a shop window, a gate...).
    Ground(Facade, [u8; 3]),
    Roof(RoofLook, [u8; 3]),
    Concrete,
}

/// How many metres of concrete one picture covers.
pub const CONCRETE_SIZE: f64 = 2.0;

fn hex(c: [u8; 3]) -> String {
    format!("{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

impl Tex {
    /// Its file name in the `texture` folder.
    pub fn name(self) -> String {
        match self {
            Tex::Upper(f, c) => format!("bg_{}_upper_{}.dds", f.code(), hex(c)),
            Tex::Ground(f, c) => format!("bg_{}_ground_{}.dds", f.code(), hex(c)),
            Tex::Roof(r, c) => format!("bg_roof_{}_{}.dds", r.code(), hex(c)),
            Tex::Concrete => "bg_concrete.dds".into(),
        }
    }

    /// Its night map's file name (the facades: their windows lit), if it has one. The same
    /// for every colour of a facade, as only the glass shows at night.
    pub fn night_name(self) -> Option<String> {
        match self {
            Tex::Upper(f, _) => Some(format!("bg_{}_upper_night.dds", f.code())),
            Tex::Ground(f, _) => Some(format!("bg_{}_ground_night.dds", f.code())),
            _ => None,
        }
    }

    /// Its night map: black, with the glass lit (warm, here and there a curtain or a room
    /// lit less), so the windows glow when OMSI turns the night lights on.
    pub fn draw_night(self) -> Option<RgbaImage> {
        let (mask, w, h) = match self {
            Tex::Upper(f, _) => glass_mask(|| upper(f, [128, 128, 128])),
            Tex::Ground(f, _) => glass_mask(|| ground(f, [128, 128, 128])),
            _ => return None,
        };
        let cool = matches!(self, Tex::Upper(Facade::Industrial, _) | Tex::Ground(Facade::Industrial, _) | Tex::Upper(Facade::Commercial, _) | Tex::Ground(Facade::Commercial, _));
        Some(RgbaImage::from_fn(w, h, |x, y| {
            if mask[(y * w + x) as usize] == 0 {
                return Rgba([0, 0, 0, 255]);
            }
            let curtain = 0.75 + 0.25 * noise(x / 6, 0, 41) * (1.0 - (y as f32 / h as f32 * 9.0).fract() * 0.3);
            let lamp = 0.85 + 0.15 * noise(x / 24, y / 24, 43);
            let k = curtain * lamp;
            let c = if cool { [210.0, 225.0, 235.0] } else { [255.0, 196.0, 120.0] };
            Rgba([(c[0] * k) as u8, (c[1] * k) as u8, (c[2] * k) as u8, 255])
        }))
    }

    pub fn draw(self) -> RgbaImage {
        match self {
            Tex::Upper(f, c) => upper(f, c),
            Tex::Ground(f, c) => ground(f, c),
            Tex::Roof(r, c) => roof(r, c),
            Tex::Concrete => concrete(),
        }
    }
}

/// Write the texture into `dir` unless it is there.
pub fn ensure(dir: &Path, t: Tex) -> std::io::Result<()> {
    write_once(dir, &t.name(), || t.draw())?;
    if let Some(n) = t.night_name() {
        write_once(dir, &n, || t.draw_night().unwrap_or_default())?;
    }
    Ok(())
}

fn write_once(dir: &Path, name: &str, draw: impl FnOnce() -> RgbaImage) -> std::io::Result<()> {
    let path = dir.join(name);
    if path.is_file() {
        return Ok(());
    }
    std::fs::create_dir_all(dir)?;
    let bytes = crate::import3d::textures::dds_dxt(&draw(), 0);
    // (written beside, then moved: another run reading it never sees half a file)
    let tmp = dir.join(format!("{name}.tmp{}", std::process::id()));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, &path)
}

thread_local! {
    /// Set by [`glass`] while a texel is drawn: the canvas marks it as glass.
    static GLASSY: Cell<bool> = const { Cell::new(false) };
    /// The glass texels of the last picture drawn while recording (None: not recording).
    static MASK: std::cell::RefCell<Option<(Vec<u8>, u32, u32)>> = const { std::cell::RefCell::new(None) };
}

/// Draw a picture and keep which of its texels are glass.
fn glass_mask(draw: impl FnOnce() -> RgbaImage) -> (Vec<u8>, u32, u32) {
    MASK.with(|m| *m.borrow_mut() = Some((Vec::new(), 0, 0)));
    let img = draw();
    MASK.with(|m| m.borrow_mut().take()).filter(|m| m.1 == img.width()).unwrap_or_else(|| (vec![0; (img.width() * img.height()) as usize], img.width(), img.height()))
}

// ---- drawing ----

/// A small fixed noise (0..1) from texel and salt.
fn noise(x: u32, y: u32, salt: u32) -> f32 {
    let mut h = x.wrapping_mul(0x8da6_b343) ^ y.wrapping_mul(0xd816_3841) ^ salt.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

fn shade(c: [u8; 3], k: f32) -> [f32; 3] {
    c.map(|v| v as f32 * k)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

struct Canvas {
    w: u32,
    h: u32,
    px: Vec<[f32; 3]>,
    /// Which texels are glass (their last paint).
    glass: Vec<u8>,
}

impl Canvas {
    /// A wall of colour `c` with a faint plaster grain.
    fn wall(w: u32, h: u32, c: [u8; 3], salt: u32) -> Canvas {
        let mut px = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            for x in 0..w {
                let n = noise(x, y, salt) * 0.06 + noise(x / 4, y / 4, salt + 1) * 0.05;
                px.push(shade(c, 0.95 + n - 0.05));
            }
        }
        Canvas { w, h, px, glass: vec![0; (w * h) as usize] }
    }

    /// Fill the rectangle (fractions of the picture, y from the top) with `f(u, v)` (0..1 in it).
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, f: impl Fn(f32, f32, [f32; 3]) -> [f32; 3]) {
        let (w, h) = (self.w as f32, self.h as f32);
        let (ax, bx) = ((x0 * w).round() as u32, ((x1 * w).round() as u32).min(self.w));
        let (ay, by) = ((y0 * h).round() as u32, ((y1 * h).round() as u32).min(self.h));
        for y in ay..by {
            for x in ax..bx {
                let u = (x - ax) as f32 / (bx - ax).max(1) as f32;
                let v = (y - ay) as f32 / (by - ay).max(1) as f32;
                let i = (y * self.w + x) as usize;
                GLASSY.with(|g| g.set(false));
                let was = self.px[i];
                self.px[i] = f(u, v, was);
                // (glass drawn: glass; left as it was: as it was; else painted over)
                if GLASSY.with(|g| g.get()) {
                    self.glass[i] = 1;
                } else if self.px[i] != was {
                    self.glass[i] = 0;
                }
            }
        }
    }

    fn image(self) -> RgbaImage {
        MASK.with(|m| {
            if let Some(m) = m.borrow_mut().as_mut() {
                *m = (self.glass.clone(), self.w, self.h);
            }
        });
        RgbaImage::from_fn(self.w, self.h, |x, y| {
            let p = self.px[(y * self.w + x) as usize];
            Rgba([p[0].clamp(0.0, 255.0) as u8, p[1].clamp(0.0, 255.0) as u8, p[2].clamp(0.0, 255.0) as u8, 255])
        })
    }
}

const FRAME: [f32; 3] = [236.0, 234.0, 228.0];
const DARK_FRAME: [f32; 3] = [70.0, 72.0, 76.0];

/// Glass: dark, the sky's light at the top, a slanting reflection.
fn glass(u: f32, v: f32) -> [f32; 3] {
    GLASSY.with(|g| g.set(true));
    let sky = mix([46.0, 56.0, 70.0], [120.0, 138.0, 156.0], (1.0 - v).powi(2) * 0.6);
    let streak = ((u * 1.4 + v * 0.8) * 3.0).fract();
    if streak < 0.18 {
        mix(sky, [170.0, 182.0, 196.0], 0.35)
    } else {
        sky
    }
}

/// A framed window with a cross of glazing bars (`bars`) in the rectangle.
fn window(c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, frame: [f32; 3], bars: bool) {
    c.rect(x0 - 0.015, y0 - 0.015, x1 + 0.015, y1 + 0.015, |_, _, _| frame);
    c.rect(x0, y0, x1, y1, |u, v, _| glass(u, v));
    if bars {
        let (mx, my) = ((x0 + x1) * 0.5, y0 + (y1 - y0) * 0.35);
        c.rect(mx - 0.008, y0, mx + 0.008, y1, |_, _, _| frame);
        c.rect(x0, my - 0.008, x1, my + 0.008, |_, _, _| frame);
    }
    // the sill
    c.rect(x0 - 0.03, y1 + 0.015, x1 + 0.03, y1 + 0.04, |_, v, _| shade([200, 198, 192], 1.0 - v * 0.3));
}

/// An arched window (a church's): the top a half circle.
fn arched(c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, aspect: f32) {
    let r = (x1 - x0) * 0.5;
    let ry = r * aspect;
    c.rect(x0 - 0.02, y0 - 0.02, x1 + 0.02, y1 + 0.02, |u, v, p| {
        let (x, y) = (x0 - 0.02 + u * (x1 - x0 + 0.04), y0 - 0.02 + v * (y1 - y0 + 0.04));
        let cy = y0 + ry;
        let inside = |m: f32| y >= cy || ((x - (x0 + r)) / (r + m)).powi(2) + ((y - cy) / (ry + m * aspect)).powi(2) <= 1.0;
        if !inside(0.02) {
            p
        } else if !inside(0.0) || x < x0 || x > x1 || y > y1 {
            [210.0, 204.0, 190.0]
        } else {
            let t = ((x - x0) / (x1 - x0) * 3.0).fract();
            let lead = t < 0.05 || ((y - y0) / (y1 - y0) * 6.0).fract() < 0.04;
            if !lead {
                GLASSY.with(|g| g.set(true));
            }
            if lead { [40.0, 40.0, 44.0] } else { mix([60.0, 70.0, 110.0], [150.0, 120.0, 80.0], ((x * 37.0).sin() * 0.5 + 0.5) * 0.5) }
        }
    });
}

fn door(c: &mut Canvas, x0: f32, y0: f32, x1: f32, colour: [f32; 3]) {
    c.rect(x0 - 0.02, y0 - 0.02, x1 + 0.02, 0.96, |_, _, _| FRAME);
    c.rect(x0, y0, x1, 0.96, |u, v, _| {
        let panel = (u - 0.5).abs() > 0.38 || ((v * 3.0).fract() < 0.06);
        let k = if panel { 0.8 } else { 1.0 } * (0.9 + noise((u * 64.0) as u32, (v * 128.0) as u32, 7) * 0.1);
        [colour[0] * k, colour[1] * k, colour[2] * k]
    });
    // a small glazed light in its top
    c.rect(x0 + (x1 - x0) * 0.2, y0 + 0.04, x1 - (x1 - x0) * 0.2, y0 + 0.2, |u, v, _| glass(u, v));
    // the step
    c.rect(x0 - 0.04, 0.96, x1 + 0.04, 1.0, |_, _, _| [150.0, 148.0, 144.0]);
}

/// Vertical ribs of sheet metal.
fn ribs(c: &mut Canvas, n: f32) {
    c.rect(0.0, 0.0, 1.0, 1.0, |u, _, p| {
        let t = (u * n).fract();
        let k = if t < 0.12 { 0.82 } else if t < 0.2 { 1.08 } else { 1.0 };
        [p[0] * k, p[1] * k, p[2] * k]
    });
}

/// The band at the foot of a wall (the plinth), so a ground floor stands on something.
fn plinth(c: &mut Canvas, from: f32) {
    c.rect(0.0, from, 1.0, 1.0, |u, v, _| shade([140, 136, 130], 0.9 + noise((u * 256.0) as u32, (v * 32.0) as u32, 3) * 0.12));
}

/// One storey's bay: 256 × 256, the floor at the bottom. Windows sit between 32 % and 78 % of
/// the height from the top, so a parapet's lower strip shows only wall.
fn upper(f: Facade, col: [u8; 3]) -> RgbaImage {
    let mut c = Canvas::wall(256, 256, col, 11);
    match f {
        Facade::House => window(&mut c, 0.3, 0.3, 0.7, 0.74, FRAME, true),
        Facade::Apartments => {
            window(&mut c, 0.24, 0.3, 0.76, 0.74, FRAME, true);
            // a floor band
            c.rect(0.0, 0.97, 1.0, 1.0, |_, _, p| mix(p, [255.0, 255.0, 255.0], 0.15));
        }
        Facade::Commercial | Facade::Public => {
            let fr = if f == Facade::Commercial { DARK_FRAME } else { FRAME };
            window(&mut c, 0.12, 0.26, 0.88, 0.76, fr, false);
            c.rect(0.12, 0.26, 0.88, 0.76, |u, _, p| if (u * 3.0).fract() < 0.02 { fr } else { p });
            if f == Facade::Public {
                // pilasters at the bay's edges
                c.rect(0.0, 0.0, 0.05, 1.0, |_, _, p| mix(p, [255.0, 255.0, 255.0], 0.25));
                c.rect(0.95, 0.0, 1.0, 1.0, |_, _, p| mix(p, [255.0, 255.0, 255.0], 0.25));
            }
        }
        Facade::Industrial => {
            ribs(&mut c, 12.0);
            c.rect(0.0, 0.18, 1.0, 0.44, |u, v, _| if (u * 4.0).fract() < 0.03 { DARK_FRAME } else { glass(u, v) });
        }
        Facade::Garage => ribs(&mut c, 8.0),
        Facade::Church => arched(&mut c, 0.36, 0.16, 0.64, 0.82, 1.0),
    }
    c.image()
}

/// The ground floor: 512 × 256, two bays.
fn ground(f: Facade, col: [u8; 3]) -> RgbaImage {
    let mut c = Canvas::wall(512, 256, col, 23);
    match f {
        Facade::House | Facade::Apartments => {
            plinth(&mut c, 0.9);
            door(&mut c, 0.16, 0.2, 0.34, [110.0, 74.0, 50.0]);
            window(&mut c, 0.64, 0.3, 0.86, 0.72, FRAME, true);
        }
        Facade::Commercial => {
            // a shop sign band, shop windows, a glass door
            c.rect(0.0, 0.04, 1.0, 0.2, |u, _, _| if (u * 2.0).fract() < 0.01 { [30.0, 30.0, 30.0] } else { [52.0, 70.0, 92.0] });
            for (x0, x1) in [(0.04, 0.3), (0.54, 0.96)] {
                c.rect(x0 - 0.01, 0.25, x1 + 0.01, 0.92, |_, _, _| DARK_FRAME);
                c.rect(x0, 0.27, x1, 0.9, |u, v, _| glass(u, v));
            }
            c.rect(0.34, 0.25, 0.5, 0.96, |_, _, _| DARK_FRAME);
            c.rect(0.355, 0.28, 0.485, 0.96, |u, v, _| glass(u, v));
            plinth(&mut c, 0.92);
        }
        Facade::Public => {
            plinth(&mut c, 0.9);
            door(&mut c, 0.12, 0.14, 0.38, [90.0, 64.0, 44.0]);
            window(&mut c, 0.6, 0.22, 0.9, 0.76, FRAME, true);
        }
        Facade::Industrial | Facade::Garage => {
            ribs(&mut c, if f == Facade::Garage { 16.0 } else { 24.0 });
            // a roller door
            let (x0, x1, top) = if f == Facade::Garage { (0.08, 0.92, 0.2) } else { (0.08, 0.46, 0.12) };
            c.rect(x0 - 0.01, top - 0.02, x1 + 0.01, 1.0, |_, _, _| DARK_FRAME);
            c.rect(x0, top, x1, 1.0, |_, v, _| {
                let k = if (v * 24.0).fract() < 0.18 { 0.8 } else { 1.0 };
                shade([176, 178, 180], k)
            });
            if f == Facade::Industrial {
                door(&mut c, 0.7, 0.3, 0.8, [80.0, 90.0, 100.0]);
            }
        }
        Facade::Church => {
            plinth(&mut c, 0.9);
            arched(&mut c, 0.12, 0.2, 0.38, 0.98, 2.0);
            c.rect(0.12, 0.45, 0.38, 0.98, |u, v, _| shade([100, 70, 50], 0.9 + 0.1 * ((u * 5.0).fract() + v) % 1.0));
            arched(&mut c, 0.66, 0.24, 0.84, 0.8, 2.0);
        }
    }
    c.image()
}

fn roof(r: RoofLook, col: [u8; 3]) -> RgbaImage {
    let n = 256;
    RgbaImage::from_fn(n, n, |x, y| {
        let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
        let grain = noise(x, y, 31) * 0.08 - 0.04;
        let k = match r {
            RoofLook::Tiles => {
                // ten rows of tiles, every other row offset half a tile
                let rows = 10.0;
                let row = (v * rows).floor();
                let fv = (v * rows).fract();
                let fu = (u * 12.0 + if row as i32 % 2 == 1 { 0.5 } else { 0.0 }).fract();
                let rounded = 1.0 - (fu - 0.5).abs() * 0.35;
                let lap = if fv > 0.82 { 0.62 } else { 0.85 + fv * 0.2 };
                let edge = if fu < 0.04 { 0.75 } else { 1.0 };
                rounded * lap * edge * (0.92 + noise(row as u32, (u * 12.0) as u32, 41) * 0.16)
            }
            RoofLook::Metal => {
                let t = (u * 8.0).fract();
                (if t < 0.05 { 1.18 } else if t < 0.1 { 0.8 } else { 1.0 }) * (0.97 + (v * 3.0).sin() * 0.02)
            }
            RoofLook::Gravel => 0.85 + noise(x, y, 53) * 0.3 + noise(x / 3, y / 3, 59) * 0.1,
        };
        let c = shade(col, k + grain);
        Rgba([c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8, 255])
    })
}

fn concrete() -> RgbaImage {
    RgbaImage::from_fn(128, 128, |x, y| {
        let k = 0.9 + noise(x, y, 61) * 0.1 + noise(x / 8, y / 8, 67) * 0.06;
        let c = shade([150, 148, 144], k);
        Rgba([c[0] as u8, c[1] as u8, c[2] as u8, 255])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn textures_are_the_same_every_time_and_read_back() {
        for t in [Tex::Upper(Facade::Apartments, [220, 210, 190]), Tex::Ground(Facade::Commercial, [200, 200, 200]), Tex::Roof(RoofLook::Tiles, [150, 70, 50]), Tex::Concrete] {
            let a = t.draw();
            assert_eq!(a, t.draw());
            let dds = crate::import3d::textures::dds_dxt(&a, 0);
            let back = omsi_texture::dds::decode(&dds).unwrap();
            assert_eq!((back.width, back.height), a.dimensions());
        }
        // a window is darker than the wall round it
        let img = Tex::Upper(Facade::House, [230, 220, 200]).draw();
        let px = |x: u32, y: u32| img.get_pixel(x, y).0.iter().take(3).map(|&c| c as u32).sum::<u32>();
        assert!(px(100, 150) < px(20, 20));
        assert_eq!(Tex::Ground(Facade::House, [1, 2, 3]).name(), "bg_house_ground_010203.dds");
    }
}
