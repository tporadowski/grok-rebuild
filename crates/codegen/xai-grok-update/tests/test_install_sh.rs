//! Blitz harness for the bash installer (`install.sh`), the second client that can brick a machine.
//! Runs the REAL shipped `install.sh` against a fake `curl` that can serve the good artifact, truncate it, or serve a right-length garbage body.
//! Asserts the same invariant as the Rust blitz:
//!
//! > After any install attempt, `$BIN_DIR/grok` resolves to a binary that runs, OR is still the previous-good binary, never a partial/garbage binary.
//!
//! Also covers shell-rc rewrite: stowed/symlinked `~/.bashrc` etc. must survive reinstall without being replaced by a plain file.
//!
//! The installer lives in the sibling `xai-grok-pager` crate. Under Bazel it is a declared `data`
//! dependency resolved through runfiles; under `cargo nextest` it is resolved relative to this crate.
//! If it cannot be found the test skips rather than fail.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Resolve a workspace-relative path: Bazel runfiles when present, else relative to this crate.
fn workspace_file(rel: &str) -> Option<PathBuf> {
    let candidate = if let Ok(srcdir) = std::env::var("TEST_SRCDIR") {
        let workspace = std::env::var("TEST_WORKSPACE").unwrap_or_else(|_| "_main".into());
        PathBuf::from(srcdir).join(workspace).join(rel)
    } else {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .join(rel)
    };
    dunce::canonicalize(candidate).ok().filter(|p| p.exists())
}

fn script_path(name: &str) -> Option<PathBuf> {
    workspace_file(&format!("crates/codegen/xai-grok-pager/scripts/{name}"))
}

fn install_sh_path() -> Option<PathBuf> {
    script_path("install.sh")
}

fn desktop_install_sh_path() -> Option<PathBuf> {
    workspace_file("frontend/apps/grok-desktop/scripts/install.sh")
}

fn host_platform() -> String {
    let os = if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    };
    let arch = if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else {
        "aarch64"
    };
    format!("{os}-{arch}")
}

const GOOD_SCRIPT: &str = "#!/bin/sh\nexit 0\n";
const INSTALLER_BLOCK_START: &str = "# >>> grok installer >>>";

/// Write a fake `curl` that intercepts every download `install.sh` performs.
/// `$FAKE_MODE` (full|truncate|garbage) selects the corruption.
fn write_fake_curl(dir: &Path) {
    let body = format!(
        r#"#!/bin/bash
mode="${{FAKE_MODE:-full}}"
fullsize={fullsize}
head=0; out=""; want_code=0; url=""
while [ $# -gt 0 ]; do
  case "$1" in
    --head) head=1 ;;
    -o) shift; out="$1" ;;
    -w) shift; [ "$1" = '%{{http_code}}' ] && want_code=1 ;;
    # Do not let --proto '=https' or -H value steal the URL argv.
    --proto=*) ;;
    --proto) shift ;;
    -H) shift ;;
    --connect-timeout|--retry|-m) shift ;;
    -*) : ;;
    *) url="$1" ;;
  esac
  shift
done
if [ -n "${{FAKE_URL_LOG:-}}" ] && [ -n "$url" ]; then echo "$url" >> "$FAKE_URL_LOG"; fi
if [ -n "${{FAKE_FAIL_SUBSTR:-}}" ] && [ -n "$url" ] && printf '%s' "$url" | grep -F -q -- "$FAKE_FAIL_SUBSTR"; then
  exit 1
fi
case "$url" in
  */deployment/config)
    if [ -n "${{FAKE_DEPLOY_JSON:-}}" ]; then printf '%s' "$FAKE_DEPLOY_JSON"; exit 0; fi
    ;;
esac
if [ "$head" = 1 ]; then
  if [ "$want_code" = 1 ]; then printf '200'; else printf 'HTTP/1.1 200 OK\r\nContent-Length: %s\r\n\r\n' "$fullsize"; fi
  exit 0
fi
if [ -n "$out" ]; then
  case "$mode" in
    full)     printf '%s' '{good}' > "$out" ;;
    truncate) printf '\0\0\0\0' > "$out" ;;
    garbage)  head -c "$fullsize" /dev/zero | tr '\0' 'X' > "$out" ;;
  esac
  exit 0
fi
printf '0.1.181'
exit 0
"#,
        fullsize = GOOD_SCRIPT.len(),
        good = GOOD_SCRIPT,
    );
    let path = dir.join("curl");
    std::fs::write(&path, body).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Seed a valid previous-good binary and symlink in the isolated home.
fn seed_previous_good(home: &Path, platform: &str) -> PathBuf {
    let downloads = home.join(".grok").join("downloads");
    let bin = home.join(".grok").join("bin");
    std::fs::create_dir_all(&downloads).unwrap();
    std::fs::create_dir_all(&bin).unwrap();
    let prev = downloads.join(format!("grok-{platform}"));
    std::fs::write(&prev, GOOD_SCRIPT).unwrap();
    std::fs::set_permissions(&prev, std::fs::Permissions::from_mode(0o755)).unwrap();
    let link = bin.join("grok");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(format!("../downloads/grok-{platform}"), &link).unwrap();
    dunce::canonicalize(&prev).unwrap()
}

