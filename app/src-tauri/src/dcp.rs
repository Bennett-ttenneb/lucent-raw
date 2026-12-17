//! Camera profiles in the DCP format (the files Adobe's DNG Converter and Camera Raw keep, and that other programs write too).
//!
//! The program does not carry anyone's profile files. It reads the ones the person already has: a folder of its own that "Open a .dcp
//! file" copies into, and Adobe's own folders when they are on the computer. A profile is a look: a table that moves hue, saturation and
//! value (`ProfileHueSatMap`, and `ProfileLookTable` after it), and a tone curve. The camera's colour matrices inside the file are not
//! used: the picture was already turned into colour when it was opened.
//!
//! Following the DNG specification 1.4 and its reference code: the table is read in ProPhoto light, hue 0 to 6, saturation 0 to 1.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// The id the recipe keeps for a DCP profile: this prefix and the file's name without .dcp.
pub const PREFIX: &str = "dcp:";

/// Is this a profile id that is safe to look up (a plain file name, no folders)?
pub fn is_id(s: &str) -> bool {
    s.strip_prefix(PREFIX).is_some_and(|n| !n.is_empty() && n.len() <= 200 && !n.contains(['/', '\\', ':', '\0']) && !n.chars().any(char::is_control))
}

#[derive(Debug)]
struct Table {
    hue: usize,
    sat: usize,
    val: usize,
    /// The table was made on gamma-encoded numbers, not on light.
    encoded: bool,
    /// hue shift in degrees, saturation scale, value scale; value-major, then hue, then saturation
    data: Vec<[f32; 3]>,
}

#[derive(Debug)]
pub struct Dcp {
    pub name: String,
    hue_sat: Option<Table>,
    look: Option<Table>,
    /// The tone curve as 4096 steps of linear light 0 to 1.
    curve: Option<Vec<f32>>,
    /// Stops of light the profile adds (BaselineExposureOffset).
    exposure: f32,
}

// ---- reading the file ---------------------------------------------------------------------------

struct Entry {
    kind: u16,
    count: usize,
    at: usize, // where the values are (inside the entry itself when they fit in four bytes)
}

struct Reader<'a> {
    b: &'a [u8],
    tags: HashMap<u16, Entry>,
}

