//! Checks on paths that come from outside the program (the front end, a catalog someone sent, an AI assistant).

/// A path that points at another computer or at a Windows device: it starts with two separators of either kind
/// (`\\server\share`, `//server/share`, `/\server`, `\\?\C:\`, `\\.\pipe`). Windows treats `/` and `\` alike, so a test for
/// only `\\` or only `//` is not enough. Touching such a path sends the Windows sign-in to that machine.
pub fn is_remote(path: &str) -> bool {
    let mut c = path.trim_start().chars();
    matches!((c.next(), c.next()), (Some('\\' | '/'), Some('\\' | '/')))
}

/// The name of a file or a folder, with nothing in it that moves it somewhere else: no separators, no `..`, no drive letter,
/// no control characters, and not empty.
pub fn is_plain_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', ':', '\0']) && !name.chars().any(char::is_control)
}

/// A folder path inside a root, written relative to it: no `..`, no drive, not absolute. Empty is allowed (the root itself).
pub fn is_inside_relative(rel: &str) -> bool {
    !is_remote(rel) && !rel.contains(':') && !rel.starts_with(['/', '\\']) && rel.split(['/', '\\']).all(|p| p != ".." && !p.contains('\0'))
}

/// Windows refuses or redirects these as file names (CON.cube is the console, not a file).
pub fn is_reserved_device_name(stem: &str) -> bool {
    let s = stem.trim_end_matches([' ', '.']).split('.').next().unwrap_or("").to_ascii_uppercase();
    matches!(s.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (s.len() == 4 && (s.starts_with("COM") || s.starts_with("LPT")) && s.as_bytes()[3].is_ascii_digit() && s.as_bytes()[3] != b'0')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_paths_are_found_whichever_way_the_slashes_lean() {
        for p in [r"\\server\share", "//server/share", r"/\server\share", r"\/server/share", r"\\?\UNC\server\share", r"\\.\pipe\x", "  \\\\x\\y"] {
            assert!(is_remote(p), "{p}");
        }
        for p in [r"C:\Users\me", "C:/Users/me", "/home/me", r"\single", "relative/path", ""] {
            assert!(!is_remote(p), "{p}");
        }
    }

    #[test]
    fn names_and_relative_folders_cannot_climb_out() {
        assert!(is_plain_name("IMG_0001") && is_plain_name("my photo (2)"));
        for n in ["", ".", "..", "a/b", r"a\b", "C:x", "a\0b", "a\nb"] {
            assert!(!is_plain_name(n), "{n:?}");
        }
        assert!(is_inside_relative("") && is_inside_relative("2026/March") && is_inside_relative(r"a\b"));
        for r in ["../x", r"a\..\b", "/etc", r"\\srv\x", "C:/x", "a/../../b"] {
            assert!(!is_inside_relative(r), "{r:?}");
        }
    }

    #[test]
    fn device_names_are_found() {
        for n in ["CON", "con", "Nul.cube", "COM1", "lpt9", "aux "] {
            assert!(is_reserved_device_name(n), "{n}");
        }
        for n in ["console", "COM0", "COM10", "my look", "Auxiliary"] {
            assert!(!is_reserved_device_name(n), "{n}");
        }
    }
}