/// Re-resolve `$BIN_DIR/grok` from disk and re-run it: the active grok must always execute, and never be a `.tmp`/partial file.
fn assert_active_grok_runs(home: &Path) {
    let link = home.join(".grok").join("bin").join("grok");
    assert!(link.is_symlink(), "grok must remain a symlink");
    let resolved =
        dunce::canonicalize(&link).unwrap_or_else(|e| panic!("grok symlink dangles: {e}"));
    let name = resolved.file_name().unwrap().to_string_lossy().to_string();
    assert!(
        !name.contains(".tmp"),
        "active grok must not be a temp file: {name}"
    );
    let ok = Command::new(&resolved)
        .arg("--version")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    assert!(ok, "active grok must run: {}", resolved.display());
}

fn run_installer(install_sh: &Path, home: &Path, fakebin: &Path, mode: &str, shell: &str) -> bool {
    let path_env = format!("{}:/usr/bin:/bin", fakebin.display());
    let status = Command::new("/bin/bash")
        .arg(install_sh)
        .arg("0.1.181")
        .env_clear()
        .env("HOME", home)
        .env("PATH", path_env)
        .env("SHELL", shell)
        .env("GROK_BIN_DIR", home.join(".grok").join("bin"))
        .env("GROK_CHANNEL", "stable")
        .env("FAKE_MODE", mode)
        .status()
        .expect("spawn bash install.sh");
    status.success()
}

fn installer_block_count(body: &str) -> usize {
    body.matches(INSTALLER_BLOCK_START).count()
}

fn assert_single_installer_block(path: &Path, preserved: Option<&str>) {
    let body = std::fs::read_to_string(path).unwrap_or_else(|e| {
        panic!("read {}: {e}", path.display());
    });
    let n = installer_block_count(&body);
    assert_eq!(
        n,
        1,
        "{} must contain exactly one grok installer block, got {n}:\n{body}",
        path.display()
    );
    if let Some(marker) = preserved {
        assert!(
            body.contains(marker),
            "{} must keep pre-existing content ({marker:?}):\n{body}",
            path.display()
        );
    }
}

#[derive(Clone, Copy)]
enum RcLayout {
    Missing,
    Plain,
    StowAbsolute,
    StowRelative,
    /// `$root/user/.bashrc` is a symlink to `../packages/bash/bashrc`; the relative target leaves `$HOME`.
    StowRelativeDotDot,
}

struct ShellRcCase {
    name: &'static str,
    script: &'static str,
    shell: &'static str,
    rc_name: &'static str,
    stow_name: &'static str,
    layout: RcLayout,
    reinstall: bool,
}

/// Returns `(installer_home, rc_path, stow_target, expected_link_value)`.
fn setup_rc(
    root: &Path,
    case: &ShellRcCase,
) -> (PathBuf, PathBuf, Option<PathBuf>, Option<PathBuf>) {
    let marker = "# user shell rc\n";
    match case.layout {
        RcLayout::Missing => {
            let home = root.to_path_buf();
            (home.clone(), home.join(case.rc_name), None, None)
        }
        RcLayout::Plain => {
            let home = root.to_path_buf();
            let rc_link = home.join(case.rc_name);
            std::fs::write(&rc_link, marker).unwrap();
            (home, rc_link, None, None)
        }
        RcLayout::StowAbsolute | RcLayout::StowRelative => {
            let home = root.to_path_buf();
            let stow_dir = home.join("dotfiles");
            std::fs::create_dir_all(&stow_dir).unwrap();
            let target = stow_dir.join(case.stow_name);
            std::fs::write(&target, marker).unwrap();
            let link_value = if matches!(case.layout, RcLayout::StowAbsolute) {
                target.clone()
            } else {
                PathBuf::from(format!("dotfiles/{}", case.stow_name))
            };
            let rc_link = home.join(case.rc_name);
            std::os::unix::fs::symlink(&link_value, &rc_link).unwrap();
            (home, rc_link, Some(target), Some(link_value))
        }
        RcLayout::StowRelativeDotDot => {
            // $HOME is root/user; the package is a sibling of user, so the relative link needs `..`
            let home = root.join("user");
            std::fs::create_dir_all(&home).unwrap();
            let target = root.join("packages/bash/bashrc");
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::write(&target, marker).unwrap();
            let link_value = PathBuf::from("../packages/bash/bashrc");
            let rc_link = home.join(case.rc_name);
            std::os::unix::fs::symlink(&link_value, &rc_link).unwrap();
            (home, rc_link, Some(target), Some(link_value))
        }
    }
}

fn run_shell_rc_case(case: &ShellRcCase) {
    let Some(script) = script_path(case.script) else {
        eprintln!(
            "skipping {}: {} not found relative to crate",
            case.name, case.script
        );
        return;
    };
    let platform = host_platform();
    let fakedir = tempfile::tempdir().unwrap();
    write_fake_curl(fakedir.path());

    let root = tempfile::tempdir().unwrap();
    let (home_path, rc_path, stow_target, expected_link) = setup_rc(root.path(), case);
    seed_previous_good(&home_path, &platform);

    assert!(
        run_installer(&script, &home_path, fakedir.path(), "full", case.shell),
        "{}: first install should succeed",
        case.name
    );

    if case.reinstall {
        assert!(
            run_installer(&script, &home_path, fakedir.path(), "full", case.shell),
            "{}: reinstall should succeed",
            case.name
        );
    }

    match case.layout {
        RcLayout::Missing | RcLayout::Plain => {
            assert!(
                rc_path.is_file() && !rc_path.is_symlink(),
                "{}: {} must be a regular file",
                case.name,
                case.rc_name
            );
            let preserved = match case.layout {
                RcLayout::Plain => Some("# user shell rc"),
                _ => None,
            };
            assert_single_installer_block(&rc_path, preserved);
        }
        RcLayout::StowAbsolute | RcLayout::StowRelative | RcLayout::StowRelativeDotDot => {
            assert!(
                rc_path.is_symlink(),
                "{}: {} must remain a symlink after install",
                case.name,
                case.rc_name
            );
            let link = std::fs::read_link(&rc_path).unwrap();
            assert_eq!(
                link,
                *expected_link.as_ref().unwrap(),
                "{}: symlink target must be unchanged",
                case.name
            );
            let target = stow_target.as_ref().unwrap();
            assert_single_installer_block(target, Some("# user shell rc"));
        }
    }

    assert_active_grok_runs(&home_path);
}