fn u16_at(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
}
fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}
fn f32_at(b: &[u8], i: usize) -> Option<f32> {
    Some(f32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

impl<'a> Reader<'a> {
    fn new(b: &'a [u8]) -> Result<Reader<'a>, String> {
        // "II" (little-endian), then 0x4352 where a TIFF file has 42: the DCP signature
        if b.len() < 8 || &b[0..2] != b"II" || u16_at(b, 2) != Some(0x4352) {
            return Err("not a DCP profile".into());
        }
        let ifd = u32_at(b, 4).ok_or("cut short")? as usize;
        let n = u16_at(b, ifd).ok_or("cut short")? as usize;
        if n > 500 {
            return Err("not a DCP profile".into());
        }
        let mut tags = HashMap::new();
        for i in 0..n {
            let e = ifd + 2 + i * 12;
            let (tag, kind, count) = (u16_at(b, e).ok_or("cut short")?, u16_at(b, e + 2).ok_or("cut short")?, u32_at(b, e + 4).ok_or("cut short")? as usize);
            let size = match kind {
                1 | 2 | 6 | 7 => 1,
                3 | 8 => 2,
                4 | 9 | 11 => 4,
                5 | 10 | 12 => 8,
                _ => continue,
            };
            let bytes = count.checked_mul(size).ok_or("cut short")?;
            let at = if bytes <= 4 { e + 8 } else { u32_at(b, e + 8).ok_or("cut short")? as usize };
            if at.checked_add(bytes).is_none_or(|end| end > b.len()) {
                return Err("cut short".into());
            }
            tags.insert(tag, Entry { kind, count, at });
        }
        Ok(Reader { b, tags })
    }
    fn text(&self, tag: u16) -> Option<String> {
        let e = self.tags.get(&tag)?;
        let s = self.b.get(e.at..e.at + e.count)?;
        Some(String::from_utf8_lossy(s).trim_end_matches('\0').trim().to_string())
    }
    fn longs(&self, tag: u16) -> Option<Vec<u32>> {
        let e = self.tags.get(&tag)?;
        match e.kind {
            3 => (0..e.count).map(|i| u16_at(self.b, e.at + i * 2).map(u32::from)).collect(),
            4 => (0..e.count).map(|i| u32_at(self.b, e.at + i * 4)).collect(),
            _ => None,
        }
    }
    fn floats(&self, tag: u16) -> Option<Vec<f32>> {
        let e = self.tags.get(&tag)?;
        match e.kind {
            11 => (0..e.count).map(|i| f32_at(self.b, e.at + i * 4)).collect(),
            12 => (0..e.count).map(|i| self.b.get(e.at + i * 8..e.at + i * 8 + 8).and_then(|s| s.try_into().ok()).map(|a| f64::from_le_bytes(a) as f32)).collect(),
            _ => None,
        }
    }
    fn signed_rational(&self, tag: u16) -> Option<f32> {
        let e = self.tags.get(&tag)?;
        if e.kind != 10 || e.count < 1 {
            return None;
        }
        let (n, d) = (u32_at(self.b, e.at)? as i32, u32_at(self.b, e.at + 4)? as i32);
        (d != 0).then(|| n as f32 / d as f32)
    }
}

fn table(r: &Reader, dims: u16, data: u16, encoding: u16) -> Option<Table> {
    let d = r.longs(dims)?;
    let (hue, sat, val) = (*d.first()? as usize, *d.get(1)? as usize, (*d.get(2).unwrap_or(&1)).max(1) as usize);
    if hue == 0 || sat == 0 || hue > 360 || sat > 256 || val > 64 {
        return None;
    }
    let f = r.floats(data)?;
    if f.len() != hue * sat * val * 3 || f.iter().any(|x| !x.is_finite()) {
        return None;
    }
    Some(Table { hue, sat, val, encoded: r.longs(encoding).and_then(|v| v.first().copied()) == Some(1), data: f.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect() })
}

impl Dcp {
    pub fn parse(bytes: &[u8], name: &str) -> Result<Dcp, String> {
        let r = Reader::new(bytes)?;
        // two illuminants: the table for the second (usually daylight, 21) is used; one table is used as it is
        let second = r.longs(50779).and_then(|v| v.first().copied());
        let first = r.longs(50778).and_then(|v| v.first().copied());
        let pick = |one: u16, two: u16, dims: u16, enc: u16| {
            let (a, b) = (table(&r, dims, one, enc), table(&r, dims, two, enc));
            if second == Some(21) || first != Some(21) { b.or(a) } else { a.or(b) }
        };
        let hue_sat = pick(50938, 50939, 50937, 51107);
        let look = table(&r, 50981, 50982, 51108);
        let curve = r.floats(50940).filter(|c| c.len() >= 4 && c.len() % 2 == 0 && c.iter().all(|x| x.is_finite())).map(|c| curve_lut(&c));
        let exposure = r.signed_rational(51109).filter(|e| e.abs() <= 3.0).unwrap_or(0.0);
        if hue_sat.is_none() && look.is_none() && curve.is_none() && exposure == 0.0 {
            return Err("this profile has no look in it (only camera colour matrices, which the program does not use)".into());
        }
        let name = r.text(50936).filter(|n| !n.is_empty()).unwrap_or_else(|| name.to_string());
        Ok(Dcp { name, hue_sat, look, curve, exposure })
    }

    /// Does the profile move colours at all (not only tones)?
    pub fn has_colour(&self) -> bool {
        self.hue_sat.is_some() || self.look.is_some()
    }

    /// The profile put on one pixel of linear sRGB light. `amount` is 0 (nothing) to 2.
    pub fn apply(&self, lin: [f32; 3], amount: f32) -> [f32; 3] {
        let m = matrices();
        let mut p = mul(&m.to_prophoto, lin);
        let e = 2f32.powf(self.exposure);
        p = [p[0] * e, p[1] * e, p[2] * e];
        for t in [&self.hue_sat, &self.look].into_iter().flatten() {
            p = map_hsv(t, p);
        }
        if let Some(c) = &self.curve {
            // the curve already ends in display numbers (it carries the gamma), so they are turned back into light for the pipeline to encode once
            p = tone(c, p);
            p = [srgb_decode(p[0]), srgb_decode(p[1]), srgb_decode(p[2])];
        }
        let out = mul(&m.from_prophoto, p);
        [lin[0] + (out[0] - lin[0]) * amount, lin[1] + (out[1] - lin[1]) * amount, lin[2] + (out[2] - lin[2]) * amount]
    }
}

// ---- the sums -----------------------------------------------------------------------------------

struct Matrices {
    to_prophoto: [[f32; 3]; 3],
    from_prophoto: [[f32; 3]; 3],
}

fn matrices() -> &'static Matrices {
    static M: OnceLock<Matrices> = OnceLock::new();
    M.get_or_init(|| {
        let srgb_to_xyz = [[0.4124564, 0.3575761, 0.1804375], [0.2126729, 0.7151522, 0.0721750], [0.0193339, 0.1191920, 0.9503041]];
        let d65_to_d50 = [[1.0478112, 0.0228866, -0.0501270], [0.0295424, 0.9904844, -0.0170491], [-0.0092345, 0.0150436, 0.7521316]];
        let xyz_to_prophoto = [[1.3459433, -0.2556075, -0.0511118], [-0.5445989, 1.5081673, 0.0205351], [0.0, 0.0, 1.2118128]];
        let to_prophoto = mat_mul(&xyz_to_prophoto, &mat_mul(&d65_to_d50, &srgb_to_xyz));
        Matrices { to_prophoto, from_prophoto: invert(&to_prophoto) }
    })
}

fn mat_mul(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut o = [[0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            o[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    o
}

fn invert(m: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let c = |r: usize, k: usize| m[r][k];
    let det = c(0, 0) * (c(1, 1) * c(2, 2) - c(1, 2) * c(2, 1)) - c(0, 1) * (c(1, 0) * c(2, 2) - c(1, 2) * c(2, 0)) + c(0, 2) * (c(1, 0) * c(2, 1) - c(1, 1) * c(2, 0));
    let i = 1.0 / det;
    [
        [(c(1, 1) * c(2, 2) - c(1, 2) * c(2, 1)) * i, (c(0, 2) * c(2, 1) - c(0, 1) * c(2, 2)) * i, (c(0, 1) * c(1, 2) - c(0, 2) * c(1, 1)) * i],
        [(c(1, 2) * c(2, 0) - c(1, 0) * c(2, 2)) * i, (c(0, 0) * c(2, 2) - c(0, 2) * c(2, 0)) * i, (c(0, 2) * c(1, 0) - c(0, 0) * c(1, 2)) * i],
        [(c(1, 0) * c(2, 1) - c(1, 1) * c(2, 0)) * i, (c(0, 1) * c(2, 0) - c(0, 0) * c(2, 1)) * i, (c(0, 0) * c(1, 1) - c(0, 1) * c(1, 0)) * i],
    ]
}

fn mul(m: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2], m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2], m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2]]
}

fn srgb_encode(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x <= 0.003_130_8 { x * 12.92 } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 }
}
fn srgb_decode(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x <= 0.040_45 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
}

