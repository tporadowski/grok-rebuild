//! `auto_update::install_npm` and `version::fetch_npm_tag` spawn `npm` by bare name (`Command::new("npm")`).
//! To test them without touching the real npm registry, we install a fake `npm` shell script that logs its args and prints canned stdout.
//! The script lives in a tempdir prepended to `PATH` for the duration of the test.
//!
//! The same pattern covers `gh` for the `gh-release` installer paths.
//!
//! All tests in this file mutate `PATH` (global), so they're serialized with `#[serial]`.

#![cfg(unix)]

mod common;

use serial_test::serial;

use std::ffi::OsString;

use common::{FakeBinGuard, reset_home, set_test_version, test_home};
use xai_grok_update::UpdateConfig;
use xai_grok_update::auto_update::{
    CliUpdateTrigger, check_update_status, install_npm_for_test, print_update_status,
    run_install_script, run_update,
};
use xai_grok_update::version::{
    fetch_gh_release_version, fetch_npm_tag_for_test, fetch_npm_version_for_test,
};

/// Official 1.0.97 text when `npm` is not on `PATH`.
const NPM_MISSING: &str = "npm was not found on your PATH. Grok CLI was installed with npm, so npm is needed to update it. Install Node.js, or open a shell where npm works, then run `grok update` again.";

/// Next step `grok update` prints when the registry rejects npm credentials.
const NPM_CREDENTIALS_NEXT: &str = "The npm registry rejected these credentials. Run `npm login`, or set `NPM_TOKEN` to a token that registry accepts, then run `grok update` again.";

fn assert_credential_next_step(msg: &str) {
    assert!(
        msg.contains(NPM_CREDENTIALS_NEXT),
        "missing next step: {msg}"
    );
    assert!(msg.contains("npm login"), "msg: {msg}");
    assert!(msg.contains("NPM_TOKEN"), "msg: {msg}");
    assert!(msg.contains("`grok update`"), "msg: {msg}");
}

/// `PATH` with no `npm`. Restores the previous value on drop.
struct EmptyPath {
    prev: OsString,
    _dir: tempfile::TempDir,
}

impl EmptyPath {
    fn enter() -> Self {
        let dir = tempfile::tempdir().expect("empty PATH dir");
        let prev = std::env::var_os("PATH").unwrap_or_default();
        // SAFETY: this test file is #[serial], so nothing else mutates PATH.
        unsafe { std::env::set_var("PATH", dir.path()) };
        Self { prev, _dir: dir }
    }
}