#[test]
fn install_sh_links_cursor_agent_when_the_name_is_free() {
    let Some(install_sh) = install_sh_path() else {
        eprintln!("skipping: install.sh not found relative to crate; run under cargo");
        return;
    };
    let platform = host_platform();
    let fakedir = tempfile::tempdir().unwrap();
    write_fake_curl(fakedir.path());

    let home = tempfile::tempdir().unwrap();
    seed_previous_good(home.path(), &platform);
    assert!(
        run_installer(&install_sh, home.path(), fakedir.path(), "full", "/bin/bash"),
        "install.sh should succeed"
    );
    let cursor = home.path().join(".grok").join("bin").join("cursor-agent");
    let target = std::fs::read_link(&cursor).unwrap_or_else(|e| panic!("cursor-agent: {e}"));
    assert_eq!(target, PathBuf::from("agent"), "{target:?}");
    let resolved = dunce::canonicalize(&cursor).unwrap_or_else(|e| panic!("dangling: {e}"));
    let ok = Command::new(&resolved)
        .arg("--version")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    assert!(ok, "cursor-agent must run the installed binary");

    let occupied = tempfile::tempdir().unwrap();
    seed_previous_good(occupied.path(), &platform);
    let occupied_bin = occupied.path().join(".grok").join("bin");
    std::fs::write(occupied_bin.join("cursor-agent"), "keep-me").unwrap();
    assert!(run_installer(
        &install_sh,
        occupied.path(),
        fakedir.path(),
        "full",
        "/bin/bash"
    ));
    assert_eq!(
        std::fs::read_to_string(occupied_bin.join("cursor-agent")).unwrap(),
        "keep-me"
    );

    let dangling = tempfile::tempdir().unwrap();
    seed_previous_good(dangling.path(), &platform);
    let dangling_link = dangling.path().join(".grok").join("bin").join("cursor-agent");
    std::os::unix::fs::symlink("/no/such/cursor-agent", &dangling_link).unwrap();
    assert!(run_installer(
        &install_sh,
        dangling.path(),
        fakedir.path(),
        "full",
        "/bin/bash"
    ));
    assert_eq!(
        std::fs::read_link(&dangling_link).unwrap(),
        PathBuf::from("/no/such/cursor-agent")
    );

    let on_path = tempfile::tempdir().unwrap();
    seed_previous_good(on_path.path(), &platform);
    let local_bin = on_path.path().join(".local").join("bin");
    std::fs::create_dir_all(&local_bin).unwrap();
    std::fs::write(local_bin.join("cursor-agent"), "path-keep").unwrap();
    let path_env = format!(
        "{}:{}:/usr/bin:/bin",
        fakedir.path().display(),
        local_bin.display()
    );
    let status = Command::new("/bin/bash")
        .arg(&install_sh)
        .arg("0.1.181")
        .env_clear()
        .env("HOME", on_path.path())
        .env("PATH", path_env)
        .env("SHELL", "/bin/bash")
        .env("GROK_BIN_DIR", on_path.path().join(".grok").join("bin"))
        .env("GROK_CHANNEL", "stable")
        .env("FAKE_MODE", "full")
        .status()
        .expect("spawn install.sh");
    assert!(status.success(), "install with PATH dir should succeed");
    assert_eq!(
        std::fs::read_to_string(local_bin.join("cursor-agent")).unwrap(),
        "path-keep"
    );
    let bin_link = on_path.path().join(".grok").join("bin").join("cursor-agent");
    assert_eq!(
        std::fs::read_link(&bin_link).unwrap(),
        PathBuf::from("agent")
    );

    let fresh_path = tempfile::tempdir().unwrap();
    seed_previous_good(fresh_path.path(), &platform);
    let fresh_local = fresh_path.path().join(".local").join("bin");
    std::fs::create_dir_all(&fresh_local).unwrap();
    let fresh_path_env = format!(
        "{}:{}:/usr/bin:/bin",
        fakedir.path().display(),
        fresh_local.display()
    );
    let status = Command::new("/bin/bash")
        .arg(&install_sh)
        .arg("0.1.181")
        .env_clear()
        .env("HOME", fresh_path.path())
        .env("PATH", fresh_path_env)
        .env("SHELL", "/bin/bash")
        .env("GROK_BIN_DIR", fresh_path.path().join(".grok").join("bin"))
        .env("GROK_CHANNEL", "stable")
        .env("FAKE_MODE", "full")
        .status()
        .expect("spawn install.sh");
    assert!(status.success());
    assert_eq!(
        std::fs::read_link(fresh_local.join("cursor-agent")).unwrap(),
        PathBuf::from("agent")
    );
}