/// Red, green, blue (0 to 1) as hue (0 to 6), saturation and value.
fn to_hsv(c: [f32; 3]) -> [f32; 3] {
    let (r, g, b) = (c[0], c[1], c[2]);
    let v = r.max(g).max(b);
    let d = v - r.min(g).min(b);
    if v <= 0.0 || d <= 0.0 {
        return [0.0, 0.0, v];
    }
    let h = if r == v { (g - b) / d } else if g == v { 2.0 + (b - r) / d } else { 4.0 + (r - g) / d };
    [if h < 0.0 { h + 6.0 } else { h }, d / v, v]
}

fn from_hsv(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = h.rem_euclid(6.0);
    let i = h.floor();
    let f = h - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i as i32 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

/// What the table says to do at one colour: (hue shift in degrees, saturation scale, value scale).
fn lookup(t: &Table, h: f32, s: f32, v: f32) -> [f32; 3] {
    let at = |vi: usize, hi: usize, si: usize| t.data[(vi * t.hue + hi) * t.sat + si];
    let hs = if t.hue < 2 { 0.0 } else { h * t.hue as f32 / 6.0 };
    let h0 = (hs.floor() as usize).min(t.hue - 1);
    let h1 = if h0 + 1 >= t.hue { 0 } else { h0 + 1 };
    let hf = hs - hs.floor();
    let ss = if t.sat < 2 { 0.0 } else { s.clamp(0.0, 1.0) * (t.sat - 1) as f32 };
    let s0 = (ss.floor() as usize).min(t.sat.saturating_sub(2));
    let s1 = (s0 + 1).min(t.sat - 1);
    let sf = if t.sat < 2 { 0.0 } else { ss - s0 as f32 };
    let vs = if t.val < 2 { 0.0 } else { v.clamp(0.0, 1.0) * (t.val - 1) as f32 };
    let v0 = (vs.floor() as usize).min(t.val.saturating_sub(2));
    let v1 = (v0 + 1).min(t.val - 1);
    let vf = if t.val < 2 { 0.0 } else { vs - v0 as f32 };
    let mut out = [0f32; 3];
    for k in 0..3 {
        let plane = |vi: usize| {
            let a = at(vi, h0, s0)[k] * (1.0 - sf) + at(vi, h0, s1)[k] * sf;
            let b = at(vi, h1, s0)[k] * (1.0 - sf) + at(vi, h1, s1)[k] * sf;
            a * (1.0 - hf) + b * hf
        };
        out[k] = plane(v0) * (1.0 - vf) + plane(v1) * vf;
    }
    out
}

fn map_hsv(t: &Table, p: [f32; 3]) -> [f32; 3] {
    // light above 1 is left out of the table and put back after
    let top = p[0].max(p[1]).max(p[2]);
    let k = if top > 1.0 { 1.0 / top } else { 1.0 };
    let mut c = [(p[0] * k).max(0.0), (p[1] * k).max(0.0), (p[2] * k).max(0.0)];
    if t.encoded {
        c = [srgb_encode(c[0]), srgb_encode(c[1]), srgb_encode(c[2])];
    }
    let [h, s, v] = to_hsv(c);
    let [dh, ds, dv] = lookup(t, h, s, v);
    let out = from_hsv(h + dh / 60.0, (s * ds).clamp(0.0, 1.0), (v * dv).clamp(0.0, 1.0));
    let out = if t.encoded { [srgb_decode(out[0]), srgb_decode(out[1]), srgb_decode(out[2])] } else { out };
    [out[0] / k, out[1] / k, out[2] / k]
}

fn curve_lut(points: &[f32]) -> Vec<f32> {
    let pts: Vec<(f32, f32)> = points.chunks_exact(2).map(|p| (p[0], p[1])).collect();
    (0..4096)
        .map(|i| {
            let x = i as f32 / 4095.0;
            let j = pts.iter().position(|p| p.0 >= x).unwrap_or(pts.len() - 1);
            if j == 0 {
                return pts[0].1;
            }
            let (a, b) = (pts[j - 1], pts[j]);
            if b.0 <= a.0 { b.1 } else { a.1 + (b.1 - a.1) * ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) }
        })
        .collect()
}

