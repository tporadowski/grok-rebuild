//! Git worktree operations.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::git::checkout::git_command;

/// `-w` says this when the directory is not inside a git repository. Nothing is created.
pub(crate) const WORKTREE_OUTSIDE_REPOSITORY: &str =
    "No worktree was created: this directory is not a git repository";

/// `-w` says this when the repository has no commits yet. Nothing is created.
pub(crate) const WORKTREE_EMPTY_REPOSITORY: &str =
    "No worktree was created: this repository has no commits";

/// Why worktree creation must stop before it touches the disk.
///
/// `None` means `source` is a checkout with at least one commit. A repository
/// whose git directory lives outside the working tree (`git init
/// --separate-git-dir`) is that kind of checkout: `rev-parse` follows the
/// `.git` file, so it is not reported as "not a git repository".
pub(crate) fn worktree_source_refusal(source: &Path) -> Option<&'static str> {
    let inside = match git_command()
        .current_dir(source)
        .args(["rev-parse", "--git-dir"])
        .output()
    {
        Ok(output) => output,
        // A missing `git` binary is reported by the create path that spawns it.
        Err(_) => return None,
    };
    if !inside.status.success() {
        return Some(WORKTREE_OUTSIDE_REPOSITORY);
    }
    match git_command()
        .current_dir(source)
        .args(["rev-parse", "--verify", "--quiet", "HEAD^{commit}"])
        .output()
    {
        Ok(output) if output.status.success() => None,
        Ok(_) => Some(WORKTREE_EMPTY_REPOSITORY),
        Err(_) => None,
    }
}

/// Create a git worktree with `--no-checkout`. Blocking.
pub(crate) fn worktree_add_no_checkout(source: &Path, dest: &str, git_ref: &str) -> Result<()> {
    if git_ref.trim().starts_with('-') {
        anyhow::bail!("worktree ref must not start with '-'");
    }
    ensure_source_git_folder_writable(source)?;
    let dest_path = Path::new(dest);
    // A folder deleted by hand leaves `.git/worktrees/<name>`. Drop that
    // registration so the same typed name can be added again.
    if matches!(dest_path.try_exists(), Ok(false)) {
        let _ = remove_stale_worktree_registration(source, dest_path);
    }
    let output = git_command()
        .current_dir(source)
        .args([
            "worktree",
            "add",
            "--detach",
            "--no-checkout",
            dest,
            git_ref,
        ])
        .output()
        .context("failed to run git worktree add")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("git worktree add failed: {}", stderr);
    }

    Ok(())
}

