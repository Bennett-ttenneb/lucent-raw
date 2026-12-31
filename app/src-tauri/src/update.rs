//! Looking for a newer version.
//!
//! When the person leaves it switched on, the program asks GitHub once, as it starts, for the list of Lucent Raw's
//! releases, and says so when one is newer than the one running. That request carries nothing about the person, their
//! photos or their catalog: GitHub sees the computer's internet address and the words "LucentRaw/<version>", as any
//! web site does. Nothing is downloaded or installed unless the person chooses "Update now" in the box that appears:
//! then the installer of that release is downloaded from the program's own GitHub page, checked against the checksum
//! GitHub publishes for it, and started.

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicU64, Ordering};

/// How much of the installer has been downloaded, and how big it is (0 until known): read by the progress bar.
pub static DOWNLOADED: AtomicU64 = AtomicU64::new(0);
pub static TOTAL: AtomicU64 = AtomicU64::new(0);

// ten, not more: every release carries its notes, and thirty of them once grew past the size `check` will read
const RELEASES_API: &str = "https://api.github.com/repos/Bennett-ttenneb/lucent-raw/releases?per_page=10";
pub const RELEASES_PAGE: &str = "https://github.com/Bennett-ttenneb/lucent-raw/releases";

/// Where the "Buy the developer a coffee" button goes: a PayPal donation page made from the developer's PayPal address. Making this
/// empty hides the button everywhere. It is a fixed address in the program, never one that anything can hand it.
pub const DONATE_URL: &str = "https://www.paypal.com/donate/?business=bbotnicsindustries%40gmail.com&item_name=Lucent+Raw+%28buy+the+developer+a+coffee%29&no_recurring=0&currency_code=USD";

/// The card-payment page for the same button, for people with no PayPal: a PayFast payment made from the developer's own payment page.
/// Like DONATE_URL it is a fixed address in the program. Making it empty hides the "Pay by card" button.
pub const CARD_URL: &str = "https://quotes-invoices-app.vercel.app/coffee.html";

// Neither payment page is offered in a Store copy: the Store only allows donations through payment systems it accepts.
pub fn card_url() -> Option<&'static str> {
    (!packaged() && CARD_URL.starts_with("https://")).then_some(CARD_URL)
}

/// The donation page, or nothing when there is none (empty, or not an https address).
pub fn donate_url() -> Option<&'static str> {
    (!packaged() && DONATE_URL.starts_with("https://")).then_some(DONATE_URL)
}

/// A version as numbers that sort: major, minor, patch, then the build number: "-testN" first, then "-betaN" (every beta sorts after
/// every test build), then a finished release with no suffix. "v0.1.0-test17" and "0.1.0-test17" are the same.
/// Anything that is not exactly that shape is not a version: it is never put into an address or shown.
pub fn parse_version(v: &str) -> Option<(u32, u32, u32, u32)> {
    let v = v.trim();
    let v = v.strip_prefix('v').unwrap_or(v);
    let (core, pre) = match v.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (v, None),
    };
    let mut parts = core.split('.');
    let mut num = || parts.next().filter(|p| !p.is_empty() && p.len() <= 6 && p.bytes().all(|b| b.is_ascii_digit())).and_then(|p| p.parse::<u32>().ok());
    let (a, b, c) = (num()?, num()?, num()?);
    if parts.next().is_some() {
        return None;
    }
    let test = match pre {
        None => u32::MAX,
        Some(p) => {
            let (base, n) = if let Some(n) = p.strip_prefix("test") { (0, n) } else { (1_000_000, p.strip_prefix("beta")?) };
            if n.is_empty() || n.len() > 6 || !n.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            base + n.parse::<u32>().ok()?
        }
    };
    Some((a, b, c, test))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    /// The version that is running.
    pub current: String,
    /// The newest version published, when it is newer than the one running.
    pub latest: Option<String>,
    /// The page of that release.
    pub url: Option<String>,
    /// The Windows installer of that release, when it has one that can be checked (a name, size and checksum from GitHub).
    pub installer: Option<Installer>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Installer {
    pub name: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

/// The installer among a release's files: it must be named exactly like the installer of that version, sit on this program's own
/// GitHub download address, have a sensible size and come with a SHA-256 checksum from GitHub. Anything else is not offered.
fn installer_of(release: &serde_json::Value, version: &str) -> Option<Installer> {
    let name = format!("Lucent.Raw_{version}_x64-setup.exe");
    let prefix = format!("https://github.com/Bennett-ttenneb/lucent-raw/releases/download/v{version}/");
    release.get("assets")?.as_array()?.iter().find_map(|a| {
        let (n, url) = (a.get("name")?.as_str()?, a.get("browser_download_url")?.as_str()?);
        let size = a.get("size")?.as_u64()?;
        let sha = a.get("digest")?.as_str()?.strip_prefix("sha256:")?.to_ascii_lowercase();
        let ok = n == name && url == format!("{prefix}{name}") && size > 1_000_000 && size < 2_000_000_000 && sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit());
        ok.then(|| Installer { name: n.to_string(), url: url.to_string(), size, sha256: sha })
    })
}

