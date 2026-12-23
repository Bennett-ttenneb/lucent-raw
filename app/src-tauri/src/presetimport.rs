//! Presets made by other programs: Lightroom and Camera Raw `.xmp` presets, and Lightroom's older `.lrtemplate` files.
//! Only the settings that mean the same here are taken (tone, presence, colour mixer, tone curve); the rest is left out, and the
//! preset's groups say which ones it carries, so applying it changes nothing else.

use crate::develop::Recipe;
use crate::xmp::{self, Crs};

/// The biggest preset file that is read.
const MAX_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug)]
pub struct Imported {
    pub name: String,
    pub groups: Vec<String>,
    pub recipe: Recipe,
    /// settings the file has that Lucent Raw does not use, by the name Lightroom gives them (bookkeeping entries are not counted)
    pub left_out: Vec<String>,
}

/// The settings that are taken, and entries that only describe the preset or the crop (which is left out on purpose).
fn is_used_or_bookkeeping(k: &str) -> bool {
    const USED: [&str; 12] = ["Exposure2012", "Contrast2012", "Highlights2012", "Shadows2012", "Whites2012", "Blacks2012", "Texture", "Clarity2012", "Dehaze", "Vibrance", "Saturation", "ToneCurvePV2012"];
    const SKIP_PREFIX: [&str; 10] = ["Supports", "Version", "ProcessVersion", "Name", "UUID", "Group", "Cluster", "HasSettings", "Crop", "HasCrop"];
    USED.contains(&k)
        || ["HueAdjustment", "SaturationAdjustment", "LuminanceAdjustment"].iter().any(|p| k.starts_with(p) && ["Red", "Orange", "Yellow", "Green", "Aqua", "Blue", "Purple", "Magenta"].contains(&&k[p.len()..]))
        || SKIP_PREFIX.iter().any(|p| k.starts_with(p))
        || k.starts_with("ToneCurveName")
        || k == "id" || k == "internalName" || k == "title" || k == "type" || k == "value" || k == "version" || k == "settings" || k == "Description" || k == "CameraModelRestriction"
}

fn left_out(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for n in names {
        if n.is_empty() || is_used_or_bookkeeping(&n) {
            continue;
        }
        let shown = n.trim_end_matches("2012").trim_end_matches("2010").to_string();
        if !out.contains(&shown) {
            out.push(shown);
        }
    }
    out
}

/// A preset from a file's text. `ext` is the file's extension, `stem` its name without it (used when the preset has no name inside).
pub fn read(text: &str, ext: &str, stem: &str) -> Result<Imported, String> {
    if text.len() > MAX_BYTES {
        return Err("it is too big to be a preset".into());
    }
    let mut names: Vec<String> = vec![];
    let (crs, name) = match ext.to_ascii_lowercase().as_str() {
        "xmp" => {
            names = xmp::crs_names(text);
            let sc = xmp::parse(text)?;
            (sc.crs.ok_or("it has no Lightroom develop settings in it")?, xmp::preset_name(text))
        }
        "lrtemplate" => {
            names = lrtemplate_keys(text);
            lrtemplate(text)?
        }
        _ => return Err("only .xmp and .lrtemplate presets can be imported".into()),
    };
    let mut crs = crs;
    crs.crop = None; // a preset does not cut the picture
    let mut groups = vec![];
    let any = |v: &[Option<f32>]| v.iter().any(|x| x.is_some());
    if [crs.exposure, crs.contrast, crs.highlights, crs.shadows, crs.whites, crs.blacks].iter().any(|x| x.is_some()) {
        groups.push("tone".to_string());
    }
    if [crs.texture, crs.clarity, crs.dehaze, crs.vibrance, crs.saturation].iter().any(|x| x.is_some()) {
        groups.push("presence".into());
    }
    if crs.curve.is_some() {
        groups.push("curve".into());
    }
    if any(&crs.hue) || any(&crs.sat) || any(&crs.lum) {
        groups.push("mixer".into());
    }
    if groups.is_empty() {
        return Err("none of its settings are ones Lucent Raw has (it can read tone, presence, colour mixer and tone curve)".into());
    }
    let recipe = crs.apply_to(&Recipe::default());
    let name = name.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| stem.trim().to_string());
    Ok(Imported { name: if name.is_empty() { "Imported preset".into() } else { name }, groups, recipe, left_out: left_out(names.into_iter()) })
}

/// Every `Key = value` name inside an `.lrtemplate`'s settings table.
fn lrtemplate_keys(text: &str) -> Vec<String> {
    let (mut in_settings, mut depth) = (false, 0i32);
    let mut out = vec![];
    for line in text.lines() {
        let l = line.trim();
        if !in_settings {
            in_settings = l.starts_with("settings") && l.contains('{');
            continue;
        }
        if depth == 0 {
            if l.starts_with('}') {
                break;
            }
            if let Some((k, _)) = l.split_once('=') {
                out.push(k.trim().to_string());
            }
        }
        depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
    }
    out
}

