//! Filesystem path tables for sandbox profiles.

use std::path::{Path, PathBuf};

/// Grok state directory (`$GROK_HOME` or `~/.grok`).
pub(crate) fn grok_home() -> PathBuf {
    xai_grok_config::grok_home()
}

/// On-disk JSONL audit log under the sessions directory.
///
/// Strict writes it via the sessions directory grant (not a file grant on the grok home parent, which would follow a planted symlink).
pub(crate) fn sandbox_events_log_path() -> PathBuf {
    grok_home().join("sessions").join("sandbox-events.jsonl")
}

/// Device files that need write access for normal tool operation. These are individual files (use `allow_file`, not
/// `allow_path`). Directory nodes under `/dev` belong in [`DEVICE_DIRS`].
#[cfg(all(feature = "enforce", unix))]
pub(crate) const DEVICE_FILES: &[&str] = &[
    "/dev/null",    // output sink — used by virtually every CLI tool
    "/dev/zero",    // zero source — used by memory allocators
    "/dev/random",  // entropy — used by crypto/TLS
    "/dev/urandom", // entropy — used by crypto/TLS
    "/dev/tty",     // controlling terminal — used by git, ssh, gpg
    "/dev/ptmx",    // PTY allocation — used by terminal spawning
];

/// Device directories that need write access (use `allow_path`, not `allow_file`).
#[cfg(all(feature = "enforce", unix))]
pub(crate) const DEVICE_DIRS: &[&str] = &[
    "/dev/pts", // PTY slaves (Linux)
    "/dev/fd",  // fd table (symlink to /proc/self/fd on Linux; a directory)
];

/// Temporary directories that need write access.
///
/// On macOS, programs use both `/tmp` (symlink to `/private/tmp`) and `/private/var/folders/` (the real `TMPDIR` / `NSTemporaryDirectory()`).
pub(crate) fn temp_writable_paths() -> Vec<PathBuf> {
    let mut paths = vec![PathBuf::from("/tmp"), PathBuf::from("/var/tmp")];

    // macOS: /tmp is a symlink to /private/tmp, but the real TMPDIR is under /private/var/folders
    // Also include /private/tmp since Seatbelt may resolve the symlink.
    if cfg!(target_os = "macos") {
        for p in ["/private/tmp", "/private/var/tmp", "/private/var/folders"] {
            let pb = PathBuf::from(p);
            if pb.exists() && pb.is_dir() {
                paths.push(pb);
            }
        }
    }

    // A custom TMPDIR is writable only when this process can read it. An unreadable
    // directory cannot be granted, and failing that grant would refuse the profile.
    if let Ok(tmpdir) = std::env::var("TMPDIR") {
        push_readable_temp_dir(&mut paths, Path::new(&tmpdir));
    }

    paths
}

/// Add `dir` when it is a directory this process can read and it is not already listed.
fn push_readable_temp_dir(paths: &mut Vec<PathBuf>, dir: &Path) {
    if !directory_readable(dir) || paths.iter().any(|existing| existing == dir) {
        return;
    }
    paths.push(dir.to_path_buf());
}

/// `read_dir` is the check a grant needs: `exists` is true for a directory whose mode is `000`.
fn directory_readable(path: &Path) -> bool {
    std::fs::read_dir(path).is_ok()
}

/// Writable directory paths for the workspace profile (full `grok_home()` and temp).
/// Device files are handled separately via `allow_file` in `to_capability_set_with_config`.
/// A linked git worktree also needs its private git dir and the main repository's
/// common git dir, which live outside the worktree folder. `git add` and `git commit`
/// write the index and objects there. An existing GnuPG agent socket is included so
/// `git commit -S` can connect; the rest of the key store stays out of this list.
pub(crate) fn essential_writable_paths(workspace: &Path) -> Vec<PathBuf> {
    essential_writable_paths_for(workspace, &gnupg_home_dirs())
}

pub(crate) fn essential_writable_paths_for(
    workspace: &Path,
    gnupg_homes: &[PathBuf],
) -> Vec<PathBuf> {
    let mut paths = vec![workspace.to_path_buf(), grok_home()];
    paths.extend(temp_writable_paths());
    for dir in linked_worktree_git_dirs(workspace) {
        if !paths.iter().any(|existing| existing == &dir) {
            paths.push(dir);
        }
    }
    for socket in gnupg_agent_sockets_under(gnupg_homes) {
        if !paths.iter().any(|existing| existing == &socket) {
            paths.push(socket);
        }
    }
    paths
}

/// Directories that may hold the GnuPG agent socket `gpg` connects to when signing.
/// `GNUPGHOME` wins when it is absolute. The default store is `~/.gnupg`. On Linux
/// the live socket is usually under `/run/user/<uid>/gnupg` instead.
pub(crate) fn gnupg_home_dirs() -> Vec<PathBuf> {
    let mut homes = Vec::new();
    if let Some(value) = std::env::var_os("GNUPGHOME") {
        let path = PathBuf::from(value);
        if path.is_absolute() {
            homes.push(path);
        }
    }
    if let Some(home) = xai_dirs::home_dir() {
        let dir = home.join(".gnupg");
        if !homes.iter().any(|existing| existing == &dir) {
            homes.push(dir);
        }
    }
    #[cfg(target_os = "linux")]
    {
        // SAFETY: getuid reads a credential and does not touch memory the caller owns.
        let uid = unsafe { libc::getuid() };
        let runtime = PathBuf::from(format!("/run/user/{uid}/gnupg"));
        if !homes.iter().any(|existing| existing == &runtime) {
            homes.push(runtime);
        }
    }
    homes
}