/// The page of a release. The version is checked first, so nothing but digits, dots and "-test" or "-beta" can be in the address.
pub fn release_url(version: &str) -> Option<String> {
    parse_version(version)?;
    let v = version.trim();
    Some(format!("{RELEASES_PAGE}/tag/v{}", v.strip_prefix('v').unwrap_or(v)))
}

/// What GitHub's list of releases says about `current`: the newest published version, if it is newer. Drafts are
/// skipped, and so is anything whose name is not a version.
pub fn newest(current: &str, releases_json: &str) -> Result<Update, String> {
    let mine = parse_version(current).ok_or("This copy has no version number to compare.")?;
    let list: serde_json::Value = serde_json::from_str(releases_json).map_err(|_| "The answer from GitHub could not be read.".to_string())?;
    let list = list.as_array().ok_or("The answer from GitHub could not be read.")?;
    let best = list
        .iter()
        .filter(|r| r.get("draft").and_then(|d| d.as_bool()) != Some(true))
        .filter_map(|r| r.get("tag_name").and_then(|t| t.as_str()).map(|t| (r, t)))
        .filter_map(|(r, t)| parse_version(t).map(|v| (v, t, r)))
        .max_by_key(|(v, _, _)| *v);
    Ok(match best {
        Some((v, tag, release)) if v > mine => {
            let tag = tag.trim();
            let version = tag.strip_prefix('v').unwrap_or(tag).to_string();
            let installer = installer_of(release, &version);
            Update { current: current.to_string(), url: release_url(&version), latest: Some(version), installer }
        }
        _ => Update { current: current.to_string(), latest: None, url: None, installer: None },
    })
}

/// Whether this copy runs from an MSIX package (the Microsoft Store): the Store replaces its files, so the program must not.
pub fn packaged() -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::{Foundation::APPMODEL_ERROR_NO_PACKAGE, Storage::Packaging::Appx::GetCurrentPackageFullName};
        let mut len = 0u32;
        // SAFETY: a length of 0 with no buffer only asks whether there is a package
        unsafe { GetCurrentPackageFullName(&mut len, std::ptr::null_mut()) != APPMODEL_ERROR_NO_PACKAGE }
    }
    #[cfg(not(target_os = "windows"))]
    false
}

/// Ask GitHub. Fails (with words for the person) when there is no internet or GitHub does not answer in a few seconds.
pub fn check(current: &str) -> Result<Update, String> {
    if packaged() {
        return Err("The Microsoft Store keeps this copy up to date.".to_string());
    }
    let agent = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(8)).redirects(0).build();
    let answer = agent
        .get(RELEASES_API)
        .set("User-Agent", &format!("LucentRaw/{current}"))
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|_| "GitHub could not be reached. Check your internet connection and try again.".to_string())?;
    // the list is a few thousand characters; a megabyte is far more than it could honestly be
    let mut text = String::new();
    use std::io::Read;
    answer.into_reader().take(1024 * 1024).read_to_string(&mut text).map_err(|_| "The answer from GitHub could not be read.".to_string())?;
    newest(current, &text)
}

/// Hosts GitHub sends release downloads through. A download that is sent anywhere else is refused.
fn trusted_download_host(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let host = rest.split(['/', '?', '#', ':']).next().unwrap_or("");
    host == "github.com" || host.ends_with(".githubusercontent.com")
}

/// Is the file still the one that was published? Checked again just before the installer is started, because the file sat in a
/// folder other programs can write to while the person read the dialog.
pub fn file_matches(path: &std::path::Path, inst: &Installer) -> bool {
    use std::io::Read;
    let Ok(mut f) = std::fs::File::open(path) else { return false };
    let (mut hash, mut buf, mut got) = (Sha256::new(), vec![0u8; 256 * 1024], 0u64);
    loop {
        match f.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                hash.update(&buf[..n]);
                got += n as u64;
            }
            Err(_) => return false,
        }
    }
    let sum: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    got == inst.size && sum == inst.sha256
}