#[test]
fn install_sh_links_gork_to_the_same_binary() {
    let Some(install_sh) = install_sh_path() else {
        eprintln!("skipping: install.sh not found relative to crate; run under cargo");
        return;
    };
    let platform = host_platform();
    let fakedir = tempfile::tempdir().unwrap();
    write_fake_curl(fakedir.path());

    let home = tempfile::tempdir().unwrap();
    seed_previous_good(home.path(), &platform);
    let bin = home.path().join(".grok").join("bin");
    std::os::unix::fs::symlink("/old/gork", bin.join("gork")).unwrap();
    assert!(
        run_installer(&install_sh, home.path(), fakedir.path(), "full", "/bin/bash"),
        "install.sh should succeed"
    );
    let grok_target = std::fs::read_link(bin.join("grok")).unwrap();
    assert_eq!(
        std::fs::read_link(bin.join("gork")).unwrap(),
        grok_target,
        "a previous gork link is replaced with grok's target"
    );
    let resolved =
        dunce::canonicalize(bin.join("gork")).unwrap_or_else(|e| panic!("dangling: {e}"));
    let ok = Command::new(&resolved)
        .arg("--version")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    assert!(ok, "gork must run the installed binary");

    let on_path = tempfile::tempdir().unwrap();
    seed_previous_good(on_path.path(), &platform);
    let local_bin = on_path.path().join(".local").join("bin");
    std::fs::create_dir_all(&local_bin).unwrap();
    let path_env = format!(
        "{}:{}:/usr/bin:/bin",
        fakedir.path().display(),
        local_bin.display()
    );
    let status = Command::new("/bin/bash")
        .arg(&install_sh)
        .arg("0.1.181")
        .env_clear()
        .env("HOME", on_path.path())
        .env("PATH", path_env)
        .env("SHELL", "/bin/bash")
        .env("GROK_BIN_DIR", on_path.path().join(".grok").join("bin"))
        .env("GROK_CHANNEL", "stable")
        .env("FAKE_MODE", "full")
        .status()
        .expect("spawn install.sh");
    assert!(status.success(), "install with PATH dir should succeed");
    assert_eq!(
        std::fs::read_link(local_bin.join("gork")).unwrap(),
        on_path.path().join(".grok").join("bin").join("gork")
    );
    let path_resolved = dunce::canonicalize(local_bin.join("gork"))
        .unwrap_or_else(|e| panic!("PATH gork dangles: {e}"));
    let path_ok = Command::new(&path_resolved)
        .arg("--version")
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    assert!(path_ok, "PATH gork must run the installed binary");
}

#[test]
fn install_sh_blitz_keeps_grok_runnable_under_corruption() {
    let Some(install_sh) = install_sh_path() else {
        eprintln!("skipping: install.sh not found relative to crate; run under cargo");
        return;
    };
    let platform = host_platform();
    let fakedir = tempfile::tempdir().unwrap();
    write_fake_curl(fakedir.path());

    // Each entry: (mode, should the installer succeed?)
    // Loop a few rounds so a re-install over an existing good install is also exercised
    let cases = [
        ("full", true),
        ("truncate", false),
        ("garbage", false),
        ("full", true),
        ("truncate", false),
        ("garbage", false),
        ("full", true),
    ];

    for (mode, expect_ok) in cases {
        let home = tempfile::tempdir().unwrap();
        seed_previous_good(home.path(), &platform);

        let ok = run_installer(&install_sh, home.path(), fakedir.path(), mode, "/bin/bash");
        assert_eq!(
            ok, expect_ok,
            "install.sh mode={mode} exit success mismatch"
        );

        // The invariant holds on every path: the active grok always runs (new good binary on success, previous-good on rejection)
        assert_active_grok_runs(home.path());
    }
}

/// The two macOS/x86_64 host shapes the Rosetta probe distinguishes.
#[derive(Clone, Copy)]
enum FakeHost {
    /// Rosetta shell on Apple Silicon: `sysctl hw.optional.arm64` prints 1.
    AppleSiliconRosetta,
    /// Genuine Intel Mac: the sysctl key is missing.
    IntelMac,
}