/// Existing `S.gpg-agent` sockets under `homes`, as their canonical paths.
/// A regular file with that name is not a socket and is left out, as is every
/// other file in the directory (the private-key store among them).
pub(crate) fn gnupg_agent_sockets_under(homes: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for home in homes {
        let path = home.join("S.gpg-agent");
        if !is_unix_socket(&path) {
            continue;
        }
        let grant = dunce::canonicalize(&path).unwrap_or(path);
        if !out.iter().any(|existing| existing == &grant) {
            out.push(grant);
        }
    }
    out
}

pub(crate) fn gnupg_agent_socket_paths() -> Vec<PathBuf> {
    gnupg_agent_sockets_under(&gnupg_home_dirs())
}

pub(crate) fn is_unix_socket(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileTypeExt;
        return std::fs::metadata(path).is_ok_and(|meta| meta.file_type().is_socket());
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        false
    }
}

/// Git directories a linked worktree writes, when `.git` is a gitfile.
/// A normal repository's `.git` directory is already inside `workspace`.
fn linked_worktree_git_dirs(workspace: &Path) -> Vec<PathBuf> {
    let dot_git = workspace.join(".git");
    if !dot_git.is_file() {
        return Vec::new();
    }
    let Ok(text) = std::fs::read_to_string(&dot_git) else {
        return Vec::new();
    };
    let Some(gitdir) = text.lines().next().and_then(|line| {
        let rest = line.trim().strip_prefix("gitdir:")?;
        let rest = rest.trim();
        (!rest.is_empty()).then_some(rest)
    }) else {
        return Vec::new();
    };
    let git_dir = existing_dir(&path_from_base(workspace, gitdir));
    let Some(git_dir) = git_dir else {
        return Vec::new();
    };
    let mut dirs = vec![git_dir.clone()];
    if let Some(common) = common_git_dir(&git_dir) {
        if common != git_dir {
            dirs.push(common);
        }
    }
    dirs
}

fn common_git_dir(git_dir: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(git_dir.join("commondir")).ok()?;
    let raw = text.lines().next()?.trim();
    if raw.is_empty() {
        return None;
    }
    existing_dir(&path_from_base(git_dir, raw))
}

fn path_from_base(base: &Path, raw: &str) -> PathBuf {
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        path
    } else {
        base.join(path)
    }
}

fn existing_dir(path: &Path) -> Option<PathBuf> {
    let path = dunce::canonicalize(path).ok()?;
    path.is_dir().then_some(path)
}

/// Writable directory paths for the strict profile (workspace, sessions, and temp). Strict may read `grok_home()` but
/// must not write the parent. Events JSONL lives under `sessions/`.
pub(crate) fn essential_writable_paths_strict(workspace: &Path) -> Vec<PathBuf> {
    let mut paths = vec![workspace.to_path_buf(), grok_home().join("sessions")];
    paths.extend(temp_writable_paths());
    paths
}

/// Writable directory paths for the read-only profile (minimal: just ~/.grok + temp).
/// Device files are handled separately via `allow_file` in `to_capability_set_with_config`.
pub(crate) fn essential_writable_paths_minimal() -> Vec<PathBuf> {
    let mut paths = vec![grok_home()];
    paths.extend(temp_writable_paths());
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_custom_tmpdir_is_granted_only_when_it_can_be_read() {
        let mut paths = vec![PathBuf::from("/tmp")];
        push_readable_temp_dir(&mut paths, Path::new("/no/such/grok-tmpdir"));
        assert_eq!(paths, vec![PathBuf::from("/tmp")]);

        let file = std::env::temp_dir().join(format!("grok-tmpdir-file-{}", std::process::id()));
        let _ = std::fs::remove_file(&file);
        std::fs::write(&file, b"not a directory").unwrap();
        push_readable_temp_dir(&mut paths, &file);
        assert!(
            !paths.iter().any(|path| path == &file),
            "a file is not a temp directory"
        );
        let _ = std::fs::remove_file(&file);

        let readable =
            std::env::temp_dir().join(format!("grok-readable-tmpdir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&readable);
        std::fs::create_dir(&readable).unwrap();
        push_readable_temp_dir(&mut paths, &readable);
        assert!(paths.iter().any(|path| path == &readable));
        let _ = std::fs::remove_dir_all(&readable);

        #[cfg(unix)]
        {
            // SAFETY: reads the process uid.
            let root = unsafe { libc::geteuid() } == 0;
            if !root {
                let blocked = std::env::temp_dir().join(format!(
                    "grok-unreadable-tmpdir-{}",
                    std::process::id()
                ));
                let _ = std::fs::remove_dir_all(&blocked);
                std::fs::create_dir(&blocked).unwrap();
                use std::os::unix::fs::PermissionsExt;
                let mut perms = std::fs::metadata(&blocked).unwrap().permissions();
                perms.set_mode(0);
                std::fs::set_permissions(&blocked, perms.clone()).unwrap();
                let mut blocked_paths = vec![PathBuf::from("/tmp")];
                push_readable_temp_dir(&mut blocked_paths, &blocked);
                perms.set_mode(0o755);
                std::fs::set_permissions(&blocked, perms).unwrap();
                let _ = std::fs::remove_dir(&blocked);
                assert!(
                    !blocked_paths.iter().any(|path| path == &blocked),
                    "mode 000 is not granted"
                );
            }
        }

        let minimal = essential_writable_paths_minimal();
        assert!(minimal.iter().any(|path| path == Path::new("/tmp")));
        assert!(minimal.iter().any(|path| path == &grok_home()));
    }
}
