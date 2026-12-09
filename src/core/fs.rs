// The Windows root listing needs no `Path`; only the Unix ones and tests do.
#[cfg(any(test, not(target_os = "windows")))]
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: Option<u64>,
    // Shown once the date formatter is ported from the old frontend.
    #[cfg_attr(not(test), expect(dead_code))]
    pub mtime: Option<i64>,
}

pub fn read_directory(path: String, include_hidden: bool) -> Result<Vec<Entry>, String> {
    let dir = std::fs::read_dir(&path).map_err(|e| format!("Cannot read \"{path}\": {e}"))?;
    let mut entries: Vec<Entry> = dir
        .filter_map(|res| res.ok())
        .filter_map(|de| entry_from_dir_entry(de, include_hidden))
        .collect();
    entries.sort_by_cached_key(|e| (!e.is_dir, e.name.to_lowercase()));
    Ok(entries)
}

/// Builds an `Entry` from a raw `DirEntry`, or `None` if it's a dotfile and
/// `include_hidden` is false.
fn entry_from_dir_entry(de: std::fs::DirEntry, include_hidden: bool) -> Option<Entry> {
    let name = de.file_name().to_string_lossy().into_owned();
    // Hidden by cross-platform dotfile convention; Windows attribute-hidden
    // files are intentionally not handled (no OS-specific code).
    if !include_hidden && name.starts_with('.') {
        return None;
    }
    let p = de.path();
    // Single lstat (does not follow symlinks) drives is_symlink, is_dir, size,
    // and mtime; a symlink to a file/dir reports the link's own size and
    // additionally needs p.is_dir() to see through to the target's type.
    let metadata = de.metadata().ok();
    let is_symlink = metadata
        .as_ref()
        .is_some_and(|m| m.file_type().is_symlink());
    let is_dir = if is_symlink {
        p.is_dir()
    } else {
        metadata
            .as_ref()
            .map(|m| m.is_dir())
            .unwrap_or_else(|| p.is_dir())
    };
    let size = if is_dir {
        None
    } else {
        metadata.as_ref().map(|m| m.len())
    };
    let mtime = metadata.as_ref().and_then(|m| m.modified().ok()).map(|t| {
        match t.duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => d.as_secs() as i64,
            Err(e) => -(e.duration().as_secs() as i64),
        }
    });
    Some(Entry {
        is_dir,
        is_symlink,
        path: p.to_string_lossy().into_owned(),
        name,
        size,
        mtime,
    })
}

/// Builds a root `Entry` for the sidebar drive list: always a directory,
/// size/mtime intentionally absent.
fn root_entry(name: String, path: String) -> Entry {
    Entry {
        name,
        path,
        is_dir: true,
        is_symlink: false,
        size: None,
        mtime: None,
    }
}

/// Lists filesystem roots (drives/volumes) for the sidebar tree.
/// Never errs today; the Result stays per the command conventions.
pub fn list_roots() -> Result<Vec<Entry>, String> {
    Ok(platform_roots())
}

/// Present drive letters, probed via metadata: absent letters fail fast and
/// empty removable slots report NOT_READY, so both are skipped.
#[cfg(target_os = "windows")]
fn platform_roots() -> Vec<Entry> {
    ('A'..='Z')
        .filter_map(|letter| {
            let path = format!("{letter}:\\");
            std::fs::metadata(&path)
                .is_ok()
                .then(|| root_entry(path.clone(), path))
        })
        .collect()
}

#[cfg(target_os = "macos")]
fn platform_roots() -> Vec<Entry> {
    let mut roots = vec![root_entry("/".into(), "/".into())];
    roots.extend(volume_roots_from_dir(Path::new("/Volumes")));
    roots
}

#[cfg(target_os = "linux")]
fn platform_roots() -> Vec<Entry> {
    let mut roots = vec![root_entry("/".into(), "/".into())];
    let content = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    roots.extend(removable_mounts_from_proc(&content).into_iter().map(|mp| {
        let name = Path::new(&mp)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| mp.clone());
        root_entry(name, mp)
    }));
    roots
}