impl Drop for EmptyPath {
    fn drop(&mut self) {
        unsafe { std::env::set_var("PATH", &self.prev) };
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// fetch_npm_tag — reads a single dist-tag from `npm view`.
// ─────────────────────────────────────────────────────────────────────────────

#[tokio::test]
#[serial]
async fn fetch_npm_tag_returns_string_response() {
    let g = FakeBinGuard::install_npm();
    g.set_stdout("\"0.1.181\"\n");

    let v = fetch_npm_tag_for_test("latest", None).await.unwrap();
    assert_eq!(v, "0.1.181");
}

#[tokio::test]
#[serial]
async fn fetch_npm_tag_returns_array_response_picks_last() {
    // npm view sometimes returns an array of versions for ambiguous specs.
    // The implementation picks the LAST one (rev().find_map).
    let g = FakeBinGuard::install_npm();
    g.set_stdout(r#"["0.1.179", "0.1.180", "0.1.181"]"#);

    let v = fetch_npm_tag_for_test("latest", None).await.unwrap();
    assert_eq!(v, "0.1.181");
}

#[tokio::test]
#[serial]
async fn fetch_npm_tag_passes_pkg_and_tag_to_npm() {
    let g = FakeBinGuard::install_npm();
    g.set_stdout("\"0.1.181\"");

    let _ = fetch_npm_tag_for_test("latest", None).await.unwrap();
    let log = g.args_log();
    assert_eq!(log.len(), 1, "exactly one npm invocation");
    let args = &log[0];
    assert!(args.contains("view"), "args: {args}");
    // For "latest" tag, no `@latest` suffix is appended in pkg_spec.
    assert!(args.contains("@xai-official/grok"), "args: {args}");
    assert!(!args.contains("@latest"), "args: {args}");
    assert!(args.contains("--json"), "args: {args}");
}

#[tokio::test]
#[serial]
async fn fetch_npm_tag_alpha_appends_at_alpha_suffix() {
    let g = FakeBinGuard::install_npm();
    g.set_alpha_stdout("\"0.1.181-alpha.1\"");

    let v = fetch_npm_tag_for_test("alpha", None).await.unwrap();
    assert_eq!(v, "0.1.181-alpha.1");

    let log = g.args_log();
    assert!(
        log[0].contains("@xai-official/grok@alpha"),
        "args: {}",
        log[0]
    );
}

#[tokio::test]
#[serial]
async fn fetch_npm_tag_passes_registry_flag_when_set() {
    let g = FakeBinGuard::install_npm();
    g.set_stdout("\"0.1.181\"");

    let _ = fetch_npm_tag_for_test("latest", Some("https://npm.example.com"))
        .await
        .unwrap();
    let log = g.args_log();
    assert!(
        log[0].contains("--registry=https://npm.example.com"),
        "args: {}",
        log[0]
    );
}

#[tokio::test]
#[serial]
async fn fetch_npm_tag_no_registry_flag_when_unset() {
    let g = FakeBinGuard::install_npm();
    g.set_stdout("\"0.1.181\"");

    let _ = fetch_npm_tag_for_test("latest", None).await.unwrap();
    let log = g.args_log();
    assert!(!log[0].contains("--registry"), "args: {}", log[0]);
}

#[tokio::test]
#[serial]
async fn fetch_npm_tag_propagates_npm_failure() {
    let g = FakeBinGuard::install_npm();
    g.set_exit_code(1);

    let err = fetch_npm_tag_for_test("latest", None).await.unwrap_err();
    let msg = format!("{err:#}");
    assert!(msg.contains("npm view"), "msg: {msg}");
    assert!(msg.contains("failed"), "msg: {msg}");
}

#[tokio::test]
#[serial]
async fn fetch_npm_tag_invalid_json_returns_err() {
    let g = FakeBinGuard::install_npm();
    g.set_stdout("not valid json {");

    let err = fetch_npm_tag_for_test("latest", None).await.unwrap_err();
    // serde_json should error on this.
    let msg = format!("{err:#}");
    assert!(!msg.is_empty());
}

#[tokio::test]
#[serial]
async fn fetch_npm_tag_unexpected_json_shape_returns_err() {
    // npm view can return null, an object, etc
    // The function expects string or array of strings; anything else is an error
    let g = FakeBinGuard::install_npm();
    g.set_stdout("42");

    let err = fetch_npm_tag_for_test("latest", None).await.unwrap_err();
    let msg = format!("{err:#}");
    assert!(msg.contains("unexpected JSON"), "msg: {msg}");
}

#[tokio::test]
#[serial]
async fn fetch_npm_tag_empty_array_returns_err() {
    let g = FakeBinGuard::install_npm();
    g.set_stdout("[]");

    let err = fetch_npm_tag_for_test("latest", None).await.unwrap_err();
    let msg = format!("{err:#}");
    assert!(msg.contains("empty"), "msg: {msg}");
}

// ─────────────────────────────────────────────────────────────────────────────
// fetch_npm_version — alpha channel calls both tags and returns the max.
// ─────────────────────────────────────────────────────────────────────────────

#[tokio::test]
#[serial]
async fn fetch_npm_version_stable_calls_only_latest() {
    let g = FakeBinGuard::install_npm();
    g.set_stdout("\"0.1.181\"");

    let v = fetch_npm_version_for_test("stable", None).await.unwrap();
    assert_eq!(v, "0.1.181");
    assert_eq!(g.args_log().len(), 1, "stable should make one call");
}

#[tokio::test]
#[serial]
async fn fetch_npm_version_alpha_returns_max_of_alpha_and_latest_when_alpha_higher() {
    let g = FakeBinGuard::install_npm();
    g.set_stdout("\"0.1.181\""); // latest tag (stable)
    g.set_alpha_stdout("\"0.1.182-alpha.1\""); // alpha tag

    let v = fetch_npm_version_for_test("alpha", None).await.unwrap();
    assert_eq!(v, "0.1.182-alpha.1");
    assert_eq!(g.args_log().len(), 2, "alpha should make two calls");
}

#[tokio::test]
#[serial]
async fn fetch_npm_version_alpha_returns_stable_when_higher() {
    // Common case: stable shipped after a stale alpha tag; the updater must not strand alpha users on the older alpha
    let g = FakeBinGuard::install_npm();
    g.set_stdout("\"0.1.182\"");
    g.set_alpha_stdout("\"0.1.181-alpha.1\"");

    let v = fetch_npm_version_for_test("alpha", None).await.unwrap();
    assert_eq!(v, "0.1.182");
}

// ─────────────────────────────────────────────────────────────────────────────
// install_npm — spawns `npm i -g @pkg@version`.
// ─────────────────────────────────────────────────────────────────────────────

#[tokio::test]
#[serial]
async fn install_npm_calls_npm_with_version_arg() {
    let g = FakeBinGuard::install_npm();
    // No stdout/exit setup, so the fake npm succeeds with empty stdout

    install_npm_for_test(Some("0.1.181"), "stable", None).unwrap();
    let log = g.args_log();
    assert_eq!(log.len(), 1, "exactly one npm invocation");
    let args = &log[0];
    assert!(args.contains("i -g"), "args: {args}");
    assert!(args.contains("@xai-official/grok@0.1.181"), "args: {args}");
}

#[tokio::test]
#[serial]
async fn install_npm_falls_back_to_dist_tag_on_no_target() {
    let g = FakeBinGuard::install_npm();

    install_npm_for_test(None, "stable", None).unwrap();
    let log = g.args_log();
    assert!(
        log[0].contains("@xai-official/grok@latest"),
        "stable channel uses @latest dist-tag: {}",
        log[0]
    );
}

#[tokio::test]
#[serial]
async fn install_npm_falls_back_to_alpha_dist_tag_on_alpha_channel() {
    let g = FakeBinGuard::install_npm();

    install_npm_for_test(None, "alpha", None).unwrap();
    let log = g.args_log();
    assert!(
        log[0].contains("@xai-official/grok@alpha"),
        "alpha channel uses @alpha dist-tag: {}",
        log[0]
    );
}

#[tokio::test]
#[serial]
async fn install_npm_passes_registry_flag_when_set() {
    let g = FakeBinGuard::install_npm();

    install_npm_for_test(Some("0.1.181"), "stable", Some("https://npm.example.com")).unwrap();
    let log = g.args_log();
    assert!(
        log[0].contains("--registry=https://npm.example.com"),
        "args: {}",
        log[0]
    );
}

#[tokio::test]
#[serial]
async fn install_npm_no_registry_flag_when_unset() {
    let g = FakeBinGuard::install_npm();

    install_npm_for_test(Some("0.1.181"), "stable", None).unwrap();
    let log = g.args_log();
    assert!(!log[0].contains("--registry"), "args: {}", log[0]);
}

#[tokio::test]
#[serial]
async fn install_npm_returns_err_on_npm_failure() {
    let g = FakeBinGuard::install_npm();
    g.set_exit_code(1);

    let err = install_npm_for_test(Some("0.1.181"), "stable", None).unwrap_err();
    let msg = format!("{err:#}");
    assert!(msg.contains("npm install failed"), "msg: {msg}");
}

fn npm_update_config() -> UpdateConfig {
    UpdateConfig {
        proxy_base_url: "http://test.invalid/v1".to_string(),
        auth_scope: "test".to_string(),
        deployment_key: None,
        alpha_test_key: None,
        channel: "stable".to_string(),
        npm_registry: None,
    }
}

/// `grok update` and `grok update --check` name `npm login` and `NPM_TOKEN` when the
/// registry rejects the login. `grok update --version` hits that rejection on
/// `npm install` instead of `npm view`.
#[tokio::test]
#[serial]
async fn grok_update_names_the_next_step_when_npm_rejects_credentials() {
    let _ = test_home();
    reset_home();
    set_test_version("1.0.106");
    // SAFETY: this file is #[serial], and reset_home clears GROK_INSTALLER.
    unsafe { std::env::set_var("GROK_INSTALLER", "npm") };
    let g = FakeBinGuard::install_npm();
    g.set_exit_code(1);
    g.set_stderr(
        "npm error code E401\n\
         npm error 401 Unauthorized - GET https://registry.npmjs.org/@xai-official%2fgrok\n\
         npm error 401 Incorrect or missing password.",
    );

    let view_err = fetch_npm_tag_for_test("latest", None).await.unwrap_err();
    let view_msg = format!("{view_err:#}");
    assert!(
        view_msg.contains("npm view @latest failed"),
        "msg: {view_msg}"
    );
    assert!(view_msg.contains("E401"), "msg: {view_msg}");
    assert!(view_msg.contains("401 Unauthorized"), "msg: {view_msg}");
    assert_credential_next_step(&view_msg);

    let mut cfg = npm_update_config();
    let status = check_update_status(&cfg).await;
    let check_err = status
        .error
        .as_deref()
        .expect("check stores the npm view failure");
    assert!(check_err.contains("E401"), "{check_err}");
    assert_credential_next_step(check_err);
    let json = serde_json::to_value(&status).unwrap();
    let json_err = json["error"]
        .as_str()
        .expect("json error is the same sentence");
    assert_credential_next_step(json_err);
    print_update_status(&status, false).unwrap();

    let update_err = run_update(
        false,
        None,
        None,
        &mut cfg,
        CliUpdateTrigger::UserCommand,
    )
    .await
    .unwrap_err();
    let update_msg = format!("{update_err:#}");
    assert!(update_msg.contains("E401"), "{update_msg}");
    assert!(
        update_msg.contains("npm view @latest failed"),
        "{update_msg}"
    );
    assert_credential_next_step(&update_msg);

    // The phrase alone, with no E401 code, is still a rejected login.
    g.set_stderr(
        "npm ERR! 401 Unauthorized - GET https://registry.npmjs.org/@xai-official%2fgrok\n",
    );
    let phrase_err = fetch_npm_tag_for_test("latest", None).await.unwrap_err();
    let phrase_msg = format!("{phrase_err:#}");
    assert!(phrase_msg.contains("401 Unauthorized"), "{phrase_msg}");
    assert!(!phrase_msg.contains("E401"), "{phrase_msg}");
    assert_credential_next_step(&phrase_msg);

    // `grok update --version` skips the view and installs. A rejected install names the same step.
    g.set_stderr(
        "npm error code ENEEDAUTH\n\
         npm error need auth This command requires you to be logged in.\n\
         npm error need auth You can use `npm login` to log in",
    );
    let install_err = run_install_script(
        "npm",
        Some("1.0.107"),
        &cfg,
        CliUpdateTrigger::UserCommand,
    )
    .await
    .unwrap_err();
    let install_msg = format!("{install_err:#}");
    assert!(
        install_msg.contains("Auto-update failed"),
        "{install_msg}"
    );
    assert!(
        install_msg.contains("npm install failed"),
        "{install_msg}"
    );
    assert!(install_msg.contains("ENEEDAUTH"), "{install_msg}");
    assert!(install_msg.contains("need auth"), "{install_msg}");
    assert_credential_next_step(&install_msg);
    assert!(
        install_msg.contains("Please reinstall via npm"),
        "{install_msg}"
    );
}

/// A signature or integrity failure names the Grok version and the npm reinstall step.
#[tokio::test]
#[serial]
async fn grok_update_names_the_version_when_the_signature_check_fails() {
    let _ = test_home();
    reset_home();
    set_test_version("1.0.108");
    unsafe { std::env::set_var("GROK_INSTALLER", "npm") };
    let g = FakeBinGuard::install_npm();
    g.set_exit_code(1);
    g.set_stderr(
        "npm error code EINTEGRITY\n\
         npm error sha512-abc integrity checksum failed when using sha512: wanted sha512-AAA but got sha512-BBB.\n\
         npm error A complete log of this run can be found in: /tmp/npm.log\n",
    );

    let view_err = fetch_npm_tag_for_test("latest", None).await.unwrap_err();
    let view_msg = format!("{view_err:#}");
    assert!(view_msg.contains("EINTEGRITY"), "{view_msg}");
    assert!(
        view_msg.contains("Grok 1.0.108 failed its signature check."),
        "{view_msg}"
    );
    assert!(
        view_msg.contains("Please reinstall via npm:\n  npm i -g @xai-official/grok"),
        "{view_msg}"
    );

    g.set_stderr("npm error code ESIGNATURE\nnpm error signature verification failed\n");
    let install_err = install_npm_for_test(Some("1.0.109"), "stable", None).unwrap_err();
    let install_msg = format!("{install_err:#}");
    assert!(
        install_msg.contains("Grok 1.0.109 failed its signature check."),
        "{install_msg}"
    );
    assert!(
        install_msg.contains("signature verification failed"),
        "{install_msg}"
    );
    assert!(
        install_msg.contains("Please reinstall via npm"),
        "{install_msg}"
    );
    assert!(
        !install_msg.contains("Please reinstall via npm:\n  npm i -g @xai-official/grok\n\nPlease reinstall"),
        "the reinstall step is not repeated: {install_msg}"
    );
}

/// A corporate mirror's E403 is not a rejected login. The raw npm text stays, with no login step.
#[tokio::test]
#[serial]
async fn npm_security_policy_403_is_not_a_rejected_login() {
    let g = FakeBinGuard::install_npm();
    g.set_exit_code(1);
    g.set_stderr(
        "npm error code E403\n\
         npm error 403 403 Forbidden - GET https://registry-mirror.example.invalid/@xai-official%2fgrok\n\
         npm error 403 a package version that is forbidden by your security policy",
    );

    let view_err = fetch_npm_tag_for_test("latest", None).await.unwrap_err();
    let view_msg = format!("{view_err:#}");
    assert!(view_msg.contains("npm view"), "{view_msg}");
    assert!(view_msg.contains("E403"), "{view_msg}");
    assert!(view_msg.contains("security policy"), "{view_msg}");
    assert!(
        !view_msg.contains("npm login"),
        "a 403 must not become a login step: {view_msg}"
    );
    assert!(!view_msg.contains("NPM_TOKEN"), "{view_msg}");

    let install_err = install_npm_for_test(Some("1.0.107"), "stable", None).unwrap_err();
    let install_msg = format!("{install_err:#}");
    assert!(
        install_msg.contains("npm install failed"),
        "{install_msg}"
    );
    assert!(
        install_msg.contains("Please try again"),
        "{install_msg}"
    );
    assert!(!install_msg.contains("npm login"), "{install_msg}");
    assert!(!install_msg.contains("NPM_TOKEN"), "{install_msg}");
}

#[tokio::test]
#[serial]
async fn install_npm_with_token_passes_userconfig() {
    // SAFETY: serial_test ensures no other thread touches NPM_TOKEN.
    unsafe { std::env::set_var("NPM_TOKEN", "secrettoken") };
    let g = FakeBinGuard::install_npm();

    install_npm_for_test(Some("0.1.181"), "stable", None).unwrap();
    let log = g.args_log();
    assert!(
        log[0].contains("--userconfig="),
        "with NPM_TOKEN, must pass --userconfig: {}",
        log[0]
    );
    // The userconfig path should be cleaned up afterwards.
    let userconfig_arg = log[0]
        .split_whitespace()
        .find(|a| a.starts_with("--userconfig="))
        .unwrap()
        .trim_start_matches("--userconfig=");
    assert!(
        !std::path::Path::new(userconfig_arg).exists(),
        "userconfig file should be cleaned up: {userconfig_arg}"
    );
    unsafe { std::env::remove_var("NPM_TOKEN") };
}

#[tokio::test]
#[serial]
async fn install_npm_no_token_no_userconfig() {
    unsafe { std::env::remove_var("NPM_TOKEN") };
    let g = FakeBinGuard::install_npm();

    install_npm_for_test(Some("0.1.181"), "stable", None).unwrap();
    let log = g.args_log();
    assert!(!log[0].contains("--userconfig"), "args: {}", log[0]);
}

// ─────────────────────────────────────────────────────────────────────────────
// fetch_gh_release_version — exercises the `gh release list` shell-out.
// ─────────────────────────────────────────────────────────────────────────────

#[tokio::test]
#[serial]
async fn fetch_gh_release_stable_returns_tag_stripped() {
    let g = FakeBinGuard::install_gh();
    // For stable channel, only the `--exclude-pre-releases` invocation is made.
    g.set_stable_only_stdout("v0.1.181\n");

    let v = fetch_gh_release_version("stable").await.unwrap();
    assert_eq!(v, "0.1.181");

    let log = g.args_log();
    assert_eq!(log.len(), 1);
    assert!(
        log[0].contains("--exclude-pre-releases"),
        "args: {}",
        log[0]
    );
}

#[tokio::test]
#[serial]
async fn fetch_gh_release_stable_handles_tag_without_v_prefix() {
    let g = FakeBinGuard::install_gh();
    g.set_stable_only_stdout("0.1.181");

    let v = fetch_gh_release_version("stable").await.unwrap();
    assert_eq!(v, "0.1.181");
}

#[tokio::test]
#[serial]
async fn fetch_gh_release_alpha_returns_max_of_pre_and_stable() {
    // Alpha channel makes two `gh release list` calls (with and without --exclude-pre-releases) and returns the semver-max
    let g = FakeBinGuard::install_gh();
    g.set_with_pre_stdout("v0.1.182-alpha.1");
    g.set_stable_only_stdout("v0.1.181");

    let v = fetch_gh_release_version("alpha").await.unwrap();
    assert_eq!(v, "0.1.182-alpha.1");
    assert_eq!(g.args_log().len(), 2);
}

#[tokio::test]
#[serial]
async fn fetch_gh_release_alpha_returns_stable_when_higher() {
    let g = FakeBinGuard::install_gh();
    g.set_with_pre_stdout("v0.1.180-alpha.5");
    g.set_stable_only_stdout("v0.1.181");

    let v = fetch_gh_release_version("alpha").await.unwrap();
    assert_eq!(v, "0.1.181");
}

#[tokio::test]
#[serial]
async fn fetch_gh_release_propagates_gh_failure() {
    let g = FakeBinGuard::install_gh();
    g.set_exit_code(1);

    let err = fetch_gh_release_version("stable").await.unwrap_err();
    let msg = format!("{err:#}");
    assert!(msg.contains("gh release list"), "msg: {msg}");
    assert!(msg.contains("failed"), "msg: {msg}");
}

#[tokio::test]
#[serial]
async fn fetch_gh_release_empty_response_returns_err() {
    let g = FakeBinGuard::install_gh();
    g.set_stable_only_stdout("");

    let err = fetch_gh_release_version("stable").await.unwrap_err();
    let msg = format!("{err:#}");
    assert!(msg.contains("No releases found"), "msg: {msg}");
}

#[tokio::test]
#[serial]
async fn fetch_gh_release_passes_repo_flag() {
    let g = FakeBinGuard::install_gh();
    g.set_stable_only_stdout("v0.1.181");

    let _ = fetch_gh_release_version("stable").await.unwrap();
    let log = g.args_log();
    assert!(log[0].contains("--repo"), "args: {}", log[0]);
    assert!(
        log[0].contains("xai-org-shared/grok-build"),
        "args: {}",
        log[0]
    );
}

#[tokio::test]
#[serial]
async fn fetch_gh_release_uses_jq_to_extract_tag() {
    // The function constructs `gh release list --json tagName --jq '.[0].tagName'`
    let g = FakeBinGuard::install_gh();
    g.set_stable_only_stdout("v0.1.181");

    let _ = fetch_gh_release_version("stable").await.unwrap();
    let log = g.args_log();
    assert!(log[0].contains("--json"), "args: {}", log[0]);
    assert!(log[0].contains("--jq"), "args: {}", log[0]);
}

#[tokio::test]
#[serial]
async fn npm_missing_from_path_explains_how_to_fix_the_update() {
    let _ = test_home();
    reset_home();
    set_test_version("1.0.97");
    unsafe { std::env::set_var("GROK_INSTALLER", "npm") };
    let _path = EmptyPath::enter();

    let check_err = fetch_npm_tag_for_test("latest", None).await.unwrap_err();
    assert_eq!(check_err.to_string(), NPM_MISSING);

    let cfg = UpdateConfig {
        proxy_base_url: "http://test.invalid/v1".to_string(),
        auth_scope: "test".to_string(),
        deployment_key: None,
        alpha_test_key: None,
        channel: "stable".to_string(),
        npm_registry: None,
    };
    let status = check_update_status(&cfg).await;
    assert_eq!(status.error.as_deref(), Some(NPM_MISSING));
    assert!(status.latest_version.is_none());
    print_update_status(&status, false).unwrap();

    let install_err = run_install_script("npm", Some("0.0.1"), &cfg, CliUpdateTrigger::UserCommand)
        .await
        .unwrap_err();
    assert_eq!(
        format!("{install_err:#}"),
        format!(
            "Auto-update failed: {NPM_MISSING}\n\nPlease reinstall via npm:\n  npm i -g @xai-official/grok"
        )
    );

    let direct = install_npm_for_test(Some("0.0.1"), "stable", None).unwrap_err();
    assert_eq!(direct.to_string(), NPM_MISSING);

    reset_home();
}