fn curve_at(lut: &[f32], x: f32) -> f32 {
    let f = x.clamp(0.0, 1.0) * 4095.0;
    let i = (f as usize).min(4094);
    lut[i] + (lut[i + 1] - lut[i]) * (f - i as f32)
}

/// The tone curve on the brightest and darkest channel, with the middle one kept in proportion, so the hue stays.
fn tone(lut: &[f32], p: [f32; 3]) -> [f32; 3] {
    let mut idx = [0usize, 1, 2];
    idx.sort_by(|&a, &b| p[b].total_cmp(&p[a]));
    let (hi, mid, lo) = (p[idx[0]], p[idx[1]], p[idx[2]]);
    let (thi, tlo) = (curve_at(lut, hi), curve_at(lut, lo));
    let tmid = if hi - lo > 1e-9 { tlo + (thi - tlo) * (mid - lo) / (hi - lo) } else { thi };
    let mut out = [0f32; 3];
    out[idx[0]] = thi;
    out[idx[1]] = tmid;
    out[idx[2]] = tlo;
    out
}

// ---- where the profiles are ---------------------------------------------------------------------

struct Registry {
    user_dir: Option<PathBuf>,
    index: Option<HashMap<String, PathBuf>>,
    loaded: HashMap<String, Option<Arc<Dcp>>>,
}

fn reg() -> &'static Mutex<Registry> {
    static R: OnceLock<Mutex<Registry>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(Registry { user_dir: None, index: None, loaded: HashMap::new() }))
}