/// Real (non-symlink, non-dot) subdirectories of `base` as roots — on macOS
/// this is /Volumes, where "Macintosh HD" is a symlink back to / and must
/// not produce a duplicate root. An unreadable base yields no volumes.
#[cfg(any(test, target_os = "macos"))]
fn volume_roots_from_dir(base: &Path) -> Vec<Entry> {
    let Ok(dir) = std::fs::read_dir(base) else {
        return Vec::new();
    };
    let mut roots: Vec<Entry> = dir
        .filter_map(|res| res.ok())
        .filter_map(|de| {
            let name = de.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                return None;
            }
            let file_type = de.file_type().ok()?;
            if file_type.is_symlink() || !file_type.is_dir() {
                return None;
            }
            Some(root_entry(name, de.path().to_string_lossy().into_owned()))
        })
        .collect();
    roots.sort_by_cached_key(|e| e.name.to_lowercase());
    roots
}

/// Extracts removable mount points (under /media/ or /run/media/) from
/// /proc/mounts content. Pure so it is unit-testable on every platform.
#[cfg(any(test, target_os = "linux"))]
fn removable_mounts_from_proc(content: &str) -> Vec<String> {
    let mut mounts: Vec<String> = content
        .lines()
        .filter_map(|line| line.split_whitespace().nth(1))
        .filter(|mp| mp.starts_with("/media/") || mp.starts_with("/run/media/"))
        .map(decode_proc_mounts_escapes)
        .collect();
    mounts.sort_by_cached_key(|p| p.to_lowercase());
    mounts
}

