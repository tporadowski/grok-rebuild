//! `--add-dir`: extra workspace folders. A folder must already be trusted.
//! The working directory and every added folder must not sit directly in one parent.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use agent_client_protocol as acp;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddDirTrust {
    Trusted,
    Untrusted,
}

static STARTUP_ADD_DIRS: OnceLock<Vec<PathBuf>> = OnceLock::new();

pub fn set_startup_add_dirs(dirs: Vec<PathBuf>) {
    let _ = STARTUP_ADD_DIRS.set(dirs);
}

pub fn startup_add_dirs() -> &'static [PathBuf] {
    STARTUP_ADD_DIRS.get().map(Vec::as_slice).unwrap_or(&[])
}

pub fn attach_startup_dirs(req: acp::NewSessionRequest) -> acp::NewSessionRequest {
    let dirs = startup_add_dirs();
    if dirs.is_empty() {
        req
    } else {
        req.additional_directories(dirs.to_vec())
    }
}

/// A directory as named, with a relative path joined onto the session working directory.
fn session_dir(cwd: &Path, dir: &Path) -> PathBuf {
    if dir.is_absolute() {
        dir.to_path_buf()
    } else {
        cwd.join(dir)
    }
}

/// Immediate parent of the folder where `path` sits. A missing path keeps its lexical parent.
fn direct_parent(path: &Path) -> Option<PathBuf> {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    resolved
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(Path::to_path_buf)
}

/// Refuse when `cwd` and every added folder are direct children of the same directory.
fn shared_parent_message(cwd: &Path, dirs: &[PathBuf]) -> Option<String> {
    if dirs.is_empty() {
        return None;
    }
    let cwd_parent = direct_parent(cwd)?;
    let shares = dirs.iter().all(|dir| {
        direct_parent(&session_dir(cwd, dir)).is_some_and(|parent| parent == cwd_parent)
    });
    if shares {
        Some(format!(
            "--add-dir: every folder of the session sits directly in one parent folder ({})",
            cwd_parent.display()
        ))
    } else {
        None
    }
}

/// Keep directories that exist and pass `trust`.
/// A relative path starts from `cwd`. When every session folder sits directly in one parent, refuse the set.
pub fn refuse_untrusted_add_dirs(
    cwd: &Path,
    dirs: &[PathBuf],
    trust: impl Fn(&Path) -> AddDirTrust,
) -> Result<Vec<PathBuf>, String> {
    let mut accepted = Vec::with_capacity(dirs.len());
    let mut bad = Vec::new();
    for dir in dirs {
        let full = session_dir(cwd, dir);
        if !full.is_dir() {
            bad.push(format!("--add-dir {}: not a directory", dir.display()));
            continue;
        }
        match trust(&full) {
            AddDirTrust::Trusted => accepted.push(dir.clone()),
            AddDirTrust::Untrusted => bad.push(format!(
                "--add-dir {}: folder is not trusted. Trust it before adding it as a workspace folder.",
                dir.display()
            )),
        }
    }
    if !bad.is_empty() {
        return Err(bad.join("\n"));
    }
    if let Some(message) = shared_parent_message(cwd, dirs) {
        return Err(message);
    }
    Ok(accepted)
}