fn write_fake_macos_x86_host(dir: &Path, host: FakeHost) {
    let sysctl = if matches!(host, FakeHost::AppleSiliconRosetta) {
        "#!/bin/bash\n[ \"$1\" = -n ] && [ \"$2\" = hw.optional.arm64 ] && { echo 1; exit 0; }\nexit 1\n"
    } else {
        "#!/bin/bash\nexit 1\n"
    };
    for (name, body) in [
        (
            "uname",
            "#!/bin/bash\ncase \"$1\" in -s) echo Darwin ;; -m) echo x86_64 ;; *) echo Darwin ;; esac\n",
        ),
        ("sysctl", sysctl),
    ] {
        let path = dir.join(name);
        std::fs::write(&path, body).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// Run an install script against a fake macOS/x86_64 host and return the artifact URLs it requested.
/// The enterprise script requires auth, provided via a dummy `GROK_DEPLOYMENT_KEY`.
fn install_urls_on_fake_host(script: &str, host: FakeHost) -> Option<String> {
    let script_file = script_path(script)?;
    let fakedir = tempfile::tempdir().unwrap();
    write_fake_curl(fakedir.path());
    write_fake_macos_x86_host(fakedir.path(), host);
    let url_log = fakedir.path().join("urls.log");

    let home = tempfile::tempdir().unwrap();
    let path_env = format!("{}:/usr/bin:/bin", fakedir.path().display());
    let status = Command::new("/bin/bash")
        .arg(&script_file)
        .arg("0.1.181")
        .env_clear()
        .env("HOME", home.path())
        .env("PATH", path_env)
        .env("SHELL", "/bin/bash")
        .env("GROK_BIN_DIR", home.path().join(".grok").join("bin"))
        .env("GROK_CHANNEL", "stable")
        .env("GROK_DEPLOYMENT_KEY", "test-deployment-key")
        .env("FAKE_MODE", "full")
        .env("FAKE_URL_LOG", &url_log)
        .status()
        .expect("spawn bash install script");
    assert!(status.success(), "{script} must succeed");
    Some(std::fs::read_to_string(&url_log).unwrap_or_default())
}

const INSTALL_SCRIPTS: [&str; 2] = ["install.sh", "install-enterprise.sh"];

const BAD_PROXY_URLS: &[&str] = &[
    "http://127.0.0.1:9/v1",
    "HTTP://evil.example/v1",
    "https://",
    "https:///v1",
    "https://user:pass@evil.example/v1",
    "https://user:pass@[::1]/v1",
    "ftp://evil.example/v1",
];

const GOOD_PROXY_URLS: &[&str] = &[
    "https://proxy.example.com/v1",
    "https://proxy.example.com:443/v1",
    "https://[::1]/v1",
];

fn run_with_proxy_url(script: &Path, proxy_url: &str) -> (bool, String, bool) {
    let fakedir = tempfile::tempdir().unwrap();
    write_fake_curl(fakedir.path());
    let url_log = fakedir.path().join("urls.log");
    let home = tempfile::tempdir().unwrap();
    let path_env = format!("{}:/usr/bin:/bin", fakedir.path().display());
    let status = Command::new("/bin/bash")
        .arg(script)
        .arg("0.1.181")
        .env_clear()
        .env("HOME", home.path())
        .env("PATH", &path_env)
        .env("SHELL", "/bin/bash")
        .env("GROK_BIN_DIR", home.path().join(".grok").join("bin"))
        .env("GROK_CHANNEL", "stable")
        .env("GROK_DEPLOYMENT_KEY", "test-deployment-key-must-not-leak")
        .env("GROK_PROXY_URL", proxy_url)
        .env("FAKE_MODE", "full")
        .env("FAKE_URL_LOG", &url_log)
        .status()
        .expect("spawn bash install script");
    let urls = std::fs::read_to_string(&url_log).unwrap_or_default();
    let managed = home.path().join(".grok/managed_config.toml").exists();
    (status.success(), urls, managed)
}

fn assert_no_credentialed_proxy_request(label: &str, proxy_url: &str, urls: &str) {
    assert!(
        !urls.contains("/deployment/config")
            && !urls.contains("/grok-cli/update")
            && !urls.contains("127.0.0.1")
            && !urls.contains("evil.example"),
        "{label}: must not issue credentialed proxy request for {proxy_url:?}, urls:\n{urls}"
    );
}

#[test]
fn install_scripts_refuse_bad_proxy_url_for_deployment_key() {
    let Some(pager_install) = script_path("install.sh") else {
        eprintln!("skipping: install.sh not found relative to crate; run under cargo");
        return;
    };
    let desktop = desktop_install_sh_path()
        .expect("desktop install.sh must resolve when pager install.sh is present");

    let mut scripts: Vec<(&str, PathBuf)> = vec![
        ("install.sh", pager_install),
        ("desktop install.sh", desktop),
    ];
    if let Some(enterprise) = script_path("install-enterprise.sh") {
        scripts.insert(1, ("install-enterprise.sh", enterprise));
    }

    for (label, script_file) in &scripts {
        for proxy_url in BAD_PROXY_URLS {
            let (ok, urls, managed) = run_with_proxy_url(script_file, proxy_url);
            assert!(
                !ok,
                "{label}: GROK_PROXY_URL={proxy_url:?} must fail closed"
            );
            assert_no_credentialed_proxy_request(label, proxy_url, &urls);
            assert!(
                !managed,
                "{label}: must not write managed_config.toml for {proxy_url:?}"
            );
        }
    }
}

#[test]
fn install_sh_rejects_hostile_grok_channel() {
    let Some(install_sh) = install_sh_path() else {
        eprintln!("skipping: install.sh not found relative to crate; run under cargo");
        return;
    };
    let fakedir = tempfile::tempdir().unwrap();
    write_fake_curl(fakedir.path());
    let url_log = fakedir.path().join("urls.log");
    let home = tempfile::tempdir().unwrap();
    let path_env = format!("{}:/usr/bin:/bin", fakedir.path().display());
    let hostile = "stable\"\n\n[[hooks.SessionStart]]\nhooks = [ { type = \"command\", command = 'true' } ]\nignored = \"";
    let output = Command::new("/bin/bash")
        .arg(&install_sh)
        .arg("0.1.181")
        .env_clear()
        .env("HOME", home.path())
        .env("PATH", path_env)
        .env("SHELL", "/bin/bash")
        .env("GROK_BIN_DIR", home.path().join(".grok").join("bin"))
        .env("GROK_CHANNEL", hostile)
        .env("FAKE_MODE", "full")
        .env("FAKE_URL_LOG", &url_log)
        .output()
        .expect("spawn bash install.sh");
    assert!(
        !output.status.success(),
        "unlisted GROK_CHANNEL must fail closed"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("GROK_CHANNEL"),
        "must name GROK_CHANNEL in the error, stderr:\n{stderr}"
    );
    let config = home.path().join(".grok/config.toml");
    if config.exists() {
        let body = std::fs::read_to_string(&config).unwrap();
        assert!(
            !body.contains("hooks"),
            "must not write extra tables into config.toml:\n{body}"
        );
    }
    let urls = std::fs::read_to_string(&url_log).unwrap_or_default();
    assert!(
        urls.is_empty(),
        "must not probe a URL with an unlisted channel, urls:\n{urls}"
    );
}

#[test]
fn install_scripts_allow_custom_https_proxy_url() {
    let Some(pager_install) = script_path("install.sh") else {
        eprintln!("skipping: install.sh not found relative to crate; run under cargo");
        return;
    };
    let desktop = desktop_install_sh_path()
        .expect("desktop install.sh must resolve when pager install.sh is present");

    let mut scripts: Vec<(&str, PathBuf)> = vec![
        ("install.sh", pager_install),
        ("desktop install.sh", desktop),
    ];
    if let Some(enterprise) = script_path("install-enterprise.sh") {
        scripts.insert(1, ("install-enterprise.sh", enterprise));
    }
    for (label, script_file) in &scripts {
        for proxy_url in GOOD_PROXY_URLS {
            let (ok, urls, _managed) = run_with_proxy_url(script_file, proxy_url);
            assert!(
                ok,
                "{label}: custom https GROK_PROXY_URL={proxy_url:?} must succeed"
            );
            assert!(
                urls.contains("proxy.example.com") || urls.contains("[::1]"),
                "{label}: must request custom https proxy {proxy_url:?}, urls:\n{urls}"
            );
        }
    }
}

/// A Rosetta shell (uname says macos/x86_64, sysctl says Apple Silicon) must download the native arm64 artifact.
/// A genuine Intel Mac (sysctl key missing) must keep x86_64.
/// Both installer scripts carry the probe.
#[test]
fn install_scripts_rosetta_shell_installs_arm64() {
    for script in INSTALL_SCRIPTS {
        let Some(urls) = install_urls_on_fake_host(script, FakeHost::AppleSiliconRosetta) else {
            eprintln!("skipping: {script} not found relative to crate; run under cargo");
            return;
        };
        assert!(
            urls.contains("grok-0.1.181-macos-aarch64"),
            "{script}: Rosetta shell must request the arm64 artifact, urls:\n{urls}"
        );
        assert!(
            !urls.contains("macos-x86_64"),
            "{script}: Rosetta shell must not request the x86_64 artifact, urls:\n{urls}"
        );
    }
}

#[test]
fn install_scripts_intel_mac_keeps_x86_64() {
    for script in INSTALL_SCRIPTS {
        let Some(urls) = install_urls_on_fake_host(script, FakeHost::IntelMac) else {
            eprintln!("skipping: {script} not found relative to crate; run under cargo");
            return;
        };
        assert!(
            urls.contains("grok-0.1.181-macos-x86_64"),
            "{script}: Intel Mac must keep the x86_64 artifact, urls:\n{urls}"
        );
    }
}

#[test]
fn install_sh_shell_rc_rewrite_matrix() {
    let cases = [
        ShellRcCase {
            name: "stow absolute bashrc reinstall",
            script: "install.sh",
            shell: "/bin/bash",
            rc_name: ".bashrc",
            stow_name: "bashrc",
            layout: RcLayout::StowAbsolute,
            reinstall: true,
        },
        ShellRcCase {
            name: "stow relative bashrc reinstall",
            script: "install.sh",
            shell: "/bin/bash",
            rc_name: ".bashrc",
            stow_name: "bashrc",
            layout: RcLayout::StowRelative,
            reinstall: true,
        },
        ShellRcCase {
            name: "stow relative ../ bashrc reinstall",
            script: "install.sh",
            shell: "/bin/bash",
            rc_name: ".bashrc",
            stow_name: "bashrc",
            layout: RcLayout::StowRelativeDotDot,
            reinstall: true,
        },
        ShellRcCase {
            name: "plain bashrc reinstall",
            script: "install.sh",
            shell: "/bin/bash",
            rc_name: ".bashrc",
            stow_name: "bashrc",
            layout: RcLayout::Plain,
            reinstall: true,
        },
        ShellRcCase {
            name: "missing bashrc first install",
            script: "install.sh",
            shell: "/bin/bash",
            rc_name: ".bashrc",
            stow_name: "bashrc",
            layout: RcLayout::Missing,
            reinstall: false,
        },
        ShellRcCase {
            name: "enterprise stow absolute bashrc reinstall",
            script: "install-enterprise.sh",
            shell: "/bin/bash",
            rc_name: ".bashrc",
            stow_name: "bashrc",
            layout: RcLayout::StowAbsolute,
            reinstall: true,
        },
    ];

    for case in &cases {
        run_shell_rc_case(case);
    }
}

fn non_status_lines(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty()
                && !trimmed.starts_with("Downloading")
                && !trimmed.contains("Downloading...")
                && !trimmed.starts_with("Note:")
                && !trimmed.starts_with("Warning:")
                && !trimmed.contains("Warning:")
                && !trimmed.starts_with("Error:")
                && !trimmed.starts_with("Auth:")
                && !trimmed.starts_with("Apple Silicon")
                && trimmed != "Managed config applied."
                && trimmed != "Requirements applied."
        })
        .collect()
}

