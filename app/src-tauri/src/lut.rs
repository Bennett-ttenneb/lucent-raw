//! Looks from `.cube` files: the open 3D colour table format that colourists, other editors and free look packs use. A look is
//! put on the picture last (after the sliders and the colour grading), at an amount from 0 to 100.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// The id the recipe keeps for a look: this prefix and the file's name without `.cube`.
pub const PREFIX: &str = "lut:";
const MAX_BYTES: u64 = 40 * 1024 * 1024;

/// Is this an id that is safe to look up (a plain file name, no folders)?
pub fn is_id(s: &str) -> bool {
    s.strip_prefix(PREFIX).is_some_and(|n| !n.is_empty() && n.len() <= 120 && !n.contains(['/', '\\', ':', '\0', '.']) && !n.chars().any(char::is_control))
}

#[derive(Debug)]
pub struct Lut {
    size: usize,
    min: [f32; 3],
    max: [f32; 3],
    /// red changes fastest, then green, then blue
    data: Vec<[f32; 3]>,
}

impl Lut {
    pub fn parse(text: &str) -> Result<Lut, String> {
        let (mut size, mut min, mut max) = (0usize, [0.0f32; 3], [1.0f32; 3]);
        let mut data: Vec<[f32; 3]> = vec![];
        let three = |rest: &str| -> Option<[f32; 3]> {
            let v: Vec<f32> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            (v.len() == 3 && v.iter().all(|x| x.is_finite())).then(|| [v[0], v[1], v[2]])
        };
        for line in text.lines() {
            let l = line.trim();
            if l.is_empty() || l.starts_with('#') || l.starts_with("TITLE") {
                continue;
            }
            if let Some(r) = l.strip_prefix("LUT_3D_SIZE") {
                size = r.trim().parse().map_err(|_| "its size is not a number")?;
                if !(2..=129).contains(&size) {
                    return Err("its size is not one this program can use (2 to 129)".into());
                }
                data.reserve(size * size * size);
            } else if l.starts_with("LUT_1D_SIZE") {
                return Err("it is a 1D table; only 3D .cube looks can be used".into());
            } else if let Some(r) = l.strip_prefix("DOMAIN_MIN") {
                min = three(r).ok_or("its DOMAIN_MIN is not three numbers")?;
            } else if let Some(r) = l.strip_prefix("DOMAIN_MAX") {
                max = three(r).ok_or("its DOMAIN_MAX is not three numbers")?;
            } else if l.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '-' || c == '.' || c == '+') {
                if size == 0 {
                    return Err("its colours come before its size".into());
                }
                data.push(three(l).ok_or("a line of colours is not three numbers")?);
                if data.len() > size * size * size {
                    return Err("it has more colours than its size says".into());
                }
            }
        }
        if size == 0 {
            return Err("it has no LUT_3D_SIZE, so it is not a 3D .cube file".into());
        }
        if data.len() != size * size * size {
            return Err(format!("it has {} colours and its size needs {}", data.len(), size * size * size));
        }
        if (0..3).any(|i| max[i] <= min[i]) {
            return Err("its domain is empty".into());
        }
        Ok(Lut { size, min, max, data })
    }

    /// The colour `c` (encoded, 0 to 1) through the table, with the nearest eight entries blended.
    pub fn apply(&self, c: [f32; 3]) -> [f32; 3] {
        let n = self.size;
        let mut p = [0.0f32; 3];
        for i in 0..3 {
            p[i] = ((c[i] - self.min[i]) / (self.max[i] - self.min[i])).clamp(0.0, 1.0) * (n - 1) as f32;
        }
        let (i0, f): ([usize; 3], [f32; 3]) = (std::array::from_fn(|i| (p[i] as usize).min(n - 2)), std::array::from_fn(|i| p[i] - (p[i] as usize).min(n - 2) as f32));
        let at = |r: usize, g: usize, b: usize| self.data[r + g * n + b * n * n];
        let mut out = [0.0f32; 3];
        for (dr, wr) in [(0, 1.0 - f[0]), (1, f[0])] {
            for (dg, wg) in [(0, 1.0 - f[1]), (1, f[1])] {
                for (db, wb) in [(0, 1.0 - f[2]), (1, f[2])] {
                    let v = at(i0[0] + dr, i0[1] + dg, i0[2] + db);
                    let w = wr * wg * wb;
                    for k in 0..3 {
                        out[k] += v[k] * w;
                    }
                }
            }
        }
        [out[0].clamp(0.0, 1.0), out[1].clamp(0.0, 1.0), out[2].clamp(0.0, 1.0)]
    }
}

struct Reg {
    dir: Option<PathBuf>,
    loaded: HashMap<String, Option<Arc<Lut>>>,
}

fn reg() -> &'static Mutex<Reg> {
    static R: OnceLock<Mutex<Reg>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(Reg { dir: None, loaded: HashMap::new() }))
}