pub fn directory_trust(dir: &Path) -> AddDirTrust {
    if xai_grok_workspace::folder_trust::add_directory_trusted(dir) {
        AddDirTrust::Trusted
    } else {
        AddDirTrust::Untrusted
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{AddDirTrust, refuse_untrusted_add_dirs};

    struct Tmp(PathBuf);

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn make_tree(label: &str) -> Tmp {
        let unique = format!(
            "grok-add-dir-{}-{}-{}",
            std::process::id(),
            label,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        );
        let root = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&root).unwrap();
        Tmp(root)
    }

    fn mkdir(path: &Path) {
        std::fs::create_dir_all(path).unwrap();
    }

    /// A working directory whose parent is not the parent of `std::env::temp_dir()`.
    fn elsewhere() -> PathBuf {
        PathBuf::from("/var/grok-add-dir-session")
    }

    #[test]
    fn untrusted_directory_is_refused_and_a_trusted_one_is_kept() {
        let dir = std::env::temp_dir();
        let cwd = elsewhere();
        let err = refuse_untrusted_add_dirs(&cwd, &[dir.clone()], |_| AddDirTrust::Untrusted)
            .expect_err("untrusted");
        assert!(err.contains("not trusted"), "{err}");
        let ok = refuse_untrusted_add_dirs(&cwd, &[dir.clone()], |_| AddDirTrust::Trusted).unwrap();
        assert_eq!(ok, vec![dir]);
    }

    #[test]
    fn missing_directory_is_refused() {
        let missing = std::env::temp_dir().join("grok-add-dir-missing-does-not-exist");
        let err = refuse_untrusted_add_dirs(&elsewhere(), &[missing], |_| AddDirTrust::Trusted)
            .unwrap_err();
        assert!(err.contains("not a directory"), "{err}");
    }

    #[test]
    fn siblings_under_one_parent_are_refused() {
        let tmp = make_tree("siblings");
        let parent = tmp.0.join("projects");
        let app = parent.join("my-app");
        let lib = parent.join("shared-lib");
        mkdir(&app);
        mkdir(&lib);
        let err = refuse_untrusted_add_dirs(&app, &[lib], |_| AddDirTrust::Trusted).unwrap_err();
        assert!(err.contains("one parent folder"), "{err}");
        assert!(err.contains(parent.to_str().unwrap_or("projects")), "{err}");
    }

    #[test]
    fn folders_with_different_parents_are_kept() {
        let tmp = make_tree("different");
        let app = tmp.0.join("projects").join("my-app");
        let shared = tmp.0.join("libraries").join("shared-lib");
        mkdir(&app);
        mkdir(&shared);
        let ok =
            refuse_untrusted_add_dirs(&app, &[shared.clone()], |_| AddDirTrust::Trusted).unwrap();
        assert_eq!(ok, vec![shared]);
    }

    #[test]
    fn a_nested_folder_is_kept() {
        let tmp = make_tree("nested");
        let app = tmp.0.join("projects").join("my-app");
        let lib = app.join("lib");
        mkdir(&lib);
        let ok = refuse_untrusted_add_dirs(&app, &[lib.clone()], |_| AddDirTrust::Trusted).unwrap();
        assert_eq!(ok, vec![lib]);
    }

    #[test]
    fn one_outside_folder_keeps_the_set() {
        let tmp = make_tree("mixed");
        let parent = tmp.0.join("projects");
        let app = parent.join("my-app");
        let sibling = parent.join("shared-lib");
        let outside = tmp.0.join("libraries").join("shared-lib");
        mkdir(&app);
        mkdir(&sibling);
        mkdir(&outside);
        let ok = refuse_untrusted_add_dirs(&app, &[sibling.clone(), outside.clone()], |_| {
            AddDirTrust::Trusted
        })
        .unwrap();
        assert_eq!(ok, vec![sibling, outside]);
    }

    #[test]
    fn a_relative_add_dir_starts_from_the_working_directory() {
        let tmp = make_tree("relative");
        let parent = tmp.0.join("projects");
        let app = parent.join("my-app");
        let lib = parent.join("shared-lib");
        mkdir(&app);
        mkdir(&lib);
        let err = refuse_untrusted_add_dirs(&app, &[PathBuf::from("../shared-lib")], |_| {
            AddDirTrust::Trusted
        })
        .unwrap_err();
        assert!(err.contains("one parent folder"), "{err}");
    }

    #[test]
    fn an_untrusted_sibling_names_trust() {
        let tmp = make_tree("trust");
        let parent = tmp.0.join("projects");
        let app = parent.join("my-app");
        let lib = parent.join("shared-lib");
        mkdir(&app);
        mkdir(&lib);
        let err = refuse_untrusted_add_dirs(&app, &[lib], |_| AddDirTrust::Untrusted).unwrap_err();
        assert!(err.contains("not trusted"), "{err}");
        assert!(!err.contains("one parent"), "{err}");
    }
}
