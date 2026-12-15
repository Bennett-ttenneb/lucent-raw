//! 16-bit pictures for export. The edits that decide banding (turn, lens, crop, resize, white balance, exposure, tone,
//! curves, colour) run on 16-bit samples. The other stages only know 8-bit; they run on an 8-bit copy and only what
//! they changed is added back onto the 16-bit picture (`lift`).
use image::{ImageBuffer, Primitive, Rgb, RgbImage};

pub type Buf<T> = ImageBuffer<Rgb<T>, Vec<T>>;
pub type Img16 = Buf<u16>;

/// A sample of a picture: 8 or 16 bits. The generic edits are written once and run for both.
pub trait Sample: Primitive + Into<f32> + Send + Sync + 'static {
    /// The largest value, as a float.
    const MAX: f32;
    /// Round to the nearest value, clamped to the range.
    fn from_f32(v: f32) -> Self;
    /// The value as a table index.
    fn idx(self) -> usize;
}
impl Sample for u8 {
    const MAX: f32 = 255.0;
    fn from_f32(v: f32) -> u8 {
        (v + 0.5) as u8
    }
    fn idx(self) -> usize {
        self as usize
    }
}
impl Sample for u16 {
    const MAX: f32 = 65535.0;
    fn from_f32(v: f32) -> u16 {
        (v + 0.5) as u16
    }
    fn idx(self) -> usize {
        self as usize
    }
}

pub fn to8(img: &Img16) -> RgbImage {
    let raw = img.as_raw().iter().map(|&v| ((v as u32 + 128) / 257) as u8).collect();
    RgbImage::from_raw(img.width(), img.height(), raw).expect("same size")
}

pub fn to16(img: &RgbImage) -> Img16 {
    let raw = img.as_raw().iter().map(|&v| v as u16 * 257).collect();
    Img16::from_raw(img.width(), img.height(), raw).expect("same size")
}

/// Run an 8-bit stage on a 16-bit picture. The stage sees an 8-bit copy; what it changed (in 8-bit steps) is added to the
/// 16-bit samples, so pixels it left alone keep every bit.
/// shortcut: a smooth change made by the stage (a gradient mask) is still in 8-bit steps, so it can band by up to one step
/// where it works; the picture under it stays smooth. Upgrade a stage to 16-bit when that shows.
pub fn lift(base: &Img16, stage: impl FnOnce(&RgbImage) -> RgbImage) -> Img16 {
    lift_try(base, |p| Ok::<_, ()>(stage(p))).unwrap_or_else(|_| base.clone())
}

/// `lift` for a stage that can fail.
pub fn lift_try<E>(base: &Img16, stage: impl FnOnce(&RgbImage) -> Result<RgbImage, E>) -> Result<Img16, E> {
    let b8 = to8(base);
    let o8 = stage(&b8)?;
    Ok(add_delta(base, &b8, &o8))
}

/// Like `lift`, for a stage that adds a frame around the picture (a border, a caption): the photo's rectangle keeps its
/// 16 bits and the frame, which is flat colour and text, is the 8-bit result widened.
pub fn lift_frame<E>(base: &Img16, stage: impl FnOnce(&RgbImage) -> Result<RgbImage, E>) -> Result<Img16, E> {
    let b8 = to8(base);
    let o8 = stage(&b8)?;
    if o8.dimensions() == b8.dimensions() {
        return Ok(add_delta(base, &b8, &o8));
    }
    let side = (o8.width().saturating_sub(b8.width())) / 2;
    let mut out = to16(&o8);
    for y in 0..base.height() {
        for x in 0..base.width() {
            if x + side < out.width() && y + side < out.height() {
                out.put_pixel(x + side, y + side, *base.get_pixel(x, y));
            }
        }
    }
    Ok(out)
}