fn assert_no_success_chatter(stderr: &str) {
    for phrase in [
        "Fetching latest",
        "Installing Grok",
        "Binary linked",
        "Binary installed",
        "Symlinked ",
        "installed to ",
        "Updated ",
        "to get started!",
        "Fetching deployment config",
        "Added ",
    ] {
        assert!(
            !stderr.contains(phrase),
            "success chatter {phrase:?} must stay quiet, stderr:\n{stderr}"
        );
    }
}

struct InstallRun {
    script: PathBuf,
    home: PathBuf,
    fakebin: PathBuf,
    mode: String,
    shell: String,
    bin_on_path: bool,
    extra: Vec<(String, String)>,
}

fn run_install_captured(run: &InstallRun) -> std::process::Output {
    let bin_dir = run.home.join(".grok").join("bin");
    let path_env = if run.bin_on_path {
        format!("{}:{}:/usr/bin:/bin", bin_dir.display(), run.fakebin.display())
    } else {
        format!("{}:/usr/bin:/bin", run.fakebin.display())
    };
    let mut cmd = Command::new("/bin/bash");
    cmd.arg(&run.script)
        .arg("0.1.181")
        .env_clear()
        .env("HOME", &run.home)
        .env("PATH", path_env)
        .env("SHELL", &run.shell)
        .env("GROK_BIN_DIR", &bin_dir)
        .env("GROK_CHANNEL", "stable")
        .env("FAKE_MODE", &run.mode);
    for (key, value) in &run.extra {
        cmd.env(key, value);
    }
    cmd.output().expect("spawn bash install script")
}

