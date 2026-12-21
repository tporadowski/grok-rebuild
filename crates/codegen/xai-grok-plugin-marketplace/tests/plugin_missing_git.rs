//! Marketplace plugin fetches explain a missing git binary.

use std::ffi::OsString;
use std::path::Path;

use xai_grok_agent::plugins::install_registry::{
    InstallError, InstallKind, InstallRegistry, InstalledRepo, MarketplaceProvenance,
};
use xai_grok_plugin_marketplace::git::{stored_marketplace_git_ref, sync_source_cache};
use xai_grok_plugin_marketplace::installer::update_from_marketplace_entry_transactional;
use xai_grok_plugin_marketplace::types::MarketplaceEntry;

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

fn assert_kept(shown: &str, prefix: &str) {
    assert!(
        shown.contains(prefix),
        "expected `{prefix}` to stay, got: {shown}"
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

fn entry(remote_sha: Option<&str>) -> MarketplaceEntry {
    MarketplaceEntry {
        name: "demo".into(),
        version: None,
        description: None,
        category: None,
        author: None,
        tags: Vec::new(),
        keywords: Vec::new(),
        domains: Vec::new(),
        homepage: None,
        relative_path: "plugins/demo".into(),
        skill_count: 0,
        has_hooks: false,
        has_agents: false,
        has_mcp: false,
        remote_url: Some("https://example.com/plugin.git".into()),
        remote_ref: if remote_sha.is_none() {
            Some("main".into())
        } else {
            None
        },
        remote_sha: remote_sha.map(str::to_string),
        remote_subdir: None,
        components: None,
    }
}

fn registry_with_plugin(root: &Path) -> InstallRegistry {
    let mut registry = InstallRegistry::empty(root.join("installed"));
    let repo_path = root.join("existing");
    std::fs::create_dir_all(&repo_path).unwrap();
    registry.insert(
        "demo-key".into(),
        InstalledRepo {
            kind: InstallKind::Git {
                url: "https://example.com/plugin.git".into(),
                git_ref: Some("main".into()),
                commit: "abc".into(),
                subdir: None,
            },
            installed_at: String::new(),
            updated_at: String::new(),
            path: repo_path,
            plugins: Default::default(),
            marketplace: Some(MarketplaceProvenance {
                source_url_or_path: "https://example.com/market.git".into(),
                source_display_name: "test".into(),
                plugin_subdir: "plugins/demo".into(),
            }),
        },
    );
    registry
}

#[test]
fn marketplace_plugin_fetch_explains_when_git_is_missing() {
    let root = tempfile::tempdir().expect("temp");
    let missing_dir = root.path().join("missing");
    std::fs::create_dir(&missing_dir).unwrap();
    let missing = missing_dir.join("git");
    let cache = root.path().join("cache");

    let _missing_git = GitBin::set(&missing);
    let synced = sync_source_cache("https://example.com/market.git", None, &cache).unwrap_err();
    assert_missing(&synced);

    let listed =
        stored_marketplace_git_ref("https://example.com/market.git", "main", false).unwrap_err();
    assert_missing(&listed);

    let mut registry = registry_with_plugin(root.path());
    let provenance = MarketplaceProvenance {
        source_url_or_path: "https://example.com/market.git".into(),
        source_display_name: "test".into(),
        plugin_subdir: "plugins/demo".into(),
    };
    let updated = update_from_marketplace_entry_transactional(
        root.path(),
        &entry(None),
        provenance.clone(),
        &mut registry,
        false,
    )
    .unwrap_err();
    let InstallError::InstallFailed { .. } = &updated else {
        panic!("expected InstallFailed, got {updated:?}");
    };
    let updated = updated.to_string();
    assert!(updated.starts_with("install failed:"));
    assert_missing(&updated);

    let pinned = update_from_marketplace_entry_transactional(
        root.path(),
        &entry(Some(SHA)),
        provenance,
        &mut registry,
        true,
    )
    .unwrap_err();
    assert_missing(&pinned.to_string());
    drop(_missing_git);

    let blocked = root.path().join("blocked");
    std::fs::create_dir(&blocked).unwrap();
    let git_dir = blocked.join("git");
    std::fs::create_dir(&git_dir).unwrap();
    let _blocked_git = GitBin::set(&git_dir);
    let synced = sync_source_cache("https://example.com/market.git", None, &cache).unwrap_err();
    assert_kept(&synced, "failed to run git clone");
    let listed =
        stored_marketplace_git_ref("https://example.com/market.git", "main", false).unwrap_err();
    assert_kept(&listed, "git ls-remote failed");
}