/// The source repository's git folder, where `git worktree add` writes the new registration.
fn git_common_dir(source: &Path) -> Option<PathBuf> {
    let output = git_command()
        .current_dir(source)
        .args(["rev-parse", "--git-common-dir"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let path = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
    if path.as_os_str().is_empty() {
        return None;
    }
    let path = if path.is_absolute() {
        path
    } else {
        source.join(path)
    };
    Some(path)
}

/// `git worktree add` writes `.git/worktrees/<name>` in the source repository.
/// A folder that cannot take that write fails here, before checkout starts.
pub(crate) fn ensure_source_git_folder_writable(source: &Path) -> Result<()> {
    let Some(folder) = git_common_dir(source) else {
        return Ok(());
    };
    refuse_unwritable_git_folder(&folder)
}

pub(crate) fn refuse_unwritable_git_folder(folder: &Path) -> Result<()> {
    let probe = folder.join(format!(".grok-write-probe-{}", std::process::id()));
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
    {
        Ok(file) => {
            drop(file);
            let _ = std::fs::remove_file(&probe);
            Ok(())
        }
        Err(err) => anyhow::bail!(
            "Cannot create a worktree: the git folder {} cannot be written ({err}).",
            folder.display()
        ),
    }
}

/// Which stale registrations [`remove_stale_worktree_registrations`] removes.
#[derive(Clone, Copy, Debug)]
enum StaleWorktreeMatch<'a> {
    /// Exactly the registration whose recorded worktree path is this path.
    Path(&'a Path),
    /// Every registration whose recorded worktree path is under this prefix
    /// (e.g. a tool-owned base directory, proving ownership of the entries).
    UnderPrefix(&'a Path),
}

/// Remove stale `.git/worktrees/<id>` registrations matching `match_rule`.
/// Not `git worktree prune`: prune also drops registrations merely invisible
/// in this mount namespace, wiping live linked worktrees in a container.
fn remove_stale_worktree_registrations(
    source_repo: &Path,
    match_rule: StaleWorktreeMatch<'_>,
) -> u64 {
    // Only a definitively-absent path is stale; a stat error keeps the
    // registration (its reflog may hold the last copy of a commit).
    if let StaleWorktreeMatch::Path(p) = match_rule
        && !matches!(p.try_exists(), Ok(false))
    {
        return 0;
    }

    let common_dir = match git_command()
        .current_dir(source_repo)
        .args(["rev-parse", "--git-common-dir"])
        .output()
    {
        Ok(o) if o.status.success() => {
            let path = PathBuf::from(String::from_utf8_lossy(&o.stdout).trim());
            if path.is_absolute() {
                path
            } else {
                source_repo.join(path)
            }
        }
        Ok(o) => {
            tracing::warn!(
                source_repo = %source_repo.display(),
                stderr = %String::from_utf8_lossy(&o.stderr),
                "stale registration scrub skipped: git rev-parse --git-common-dir failed"
            );
            return 0;
        }
        Err(e) => {
            tracing::warn!(
                source_repo = %source_repo.display(),
                error = %e,
                "stale registration scrub skipped: git failed to spawn"
            );
            return 0;
        }
    };

    let Ok(entries) = std::fs::read_dir(common_dir.join("worktrees")) else {
        return 0;
    };
    let normalized_target = match match_rule {
        StaleWorktreeMatch::Path(p) | StaleWorktreeMatch::UnderPrefix(p) => normalized_for_match(p),
    };
    let mut removed = 0u64;
    for entry in entries.flatten() {
        let registration = entry.path();
        // Keep on a `locked` marker, or if we cannot tell whether one exists
        // (a stat error must not be read as unlocked).
        if !registration.is_dir() || !matches!(registration.join("locked").try_exists(), Ok(false))
        {
            continue;
        }
        let Ok(backlink) = std::fs::read_to_string(registration.join("gitdir")) else {
            continue;
        };
        // The backlink names `<worktree>/.git`; under
        // `worktree.useRelativePaths` (git >= 2.48) it is relative to the
        // registration dir, not the CWD.
        let backlink_path = Path::new(backlink.trim());
        let backlink_abs = if backlink_path.is_relative() {
            registration.join(backlink_path)
        } else {
            backlink_path.to_path_buf()
        };
        let Some(recorded) = backlink_abs.parent() else {
            continue;
        };
        // Present, or a stat error we cannot see past: keep the registration.
        if !matches!(recorded.try_exists(), Ok(false)) {
            continue;
        }
        let recorded = normalized_for_match(recorded);
        let matched = match match_rule {
            StaleWorktreeMatch::Path(_) => recorded == normalized_target,
            StaleWorktreeMatch::UnderPrefix(_) => recorded.starts_with(&normalized_target),
        };
        if !matched {
            continue;
        }
        // Removing the registration also drops its `logs/` reflog. The tree is
        // confirmed gone and unlocked, and this scrub is opt-in; a reflog-only
        // commit here is accepted as lost (age-GC names via reclaimed.rs).
        match std::fs::remove_dir_all(&registration) {
            Ok(()) => {
                tracing::debug!(
                    registration = %registration.display(),
                    worktree = %recorded.display(),
                    "removed stale worktree registration"
                );
                removed += 1;
            }
            Err(e) => {
                tracing::warn!(
                    registration = %registration.display(),
                    error = %e,
                    "failed to remove stale worktree registration"
                );
            }
        }
    }
    removed
}

/// Remove the stale registration for exactly one worktree path.
pub fn remove_stale_worktree_registration(source_repo: &Path, worktree_path: &Path) -> u64 {
    remove_stale_worktree_registrations(source_repo, StaleWorktreeMatch::Path(worktree_path))
}

/// Remove stale registrations under a tool-owned base. Not `git worktree prune`:
/// prune also drops paths merely invisible in this mount namespace. This only
/// removes registrations whose recorded path is confirmed gone.
pub fn remove_stale_worktree_registrations_under(source_repo: &Path, prefix: &Path) -> u64 {
    remove_stale_worktree_registrations(source_repo, StaleWorktreeMatch::UnderPrefix(prefix))
}

/// Normalized worktree path a registration's `gitdir` backlink names, or `None`
/// if missing or malformed. The backlink may be relative (`worktree.useRelativePaths`).
pub(crate) fn registration_worktree_path(registration: &Path) -> Option<PathBuf> {
    let backlink = std::fs::read_to_string(registration.join("gitdir")).ok()?;
    let backlink_path = Path::new(backlink.trim());
    let backlink_abs = if backlink_path.is_relative() {
        registration.join(backlink_path)
    } else {
        backlink_path.to_path_buf()
    };
    Some(normalized_for_match(backlink_abs.parent()?))
}

/// Canonicalize the deepest existing ancestor and re-append the missing tail, so
/// a symlinked spelling still compares equal after the path is deleted.
pub(crate) fn normalized_for_match(path: &Path) -> PathBuf {
    let mut missing = Vec::new();
    let mut cursor = path;
    loop {
        if let Ok(canonical) = dunce::canonicalize(cursor) {
            let mut result = canonical;
            for component in missing.iter().rev() {
                result.push(component);
            }
            return result;
        }
        match (cursor.parent(), cursor.file_name()) {
            (Some(parent), Some(name)) => {
                missing.push(name.to_os_string());
                cursor = parent;
            }
            _ => return path.to_path_buf(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worktree_add_reuses_a_name_after_the_folder_was_deleted() {
        xai_test_utils::require_git!();
        let (tmp, repo) = init_repo_with_worktrees();
        let dest = tmp.path().join("fix");
        worktree_add_no_checkout(&repo, dest.to_str().unwrap(), "HEAD").unwrap();
        std::fs::remove_dir_all(&dest).unwrap();
        assert!(
            repo.join(".git/worktrees")
                .read_dir()
                .unwrap()
                .next()
                .is_some(),
            "deleting the folder leaves the git worktree name"
        );
        worktree_add_no_checkout(&repo, dest.to_str().unwrap(), "HEAD")
            .expect("the deleted folder's name can be added again");
        assert!(dest.join(".git").exists());
    }

    #[test]
    fn worktree_add_refuses_a_leading_dash() {
        let err = worktree_add_no_checkout(Path::new("/tmp/not-a-repo"), "/tmp/dest", "-main")
            .expect_err("a ref that starts with - is refused");
        assert!(err.to_string().contains("must not start with '-'"), "{err}");
    }

    #[test]
    fn an_unwritable_git_folder_is_named_before_the_worktree_is_created() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = tmp.path().join(".git");
        std::fs::write(&folder, b"not a git directory\n").unwrap();
        let err = refuse_unwritable_git_folder(&folder).expect_err("a file is not a writable folder");
        let message = err.to_string();
        assert!(
            message.contains("Cannot create a worktree") && message.contains("cannot be written"),
            "{message}"
        );
        let shown = folder.display().to_string();
        assert!(message.contains(shown.as_str()), "{message}");
    }

    /// Hermetic git (pinned binary, masked global/system config) so a
    /// developer's `~/.gitconfig` cannot steer these registration tests.
    fn run_git(cwd: &Path, args: &[&str]) {
        let _ = xai_test_utils::git::run_git(cwd, args);
    }

    fn init_repo_with_worktrees() -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::TempDir::new().unwrap();
        let repo = tmp.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        xai_test_utils::git::init_git_repo(&repo);
        std::fs::write(repo.join("f.txt"), b"x").unwrap();
        run_git(&repo, &["add", "f.txt"]);
        run_git(&repo, &["commit", "-m", "init"]);
        (tmp, repo)
    }

    fn add_worktree(repo: &Path, wt: &Path) {
        run_git(
            repo,
            &["worktree", "add", "--detach", wt.to_str().unwrap(), "HEAD"],
        );
    }

    #[test]
    fn removes_only_the_matching_stale_registration() {
        let (tmp, repo) = init_repo_with_worktrees();
        let git_worktrees = repo.join(".git").join("worktrees");

        let target = tmp.path().join("target-wt");
        add_worktree(&repo, &target);
        std::fs::remove_dir_all(&target).unwrap();

        let hidden = tmp.path().join("hidden-wt");
        add_worktree(&repo, &hidden);
        std::fs::rename(&hidden, tmp.path().join("hidden-wt-moved")).unwrap();

        std::fs::create_dir(git_worktrees.join("bare-entry")).unwrap();

        let removed = remove_stale_worktree_registration(&repo, &target);

        assert_eq!(removed, 1);
        assert!(!git_worktrees.join("target-wt").exists());
        assert!(
            git_worktrees.join("hidden-wt").exists(),
            "non-matching registration must survive even when its path is gone"
        );
        assert!(git_worktrees.join("bare-entry").exists());
        assert!(git_worktrees.exists());
    }

    /// Rewrite a registration's `gitdir` backlink to the relative layout
    /// `worktree.useRelativePaths` (git >= 2.48) produces, without requiring
    /// that git version on the test host.
    fn make_backlink_relative(repo: &Path, reg_name: &str, worktree: &Path) {
        let reg_dir = repo.join(".git").join("worktrees").join(reg_name);
        let target = worktree.join(".git");
        let mut ups = PathBuf::new();
        let mut cursor = reg_dir.as_path();
        loop {
            if let Ok(rest) = target.strip_prefix(cursor) {
                std::fs::write(
                    reg_dir.join("gitdir"),
                    format!("{}\n", ups.join(rest).display()),
                )
                .unwrap();
                return;
            }
            cursor = cursor.parent().expect("shared ancestor");
            ups.push("..");
        }
    }

    #[test]
    fn resolves_relative_backlink_against_registration_dir() {
        let (tmp, repo) = init_repo_with_worktrees();

        let stale = tmp.path().join("rel-stale");
        add_worktree(&repo, &stale);
        make_backlink_relative(&repo, "rel-stale", &stale);
        std::fs::remove_dir_all(&stale).unwrap();

        let live = tmp.path().join("rel-live");
        add_worktree(&repo, &live);
        make_backlink_relative(&repo, "rel-live", &live);

        let removed_live = remove_stale_worktree_registrations_under(&repo, tmp.path());
        assert_eq!(removed_live, 1, "only the stale relative entry is removed");
        assert!(!repo.join(".git/worktrees/rel-stale").exists());
        assert!(
            repo.join(".git/worktrees/rel-live").exists(),
            "live worktree with relative backlink must survive"
        );
    }

    #[test]
    fn keeps_registration_when_worktree_still_exists() {
        let (tmp, repo) = init_repo_with_worktrees();
        let wt = tmp.path().join("live-wt");
        add_worktree(&repo, &wt);

        let removed = remove_stale_worktree_registration(&repo, &wt);

        assert_eq!(removed, 0);
        assert!(repo.join(".git/worktrees/live-wt").exists());
    }

    #[test]
    fn keeps_locked_registration() {
        let (tmp, repo) = init_repo_with_worktrees();
        let wt = tmp.path().join("locked-wt");
        add_worktree(&repo, &wt);
        run_git(&repo, &["worktree", "lock", wt.to_str().unwrap()]);
        std::fs::remove_dir_all(&wt).unwrap();

        let removed = remove_stale_worktree_registration(&repo, &wt);

        assert_eq!(removed, 0);
        assert!(repo.join(".git/worktrees/locked-wt").exists());
    }

    #[test]
    fn under_prefix_removes_only_owned_stale_registrations() {
        let (tmp, repo) = init_repo_with_worktrees();
        let git_worktrees = repo.join(".git").join("worktrees");

        let owned_base = tmp.path().join("owned-base");
        let owned_stale = owned_base.join("instance").join("wt-stale");
        let owned_locked = owned_base.join("instance").join("wt-locked");
        let owned_live = owned_base.join("instance").join("wt-live");
        std::fs::create_dir_all(owned_stale.parent().unwrap()).unwrap();
        add_worktree(&repo, &owned_stale);
        add_worktree(&repo, &owned_locked);
        add_worktree(&repo, &owned_live);
        std::fs::remove_dir_all(&owned_stale).unwrap();
        run_git(&repo, &["worktree", "lock", owned_locked.to_str().unwrap()]);
        std::fs::remove_dir_all(&owned_locked).unwrap();

        let foreign = tmp.path().join("foreign-wt");
        add_worktree(&repo, &foreign);
        std::fs::rename(&foreign, tmp.path().join("foreign-wt-moved")).unwrap();

        std::fs::create_dir(git_worktrees.join("bare-entry")).unwrap();

        let removed = remove_stale_worktree_registrations_under(&repo, &owned_base);

        assert_eq!(removed, 1);
        assert!(!git_worktrees.join("wt-stale").exists());
        assert!(
            git_worktrees.join("wt-locked").exists(),
            "locked registration must survive even when owned and stale"
        );
        assert!(
            git_worktrees.join("wt-live").exists(),
            "live owned registration must survive"
        );
        assert!(
            git_worktrees.join("foreign-wt").exists(),
            "foreign registration must survive even when its path is hidden"
        );
        assert!(git_worktrees.join("bare-entry").exists());
        assert!(git_worktrees.exists());
    }

    #[cfg(unix)]
    #[test]
    fn under_prefix_matches_symlinked_base_spelling() {
        let (tmp, repo) = init_repo_with_worktrees();

        let real_base = tmp.path().join("real-base");
        std::fs::create_dir(&real_base).unwrap();
        let wt = real_base.join("wt");
        add_worktree(&repo, &wt);
        std::fs::remove_dir_all(&wt).unwrap();

        let alias_base = tmp.path().join("alias-base");
        std::os::unix::fs::symlink(&real_base, &alias_base).unwrap();

        let removed = remove_stale_worktree_registrations_under(&repo, &alias_base);
        assert_eq!(removed, 1, "symlinked base spelling must match");
        assert!(!repo.join(".git/worktrees/wt").exists());
    }

    #[test]
    fn matches_across_symlinked_parent_spelling() {
        let (tmp, repo) = init_repo_with_worktrees();
        let real_parent = tmp.path().join("real-parent");
        std::fs::create_dir(&real_parent).unwrap();
        let wt = real_parent.join("wt");
        add_worktree(&repo, &wt);
        std::fs::remove_dir_all(&wt).unwrap();

        #[cfg(unix)]
        {
            let alias = tmp.path().join("alias-parent");
            std::os::unix::fs::symlink(&real_parent, &alias).unwrap();
            let removed = remove_stale_worktree_registration(&repo, &alias.join("wt"));
            assert_eq!(removed, 1, "symlinked spelling of the parent must match");
            assert!(!repo.join(".git/worktrees/wt").exists());
        }
    }
}
