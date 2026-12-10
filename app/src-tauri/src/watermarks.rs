//! The program's own folder of watermark images. A watermark the person chooses is copied in, so it still works when the original file
//! is moved or deleted, and any watermark used before can be picked again later.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn set_dir(d: PathBuf) {
    let _ = DIR.set(d);
}

fn dir() -> Result<&'static PathBuf, String> {
    DIR.get().ok_or_else(|| "There is no folder for watermarks.".to_string())
}

/// Copy an image into the folder (checking that it is a picture) and return the path of the copy. The same picture chosen again
/// is not stored twice.
pub fn import(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("The image could not be read: {e}"))?;
    if bytes.len() > 50 * 1024 * 1024 {
        return Err("That image is too big to use as a watermark (50 MB at most).".into());
    }
    image::load_from_memory(&bytes).map_err(|_| "That file is not a picture the program can read.".to_string())?;
    let hash = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3));
    let stem: String = path.file_stem().and_then(|s| s.to_str()).unwrap_or("watermark").chars().filter(|c| c.is_alphanumeric() || " -_".contains(*c)).take(40).collect();
    let ext = path.extension().and_then(|e| e.to_str()).map(str::to_lowercase).filter(|e| ["png", "jpg", "jpeg", "webp"].contains(&e.as_str())).unwrap_or_else(|| "png".into());
    let d = dir()?;
    std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    let to = d.join(format!("{}-{:08x}.{ext}", stem.trim(), hash as u32));
    if !to.is_file() {
        std::fs::write(&to, &bytes).map_err(|e| e.to_string())?;
    }
    Ok(to.to_string_lossy().into_owned())
}

/// The stored watermarks, newest first.
pub fn list() -> Vec<String> {
    let Ok(d) = dir() else { return vec![] };
    let mut v: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(d)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| (e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), e.path()))
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.into_iter().map(|(_, p)| p.to_string_lossy().into_owned()).collect()
}

/// Take a stored watermark away. Only files in the folder can be removed.
pub fn remove(path: &str) -> Result<(), String> {
    let p = PathBuf::from(path);
    let inside = p.canonicalize().ok().zip(dir()?.canonicalize().ok()).map(|(a, d)| a.parent() == Some(d.as_path())).unwrap_or(false);
    if !inside {
        return Err("That is not one of the stored watermarks.".into());
    }
    std::fs::remove_file(p).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chosen_image_is_copied_in_once_listed_and_removable_and_a_non_picture_is_refused() {
        let base = std::env::temp_dir().join(format!("lr-wm-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        set_dir(base.join("store"));
        let src = base.join("logo.png");
        image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 10, 10, 255])).save(&src).unwrap();
        let stored = import(&src).unwrap();
        assert!(stored.contains("store") && Path::new(&stored).is_file());
        std::fs::remove_file(&src).unwrap();
        assert!(Path::new(&stored).is_file(), "still there when the original is gone");
        image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 10, 10, 255])).save(&src).unwrap();
        assert_eq!(import(&src).unwrap(), stored, "the same picture is not stored twice");
        assert_eq!(list(), vec![stored.clone()]);
        let text = base.join("note.png");
        std::fs::write(&text, b"not a picture").unwrap();
        assert!(import(&text).is_err());
        assert!(remove(&text.to_string_lossy()).is_err());
        remove(&stored).unwrap();
        assert!(list().is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }
}
