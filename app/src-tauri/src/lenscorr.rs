//! The lens-profile database: which lens took a photo, and the numbers that correct its distortion, colour fringes and dark corners.
//!
//! The data is the Lensfun database (https://lensfun.github.io, CC BY-SA 3.0), turned into `resources/lensfun.json` by
//! `tools/make-lens-db.mjs`. The numbers are used the way Lensfun uses them (see geometry.rs for the sums); this file only finds the
//! right lens and the numbers for the focal length and aperture of one photo.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::geometry::LensProfile;

#[derive(Deserialize)]
struct Db {
    mounts: HashMap<String, Vec<String>>,
    /// (maker, model, mount, crop factor)
    cameras: Vec<(String, String, String, f32)>,
    lenses: Vec<Lens>,
}

#[derive(Deserialize)]
struct Lens {
    k: String,
    n: String,
    m: Vec<String>,
    c: f32,
    a: f32,
    /// focal, model (3 PTLens, 5 two-term), a, b, c
    #[serde(default)]
    d: Vec<[f32; 5]>,
    /// focal, model (1 plain, 3 cubic), red scale, blue scale, red c, blue c, red b, blue b
    #[serde(default)]
    t: Vec<[f32; 8]>,
    /// focal, aperture, k1, k2, k3
    #[serde(default)]
    v: Vec<[f32; 5]>,
}

fn db() -> &'static Db {
    static DB: OnceLock<Db> = OnceLock::new();
    DB.get_or_init(|| serde_json::from_slice(include_bytes!("../resources/lensfun.json")).expect("the lens database in the program is valid"))
}

/// A lens the search found, shown to the person.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LensHit {
    pub name: String,
    pub score: f32,
}

/// The lens as the person sees it: the maker's name once, the way the database spells the model.
fn full_name(l: &Lens) -> String {
    let (k, n) = (l.k.trim(), l.n.trim());
    if k.is_empty() || n.to_lowercase().starts_with(&k.to_lowercase()) || alnum(n).starts_with(&alnum(k)) {
        n.to_string()
    } else {
        format!("{k} {n}")
    }
}

fn alnum(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect()
}

/// The words and numbers of a name, lower case. "EF24-70mm f/2.8L II USM" is ef, 24, 70, mm, f, 2.8, l, ii, usm.
fn tokens(s: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut cur = String::new();
    let mut digits = false;
    let flush = |cur: &mut String, out: &mut HashSet<String>| {
        let t = cur.trim_matches('.').to_string();
        if !t.is_empty() && t != "mm" && t != "f" && t != "lens" {
            out.insert(t);
        }
        cur.clear();
    };
    for ch in s.to_lowercase().chars() {
        let is_digit = ch.is_ascii_digit() || (ch == '.' && digits);
        if ch.is_alphanumeric() || is_digit {
            if !cur.is_empty() && ch.is_ascii_digit() != digits && !(ch == '.') {
                flush(&mut cur, &mut out);
            }
            digits = ch.is_ascii_digit() || (ch == '.' && digits);
            cur.push(ch);
        } else {
            flush(&mut cur, &mut out);
            digits = false;
        }
    }
    flush(&mut cur, &mut out);
    out
}

/// The camera as the database knows it: the model without the maker's name in front of it, letters and digits only.
fn camera_key(make: &str, model: &str) -> String {
    let m = alnum(model);
    let mk = alnum(make.split_whitespace().next().unwrap_or(""));
    if !mk.is_empty() && m.starts_with(&mk) && m.len() > mk.len() {
        m[mk.len()..].to_string()
    } else {
        m
    }
}

/// (mount, crop factor) of a camera, if the database has it.
fn find_camera(make: &str, model: &str) -> Option<(&'static str, f32)> {
    let want = camera_key(make, model);
    if want.is_empty() {
        return None;
    }
    db().cameras.iter().find(|(mk, md, _, _)| camera_key(mk, md) == want).map(|(_, _, mount, crop)| (mount.as_str(), *crop))
}

/// The mounts a lens may have to fit this camera: its own and everything it takes with an adapter.
fn mounts_for(mount: &str) -> HashSet<&str> {
    let mut set: HashSet<&str> = HashSet::from([mount]);
    if let Some(c) = db().mounts.get(mount) {
        set.extend(c.iter().map(|s| s.as_str()));
    }
    set
}

fn score(want: &HashSet<String>, lens: &Lens) -> f32 {
    let have = tokens(&format!("{} {}", lens.k, lens.n));
    let maker = tokens(&lens.k);
    // the maker's name is in the lens's name in the database but often not in the file's
    let want: HashSet<&String> = want.iter().filter(|t| !maker.contains(*t)).collect();
    let have: HashSet<&String> = have.iter().filter(|t| !maker.contains(*t)).collect();
    if want.is_empty() || have.is_empty() {
        return 0.0;
    }
    let common = want.intersection(&have).count() as f32;
    // the numbers (focal length, aperture) must agree: a 24-70 is not a 24-105
    let num = |s: &HashSet<&String>| s.iter().filter(|t| t.chars().next().is_some_and(|c| c.is_ascii_digit())).map(|t| t.to_string()).collect::<HashSet<String>>();
    let (nw, nh) = (num(&want), num(&have));
    if !nw.is_empty() && !nh.is_empty() && nw.intersection(&nh).count() < nw.len().min(nh.len()) {
        return 0.0;
    }
    common / (want.len() + have.len()) as f32 * 2.0
}