/// The folder the program copies chosen .dcp files into.
pub fn set_user_dir(dir: PathBuf) {
    if let Ok(mut r) = reg().lock() {
        r.user_dir = Some(dir);
        r.index = None;
        r.loaded.clear();
    }
}

fn folders(user: &Option<PathBuf>) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = user.iter().cloned().collect();
    // Adobe's own folders, when Lightroom, Photoshop or the DNG Converter put profiles on this computer
    for var in ["PROGRAMDATA", "APPDATA"] {
        if let Some(base) = std::env::var_os(var) {
            v.push(PathBuf::from(base).join("Adobe").join("CameraRaw").join("CameraProfiles"));
        }
    }
    v
}

fn scan(user: &Option<PathBuf>) -> HashMap<String, PathBuf> {
    let mut map = HashMap::new();
    // the person's own files come last, so a file they chose wins over one of Adobe's with the same name
    for dir in folders(user).into_iter().rev() {
        for e in walkdir::WalkDir::new(&dir).max_depth(4).into_iter().filter_map(Result::ok) {
            let p = e.path();
            if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("dcp")) {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    map.insert(format!("{PREFIX}{stem}"), p.to_path_buf());
                }
            }
        }
    }
    map
}

fn with_index<T>(f: impl FnOnce(&HashMap<String, PathBuf>) -> T) -> T {
    let mut r = reg().lock().unwrap_or_else(|e| e.into_inner());
    if r.index.is_none() {
        let idx = scan(&r.user_dir);
        r.index = Some(idx);
    }
    f(r.index.as_ref().expect("just made"))
}

/// The profile with this id (`dcp:` and a file name), read once and kept. None when the file is not here or is not a usable profile.
pub fn get(id: &str) -> Option<Arc<Dcp>> {
    if !is_id(id) {
        return None;
    }
    if let Some(done) = reg().lock().ok()?.loaded.get(id) {
        return done.clone();
    }
    let path = with_index(|i| i.get(id).cloned());
    let loaded = path.and_then(|p| std::fs::read(&p).ok()).and_then(|b| Dcp::parse(&b, &id[PREFIX.len()..]).ok()).map(Arc::new);
    reg().lock().ok()?.loaded.insert(id.to_string(), loaded.clone());
    loaded
}

/// Copy a .dcp file the person chose into the program's own folder; returns its id. The file is checked first.
pub fn import(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    if bytes.len() > 64 * 1024 * 1024 {
        return Err("that file is too big to be a profile".into());
    }
    let stem = path.file_stem().and_then(|s| s.to_str()).ok_or("the file has no name")?.to_string();
    Dcp::parse(&bytes, &stem)?;
    let id = format!("{PREFIX}{stem}");
    if !is_id(&id) || crate::pathsafe::is_reserved_device_name(&stem) {
        return Err("the file's name has characters that cannot be used".into());
    }
    let dir = reg().lock().map_err(|_| "busy".to_string())?.user_dir.clone().ok_or("no folder for profiles")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(format!("{stem}.dcp")), &bytes).map_err(|e| e.to_string())?;
    let mut r = reg().lock().map_err(|_| "busy".to_string())?;
    r.index = None;
    r.loaded.remove(&id);
    Ok(id)
}

/// A name for the list: the file's name without the prefix.
pub fn label(id: &str) -> String {
    id.strip_prefix(PREFIX).unwrap_or(id).to_string()
}