/// Download the installer to a folder of its own in the temporary folder, check its size and its SHA-256 against what GitHub
/// published, and return where it is. A file that does not match is deleted and never started.
pub fn download_installer(current: &str, inst: &Installer) -> Result<std::path::PathBuf, String> {
    use std::io::{Read, Write};
    // a new folder for every download, so nothing put in the temporary folder beforehand can be where the installer is saved
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("LucentRaw-update-{}-{stamp:x}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("The download folder could not be made: {e}"))?;
    let path = dir.join(&inst.name);
    let agent = ureq::AgentBuilder::new().timeout_connect(std::time::Duration::from_secs(15)).timeout_read(std::time::Duration::from_secs(30)).redirects(0).build();
    let mut url = inst.url.clone();
    let mut answer = None;
    for _ in 0..5 {
        if !trusted_download_host(&url) {
            return Err("The download was sent to an address that is not GitHub's, so it was stopped.".into());
        }
        match agent.get(&url).set("User-Agent", &format!("LucentRaw/{current}")).call() {
            Ok(r) if (300..400).contains(&r.status()) => url = r.header("Location").ok_or("The download address was not understood.")?.to_string(),
            Ok(r) => {
                answer = Some(r);
                break;
            }
            Err(ureq::Error::Status(c, r)) if (300..400).contains(&c) => url = r.header("Location").ok_or("The download address was not understood.")?.to_string(),
            Err(_) => return Err("The download failed. Check your internet connection and try again.".into()),
        }
    }
    let answer = answer.ok_or("The download address kept moving, so it was stopped.")?;
    TOTAL.store(inst.size, Ordering::Relaxed);
    DOWNLOADED.store(0, Ordering::Relaxed);
    let mut file = std::fs::File::create(&path).map_err(|e| format!("The installer could not be saved: {e}"))?;
    let mut reader = answer.into_reader().take(inst.size + 1);
    let (mut hash, mut buf, mut got) = (Sha256::new(), vec![0u8; 256 * 1024], 0u64);
    let outcome: Result<(), String> = (|| loop {
        let n = reader.read(&mut buf).map_err(|_| "The download was interrupted. Try again.".to_string())?;
        if n == 0 {
            return Ok(());
        }
        hash.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(|e| format!("The installer could not be saved: {e}"))?;
        got += n as u64;
        DOWNLOADED.store(got, Ordering::Relaxed);
    })();
    drop(file);
    let sum: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if outcome.is_err() || got != inst.size || sum != inst.sha256 {
        let _ = std::fs::remove_file(&path);
        return Err(outcome.err().unwrap_or_else(|| "The downloaded file did not match the one GitHub published, so it was deleted and not started.".into()));
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_donate_address_is_a_secure_address_on_a_payment_site_or_there_is_none() {
        match donate_url() {
            None => assert!(DONATE_URL.is_empty()),
            Some(u) => {
                let host = u.trim_start_matches("https://").split(['/', '?']).next().unwrap();
                assert!(["www.paypal.com", "paypal.me", "www.buymeacoffee.com", "buymeacoffee.com", "ko-fi.com"].contains(&host), "{host}");
                assert!(!u.contains(' ') && !u.contains('"'), "an address with no stray characters");
            }
        }
    }

    #[test]
    fn the_card_payment_address_is_a_secure_address_with_no_stray_characters_or_there_is_none() {
        match card_url() {
            None => assert!(CARD_URL.is_empty()),
            Some(u) => assert!(u.starts_with("https://") && !u.contains(' ') && !u.contains('"') && !u.contains('?'), "{u}"),
        }
    }

    fn release_with(tag: &str, assets: &str) -> String {
        format!(r#"[{{"tag_name":"{tag}","draft":false,"assets":[{assets}]}}]"#)
    }
    const GOOD: &str = r#"{"name":"Lucent.Raw_0.1.0-beta9_x64-setup.exe","size":342411778,"browser_download_url":"https://github.com/Bennett-ttenneb/lucent-raw/releases/download/v0.1.0-beta9/Lucent.Raw_0.1.0-beta9_x64-setup.exe","digest":"sha256:242262a5bb09d9bf91eb1f430b95bd4e8067b3518960a7c3282ead0b68a2cd49"}"#;

    #[test]
    fn a_newer_release_brings_its_installer_only_when_it_is_the_right_file_from_the_right_place_with_a_checksum() {
        let u = newest("0.1.0-beta4", &release_with("v0.1.0-beta9", GOOD)).unwrap();
        let i = u.installer.expect("the installer is offered");
        assert_eq!((i.size, i.sha256.len()), (342411778, 64));
        // another address, another name, no checksum, a tiny file: none of them is offered, and the page is still there
        for bad in [
            GOOD.replace("github.com/Bennett-ttenneb", "example.com/Bennett-ttenneb"),
            GOOD.replace("\"name\":\"Lucent.Raw_0.1.0-beta9_x64-setup.exe\"", "\"name\":\"other.exe\""),
            GOOD.replace("sha256:", "md5:"),
            GOOD.replace("342411778", "5"),
        ] {
            let u = newest("0.1.0-beta4", &release_with("v0.1.0-beta9", &bad)).unwrap();
            assert!(u.installer.is_none() && u.url.is_some(), "{bad}");
        }
    }

    #[test]
    fn a_download_may_only_come_from_github() {
        assert!(trusted_download_host("https://github.com/Bennett-ttenneb/lucent-raw/releases/download/v1/x.exe"));
        assert!(trusted_download_host("https://objects.githubusercontent.com/abc?x=1"));
        for no in ["http://github.com/x", "https://evilgithub.com/x", "https://github.com.evil.com/x", "https://example.com/github.com", "https://githubusercontent.com.evil.org/x"] {
            assert!(!trusted_download_host(no), "{no}");
        }
    }

    #[test]
    fn versions_sort_by_number_and_a_finished_release_beats_its_test_builds() {
        assert_eq!(parse_version("v0.1.0-test17"), Some((0, 1, 0, 17)));
        assert_eq!(parse_version("0.1.0-test17"), parse_version("v0.1.0-test17"));
        assert!(parse_version("0.1.0-test9") < parse_version("0.1.0-test17"), "17 is after 9, not before it");
        assert!(parse_version("0.1.0-test99") < parse_version("0.1.0"));
        assert!(parse_version("0.1.0-test99") < parse_version("0.1.0-beta1"), "a beta is after every test build");
        assert!(parse_version("0.1.0-beta2") > parse_version("0.1.0-beta1") && parse_version("0.1.0-beta99") < parse_version("0.1.0"));
        assert_eq!(parse_version("0.1.0-beta1"), parse_version("v0.1.0-beta1"));
        assert!(parse_version("0.1.0") < parse_version("0.2.0-test1"));
        assert!(parse_version("1.0.0") > parse_version("0.9.9"));
    }

    #[test]
    fn anything_that_is_not_a_version_is_refused() {
        for bad in ["", "v", "model-assets", "1.0", "1.0.0.0", "1.0.0-beta", "1.0.0-test", "1.0.0-test1x", "1.0.x", "v1.0.0/../../evil", "1.0.0-test1?x=1", "９.0.0", "1.0.0-test-1", "9999999.0.0"] {
            assert_eq!(parse_version(bad), None, "{bad:?}");
            assert_eq!(release_url(bad), None, "{bad:?}");
        }
        assert_eq!(release_url("0.1.0-test18").as_deref(), Some("https://github.com/Bennett-ttenneb/lucent-raw/releases/tag/v0.1.0-test18"));
        assert_eq!(release_url("0.1.0-beta1").as_deref(), Some("https://github.com/Bennett-ttenneb/lucent-raw/releases/tag/v0.1.0-beta1"));
        for bad in ["1.0.0-beta", "1.0.0-beta1x", "1.0.0-beta-1", "1.0.0-betas1"] {
            assert_eq!(parse_version(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn the_newest_release_is_offered_only_when_it_is_newer_and_drafts_and_other_tags_are_skipped() {
        let list = r#"[
            {"tag_name": "v0.1.0-test16", "draft": false, "prerelease": true, "html_url": "https://evil.example/x"},
            {"tag_name": "v0.1.0-test18", "draft": false, "prerelease": true},
            {"tag_name": "v0.1.0-test30", "draft": true},
            {"tag_name": "model-assets", "draft": false},
            {"tag_name": "v9.9.9/../../x", "draft": false},
            {"name": "no tag"}
        ]"#;
        let u = newest("0.1.0-test17", list).unwrap();
        assert_eq!(u.latest.as_deref(), Some("0.1.0-test18"));
        // the address is built here from the checked version, never taken from the answer
        assert_eq!(u.url.as_deref(), Some("https://github.com/Bennett-ttenneb/lucent-raw/releases/tag/v0.1.0-test18"));
        assert_eq!(newest("0.1.0-test18", list).unwrap().latest, None, "already on the newest");
        assert_eq!(newest("0.1.0", list).unwrap().latest, None, "a finished release is newer than its test builds");
        assert!(newest("0.1.0-test17", "<html>not json</html>").is_err());
        assert!(newest("0.1.0-test17", r#"{"message": "rate limit"}"#).is_err());
        assert_eq!(newest("0.1.0-test17", "[]").unwrap().latest, None);
        // Beta 1 is newer than any test build, and nothing is offered once on it
        let beta = r#"[{"tag_name": "v0.1.0-test20", "draft": false}, {"tag_name": "v0.1.0-beta1", "draft": false}]"#;
        assert_eq!(newest("0.1.0-test20", beta).unwrap().latest.as_deref(), Some("0.1.0-beta1"));
        assert_eq!(newest("0.1.0-beta1", beta).unwrap().latest, None);
    }
}
