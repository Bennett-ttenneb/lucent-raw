//! Learn my style: for each photo the person has edited, a small fingerprint of the untouched picture (how bright it is, how its
//! tones spread, its colour cast) is kept beside the sliders they chose. A new photo is matched to the closest fingerprints, and the
//! suggestion is the blend of how those were edited. It runs on the computer, needs no model file, and a suggestion can be
//! explained: "these are the photos it looked most like".

use image::{imageops::FilterType, RgbImage};

pub const N: usize = 12;
/// the sliders that are learned: temperature, tint, exposure, contrast, highlights, shadows, whites, blacks, texture, clarity, dehaze, vibrance, saturation
pub const P: usize = 13;
/// fewer edited photos than this is too little to learn from
pub const MIN_PHOTOS: usize = 15;
const K: usize = 7;

pub type Feat = [f32; N];
pub type Params = [f32; P];

/// The fingerprint of an untouched picture: seven points of its brightness spread, its colour cast (two numbers), how colourful it is,
/// how much contrast it has, and how much of it is nearly white.
pub fn features(img: &RgbImage) -> Feat {
    let long = img.width().max(img.height()).max(1);
    let small;
    let img = if long > 96 {
        let k = 96.0 / long as f32;
        small = image::imageops::resize(img, ((img.width() as f32 * k) as u32).max(1), ((img.height() as f32 * k) as u32).max(1), FilterType::Triangle);
        &small
    } else {
        img
    };
    let n = (img.width() * img.height()).max(1) as f32;
    let mut lum = Vec::with_capacity(n as usize);
    let (mut cast_rg, mut cast_bg, mut sat, mut white) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for p in img.pixels() {
        let [r, g, b] = [p[0] as f32, p[1] as f32, p[2] as f32];
        let l = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0;
        lum.push(l);
        cast_rg += ((r + 1.0) / (g + 1.0)).ln();
        cast_bg += ((b + 1.0) / (g + 1.0)).ln();
        let mx = r.max(g).max(b);
        sat += if mx > 0.0 { (mx - r.min(g).min(b)) / mx } else { 0.0 };
        if l > 0.98 {
            white += 1.0;
        }
    }
    let mean = lum.iter().sum::<f32>() / n;
    let sd = (lum.iter().map(|l| (l - mean) * (l - mean)).sum::<f32>() / n).sqrt();
    lum.sort_by(|a, b| a.total_cmp(b));
    let at = |q: f32| lum.get(((lum.len() as f32 - 1.0) * q) as usize).copied().unwrap_or(0.0);
    [at(0.02), at(0.10), at(0.25), at(0.50), at(0.75), at(0.90), at(0.98), cast_rg / n, cast_bg / n, sat / n, sd, white / n]
}

/// The learned sliders of a recipe, in the order of `P`.
pub fn params_of(r: &crate::develop::Recipe) -> Params {
    [r.temperature, r.tint, r.exposure, r.contrast, r.highlights, r.shadows, r.whites, r.blacks, r.texture, r.clarity, r.dehaze, r.vibrance, r.saturation]
}

/// One edited photo: what its untouched picture looked like and what was done to it.
#[derive(Clone)]
pub struct Sample {
    pub feat: Feat,
    pub params: Params,
}

pub struct Suggestion {
    pub params: Params,
    /// how many photos it was blended from
    pub matched: usize,
}

/// The suggestion for a picture with fingerprint `q`: the average of the edits of the closest samples, the closer the more it counts.
pub fn suggest(samples: &[Sample], q: &Feat) -> Option<Suggestion> {
    if samples.len() < MIN_PHOTOS {
        return None;
    }
    // each fingerprint number counts the same whatever its scale
    let n = samples.len() as f32;
    let mut mean = [0.0f32; N];
    let mut sd = [0.0f32; N];
    for s in samples {
        for i in 0..N {
            mean[i] += s.feat[i] / n;
        }
    }
    for s in samples {
        for i in 0..N {
            sd[i] += (s.feat[i] - mean[i]).powi(2) / n;
        }
    }
    for v in sd.iter_mut() {
        *v = v.sqrt().max(0.01);
    }
    let dist = |a: &Feat| -> f32 { (0..N).map(|i| ((a[i] - q[i]) / sd[i]).powi(2)).sum::<f32>().sqrt() };
    let mut near: Vec<(f32, &Sample)> = samples.iter().map(|s| (dist(&s.feat), s)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(K);
    let mut out = [0.0f32; P];
    let mut total = 0.0;
    for (d, s) in &near {
        let w = 1.0 / (d + 0.25);
        total += w;
        for i in 0..P {
            out[i] += s.params[i] * w;
        }
    }
    for v in out.iter_mut() {
        *v /= total;
    }
    Some(Suggestion { params: out, matched: near.len() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn flat(v: u8) -> RgbImage {
        RgbImage::from_pixel(40, 30, Rgb([v, v, v]))
    }

    #[test]
    fn a_brighter_picture_has_a_higher_middle_and_a_warmer_one_a_redder_cast() {
        assert!(features(&flat(200))[3] > features(&flat(60))[3]);
        let warm = RgbImage::from_pixel(40, 30, Rgb([200, 150, 100]));
        assert!(features(&warm)[7] > features(&flat(150))[7]);
        assert!(features(&warm)[8] < 0.0);
    }

    fn sample(level: u8, exposure: f32) -> Sample {
        let mut params = [0.0; P];
        params[2] = exposure;
        Sample { feat: features(&flat(level)), params }
    }

    #[test]
    fn a_dark_photo_is_suggested_what_was_done_to_dark_photos_and_a_bright_one_what_was_done_to_bright_ones() {
        // dark photos were lifted by a stop, bright ones pulled down a little
        let mut s: Vec<Sample> = (0..10).map(|i| sample(40 + i, 1.0)).collect();
        s.extend((0..10).map(|i| sample(210 + i, -0.5)));
        let dark = suggest(&s, &features(&flat(45))).unwrap();
        let bright = suggest(&s, &features(&flat(215))).unwrap();
        assert!((dark.params[2] - 1.0).abs() < 0.05, "{}", dark.params[2]);
        assert!((bright.params[2] + 0.5).abs() < 0.05, "{}", bright.params[2]);
        assert_eq!(dark.matched, K);
    }

    #[test]
    fn too_few_edited_photos_give_no_suggestion() {
        let s: Vec<Sample> = (0..MIN_PHOTOS - 1).map(|i| sample(100 + i as u8, 0.3)).collect();
        assert!(suggest(&s, &features(&flat(100))).is_none());
    }
}