/// Decodes the octal escapes /proc/mounts uses in mount points
/// (\040 space, \011 tab, \012 newline, \134 backslash).
#[cfg(any(test, target_os = "linux"))]
fn decode_proc_mounts_escapes(mount_point: &str) -> String {
    let bytes = mount_point.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 3 < bytes.len() {
            let digits = &bytes[i + 1..i + 4];
            if digits.iter().all(|b| (b'0'..=b'7').contains(b)) {
                let value = digits
                    .iter()
                    .fold(0u32, |acc, b| acc * 8 + u32::from(b - b'0'));
                out.push(value as u8);
                i += 4;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn touch(path: &Path) {
        fs::write(path, b"").unwrap();
    }

    #[test]
    fn read_directory_sorts_dirs_first_then_case_insensitive_names() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join("zeta")).unwrap();
        fs::create_dir(tmp.path().join("Alpha")).unwrap();
        touch(&tmp.path().join("beta.txt"));
        touch(&tmp.path().join("Apple.txt"));

        let entries = read_directory(tmp.path().to_string_lossy().into_owned(), false).unwrap();
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["Alpha", "zeta", "Apple.txt", "beta.txt"]);
    }

    #[test]
    fn read_directory_skips_dotfiles() {
        let tmp = tempfile::tempdir().unwrap();
        touch(&tmp.path().join(".hidden"));
        touch(&tmp.path().join("visible.txt"));

        let entries = read_directory(tmp.path().to_string_lossy().into_owned(), false).unwrap();
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["visible.txt"]);
    }

    #[test]
    fn read_directory_includes_dotfiles_when_asked() {
        let tmp = tempfile::tempdir().unwrap();
        touch(&tmp.path().join(".hidden"));
        touch(&tmp.path().join("visible.txt"));

        let entries = read_directory(tmp.path().to_string_lossy().into_owned(), true).unwrap();
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, [".hidden", "visible.txt"]);
    }

    #[test]
    fn read_directory_nonexistent_path_errors_with_path() {
        let err = read_directory("/nonexistent-voyager-test".into(), false).unwrap_err();
        assert!(err.contains("/nonexistent-voyager-test"));
    }

    #[test]
    fn read_directory_reports_file_size_and_mtime() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("data.txt"), b"hello world").unwrap();

        let entries = read_directory(tmp.path().to_string_lossy().into_owned(), false).unwrap();
        let entry = entries.iter().find(|e| e.name == "data.txt").unwrap();
        assert_eq!(entry.size, Some(11));
        assert!(entry.mtime.is_some());
    }

    #[test]
    fn read_directory_directory_size_is_none() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join("sub")).unwrap();

        let entries = read_directory(tmp.path().to_string_lossy().into_owned(), false).unwrap();
        let entry = entries.iter().find(|e| e.name == "sub").unwrap();
        assert_eq!(entry.size, None);
        assert!(entry.mtime.is_some());
    }

    #[cfg(unix)]
    #[test]
    fn read_directory_marks_symlinks() {
        let tmp = tempfile::tempdir().unwrap();
        touch(&tmp.path().join("real.txt"));
        std::os::unix::fs::symlink(tmp.path().join("real.txt"), tmp.path().join("link.txt"))
            .unwrap();

        let entries = read_directory(tmp.path().to_string_lossy().into_owned(), false).unwrap();
        let real = entries.iter().find(|e| e.name == "real.txt").unwrap();
        let link = entries.iter().find(|e| e.name == "link.txt").unwrap();
        assert!(!real.is_symlink);
        assert!(link.is_symlink);
    }

    #[test]
    fn volume_roots_from_dir_lists_real_dirs_sorted() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join("beta")).unwrap();
        fs::create_dir(tmp.path().join("Alpha")).unwrap();
        fs::create_dir(tmp.path().join(".timemachine")).unwrap();
        touch(&tmp.path().join("file.txt"));

        let roots = volume_roots_from_dir(tmp.path());
        let names: Vec<&str> = roots.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["Alpha", "beta"]);
        assert!(
            roots
                .iter()
                .all(|e| e.is_dir && !e.is_symlink && e.size.is_none() && e.mtime.is_none())
        );
        assert_eq!(
            roots[0].path,
            tmp.path().join("Alpha").to_string_lossy().into_owned()
        );
    }

    #[cfg(unix)]
    #[test]
    fn volume_roots_from_dir_skips_symlinks() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir(tmp.path().join("Real")).unwrap();
        std::os::unix::fs::symlink("/", tmp.path().join("Macintosh HD")).unwrap();

        let names: Vec<String> = volume_roots_from_dir(tmp.path())
            .into_iter()
            .map(|e| e.name)
            .collect();
        assert_eq!(names, ["Real"]);
    }

    #[test]
    fn volume_roots_from_dir_missing_base_is_empty() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(volume_roots_from_dir(&tmp.path().join("missing")).is_empty());
    }

    #[test]
    fn removable_mounts_from_proc_filters_media_prefixes() {
        let content = "sysfs /sys sysfs rw 0 0\n\
                       /dev/sda1 / ext4 rw 0 0\n\
                       /dev/sdb1 /media/user/USB vfat rw 0 0\n\
                       /dev/sdc1 /run/media/user/SD exfat rw 0 0\n\
                       /dev/sda2 /home ext4 rw 0 0\n";
        assert_eq!(
            removable_mounts_from_proc(content),
            ["/media/user/USB", "/run/media/user/SD"]
        );
    }

    #[test]
    fn removable_mounts_from_proc_decodes_octal_escapes() {
        let content = "/dev/sdb1 /media/user/USB\\040DISK vfat rw 0 0\n";
        assert_eq!(
            removable_mounts_from_proc(content),
            ["/media/user/USB DISK"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn list_roots_first_entry_is_the_filesystem_root() {
        let roots = list_roots().unwrap();
        assert_eq!(roots[0].path, "/");
        assert!(roots[0].is_dir);
        assert!(roots[0].size.is_none() && roots[0].mtime.is_none());
    }
}
