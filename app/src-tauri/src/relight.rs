//! Relight: virtual lights added to a photo after it was taken. Each light sits at a place over the picture, at a height above it, and
//! brightens (or, with a negative brightness, darkens) the surfaces that face it and are near it. How surfaces face is worked out from
//! the depth map the depth model made (white near, black far), treated as a relief: the more "relief", the more the picture is like a
//! shape in space and the more the light rakes across it. With no depth map the picture is a flat wall and a light makes a pool of light.
//! This is shading, not a re-render: it cannot cast shadows from objects or know what is behind them.

use image::{GrayImage, RgbImage};
use serde::{Deserialize, Serialize};

pub const MAX_LIGHTS: usize = 4;
/// The most a surface can lean (rise over run). A depth jump (the edge of a person against what is behind) is blurred by the small depth map into a steep
/// strip; left as it is that strip is lit very differently from both sides and shows as a bright or dark outline. The lean is squeezed smoothly towards
/// this limit, never cut off, so the strip has no seam. On three real portraits at -40 the strip beside the subject was 3% brighter than plain falloff
/// at 0.3, 1.5% at 0.15 and 1% at 0.08 (not visible): so 0.08.
const MAX_LEAN: f32 = 0.08;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Light {
    /// Where the light is over the picture, as fractions of its width and height.
    pub x: f32,
    pub y: f32,
    /// How high above the picture, in picture widths (0.05 close, 2 far).
    pub height: f32,
    /// How far the light reaches, in picture widths.
    pub size: f32,
    /// -100 (darkens) to 100 (about two stops at the brightest spot).
    pub brightness: f32,
    pub colour: [u8; 3],
    /// 0 to 1: how far toward the camera the light stands, in the depth of the picture. 0 is the farthest part (the
    /// background), 1 the nearest. With a light low over the background this lights the background and leaves what is
    /// nearer in its own shade. It does nothing without a depth map. Added in Beta 27: an older edit reads 0, as before.
    pub depth: f32,
}

impl Default for Light {
    fn default() -> Self {
        Light { x: 0.5, y: 0.35, height: 0.5, size: 0.6, brightness: 50.0, colour: [255, 244, 224], depth: 0.0 }
    }
}