/// The folder the program copies chosen looks into.
pub fn set_dir(dir: PathBuf) {
    if let Ok(mut r) = reg().lock() {
        r.dir = Some(dir);
        r.loaded.clear();
    }
}

/// The look with this id, read once and kept. None when the file is not here or is not a usable look.
pub fn get(id: &str) -> Option<Arc<Lut>> {
    if !is_id(id) {
        return None;
    }
    let mut r = reg().lock().ok()?;
    if let Some(done) = r.loaded.get(id) {
        return done.clone();
    }
    let path = r.dir.clone()?.join(format!("{}.cube", &id[PREFIX.len()..]));
    let loaded = std::fs::read_to_string(path).ok().and_then(|t| Lut::parse(&t).ok()).map(Arc::new);
    r.loaded.insert(id.to_string(), loaded.clone());
    loaded
}

/// Copy a `.cube` file the person chose into the program's folder of looks; returns its id. The file is checked first.
pub fn import(path: &Path) -> Result<String, String> {
    if std::fs::metadata(path).map_err(|e| e.to_string())?.len() > MAX_BYTES {
        return Err("that file is too big to be a look".into());
    }
    let text = std::fs::read_to_string(path).map_err(|_| "it could not be read as text".to_string())?;
    Lut::parse(&text)?;
    let stem: String = path.file_stem().and_then(|s| s.to_str()).unwrap_or("look").chars().filter(|c| c.is_alphanumeric() || " -_".contains(*c)).take(80).collect();
    let stem = stem.trim().to_string();
    let id = format!("{PREFIX}{stem}");
    if !is_id(&id) || crate::pathsafe::is_reserved_device_name(&stem) {
        return Err("the file's name has no letters or numbers to name it by, or is a name Windows keeps for itself".into());
    }
    let dir = reg().lock().map_err(|_| "busy".to_string())?.dir.clone().ok_or("no folder for looks")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(format!("{stem}.cube")), text).map_err(|e| e.to_string())?;
    reg().lock().map_err(|_| "busy".to_string())?.loaded.remove(&id);
    Ok(id)
}

/// The looks kept so far, by name.
pub fn list() -> Vec<String> {
    let Some(dir) = reg().lock().ok().and_then(|r| r.dir.clone()) else { return vec![] };
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("cube")) {
                return None;
            }
            Some(format!("{PREFIX}{}", p.file_stem()?.to_str()?))
        })
        .filter(|id| is_id(id))
        .collect();
    v.sort_by_key(|s| s.to_lowercase());
    v
}

pub fn label(id: &str) -> String {
    id.strip_prefix(PREFIX).unwrap_or(id).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube(size: usize, f: impl Fn(f32, f32, f32) -> [f32; 3]) -> String {
        let mut s = format!("TITLE \"t\"\nLUT_3D_SIZE {size}\n");
        for b in 0..size {
            for g in 0..size {
                for r in 0..size {
                    let k = (size - 1) as f32;
                    let v = f(r as f32 / k, g as f32 / k, b as f32 / k);
                    s += &format!("{} {} {}\n", v[0], v[1], v[2]);
                }
            }
        }
        s
    }

    #[test]
    fn an_identity_table_changes_nothing_and_a_swap_table_swaps_red_and_blue() {
        let id = Lut::parse(&cube(5, |r, g, b| [r, g, b])).unwrap();
        for c in [[0.1, 0.5, 0.9], [0.33, 0.77, 0.02], [1.0, 1.0, 1.0]] {
            let o = id.apply(c);
            assert!((0..3).all(|i| (o[i] - c[i]).abs() < 1e-5), "{o:?}");
        }
        let swap = Lut::parse(&cube(9, |r, g, b| [b, g, r])).unwrap();
        let o = swap.apply([0.8, 0.4, 0.1]);
        assert!((o[0] - 0.1).abs() < 1e-3 && (o[1] - 0.4).abs() < 1e-3 && (o[2] - 0.8).abs() < 1e-3, "{o:?}");
    }

    #[test]
    fn files_that_are_not_usable_looks_are_refused_with_a_reason() {
        assert!(Lut::parse("LUT_1D_SIZE 4\n0 0 0\n").unwrap_err().contains("1D"));
        assert!(Lut::parse("nothing here").unwrap_err().contains("LUT_3D_SIZE"));
        assert!(Lut::parse("LUT_3D_SIZE 2\n0 0 0\n").unwrap_err().contains("needs 8"));
        assert!(Lut::parse("LUT_3D_SIZE 1\n").unwrap_err().contains("size"));
        assert!(Lut::parse(&(cube(2, |r, g, b| [r, g, b]) + "1 1 1\n")).unwrap_err().contains("more"));
    }

    #[test]
    fn only_plain_names_are_ids() {
        assert!(is_id("lut:Warm film") && !is_id("lut:../x") && !is_id("lut:a.b") && !is_id("lut:") && !is_id("dcp:x"));
    }
}