/// The Lua table of an `.lrtemplate`: `title = "…"` and, inside `settings = { … }`, lines such as `Exposure2012 = 0.5,`.
fn lrtemplate(text: &str) -> Result<(Crs, Option<String>), String> {
    let mut name = None;
    let mut values: std::collections::HashMap<String, f32> = Default::default();
    let mut points: Vec<f32> = vec![];
    let (mut in_settings, mut in_curve) = (false, false);
    for line in text.lines() {
        let l = line.trim();
        if in_curve {
            if l.starts_with('}') {
                in_curve = false;
            } else {
                points.extend(l.split(',').filter_map(|v| v.trim().parse::<f32>().ok()));
            }
            continue;
        }
        if !in_settings {
            if name.is_none() && l.starts_with("title") {
                name = l.split_once('=').map(|(_, v)| v.trim().trim_end_matches(',').trim_matches('"').to_string());
            }
            if l.starts_with("settings") && l.contains('{') {
                in_settings = true;
            }
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            let (k, v) = (k.trim(), v.trim().trim_end_matches(','));
            if k == "ToneCurvePV2012" && v.starts_with('{') {
                in_curve = !v.contains('}');
                let inner = v.trim_start_matches('{').trim_end_matches('}');
                points.extend(inner.split(',').filter_map(|p| p.trim().parse::<f32>().ok()));
            } else if let Ok(n) = v.parse::<f32>() {
                if n.is_finite() {
                    values.insert(k.to_string(), n);
                }
            }
        }
    }
    if values.is_empty() && points.is_empty() {
        return Err("it has no settings in it".into());
    }
    let pairs: Vec<[f32; 2]> = points.chunks_exact(2).map(|p| [p[0], p[1]]).collect();
    Ok((xmp::crs_from_values(&|k| values.get(k).copied(), pairs), name.filter(|n| !n.is_empty())))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LRT: &str = r#"
s = {
	id = "1234",
	internalName = "Warm",
	title = "Warm Glow",
	type = "Develop",
	value = {
		settings = {
			Contrast2012 = 15,
			Exposure2012 = 0.35,
			HueAdjustmentOrange = 8,
			SaturationAdjustmentBlue = -20,
			Shadows2012 = 30,
			ToneCurvePV2012 = {
				0,
				0,
				64,
				50,
				192,
				210,
				255,
				255,
			},
			Vibrance = 12,
			WhiteBalance = "As Shot",
		},
	},
	version = 0,
}
"#;

    #[test]
    fn what_a_preset_has_that_is_not_taken_is_listed_but_what_is_taken_is_not() {
        let with_grain = LRT.replace("Vibrance = 12,", "Vibrance = 12,\n\t\t\tGrainAmount = 30,\n\t\t\tPostCropVignetteAmount = -20,");
        let p = read(&with_grain, "lrtemplate", "file").unwrap();
        assert_eq!(p.left_out, vec!["GrainAmount", "PostCropVignetteAmount", "WhiteBalance"]);
        let xmp = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description xmlns:crs="http://ns.adobe.com/camera-raw-settings/1.0/" crs:Name="Moody" crs:Exposure2012="+0.5" crs:SplitToningShadowHue="220" crs:SupportsAmount="True" crs:Version="15.0"/></rdf:RDF></x:xmpmeta>"#;
        let q = read(xmp, "xmp", "f").unwrap();
        assert_eq!(q.left_out, vec!["SplitToningShadowHue"]);
    }

    #[test]
    fn an_lrtemplate_gives_its_name_groups_and_settings() {
        let p = read(LRT, "lrtemplate", "file").unwrap();
        assert_eq!(p.name, "Warm Glow");
        assert_eq!(p.groups, vec!["tone", "presence", "curve", "mixer"]);
        assert_eq!(p.recipe.exposure, 0.35);
        assert_eq!(p.recipe.shadows, 30.0);
        assert_eq!(p.recipe.vibrance, 12.0);
        assert_eq!(p.recipe.hsl.hue[1], 8.0);
        assert_eq!(p.recipe.hsl.sat[5], -20.0);
        assert_eq!(p.recipe.curve.len(), 2);
    }

    #[test]
    fn an_xmp_preset_is_read_and_a_crop_in_it_is_ignored() {
        let x = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
<rdf:Description rdf:about="" xmlns:crs="http://ns.adobe.com/camera-raw-settings/1.0/" crs:Exposure2012="+0.50" crs:Contrast2012="+10"
 crs:HasCrop="True" crs:CropTop="0.1" crs:CropLeft="0.1" crs:CropBottom="0.9" crs:CropRight="0.9" crs:CropAngle="0">
<crs:Name><rdf:Alt><rdf:li xml:lang="x-default">Punchy</rdf:li></rdf:Alt></crs:Name></rdf:Description></rdf:RDF></x:xmpmeta>"#;
        let p = read(x, "XMP", "file").unwrap();
        assert_eq!(p.name, "Punchy");
        assert_eq!(p.groups, vec!["tone"]);
        assert!(p.recipe.crop.rect.is_none());
    }

    #[test]
    fn files_that_are_not_presets_are_refused_with_a_reason() {
        assert!(read("not xml", "xmp", "a").is_err());
        assert!(read("s = { title = \"x\", value = { settings = { WhiteBalance = \"As Shot\", }, }, }", "lrtemplate", "a").is_err());
        assert!(read(LRT, "txt", "a").unwrap_err().contains("only .xmp"));
        let name_less = read(&LRT.replace("title = \"Warm Glow\",", ""), "lrtemplate", "My file").unwrap();
        assert_eq!(name_less.name, "My file");
    }
}