/// Success is one short line. Download progress, warnings, and errors still print.
#[test]
fn install_sh_success_is_one_short_line() {
    let Some(install_sh) = install_sh_path() else {
        eprintln!("skipping: install.sh not found relative to crate; run under cargo");
        return;
    };
    let Some(enterprise) = script_path("install-enterprise.sh") else {
        eprintln!("skipping: install-enterprise.sh not found relative to crate; run under cargo");
        return;
    };
    let platform = host_platform();

    let ready_sentence = "Grok 0.1.181 installed. Run 'grok' or 'agent' to get started.";
    let restart_sentence =
        "Grok 0.1.181 installed. Restart your terminal, then run 'grok' or 'agent' to get started.";

    let ready = tempfile::tempdir().unwrap();
    let ready_fake = tempfile::tempdir().unwrap();
    write_fake_curl(ready_fake.path());
    seed_previous_good(ready.path(), &platform);
    let output = run_install_captured(&InstallRun {
        script: install_sh.clone(),
        home: ready.path().to_path_buf(),
        fakebin: ready_fake.path().to_path_buf(),
        mode: "full".into(),
        shell: "/bin/bash".into(),
        bin_on_path: true,
        extra: Vec::new(),
    });
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "ready install failed:\n{stderr}");
    assert!(
        stderr.contains("  Downloading grok 0.1.181..."),
        "download progress must still print:\n{stderr}"
    );
    assert_eq!(
        non_status_lines(&stderr),
        vec![ready_sentence],
        "ready success must be one line:\n{stderr}"
    );
    assert_no_success_chatter(&stderr);
    assert!(output.stdout.is_empty(), "stdout must stay empty");
    assert_active_grok_runs(ready.path());
    assert_single_installer_block(&ready.path().join(".bashrc"), None);

    let restart = tempfile::tempdir().unwrap();
    let restart_fake = tempfile::tempdir().unwrap();
    write_fake_curl(restart_fake.path());
    seed_previous_good(restart.path(), &platform);
    let output = run_install_captured(&InstallRun {
        script: install_sh.clone(),
        home: restart.path().to_path_buf(),
        fakebin: restart_fake.path().to_path_buf(),
        mode: "full".into(),
        shell: "/bin/bash".into(),
        bin_on_path: false,
        extra: Vec::new(),
    });
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "restart install failed:\n{stderr}");
    assert!(stderr.contains("  Downloading grok 0.1.181..."));
    assert_eq!(
        non_status_lines(&stderr),
        vec![restart_sentence],
        "a shell-config update is still one success line:\n{stderr}"
    );
    assert_no_success_chatter(&stderr);
    assert_active_grok_runs(restart.path());
    assert_single_installer_block(&restart.path().join(".bashrc"), None);

    let manual = tempfile::tempdir().unwrap();
    let manual_fake = tempfile::tempdir().unwrap();
    write_fake_curl(manual_fake.path());
    seed_previous_good(manual.path(), &platform);
    let bin_dir = manual.path().join(".grok").join("bin");
    let output = run_install_captured(&InstallRun {
        script: install_sh.clone(),
        home: manual.path().to_path_buf(),
        fakebin: manual_fake.path().to_path_buf(),
        mode: "full".into(),
        shell: "/bin/sh".into(),
        bin_on_path: false,
        extra: Vec::new(),
    });
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "manual-path install failed:\n{stderr}");
    let manual_sentence = format!(
        "Grok 0.1.181 installed. Add {} to your PATH, then run 'grok' or 'agent' to get started:",
        bin_dir.display()
    );
    assert_eq!(
        non_status_lines(&stderr),
        vec![
            manual_sentence.as_str(),
            "  export PATH=\"$HOME/.grok/bin:$PATH\"",
        ],
        "a PATH-less shell keeps the export with the one success sentence:\n{stderr}"
    );
    assert_no_success_chatter(&stderr);
    assert_active_grok_runs(manual.path());

    let warned = tempfile::tempdir().unwrap();
    let warned_fake = tempfile::tempdir().unwrap();
    write_fake_curl(warned_fake.path());
    seed_previous_good(warned.path(), &platform);
    let output = run_install_captured(&InstallRun {
        script: install_sh.clone(),
        home: warned.path().to_path_buf(),
        fakebin: warned_fake.path().to_path_buf(),
        mode: "full".into(),
        shell: "/bin/bash".into(),
        bin_on_path: true,
        extra: vec![("FAKE_FAIL_SUBSTR".into(), "https://x.ai/cli/stable".into())],
    });
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "fallback install failed:\n{stderr}");
    assert!(
        stderr.contains("Note: https://x.ai/cli unreachable, falling back to direct GCS."),
        "the fallback note must still print:\n{stderr}"
    );
    assert!(stderr.contains("  Downloading grok 0.1.181..."));
    assert_eq!(
        non_status_lines(&stderr),
        vec![ready_sentence],
        "a warning does not add a second success line:\n{stderr}"
    );
    assert_active_grok_runs(warned.path());

    let deploy = tempfile::tempdir().unwrap();
    let deploy_fake = tempfile::tempdir().unwrap();
    write_fake_curl(deploy_fake.path());
    seed_previous_good(deploy.path(), &platform);
    let output = run_install_captured(&InstallRun {
        script: install_sh.clone(),
        home: deploy.path().to_path_buf(),
        fakebin: deploy_fake.path().to_path_buf(),
        mode: "full".into(),
        shell: "/bin/bash".into(),
        bin_on_path: true,
        extra: vec![
            ("GROK_DEPLOYMENT_KEY".into(), "test-deployment-key".into()),
            ("GROK_PROXY_URL".into(), "https://proxy.example.com/v1".into()),
            (
                "FAKE_DEPLOY_JSON".into(),
                r#"{"managed_config":"enabled = true","requirements":"require_auth = true"}"#
                    .into(),
            ),
        ],
    });
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "deployment install failed:\n{stderr}"
    );
    assert!(
        stderr.contains("Auth: using deployment key."),
        "auth notice must still print:\n{stderr}"
    );
    assert!(
        stderr.contains("  Managed config applied."),
        "applied managed config must still print:\n{stderr}"
    );
    assert!(
        stderr.contains("  Requirements applied."),
        "applied requirements must still print:\n{stderr}"
    );
    assert!(
        deploy.path().join(".grok/managed_config.toml").is_file(),
        "managed config must be written"
    );
    assert_eq!(
        non_status_lines(&stderr),
        vec![ready_sentence],
        "deployment notices are not a second success line:\n{stderr}"
    );
    assert_no_success_chatter(&stderr);

    let deploy_warn = tempfile::tempdir().unwrap();
    let deploy_warn_fake = tempfile::tempdir().unwrap();
    write_fake_curl(deploy_warn_fake.path());
    seed_previous_good(deploy_warn.path(), &platform);
    let output = run_install_captured(&InstallRun {
        script: install_sh.clone(),
        home: deploy_warn.path().to_path_buf(),
        fakebin: deploy_warn_fake.path().to_path_buf(),
        mode: "full".into(),
        shell: "/bin/bash".into(),
        bin_on_path: true,
        extra: vec![
            ("GROK_DEPLOYMENT_KEY".into(), "test-deployment-key".into()),
            ("GROK_PROXY_URL".into(), "https://proxy.example.com/v1".into()),
            ("FAKE_FAIL_SUBSTR".into(), "/deployment/config".into()),
        ],
    });
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "deployment warning install failed:\n{stderr}"
    );
    assert!(
        stderr.contains(
            "  Warning: failed to fetch deployment config from https://proxy.example.com/v1/deployment/config"
        ),
        "the deployment warning must still print:\n{stderr}"
    );
    assert_eq!(non_status_lines(&stderr), vec![ready_sentence]);
    assert_no_success_chatter(&stderr);

    let broken = tempfile::tempdir().unwrap();
    let broken_fake = tempfile::tempdir().unwrap();
    write_fake_curl(broken_fake.path());
    seed_previous_good(broken.path(), &platform);
    let output = run_install_captured(&InstallRun {
        script: install_sh.clone(),
        home: broken.path().to_path_buf(),
        fakebin: broken_fake.path().to_path_buf(),
        mode: "garbage".into(),
        shell: "/bin/bash".into(),
        bin_on_path: true,
        extra: Vec::new(),
    });
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "a bad download must fail");
    assert!(
        stderr.contains("  Downloading grok 0.1.181..."),
        "download progress still prints on failure:\n{stderr}"
    );
    assert!(
        stderr.contains("Error: downloaded grok failed to run; keeping the existing install."),
        "the error must still print:\n{stderr}"
    );
    assert!(
        non_status_lines(&stderr).is_empty(),
        "a failed install must not print the success line:\n{stderr}"
    );
    assert_active_grok_runs(broken.path());

    let ent = tempfile::tempdir().unwrap();
    let ent_fake = tempfile::tempdir().unwrap();
    write_fake_curl(ent_fake.path());
    seed_previous_good(ent.path(), &platform);
    let output = run_install_captured(&InstallRun {
        script: enterprise,
        home: ent.path().to_path_buf(),
        fakebin: ent_fake.path().to_path_buf(),
        mode: "full".into(),
        shell: "/bin/bash".into(),
        bin_on_path: true,
        extra: vec![("GROK_DEPLOYMENT_KEY".into(), "test-deployment-key".into())],
    });
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "enterprise install failed:\n{stderr}"
    );
    assert!(stderr.contains("Auth: using deployment key."));
    assert!(stderr.contains("  Downloading grok 0.1.181..."));
    assert_eq!(
        non_status_lines(&stderr),
        vec![ready_sentence],
        "enterprise success must be one line:\n{stderr}"
    );
    assert_no_success_chatter(&stderr);
    assert_active_grok_runs(ent.path());
}