/// Profile ids for a camera (`make` and `model` as the photo's file gives them), nearest names first, and how many other profiles there are.
pub fn list_for(make: Option<&str>, model: Option<&str>) -> (Vec<String>, usize) {
    let alnum = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect::<String>();
    let mut keys: Vec<String> = Vec::new();
    if let Some(m) = model.map(str::trim).filter(|m| !m.is_empty()) {
        keys.push(alnum(m));
        if let Some(mk) = make.and_then(|x| x.split_whitespace().next()) {
            keys.push(alnum(&format!("{mk} {m}")));
        }
    }
    // after the camera's name a profile's name goes on with words like these; "Mark III" after "5D" would be another camera
    const NEXT: [&str; 17] = ["adobe", "camera", "back", "front", "standard", "faithful", "landscape", "neutral", "portrait", "vivid", "flat", "embedded", "color", "colour", "profile", "dcp", "dual"];
    with_index(|idx| {
        let mut mine: Vec<String> = idx
            .keys()
            .filter(|id| {
                let name = id.strip_prefix(PREFIX).unwrap_or(id);
                let a = alnum(name);
                keys.iter().any(|k| {
                    if k.is_empty() || !a.starts_with(k.as_str()) {
                        return false;
                    }
                    // the first word after the camera's name, found in the original text
                    let lower = name.to_lowercase();
                    let mut seen = 0;
                    let rest = lower.char_indices().find(|(_, c)| {
                        if c.is_alphanumeric() {
                            seen += 1;
                        }
                        seen == k.chars().count()
                    });
                    match rest {
                        Some((i, c)) => lower[i + c.len_utf8()..].split_whitespace().next().is_none_or(|w| NEXT.contains(&w)),
                        None => true,
                    }
                })
            })
            .cloned()
            .collect();
        mine.sort_by(|a, b| a.len().cmp(&b.len()).then(a.cmp(b)));
        let others = idx.len() - mine.len();
        (mine, others)
    })
}