fn add_delta(base: &Img16, b8: &RgbImage, o8: &RgbImage) -> Img16 {
    if o8.dimensions() != b8.dimensions() {
        return to16(o8); // a stage that changed the size: nothing to add onto
    }
    let raw = base
        .as_raw()
        .iter()
        .zip(b8.as_raw().iter().zip(o8.as_raw()))
        .map(|(&v, (&a, &b))| if a == b { v } else { (v as i32 + (b as i32 - a as i32) * 257).clamp(0, 65535) as u16 })
        .collect();
    Img16::from_raw(base.width(), base.height(), raw).expect("same size")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene() -> RgbImage {
        RgbImage::from_fn(120, 80, |x, y| Rgb([(40 + x) as u8, (30 + y * 2) as u8, (200 - x) as u8]))
    }
    fn close(a: &RgbImage, b: &RgbImage) -> u8 {
        assert_eq!(a.dimensions(), b.dimensions());
        a.as_raw().iter().zip(b.as_raw()).map(|(&p, &q)| p.abs_diff(q)).max().unwrap()
    }

    #[test]
    fn the_tone_stage_gives_the_same_picture_in_16_bits_as_in_8() {
        let r = crate::develop::Recipe { exposure: 0.4, contrast: 25.0, saturation: 20.0, temperature: 15.0, ..Default::default() };
        let img = scene();
        let eight = crate::develop::apply_tone(&img, &r);
        let sixteen = to8(&crate::develop::apply_tone_t(&to16(&img), &r));
        assert!(close(&eight, &sixteen) <= 1, "tone differs by {}", close(&eight, &sixteen));
    }

    #[test]
    fn the_turn_the_lens_and_the_crop_give_the_same_picture_in_16_bits_as_in_8() {
        let g = crate::geometry::Geometry { quarter_turns: 1, rotate: 3.0, distortion: 10.0, ..Default::default() };
        let c = crate::develop::Crop { aspect: "1:1".into(), angle: 4.0, rect: None };
        let img = scene();
        let eight = crate::develop::apply_crop(&crate::geometry::apply_geometry(&img, &g), &c);
        let sixteen = to8(&crate::develop::apply_crop(&crate::geometry::apply_geometry(&to16(&img), &g), &c));
        assert!(close(&eight, &sixteen) <= 1, "geometry differs by {}", close(&eight, &sixteen));
    }

    #[test]
    fn eight_to_sixteen_and_back_is_exact() {
        let img = RgbImage::from_fn(16, 16, |x, y| Rgb([(x * 16) as u8, (y * 16) as u8, 255]));
        assert_eq!(to8(&to16(&img)), img);
        assert_eq!(to16(&img).get_pixel(0, 0)[2], 65535);
    }

    #[test]
    fn a_stage_that_changes_nothing_keeps_every_bit() {
        let img = Img16::from_fn(8, 8, |x, y| Rgb([(x * 1000 + 3) as u16, (y * 900 + 7) as u16, 12345]));
        assert_eq!(lift(&img, |p| p.clone()), img);
    }

    #[test]
    fn a_stage_that_brightens_adds_its_change_and_keeps_the_low_bits() {
        let img = Img16::from_fn(8, 8, |_, _| Rgb([20000u16 + 5, 20000, 20000]));
        let out = lift(&img, |p| RgbImage::from_fn(p.width(), p.height(), |x, y| Rgb([p.get_pixel(x, y)[0] + 10, p.get_pixel(x, y)[1], p.get_pixel(x, y)[2]])));
        assert_eq!(out.get_pixel(0, 0)[0], 20005 + 2570);
        assert_eq!(out.get_pixel(0, 0)[1], 20000);
    }

    #[test]
    fn a_frame_keeps_the_photos_bits_and_widens_the_border_colour() {
        let img = Img16::from_fn(4, 4, |_, _| Rgb([1234, 2345, 3456]));
        let out = lift_frame(&img, |p| {
            let mut o = RgbImage::from_pixel(p.width() + 4, p.height() + 4, Rgb([255, 255, 255]));
            image::imageops::replace(&mut o, p, 2, 2);
            Ok::<_, ()>(o)
        })
        .unwrap();
        assert_eq!(out.dimensions(), (8, 8));
        assert_eq!(*out.get_pixel(0, 0), Rgb([65535, 65535, 65535]));
        assert_eq!(*out.get_pixel(2, 2), Rgb([1234, 2345, 3456]));
    }
}
