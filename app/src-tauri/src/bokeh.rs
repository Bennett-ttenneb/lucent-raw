//! Lens blur with the look of a real lens: every point of light spreads into the shape of the lens' opening (a round disc, a ring,
//! a polygon from the aperture blades, a star, a heart), and bright points stay bright, which a plain blur cannot do.
//! The picture is turned to linear light, each pixel is weighted by how bright it is (`glow`), the weighted pixels are spread
//! with the shape, and the result is divided by the spread weights. A wide blur is done on a smaller copy, as a soft blur looks
//! the same and the cost stays the same however wide it is.

use image::RgbImage;

/// The shapes, by number (the number is what is kept in the recipe). 0 is the plain gaussian blur and is not made here.
pub const SHAPES: [&str; 11] = ["Smooth", "Round disc", "Soap bubble", "Ring", "Pentagon", "Hexagon", "Octagon", "Star", "Heart", "Cat's eye", "Swirly"];

/// The shapes from this number on depend on where in the picture the point of light is (a lens clips its opening towards the corners).
const FIRST_POSITIONAL: u8 = 9;

fn srgb_to_linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn linear_to_srgb(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

/// How much the opening lets through at this spot: (dx, dy) in units of the radius.
fn opening(shape: u8, dx: f32, dy: f32, r: f32) -> f32 {
    let d = (dx * dx + dy * dy).sqrt();
    let edge = |boundary: f32| ((boundary - d) * r + 0.5).clamp(0.0, 1.0); // one pixel of soft edge
    let theta = dy.atan2(dx);
    let polygon = |n: f32| {
        let a = std::f32::consts::TAU / n;
        let phi = (theta + std::f32::consts::PI).rem_euclid(a) - a / 2.0;
        edge((std::f32::consts::PI / n).cos() / phi.cos())
    };
    match shape {
        1 => edge(1.0),
        2 => edge(1.0) * (0.45 + 1.4 * ((d - 0.7) / 0.3).clamp(0.0, 1.0)), // a brighter rim, like a soap bubble
        3 => edge(1.0) * ((d - 0.55) * r + 0.5).clamp(0.0, 1.0),
        4 => polygon(5.0),
        5 => polygon(6.0),
        6 => polygon(8.0),
        7 => {
            let a = std::f32::consts::TAU / 5.0;
            let t = (((theta + std::f32::consts::PI).rem_euclid(a) - a / 2.0).abs() / (a / 2.0)).clamp(0.0, 1.0);
            edge(1.0 - 0.58 * t) // points at the middle of each fifth, dips between them
        }
        8 => {
            let (x, y) = (dx * 1.15, -dy * 1.15 + 0.15);
            let v = (x * x + y * y - 1.0).powi(3) - x * x * y.powi(3);
            ((-v) * 6.0 * r.min(8.0) / 8.0 + 0.5).clamp(0.0, 1.0)
        }
        _ => edge(1.0),
    }
}

/// How much the opening lets through for a point of light at (u, v), each from -1 (left, top) to 1 (right, bottom) from the middle of the
/// picture. Cat's eye: the round opening is cut by a second one pushed towards the corner, so the spot is narrow across the picture's
/// radius. Swirly: the spot is stretched round the middle, more the further out it is, so the background seems to turn.
fn positional(shape: u8, u: f32, v: f32, dx: f32, dy: f32, r: f32) -> f32 {
    let edge = |boundary: f32, d: f32| ((boundary - d) * r + 0.5).clamp(0.0, 1.0);
    let len = (u * u + v * v).sqrt().max(1e-4);
    let rho = (len / std::f32::consts::SQRT_2).clamp(0.0, 1.0);
    let (nx, ny) = (u / len, v / len); // away from the middle
    if shape == 9 {
        let (ox, oy) = (nx * 0.9 * rho, ny * 0.9 * rho);
        let d1 = (dx * dx + dy * dy).sqrt();
        let d2 = ((dx - ox).powi(2) + (dy - oy).powi(2)).sqrt();
        edge(1.0, d1) * edge(1.0, d2)
    } else {
        let radial = dx * nx + dy * ny;
        let round = -dx * ny + dy * nx;
        let b = 1.0 - 0.62 * rho; // the shape's width along the radius
        let d = (round * round + (radial / b) * (radial / b)).sqrt();
        edge(1.0, d)
    }
}

/// The picture with its light spread into `shape` (1 to 10) with a radius of `radius` pixels. `glow` (0 to 1) makes bright points
/// stand out as bright shapes. Shape 0, or a radius under a pixel and a half, is a plain blur.
/// `source` (one value 0..1 for each pixel of `img`) says how much each pixel may feed the blur: a pixel that is not covered by the
/// mask does not spread its light into the ones that are, which is what stops a bright subject from leaving a halo in a blurred background.
pub fn blur(img: &RgbImage, radius: f32, shape: u8, glow: f32, source: Option<&[f32]>) -> RgbImage {
    if shape == 0 || shape > SHAPES.len() as u8 - 1 || radius < 1.5 {
        return if radius < 0.3 { img.clone() } else { image::imageops::blur(img, radius * 0.5) };
    }
    let (w0, h0) = img.dimensions();
    let k = (radius / 6.0).ceil().max(1.0);
    let (sw, sh) = (((w0 as f32 / k) as u32).max(1), ((h0 as f32 / k) as u32).max(1));
    let (small, feed) = match source.and_then(|s| shrink_with_feed(img, s, sw, sh)) {
        Some((small, feed)) => (small, Some(feed)),
        None => (if k > 1.0 { image::imageops::resize(img, sw, sh, image::imageops::FilterType::Triangle) } else { img.clone() }, None),
    };
    let r = (radius / k).max(1.0);
    let (w, h) = (small.width() as usize, small.height() as usize);

    let lut: Vec<f32> = (0..256).map(|v| srgb_to_linear(v as f32 / 255.0)).collect();
    // premultiplied light and the weight, as four planes
    let mut planes = vec![vec![0f32; w * h]; 4];
    for (i, p) in small.pixels().enumerate() {
        let c = [lut[p[0] as usize], lut[p[1] as usize], lut[p[2] as usize]];
        let lum = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        let wt = (1.0 + glow * 24.0 * lum * lum) * feed.as_ref().map_or(1.0, |f| f[i]);
        for k in 0..3 {
            planes[k][i] = c[k] * wt;
        }
        planes[3][i] = wt;
    }

    let half = r.ceil() as i32;
    let mut taps: Vec<(i32, i32, f32)> = Vec::new();
    for ky in -half..=half {
        for kx in -half..=half {
            if shape >= FIRST_POSITIONAL {
                continue;
            }
            let v = opening(shape, kx as f32 / r, ky as f32 / r, r);
            if v > 0.001 {
                taps.push((kx, ky, v));
            }
        }
    }
    let total: f32 = taps.iter().map(|t| t.2).sum();
    for t in taps.iter_mut() {
        t.2 /= total.max(1e-6);
    }

    let mut out = vec![0u8; w * h * 3];
    let threads = crate::perf::threads(false).clamp(1, 16);
    let rows_per = h.div_ceil(threads);
    std::thread::scope(|s| {
        for (ci, chunk) in out.chunks_mut(rows_per * w * 3).enumerate() {
            let (planes, taps, small) = (&planes, &taps, &small);
            s.spawn(move || {
                for (ry, row) in chunk.chunks_exact_mut(w * 3).enumerate() {
                    let y = (ci * rows_per + ry) as i32;
                    for x in 0..w as i32 {
                        let mut acc = [0f32; 4];
                        if shape >= FIRST_POSITIONAL {
                            let (u, vv) = ((x as f32 + 0.5) / w as f32 * 2.0 - 1.0, (y as f32 + 0.5) / h as f32 * 2.0 - 1.0);
                            let mut spread = 0.0f32;
                            for ky in -half..=half {
                                for kx in -half..=half {
                                    let v = positional(shape, u, vv, kx as f32 / r, ky as f32 / r, r);
                                    if v > 0.001 {
                                        let i = ((y + ky).clamp(0, h as i32 - 1) as usize) * w + (x + kx).clamp(0, w as i32 - 1) as usize;
                                        for c in 0..4 {
                                            acc[c] += planes[c][i] * v;
                                        }
                                        spread += v;
                                    }
                                }
                            }
                            acc[3] /= spread.max(1e-6); // as the shapes that are the same everywhere, whose weights add up to 1
                            if acc[3] >= 1e-4 {
                                for c in 0..3 {
                                    row[x as usize * 3 + c] = (linear_to_srgb(acc[c] / spread.max(1e-6) / acc[3]) * 255.0 + 0.5) as u8;
                                }
                            } else {
                                let p = small.get_pixel(x as u32, y as u32);
                                row[x as usize * 3..x as usize * 3 + 3].copy_from_slice(&p.0);
                            }
                            continue;
                        }
                        for &(kx, ky, v) in taps.iter() {
                            let i = ((y + ky).clamp(0, h as i32 - 1) as usize) * w + (x + kx).clamp(0, w as i32 - 1) as usize;
                            for c in 0..4 {
                                acc[c] += planes[c][i] * v;
                            }
                        }
                        // nothing round here feeds the blur (deep inside what the mask leaves alone): keep the pixel
                        if acc[3] < 1e-4 {
                            let p = small.get_pixel(x as u32, y as u32);
                            row[x as usize * 3..x as usize * 3 + 3].copy_from_slice(&p.0);
                            continue;
                        }
                        for c in 0..3 {
                            row[x as usize * 3 + c] = (linear_to_srgb(acc[c] / acc[3]) * 255.0 + 0.5) as u8;
                        }
                    }
                }
            });
        }
    });
    let blurred = RgbImage::from_raw(w as u32, h as u32, out).expect("the size of the planes");
    if k > 1.0 { image::imageops::resize(&blurred, w0, h0, image::imageops::FilterType::CatmullRom) } else { blurred }
}

/// The picture and its source weights at a smaller size, with the picture shrunk weighted by them, so a pixel on the edge of what the
/// mask covers keeps the colour of the covered side and nothing of the other. None when the weights are all (nearly) 1: nothing to change.
pub(crate) fn shrink_with_feed(img: &RgbImage, src: &[f32], w: u32, h: u32) -> Option<(RgbImage, Vec<f32>)> {
    let (w0, h0) = img.dimensions();
    if src.len() != w0 as usize * h0 as usize || src.iter().all(|&v| v > 0.98) {
        return None;
    }
    if (w, h) == (w0, h0) {
        return Some((img.clone(), src.to_vec()));
    }
    let t = image::imageops::FilterType::Triangle;
    let weights = image::ImageBuffer::<image::Luma<f32>, Vec<f32>>::from_raw(w0, h0, src.to_vec())?;
    let feed = image::imageops::resize(&weights, w, h, t).into_raw();
    let premult = image::ImageBuffer::<image::Rgb<f32>, Vec<f32>>::from_raw(w0, h0, img.as_raw().iter().enumerate().map(|(i, &v)| v as f32 / 255.0 * src[i / 3]).collect())?; // 0..1: the resizer clips float pictures there
    let premult = image::imageops::resize(&premult, w, h, t);
    let plain = image::imageops::resize(img, w, h, t);
    let mut out = plain.clone();
    for (i, p) in out.pixels_mut().enumerate() {
        let m = feed[i];
        if m > 0.02 {
            for c in 0..3 {
                p[c] = (premult.as_raw()[i * 3 + c] / m * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
            }
        }
    }
    Some((out, feed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    /// A dark picture with one small bright dot in the middle.
    fn dot() -> RgbImage {
        let mut i = RgbImage::from_pixel(120, 120, Rgb([20, 20, 20]));
        for y in 54..66 {
            for x in 54..66 {
                i.put_pixel(x, y, Rgb([255, 255, 255]));
            }
        }
        i
    }

    #[test]
    fn a_bright_dot_becomes_the_shape_of_the_opening_and_glow_keeps_it_brighter() {
        let img = dot();
        let round = blur(&img, 20.0, 1, 1.0, None);
        // spread out: the middle is dimmer than the dot was, and a point 15 pixels away has picked up light
        assert!(round.get_pixel(60, 60)[0] < 255 && round.get_pixel(60 + 15, 60)[0] > 60, "{:?} {:?}", round.get_pixel(60, 60), round.get_pixel(75, 60));
        // far outside the radius nothing arrives
        assert!(round.get_pixel(60 + 40, 60)[0] <= 22);
        // a ring is dimmer in its middle than at its edge; a plain disc is the same across
        let ring = blur(&img, 20.0, 3, 1.0, None);
        assert!(ring.get_pixel(60, 60)[0] + 8 < ring.get_pixel(60 + 17, 60)[0], "{} {}", ring.get_pixel(60, 60)[0], ring.get_pixel(77, 60)[0]);
        // glow keeps the shape brighter than no glow does
        let flat = blur(&img, 20.0, 1, 0.0, None);
        assert!(round.get_pixel(70, 60)[0] > flat.get_pixel(70, 60)[0]);
        // a hexagon has corners the disc does not: just outside the flat side direction there is less light than in the corner direction
        let hex = blur(&img, 20.0, 5, 1.0, None);
        let (a, b) = (hex.get_pixel(60 + 19, 60)[0] as i32, hex.get_pixel(60, 60 + 19)[0] as i32);
        assert_ne!(a, b);
        // every shape runs and keeps the picture's size; shape 0 and a tiny radius are the plain blur
        for s in 0..SHAPES.len() as u8 {
            assert_eq!(blur(&img, 10.0, s, 0.5, None).dimensions(), img.dimensions());
        }
        assert_eq!(blur(&img, 0.1, 1, 0.5, None), img);
    }

    /// How far the lit area spreads (in pixels) to the sides and up and down, for a bright dot put at (cx, cy) of a 200 x 200 picture.
    fn spread_of(shape: u8, cx: u32, cy: u32) -> (usize, usize) {
        let mut i = RgbImage::from_pixel(200, 200, Rgb([10, 10, 10]));
        for y in cy - 3..cy + 3 {
            for x in cx - 3..cx + 3 {
                i.put_pixel(x, y, Rgb([255, 255, 255]));
            }
        }
        let b = blur(&i, 24.0, shape, 0.5, None);
        let lit = |x: u32, y: u32| b.get_pixel(x, y)[0] > 40;
        let across = (0..200u32).filter(|x| lit(*x, cy)).count();
        let up_down = (0..200u32).filter(|y| lit(cx, *y)).count();
        (across, up_down)
    }

    #[test]
    fn cat_eye_and_swirly_shapes_are_narrow_across_the_radius_at_the_edge_and_round_in_the_middle() {
        for shape in [9u8, 10] {
            // far to the right of the middle, the radius runs left to right: the spot is narrower that way than up and down
            let (across, up_down) = spread_of(shape, 160, 100);
            assert!(across + 6 < up_down, "shape {shape}: across {across}, up and down {up_down}");
            // at the middle there is no direction to prefer
            let (a, u) = spread_of(shape, 100, 100);
            assert!((a as i32 - u as i32).abs() <= 3, "shape {shape} in the middle: {a} against {u}");
        }
        assert_eq!(blur(&dot(), 10.0, 9, 0.5, None).dimensions(), (120, 120));
    }

    #[test]
    fn a_flat_picture_stays_flat() {
        let flat = RgbImage::from_pixel(80, 60, Rgb([100, 120, 140]));
        let out = blur(&flat, 12.0, 7, 0.8, None);
        assert!(out.pixels().all(|p| (p[0] as i32 - 100).abs() <= 1 && (p[2] as i32 - 140).abs() <= 1));
    }

    /// Bright on the left (what the mask leaves alone), dark on the right (what is blurred).
    fn edge() -> (RgbImage, Vec<f32>) {
        let img = RgbImage::from_fn(120, 60, |x, _| if x < 60 { Rgb([250, 250, 250]) } else { Rgb([20, 20, 20]) });
        let feed = (0..120 * 60).map(|i| if i % 120 < 60 { 0.0 } else { 1.0 }).collect();
        (img, feed)
    }

    #[test]
    fn a_bright_subject_does_not_leave_a_halo_in_the_blurred_background() {
        let (img, feed) = edge();
        for shape in [1u8, 3, 5] {
            let leaky = blur(&img, 16.0, shape, 0.5, None);
            let clean = blur(&img, 16.0, shape, 0.5, Some(&feed));
            assert!(leaky.get_pixel(66, 30)[0] > 60, "without the weights the light spreads in");
            for x in [66u32, 80, 110] {
                let v = clean.get_pixel(x, 30)[0];
                assert!((14..=26).contains(&v), "shape {shape}: the background at {x} keeps its own colour (20): {v}");
            }
        }
    }
}