fn focal_range(l: &Lens) -> Option<(f32, f32)> {
    let f: Vec<f32> = l.d.iter().map(|x| x[0]).chain(l.t.iter().map(|x| x[0])).chain(l.v.iter().map(|x| x[0])).collect();
    Some((f.iter().cloned().fold(f32::MAX, f32::min), f.iter().cloned().fold(0.0, f32::max))).filter(|(lo, hi)| lo.is_finite() && *hi > 0.0)
}

/// The best lenses in the database for a lens name from a photo, best first. `camera` limits them to lenses that fit its mount.
pub fn search(lens_name: &str, camera: Option<(&str, &str)>, limit: usize) -> Vec<LensHit> {
    let want = tokens(lens_name);
    if want.is_empty() {
        return Vec::new();
    }
    let allowed = camera.and_then(|(mk, md)| find_camera(mk, md)).map(|(mount, _)| mounts_for(mount));
    let mut hits: Vec<LensHit> = db()
        .lenses
        .iter()
        .filter(|l| allowed.as_ref().is_none_or(|a| l.m.is_empty() || l.m.iter().any(|m| a.contains(m.as_str()))))
        .map(|l| LensHit { name: full_name(l), score: score(&want, l) })
        .filter(|h| h.score > 0.0)
        .collect();
    hits.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.name.len().cmp(&b.name.len())));
    hits.dedup_by(|a, b| a.name == b.name);
    hits.truncate(limit);
    hits
}

/// Between two rows that bracket `x` (rows sorted by their first number): the weight of the second one, and the two rows.
fn bracket<T: Copy>(rows: &[T], key: impl Fn(&T) -> f32, x: f32) -> Option<(T, T, f32)> {
    let first = *rows.first()?;
    let last = *rows.last()?;
    if x <= key(&first) {
        return Some((first, first, 0.0));
    }
    if x >= key(&last) {
        return Some((last, last, 0.0));
    }
    let i = rows.iter().position(|r| key(r) >= x)?;
    let (lo, hi) = (rows[i - 1], rows[i]);
    let span = key(&hi) - key(&lo);
    Some((lo, hi, if span > 0.0 { (x - key(&lo)) / span } else { 0.0 }))
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// The profile of the lens named `name` (as `search` gives it) for a photo taken at `focal` mm and f/`aperture` on `camera`.
pub fn profile_for(name: &str, camera: Option<(&str, &str)>, focal: Option<f64>, aperture: Option<f64>) -> Option<LensProfile> {
    let lens = db().lenses.iter().find(|l| full_name(l) == name)?;
    // a lens measured on one sensor is used on another through the two crop factors
    let crop = camera.and_then(|(mk, md)| find_camera(mk, md)).map(|(_, c)| c).unwrap_or(lens.c);
    let focal = focal.map(|f| f as f32).filter(|f| *f > 0.0).or_else(|| focal_range(lens).map(|(lo, hi)| (lo + hi) / 2.0))?;
    let mut p = LensProfile { name: name.to_string(), crop, cal_crop: lens.c, cal_aspect: lens.a.max(1.0), ..LensProfile::default() };
    if let Some((lo, hi, t)) = bracket(&lens.d, |r| r[0], focal) {
        // a lens measured with two different forms at its two ends cannot be blended: the nearer one is used
        let pick = if t < 0.5 { lo } else { hi };
        p.dist_model = pick[1] as u8;
        if lo[1] == hi[1] {
            p.dist = [lerp(lo[2], hi[2], t), lerp(lo[3], hi[3], t), lerp(lo[4], hi[4], t)];
        } else {
            p.dist = [pick[2], pick[3], pick[4]];
        }
    }
    if let Some((lo, hi, t)) = bracket(&lens.t, |r| r[0], focal) {
        let pick = if t < 0.5 { lo } else { hi };
        p.tca_model = pick[1] as u8;
        for i in 0..6 {
            p.tca[i] = if lo[1] == hi[1] { lerp(lo[2 + i], hi[2 + i], t) } else { pick[2 + i] };
        }
    }
    if !lens.v.is_empty() {
        let mut focals: Vec<f32> = lens.v.iter().map(|r| r[0]).collect();
        focals.dedup();
        // at one focal length: between the two measured apertures that bracket this one (the middle of the range if it is not known)
        let at = |f: f32| -> Option<[f32; 3]> {
            let rows: Vec<[f32; 5]> = lens.v.iter().filter(|r| r[0] == f).cloned().collect();
            let wanted = aperture.map(|a| a as f32).filter(|a| *a > 0.0).unwrap_or_else(|| rows.get(rows.len() / 2).map_or(5.6, |r| r[1]));
            let (lo, hi, t) = bracket(&rows, |r| r[1], wanted)?;
            Some([lerp(lo[2], hi[2], t), lerp(lo[3], hi[3], t), lerp(lo[4], hi[4], t)])
        };
        if let Some((fl, fh, t)) = bracket(&focals, |f| *f, focal) {
            if let (Some(a), Some(b)) = (at(fl), at(fh)) {
                p.has_vig = true;
                p.vig = [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)];
            }
        }
    }
    (p.dist_model != 0 || p.tca_model != 0 || p.has_vig).then_some(p)
}