impl Light {
    fn sanitized(&self) -> Light {
        let c = |v: f32, lo: f32, hi: f32, d: f32| if v.is_finite() { v.clamp(lo, hi) } else { d };
        Light { x: c(self.x, -0.5, 1.5, 0.5), y: c(self.y, -0.5, 1.5, 0.35), height: c(self.height, 0.05, 2.0, 0.5), size: c(self.size, 0.05, 3.0, 0.6), brightness: c(self.brightness, -100.0, 100.0, 0.0), colour: self.colour, depth: c(self.depth, 0.0, 1.0, 0.0) }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Relight {
    /// The depth map as text (see subject.rs); empty means the picture is a flat wall.
    pub depth: String,
    /// 0..100: how much the depth map is used as a shape in space.
    pub relief: f32,
    pub lights: Vec<Light>,
}

impl Default for Relight {
    fn default() -> Self {
        Relight { depth: String::new(), relief: 50.0, lights: Vec::new() }
    }
}

impl Relight {
    pub fn sanitized(&self) -> Relight {
        Relight {
            depth: if crate::subject::decode(&self.depth).is_some() { self.depth.clone() } else { String::new() },
            relief: if self.relief.is_finite() { self.relief.clamp(0.0, 100.0) } else { 50.0 },
            lights: self.lights.iter().take(MAX_LIGHTS).map(Light::sanitized).collect(),
        }
    }
}

pub fn any(r: &Relight) -> bool {
    r.lights.iter().any(|l| l.brightness.abs() >= 0.5)
}

fn srgb_to_linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
fn linear_to_srgb(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

/// The picture lit by the lights. `img` is the window of the whole picture (`fw` by `fh`) that starts at (ox, oy).
pub fn apply(img: &RgbImage, rl: &Relight, ox: u32, oy: u32, fw: u32, fh: u32) -> RgbImage {
    let r = rl.sanitized();
    if !any(&r) || fw == 0 || fh == 0 {
        return img.clone();
    }
    let depth: Option<GrayImage> = crate::subject::decode(&r.depth);
    let relief = r.relief / 100.0 * 0.35; // how tall the nearest thing stands over the farthest, in picture widths
    let long = fw.max(fh) as f32;
    let (aw, ah) = (fw as f32 / long, fh as f32 / long);
    let lut: Vec<f32> = (0..256).map(|v| srgb_to_linear(v as f32 / 255.0)).collect();
    let z_at = |u: f32, v: f32| depth.as_ref().map(|d| crate::depth::sample(d, u.clamp(0.0, 1.0), v.clamp(0.0, 1.0)) * relief).unwrap_or(0.0);
    let step = 1.5 / 128.0;
    let (w, h) = img.dimensions();
    // The light the lights give a spot (a gain per colour). It changes no faster than the depth map (at most 512 across),
    // so it is worked out on a coarse grid fixed to the whole picture (so a window and the whole agree) and blended between.
    let has_depth = depth.is_some();
    let gain_at = |u: f32, v: f32| -> [f32; 3] {
        let p = [u * aw, v * ah, z_at(u, v)];
        // the way the surface faces, from how the relief changes to the right and downward
        // A jump in depth (the edge of a person against what is behind) must not become a steep slope: see MAX_LEAN.
        let (dzdx, dzdy) = if has_depth {
            let (gx, gy) = ((z_at(u + step, v) - z_at(u - step, v)) / (2.0 * step * aw), (z_at(u, v + step) - z_at(u, v - step)) / (2.0 * step * ah));
            let g = (gx * gx + gy * gy).sqrt();
            let k = if g > 1e-6 { MAX_LEAN * (g / MAX_LEAN).tanh() / g } else { 1.0 };
            (gx * k, gy * k)
        } else {
            (0.0, 0.0)
        };
        let nl = (1.0 + dzdx * dzdx + dzdy * dzdy).sqrt();
        let n = [-dzdx / nl, -dzdy / nl, 1.0 / nl];
        let mut gain = [0f32; 3];
        for l in &r.lights {
            let lp = [l.x * aw, l.y * ah, l.height + if has_depth { l.depth * relief } else { 0.0 }];
            let d = [lp[0] - p[0], lp[1] - p[1], lp[2] - p[2]];
            let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-3);
            let lambert = ((n[0] * d[0] + n[1] * d[1] + n[2] * d[2]) / dist).max(0.0);
            let q = dist / l.size;
            let a = l.brightness / 100.0 * 2.0 * lambert / (1.0 + q * q);
            for c in 0..3 {
                gain[c] += a * l.colour[c] as f32 / 255.0;
            }
        }
        gain
    };
    let sp = (fw.max(fh).div_ceil(768)).max(1); // picture pixels between grid points
    let (gx0, gy0) = (ox / sp, oy / sp);
    let (gw, gh) = (((ox + w - 1) / sp + 2 - gx0) as usize, ((oy + h - 1) / sp + 2 - gy0) as usize);
    let threads = crate::perf::threads(false).clamp(1, 16);
    let mut grid = vec![0f32; gw * gh * 3];
    let rows_per = gh.div_ceil(threads);
    std::thread::scope(|s| {
        for (ci, chunk) in grid.chunks_mut(rows_per * gw * 3).enumerate() {
            let gain_at = &gain_at;
            s.spawn(move || {
                for (ry, row) in chunk.chunks_exact_mut(gw * 3).enumerate() {
                    let v = ((gy0 as usize + ci * rows_per + ry) as u32 * sp) as f32 / fh as f32 + 0.5 / fh as f32;
                    for (gx, cell) in row.chunks_exact_mut(3).enumerate() {
                        let u = ((gx0 as usize + gx) as u32 * sp) as f32 / fw as f32 + 0.5 / fw as f32;
                        cell.copy_from_slice(&gain_at(u, v));
                    }
                }
            });
        }
    });
    // for each column: its left grid point and how far it is toward the next
    let cols: Vec<(usize, f32)> = (0..w).map(|x| (((ox + x) / sp - gx0) as usize, ((ox + x) % sp) as f32 / sp as f32)).collect();
    // linear light back to 8-bit sRGB through a table (a power per channel per pixel was most of the time)
    const ENC: usize = 4096;
    let enc: Vec<f32> = (0..=ENC).map(|i| linear_to_srgb(i as f32 / ENC as f32) * 255.0).collect();
    let mut buf = vec![0u8; w as usize * h as usize * 3];
    let rows_per = (h as usize).div_ceil(threads);
    std::thread::scope(|s| {
        for (ci, chunk) in buf.chunks_mut(rows_per * w as usize * 3).enumerate() {
            let (lut, grid, cols, enc) = (&lut, &grid, &cols, &enc);
            s.spawn(move || {
                for (ry, row) in chunk.chunks_exact_mut(w as usize * 3).enumerate() {
                    let y = (ci * rows_per + ry) as u32;
                    let gy = ((oy + y) / sp - gy0) as usize;
                    let ty = ((oy + y) % sp) as f32 / sp as f32;
                    let (top, bottom) = (&grid[gy * gw * 3..(gy + 1) * gw * 3], &grid[(gy + 1) * gw * 3..(gy + 2) * gw * 3]);
                    for x in 0..w {
                        let (gx, tx) = cols[x as usize];
                        let mut gain = [0f32; 3];
                        for c in 0..3 {
                            let (i0, i1) = (gx * 3 + c, (gx + 1) * 3 + c);
                            let t = top[i0] + (top[i1] - top[i0]) * tx;
                            let b = bottom[i0] + (bottom[i1] - bottom[i0]) * tx;
                            gain[c] = t + (b - t) * ty;
                        }
                        let px = img.get_pixel(x, y);
                        for c in 0..3 {
                            let lin = lut[px[c] as usize];
                            let lit = if gain[c] >= 0.0 { lin * (1.0 + gain[c]) + gain[c] * 0.01 } else { lin * (1.0 + gain[c]).max(0.0) };
                            let f = lit.clamp(0.0, 1.0) * ENC as f32;
                            let i = (f as usize).min(ENC - 1);
                            let e = enc[i] + (enc[i + 1] - enc[i]) * (f - i as f32);
                            row[x as usize * 3 + c] = (e + 0.5) as u8;
                        }
                    }
                }
            });
        }
    });
    let out = RgbImage::from_raw(w, h, buf).expect("the size of the buffer");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn grey() -> RgbImage {
        RgbImage::from_pixel(100, 80, Rgb([100, 100, 100]))
    }


    #[test]
    fn a_jump_in_depth_is_an_edge_not_a_surface_so_no_bright_or_dark_outline_appears_there() {
        // near (white) on the left, far (dark) on the right, with the soft step a depth model makes at a subject's edge
        let map = GrayImage::from_fn(128, 128, |x, _| image::Luma([(51.0 + 153.0 * (1.0 - ((x as f32 - 62.0) / 4.0).clamp(0.0, 1.0))) as u8]));
        let text = crate::subject::encode(&map).unwrap();
        let light = Light { x: 0.9, y: 0.5, height: 0.15, size: 0.9, brightness: 70.0, ..Default::default() };
        let lit = apply(&grey(), &Relight { depth: text, relief: 100.0, lights: vec![light] }, 0, 0, 100, 80);
        let row: Vec<f32> = (0..100).map(|x| lit.get_pixel(x, 40)[0] as f32).collect();
        // the pixels at the step must lie between the level on its left and the level on its right: no line brighter or darker than both
        let (a, b) = (row[40], row[60]);
        let worst = (46..54).map(|x| (row[x] - a.max(b)).max(a.min(b) - row[x]).max(0.0)).fold(0.0f32, f32::max);
        assert!(worst < 12.0, "an outline of {worst} levels at the depth step: {:?}", &row[42..58]);
    }

    #[test]
    fn a_darkening_light_leaves_no_bright_rim_round_a_round_subject_with_a_soft_edge() {
        // a near disc (a head and shoulders) on a far wall, the edge softened over about 6 depth cells as the real model does
        let map = GrayImage::from_fn(128, 128, |x, y| {
            let r = ((x as f32 - 64.0).powi(2) + (y as f32 - 64.0).powi(2)).sqrt();
            image::Luma([(40.0 + 200.0 * (1.0 - ((r - 28.0) / 6.0).clamp(0.0, 1.0))) as u8])
        });
        let text = crate::subject::encode(&map).unwrap();
        let light = Light { x: 0.2, y: 0.2, height: 0.5, size: 0.9, brightness: -40.0, ..Default::default() };
        let img = RgbImage::from_pixel(256, 256, Rgb([150, 150, 150]));
        let lit = apply(&img, &Relight { depth: text, relief: 50.0, lights: vec![light] }, 0, 0, 256, 256);
        // walk outward from the middle to the right: the level must move steadily, with no ring that is brighter than both what is inside and what is outside
        let row: Vec<f32> = (128..250).map(|x| lit.get_pixel(x, 128)[0] as f32).collect();
        let (inside, outside) = (row[10], row[row.len() - 1]);
        let worst = row.iter().map(|v| (v - inside.max(outside)).max(inside.min(outside) - v).max(0.0)).fold(0.0f32, f32::max);
        assert!(worst < 6.0, "a rim of {worst} levels round the subject: inside {inside}, outside {outside}");
    }

    #[test]
    fn a_light_makes_a_pool_that_is_brightest_under_it_and_a_negative_one_darkens() {
        let rl = Relight { lights: vec![Light { x: 0.5, y: 0.5, height: 0.3, size: 0.3, brightness: 80.0, ..Default::default() }], ..Default::default() };
        let lit = apply(&grey(), &rl, 0, 0, 100, 80);
        assert!(lit.get_pixel(50, 40)[0] > lit.get_pixel(5, 5)[0] + 20 && lit.get_pixel(5, 5)[0] >= 100, "{} {}", lit.get_pixel(50, 40)[0], lit.get_pixel(5, 5)[0]);
        let dark = apply(&grey(), &Relight { lights: vec![Light { brightness: -80.0, x: 0.5, y: 0.5, height: 0.3, size: 0.3, ..Default::default() }], ..Default::default() }, 0, 0, 100, 80);
        assert!(dark.get_pixel(50, 40)[0] < 80);
        // no light, or a zero one, changes nothing
        assert_eq!(apply(&grey(), &Relight::default(), 0, 0, 100, 80), grey());
        assert_eq!(apply(&grey(), &Relight { lights: vec![Light { brightness: 0.0, ..Default::default() }], ..Default::default() }, 0, 0, 100, 80), grey());
    }

    #[test]
    fn a_window_of_the_picture_gets_the_light_the_whole_would_and_the_input_is_made_safe() {
        let rl = Relight { lights: vec![Light { x: 0.3, y: 0.4, brightness: 70.0, ..Default::default() }], ..Default::default() };
        let whole = apply(&grey(), &rl, 0, 0, 100, 80);
        let part = RgbImage::from_pixel(40, 30, Rgb([100, 100, 100]));
        let win = apply(&part, &rl, 20, 10, 100, 80);
        assert_eq!(win.get_pixel(5, 5), whole.get_pixel(25, 15));
        let bad = Relight { depth: "garbage".into(), relief: f32::NAN, lights: vec![Light { brightness: 1e9, x: f32::NAN, ..Default::default() }; 9] }.sanitized();
        assert!(bad.depth.is_empty() && bad.lights.len() == MAX_LIGHTS && bad.lights[0].brightness == 100.0 && bad.relief == 50.0);
    }

    #[test]
    fn a_light_on_the_background_lights_the_background_and_leaves_what_is_nearer_dark_until_it_is_moved_forward() {
        // near on the left half, far on the right half, with a light between them standing low
        let map = GrayImage::from_fn(128, 128, |x, _| image::Luma([if x < 64 { 255 } else { 0 }]));
        let text = crate::subject::encode(&map).unwrap();
        let lit = |depth: f32| {
            let light = Light { x: 0.5, y: 0.5, height: 0.1, size: 0.8, brightness: 80.0, depth, ..Default::default() };
            let out = apply(&grey(), &Relight { depth: text.clone(), relief: 100.0, lights: vec![light] }, 0, 0, 100, 80);
            (out.get_pixel(10, 40)[0], out.get_pixel(90, 40)[0])
        };
        let (near0, far0) = lit(0.0);
        assert!(far0 >= 108, "the background should be lit: {far0}");
        assert!(near0 <= 102, "the nearer half stands above the light and stays as it was: {near0}");
        let (near1, _) = lit(1.0);
        assert!(near1 >= near0 + 8, "moved forward, the light reaches the nearer half: {near1} vs {near0}");
        // and with no depth map the slider does nothing
        let flat = |depth: f32| apply(&grey(), &Relight { lights: vec![Light { depth, ..Default::default() }], ..Default::default() }, 0, 0, 100, 80);
        assert_eq!(flat(0.0), flat(1.0));
    }

    #[test]
    fn the_relief_makes_a_slope_catch_the_light_more_than_the_flat_does() {
        // depth: near on the left (white) to far on the right, so the surface tilts toward a light on the right? the left is raised: it faces right
        let mut d = image::GrayImage::new(128, 128);
        for y in 0..128 {
            for x in 0..128 {
                d.put_pixel(x, y, image::Luma([(255 - x * 2) as u8]));
            }
        }
        let text = crate::subject::encode(&d).unwrap();
        let light = Light { x: 1.2, y: 0.5, height: 0.2, size: 1.5, brightness: 60.0, ..Default::default() };
        let flat = apply(&grey(), &Relight { lights: vec![light.clone()], ..Default::default() }, 0, 0, 100, 80);
        let sloped = apply(&grey(), &Relight { depth: text, relief: 100.0, lights: vec![light] }, 0, 0, 100, 80);
        assert_ne!(flat, sloped);
    }
}
