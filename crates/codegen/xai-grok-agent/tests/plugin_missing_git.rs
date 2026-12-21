//! A plugin install that cannot start git says to install git and restart Grok.

use std::ffi::OsString;
use std::path::Path;

use xai_grok_agent::plugins::git_install::{InstallSource, install_from_source, update_repo};
use xai_grok_agent::plugins::install_registry::{
    InstallError, InstallKind, InstallRegistry, InstalledRepo,
};

const SENTENCE: &str = "Git is missing. Install git and restart Grok.";
const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

struct GitBin {
    previous: Option<OsString>,
}

impl GitBin {
    fn set(path: &Path) -> Self {
        let previous = std::env::var_os("GIT_BIN_PATH");
        // SAFETY: this binary's only test sets the var and restores it on drop.
        // No other test in this process reads GIT_BIN_PATH.
        unsafe { std::env::set_var("GIT_BIN_PATH", path) };
        Self { previous }
    }
}

impl Drop for GitBin {
    fn drop(&mut self) {
        match self.previous.take() {
            Some(value) => unsafe { std::env::set_var("GIT_BIN_PATH", value) },
            None => unsafe { std::env::remove_var("GIT_BIN_PATH") },
        }
    }
}

fn branch_source() -> InstallSource {
    InstallSource::Git {
        url: "https://example.com/plugin.git".into(),
        git_ref: Some("main".into()),
        git_sha: None,
        subdir: None,
    }
}

fn sha_source() -> InstallSource {
    InstallSource::Git {
        url: "https://example.com/plugin.git".into(),
        git_ref: None,
        git_sha: Some(SHA.into()),
        subdir: None,
    }
}

fn installed_branch(path: &Path) -> InstalledRepo {
    InstalledRepo {
        kind: InstallKind::Git {
            url: "https://example.com/plugin.git".into(),
            git_ref: Some("main".into()),
            commit: "abc".into(),
            subdir: None,
        },
        installed_at: String::new(),
        updated_at: String::new(),
        path: path.to_path_buf(),
        plugins: Default::default(),
        marketplace: None,
    }
}

fn assert_missing(shown: &str) {
    assert!(
        shown.contains(SENTENCE),
        "expected the missing-git sentence, got: {shown}"
    );
    assert!(
        !shown.contains("os error"),
        "raw spawn text leaked: {shown}"
    );
}

fn must_fail<T>(result: Result<T, InstallError>) -> InstallError {
    match result {
        Err(err) => err,
        Ok(_) => panic!("expected the git spawn to fail"),
    }
}

fn assert_kept(shown: &str, op: &str) {
    assert!(
        shown.contains(&format!("failed to run git {op}")),
        "expected the existing spawn text for {op}, got: {shown}"
    );
    assert!(
        !shown.contains("restart Grok"),
        "this spawn failure must keep its own text: {shown}"
    );
    assert!(
        !shown.contains("Git is missing"),
        "this spawn failure must not say git is missing: {shown}"
    );
}

#[test]
fn plugin_install_explains_when_git_is_missing() {
    let root = tempfile::tempdir().expect("temp");
    let missing_dir = root.path().join("missing");
    std::fs::create_dir(&missing_dir).unwrap();
    let missing = missing_dir.join("git");
    let registry = InstallRegistry::empty(root.path().join("installed"));
    let repo_dir = root.path().join("repo");
    std::fs::create_dir(&repo_dir).unwrap();

    let _missing_git = GitBin::set(&missing);
    let clone = must_fail(install_from_source(&branch_source(), &registry, false));
    let InstallError::InstallFailed { .. } = &clone else {
        panic!("expected InstallFailed, got {clone:?}");
    };
    let clone = clone.to_string();
    assert!(clone.starts_with("install failed:"));
    assert_missing(&clone);

    let pinned = must_fail(install_from_source(&sha_source(), &registry, true));
    assert_missing(&pinned.to_string());

    let pulled = must_fail(update_repo("plugin", &installed_branch(&repo_dir), false));
    assert_missing(&pulled.to_string());
    drop(_missing_git);

    let blocked = root.path().join("blocked");
    std::fs::create_dir(&blocked).unwrap();
    let git_dir = blocked.join("git");
    std::fs::create_dir(&git_dir).unwrap();
    let _blocked_git = GitBin::set(&git_dir);
    let clone = must_fail(install_from_source(&branch_source(), &registry, false));
    assert_kept(&clone.to_string(), "clone");
    let pinned = must_fail(install_from_source(&sha_source(), &registry, true));
    assert_kept(&pinned.to_string(), "init");
    let pulled = must_fail(update_repo("plugin", &installed_branch(&repo_dir), false));
    assert_kept(&pulled.to_string(), "pull");
}