/// Profiles whose names contain all the words typed, for when the camera's own are not what is wanted.
pub fn search(query: &str, limit: usize) -> Vec<String> {
    let words: Vec<String> = query.to_lowercase().split_whitespace().map(str::to_string).collect();
    if words.is_empty() {
        return Vec::new();
    }
    with_index(|idx| {
        let mut hits: Vec<String> = idx.keys().filter(|id| words.iter().all(|w| id.to_lowercase().contains(w.as_str()))).cloned().collect();
        hits.sort_by(|a, b| a.len().cmp(&b.len()).then(a.cmp(b)));
        hits.truncate(limit);
        hits
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small DCP made by hand: one table (hue 6 by sat 2 by val 1) that turns every colour and scales its saturation.
    fn tiny(shift: f32, sat_scale: f32) -> Vec<u8> {
        let mut data: Vec<u8> = Vec::new();
        let mut entries: Vec<(u16, u16, u32, Vec<u8>)> = Vec::new();
        let longs = |v: &[u32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
        let floats = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
        entries.push((50936, 2, 5, b"Test\0".to_vec()));
        entries.push((50937, 4, 3, longs(&[6, 2, 1])));
        let cells: Vec<f32> = (0..12).flat_map(|_| [shift, sat_scale, 1.0]).collect();
        entries.push((50939, 11, 36, floats(&cells)));
        entries.sort_by_key(|e| e.0);
        data.extend_from_slice(b"IIRC");
        data.extend_from_slice(&8u32.to_le_bytes());
        let ifd_len = 2 + entries.len() * 12 + 4;
        let mut extra: Vec<u8> = Vec::new();
        let mut ifd: Vec<u8> = (entries.len() as u16).to_le_bytes().to_vec();
        for (tag, kind, count, bytes) in &entries {
            ifd.extend_from_slice(&tag.to_le_bytes());
            ifd.extend_from_slice(&kind.to_le_bytes());
            ifd.extend_from_slice(&count.to_le_bytes());
            if bytes.len() <= 4 {
                let mut v = bytes.clone();
                v.resize(4, 0);
                ifd.extend_from_slice(&v);
            } else {
                ifd.extend_from_slice(&((8 + ifd_len + extra.len()) as u32).to_le_bytes());
                extra.extend_from_slice(bytes);
            }
        }
        ifd.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&ifd);
        data.extend_from_slice(&extra);
        data
    }

    #[test]
    fn a_dcp_is_read_and_a_file_that_is_not_one_is_refused() {
        let d = Dcp::parse(&tiny(0.0, 1.0), "x").unwrap();
        assert_eq!(d.name, "Test");
        assert!(d.has_colour());
        assert!(Dcp::parse(b"not a profile at all", "x").is_err());
        assert!(Dcp::parse(&tiny(0.0, 1.0)[..40], "x").is_err(), "a file cut short is refused, not read past its end");
    }

    #[test]
    fn a_table_that_changes_nothing_changes_nothing_and_one_that_turns_hue_does() {
        let same = Dcp::parse(&tiny(0.0, 1.0), "x").unwrap();
        for c in [[0.2, 0.4, 0.6], [0.8, 0.1, 0.1], [0.3, 0.3, 0.3]] {
            let o = same.apply(c, 1.0);
            assert!((0..3).all(|k| (o[k] - c[k]).abs() < 0.01), "{c:?} -> {o:?}");
        }
        let turned = Dcp::parse(&tiny(60.0, 1.0), "x").unwrap();
        let red = turned.apply([0.8, 0.1, 0.1], 1.0);
        assert!(red[1] > red[2] + 0.1 && red[0] > red[2], "red turned 60 degrees towards yellow: {red:?}");
        let grey = turned.apply([0.3, 0.3, 0.3], 1.0);
        assert!((grey[0] - grey[1]).abs() < 0.01 && (grey[1] - grey[2]).abs() < 0.01, "grey has no hue to turn: {grey:?}");
    }

    #[test]
    fn the_amount_goes_from_nothing_to_all_of_it() {
        let turned = Dcp::parse(&tiny(60.0, 1.0), "x").unwrap();
        let c = [0.8, 0.1, 0.1];
        assert_eq!(turned.apply(c, 0.0), c);
        let (half, full) = (turned.apply(c, 0.5), turned.apply(c, 1.0));
        assert!(half[1] > c[1] && half[1] < full[1]);
    }

    #[test]
    fn saturation_scale_dulls_colours_and_the_matrices_are_each_others_inverse() {
        let dull = Dcp::parse(&tiny(0.0, 0.5), "x").unwrap();
        let o = dull.apply([0.8, 0.2, 0.2], 1.0);
        assert!(o[0] - o[1] < 0.55 * (0.8 - 0.2) + 0.05, "half as colourful: {o:?}");
        let m = matrices();
        let back = mul(&m.from_prophoto, mul(&m.to_prophoto, [0.3, 0.5, 0.7]));
        assert!((0..3).all(|k| (back[k] - [0.3, 0.5, 0.7][k]).abs() < 1e-4));
        // white stays white through ProPhoto
        let w = mul(&m.to_prophoto, [1.0, 1.0, 1.0]);
        assert!((w[0] - 1.0).abs() < 0.02 && (w[1] - 1.0).abs() < 0.02 && (w[2] - 1.0).abs() < 0.02, "{w:?}");
    }

    #[test]
    fn a_tone_curve_that_carries_the_gamma_is_not_gamma_encoded_a_second_time() {
        // the curve is the sRGB curve itself: light in, display numbers out. The pipeline encodes once more, so it must get light back.
        let pts: Vec<f32> = (0..=32).flat_map(|i| { let x = i as f32 / 32.0; [x, srgb_encode(x)] }).collect();
        let mut bytes = tiny(0.0, 1.0);
        // the hand-made file has the straight curve 0,0 1,1: swap it for this one by reading the profile and setting its curve
        let mut d = Dcp::parse(&bytes, "x").unwrap();
        d.curve = Some(curve_lut(&pts));
        bytes.clear();
        for c in [[0.18, 0.18, 0.18], [0.5, 0.4, 0.3]] {
            let o = d.apply(c, 1.0);
            assert!((0..3).all(|k| (o[k] - c[k]).abs() < 0.01), "{c:?} -> {o:?}: the picture should look the same as without the curve");
        }
    }

    #[test]
    fn profile_ids_are_plain_file_names() {
        assert!(is_id("dcp:Canon EOS 5D Mark III Camera Standard"));
        assert!(!is_id("dcp:../secret") && !is_id("dcp:a\\b") && !is_id("vivid") && !is_id("dcp:") && !is_id("dcp:C:x"));
    }

    #[test]
    fn real_adobe_profiles_on_this_computer_are_read_when_there_are_any() {
        // only where Adobe's folder exists; the files are never copied into the program
        let (mine, _) = list_for(Some("Canon"), Some("Canon EOS 5D Mark III"));
        for id in mine.iter().take(8) {
            let d = get(id).unwrap_or_else(|| panic!("{id} should be readable"));
            let o = d.apply([0.5, 0.3, 0.2], 1.0);
            assert!(o.iter().all(|v| v.is_finite()), "{id}: {o:?}");
        }
        assert!(mine.iter().all(|id| !id.contains("Mark IV") || id.contains("5D Mark IV")));
    }
}