/// The lens a photo was taken with, found by the camera and lens names in its file, and its profile. Only a close match counts: a wrong
/// profile is worse than none.
pub fn find(make: Option<&str>, model: Option<&str>, lens: Option<&str>, focal: Option<f64>, aperture: Option<f64>) -> Option<LensProfile> {
    let camera = make.zip(model);
    let hit = match lens.map(str::trim).filter(|l| !l.is_empty()) {
        Some(l) => search(l, camera, 1).into_iter().next().filter(|h| h.score >= 0.6),
        // a camera with its lens built in: the database has the lens under the camera's name
        None => {
            let (mk, md) = camera?;
            let key = camera_key(mk, md);
            db().lenses.iter().find(|l| key.len() > 3 && alnum(&l.n).contains(&key)).map(|l| LensHit { name: full_name(l), score: 1.0 })
        }
    }?;
    profile_for(&hit.name, camera, focal, aperture)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_database_is_in_the_program_and_knows_common_cameras_and_lenses() {
        assert!(db().lenses.len() > 1000 && db().cameras.len() > 800);
        let (mount, crop) = find_camera("Canon", "Canon EOS 5D Mark III").expect("a full-frame Canon");
        assert_eq!((mount, crop), ("Canon EF", 1.0));
        assert_eq!(find_camera("NIKON CORPORATION", "NIKON D850").map(|c| c.1), Some(1.0));
        assert!(find_camera("Canon", "Canon EOS Nothing 1").is_none());
    }

    #[test]
    fn a_lens_name_as_cameras_write_it_finds_the_lens_in_the_database() {
        let canon = search("EF24-70mm f/2.8L II USM", Some(("Canon", "Canon EOS 5D Mark III")), 3);
        assert_eq!(canon.first().map(|h| h.name.as_str()), Some("Canon EF 24-70mm f/2.8L II USM"), "{canon:?}");
        // a different range is not it
        let other = search("EF24-105mm f/4L IS USM", Some(("Canon", "Canon EOS 5D Mark III")), 1);
        assert!(other.first().is_some_and(|h| h.name.contains("24-105")), "{other:?}");
        // a lens that does not fit the camera's mount is not offered
        assert!(search("EF24-70mm f/2.8L II USM", Some(("Nikon", "NIKON D850")), 5).iter().all(|h| !h.name.starts_with("Canon EF 24-70mm f/2.8L II")));
    }

    #[test]
    fn the_numbers_are_worked_out_between_the_focal_lengths_that_were_measured() {
        let cam = Some(("Canon", "Canon EOS 5D Mark III"));
        let at35 = profile_for("Canon EF 24-70mm f/2.8L II USM", cam, Some(35.0), Some(2.8)).unwrap();
        assert_eq!((at35.dist_model, at35.tca_model, at35.has_vig), (3, 3, true));
        assert!((at35.dist[0] - 0.01668).abs() < 1e-5 && (at35.dist[1] + 0.04154).abs() < 1e-5, "35 mm is a measured point: {:?}", at35.dist);
        let at42 = profile_for("Canon EF 24-70mm f/2.8L II USM", cam, Some(42.5), Some(2.8)).unwrap();
        assert!(at42.dist[0] < at35.dist[0] && at42.dist[0] > -0.00223, "between 35 mm and 50 mm: {:?}", at42.dist);
        // outside what was measured the nearest is used, not a guess beyond it
        let wide = profile_for("Canon EF 24-70mm f/2.8L II USM", cam, Some(10.0), Some(2.8)).unwrap();
        assert!((wide.dist[0] - 0.02964).abs() < 1e-5);
        assert_eq!((at35.crop, at35.cal_crop), (1.0, 1.0));
    }

    #[test]
    fn find_uses_the_names_in_the_photo_and_gives_up_when_it_is_not_sure() {
        let p = find(Some("Canon"), Some("Canon EOS 5D Mark III"), Some("EF24-70mm f/2.8L II USM"), Some(24.0), Some(4.0)).expect("a profile");
        assert_eq!(p.name, "Canon EF 24-70mm f/2.8L II USM");
        assert!(find(Some("Canon"), Some("Canon EOS 5D Mark III"), Some("Unknown Mystery Lens 77mm"), Some(24.0), Some(4.0)).is_none());
        assert!(find(None, None, None, Some(24.0), None).is_none());
    }
}
