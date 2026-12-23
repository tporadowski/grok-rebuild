#![allow(
    unused_imports,
    unused_variables,
    unused_mut,
    unreachable_code,
    dead_code
)]
//! OS-level sandboxing for Grok Build via [nono](https://crates.io/crates/nono).
//!
//! Applied once at process startup. Covers in-process `tokio::fs` calls and child processes.
//! Network is left open at the process level (agent needs LLM API); child network is blocked per-subprocess via seccomp.
//!
//! The `enforce` feature (on by default) pulls in `nono` for kernel-enforced sandboxing (Landlock/Seatbelt).
//! When disabled, the crate still provides lightweight helpers (`log_violation`, `should_restrict_child_network`, `child_net`).
//! Those helpers compile on all targets including musl.
//!
//! ```rust,no_run
//! use xai_grok_sandbox::{SandboxManager, ProfileName};
//! use std::path::Path;
//!
//! let workspace = Path::new("/home/user/project");
//! let mut sandbox = SandboxManager::new(ProfileName::Workspace, workspace);
//! sandbox.apply(workspace).expect("sandbox apply failed");
//! sandbox.install();
//! ```
#![deny(clippy::indexing_slicing)]
mod allow_path;
pub mod child_net;
pub mod command;
mod deny;
mod hook_write_deny;
mod logging;
mod network_policy;
mod paths;
mod profiles;
mod read_deny_verify;
mod runtime_sockets;
#[cfg(test)]
mod test_util;
mod types;
pub use hook_write_deny::{profile_enforces_hook_write_deny, verify_hook_write_deny_enforced};
pub use logging::SandboxLogger;
pub use network_policy::{
    ChildNetworkPolicy, NETWORK_POLICY_SNAPSHOT_VERSION, NetworkPolicySnapshot,
    NetworkPolicySnapshotError, WebsiteAction, WebsiteOrigin, WebsiteOriginError, WebsitePolicy,
};
pub use profiles::{
    ProfileName, SandboxConfig, SandboxConfigLoadError, SandboxProfile,
    ancestor_gitfile_read_paths, ancestor_hook_read_dirs, cli_sandbox_enabled_name,
    load_sandbox_config, profile_blocks_write, profile_grants_write, sandbox_config_failure_line,
    sandbox_config_failure_lines, sandbox_config_failure_lines_at, sandbox_config_load_errors,
    sandbox_config_load_errors_at, sandbox_profile_conflicts, startup_profile_name,
    unwritable_session_folder_warning, visible_notice_path, worktree_create_refusal,
};
pub use read_deny_verify::{verify_data_write_deny_enforced, verify_read_deny_enforced};
pub use types::{SandboxEvent, SandboxEventType, SandboxMetrics};
/// Whether this profile requires direct-hook write protection (non-devbox enforcing profiles).
/// Shell fails closed when protection cannot be applied.
pub fn requires_hook_write_deny(profile: &ProfileName, workspace: &Path) -> bool {
    if !profile_enforces_hook_write_deny(profile) || *profile == ProfileName::Off {
        return false;
    }
    let config = profiles::load_sandbox_config(workspace);
    match profile {
        ProfileName::Custom(name) => {
            config.profiles.get(name).and_then(|p| p.extends.as_deref()) != Some("devbox")
        }
        ProfileName::Devbox => false,
        _ => true,
    }
}
#[cfg(all(feature = "enforce", unix))]
use nono::Sandbox;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
static SANDBOX: OnceLock<GlobalSandboxState> = OnceLock::new();
static CONFIGURED_PROFILE: OnceLock<String> = OnceLock::new();
static CONFINEMENT_ROOT: OnceLock<std::path::PathBuf> = OnceLock::new();
static EXTRA_WRITE_ROOTS: OnceLock<Vec<std::path::PathBuf>> = OnceLock::new();
static EXTRA_READ_ROOTS: OnceLock<Vec<std::path::PathBuf>> = OnceLock::new();
static AUTO_ALLOW_BASH: AtomicBool = AtomicBool::new(false);
const BWRAP_ENV_VAR: &str = "__GROK_INSIDE_BWRAP";
pub fn is_inside_bwrap() -> bool {
    std::env::var(BWRAP_ENV_VAR).is_ok()
}
pub fn trust_bwrap_marker_for_devbox() -> bool {
    false
}
struct GlobalSandboxState {
    profile: String,
    logger: SandboxLogger,
    applied: bool,
    restrict_network: bool,
    restrict_network_at_known_linux_launches: bool,
}
/// The per-spawn seccomp filter is self-contained: it needs neither Landlock nor bwrap, so it keys on the resolved `restrict_network` alone.
/// In the degraded states (Landlock unsupported, or `Sandbox::apply` failing inside bwrap) this filter is the only remaining enforcement.
/// Keying on Landlock success would silently disable that session-long child-network control; keying on the config is the fail-closed direction.
fn restrict_network_at_known_linux_launches(configured: bool) -> bool {
    configured && cfg!(target_os = "linux")
}
/// Whether known Linux child launch paths should install the seccomp network filter.
pub fn should_restrict_child_network() -> bool {
    SANDBOX
        .get()
        .is_some_and(|state| state.restrict_network_at_known_linux_launches)
}
/// Whether bash commands should be auto-approved when the sandbox is active.
pub fn should_auto_allow_bash() -> bool {
    AUTO_ALLOW_BASH.load(Ordering::Relaxed) && is_active()
}
pub fn set_auto_allow_bash(enabled: bool) {
    AUTO_ALLOW_BASH.store(enabled, Ordering::Relaxed);
}
/// Record the resolved sandbox profile at process startup (including `"off"`).
pub fn set_configured_profile(name: impl Into<String>) {
    let _ = CONFIGURED_PROFILE.set(name.into());
}
/// Resolved sandbox profile from startup, or `None` if `set_configured_profile` was never called.
pub fn configured_profile_name() -> Option<&'static str> {
    CONFIGURED_PROFILE.get().map(|s| s.as_str())
}
/// The non-`off` sandbox profile this process was requested with, if any. This is the configured request, not a report
/// that enforcement succeeded. `is_active()` can be false while the process is still confined (e.g. some Linux bwrap
/// paths). A requested-but-unapplied profile already warns the user; keying on the request is the fail-closed choice.
pub fn requested_confinement_profile() -> Option<&'static str> {
    configured_profile_name().filter(|name| profile_confines(name))
}
/// Record the workspace the startup sandbox is scoped to.
pub fn set_confinement_root(workspace: &Path) {
    let _ = CONFINEMENT_ROOT.set(workspace.to_path_buf());
}
/// The workspace that [`requested_confinement_profile`] confines this process to, or `None` without one.
pub fn confinement_root() -> Option<&'static Path> {
    requested_confinement_profile()?;
    CONFINEMENT_ROOT.get().map(std::path::PathBuf::as_path)
}
/// The requested sandbox profile cannot write the user `config.toml`.
/// No requested profile, or a profile that grants `~/.grok`, returns false.
pub fn requested_profile_blocks_user_config_write() -> bool {
    let Some(name) = requested_confinement_profile() else {
        return false;
    };
    let Some(workspace) = confinement_root() else {
        return false;
    };
    profile_blocks_write(name, workspace, &paths::grok_home().join("config.toml"))
}
/// The requested sandbox profile cannot write `trusted_folders.toml`.
/// No requested profile, or a profile that grants `~/.grok`, returns false.
pub fn requested_profile_blocks_trust_store_write() -> bool {
    let Some(name) = requested_confinement_profile() else {
        return false;
    };
    let Some(workspace) = confinement_root() else {
        return false;
    };
    profile_blocks_write(
        name,
        workspace,
        &paths::grok_home().join(xai_grok_config::TRUSTED_FOLDERS_FILENAME),
    )
}
/// On Linux, `xdg-open` and `gio` open a browser through the session bus.
/// Confining profiles other than devbox deny that bus, so the opener cannot start.
/// `off` is not applied. A custom profile that `extends = "devbox"` keeps the bus.
pub fn profile_blocks_browser_open(name: &str, extends_devbox: bool) -> bool {
    if !cfg!(target_os = "linux") {
        return false;
    }
    match name {
        "off" | "none" | "devbox" => false,
        _ if extends_devbox => false,
        _ => true,
    }
}
/// The applied sandbox profile denies the session bus a Linux browser opener needs.
/// No applied profile does not block the opener.
pub fn sandbox_blocks_browser_open() -> bool {
    let Some(name) = profile_name() else {
        return false;
    };
    profile_blocks_browser_open(name, applied_profile_extends_devbox(name))
}
fn applied_profile_extends_devbox(name: &str) -> bool {
    if name == "devbox" {
        return true;
    }
    let Some(workspace) = confinement_root() else {
        return false;
    };
    profiles::load_sandbox_config(workspace)
        .profiles
        .get(name)
        .and_then(|profile| profile.extends.as_deref())
        == Some("devbox")
}
/// Directories named with `--add-dir`. Register these before the sandbox is applied.
///
/// Profiles that can write the workspace treat them as further write roots. The read-only profile does not.
/// A second call is ignored; startup registers the list once.
pub fn set_extra_write_roots(dirs: Vec<std::path::PathBuf>) {
    let _ = EXTRA_WRITE_ROOTS.set(absolutize_extra_write_roots(dirs));
}
/// Extra write roots from [`set_extra_write_roots`], or an empty slice when none were registered.
pub fn extra_write_roots() -> &'static [std::path::PathBuf] {
    EXTRA_WRITE_ROOTS.get().map(Vec::as_slice).unwrap_or(&[])
}
/// Directories a strict or minimal profile may read above the launch folder.
/// Register these before the sandbox is applied. A second call is ignored.
pub fn set_extra_read_roots(dirs: Vec<std::path::PathBuf>) {
    let _ = EXTRA_READ_ROOTS.set(absolutize_extra_write_roots(dirs));
}
/// Extra read roots from [`set_extra_read_roots`], or an empty slice when none were registered.
pub fn extra_read_roots() -> &'static [std::path::PathBuf] {
    EXTRA_READ_ROOTS.get().map(Vec::as_slice).unwrap_or(&[])
}
pub(crate) fn absolutize_extra_write_roots(
    dirs: Vec<std::path::PathBuf>,
) -> Vec<std::path::PathBuf> {
    dirs.into_iter().map(absolutize_one_write_root).collect()
}
fn absolutize_one_write_root(dir: std::path::PathBuf) -> std::path::PathBuf {
    let absolute = if dir.is_absolute() {
        dir
    } else {
        match std::env::current_dir() {
            Ok(cwd) => cwd.join(&dir),
            Err(_) => return dir,
        }
    };
    dunce::canonicalize(&absolute).unwrap_or(absolute)
}
fn profile_confines(name: &str) -> bool {
    name.parse::<ProfileName>()
        .is_ok_and(|profile| profile != ProfileName::Off)
}
/// Whether the sandbox was successfully applied to this process.
pub fn is_active() -> bool {
    SANDBOX.get().is_some_and(|s| s.applied)
}
/// The active sandbox profile name, or `None` if sandbox is not applied.
pub fn profile_name() -> Option<&'static str> {
    SANDBOX
        .get()
        .filter(|s| s.applied)
        .map(|s| s.profile.as_str())
}
/// How the active profile holds a command's network access.
/// `None` when the sandbox is not applied.
pub fn command_network_hold() -> Option<&'static str> {
    let state = SANDBOX.get().filter(|state| state.applied)?;
    Some(command_network_hold_line(
        &state.profile,
        state.restrict_network,
    ))
}
/// The sentence `/session-info` appends to the sandbox profile.
pub fn command_network_hold_line(profile: &str, restrict_network: bool) -> &'static str {
    if restrict_network {
        "commands cannot open network connections"
    } else if profile == "off" || profile == "none" {
        "the sandbox is off, so commands use this process's network"
    } else {
        "commands can open network connections"
    }
}
/// The violation is flushed to disk immediately. No-op if sandbox is not active.
pub fn log_violation(target: &str, operation: &str) {
    if let Some(state) = SANDBOX.get() {
        state.logger.log(SandboxEvent::fs_violation(
            &state.profile,
            target,
            operation,
        ));
        let _ = state.logger.flush_to_disk();
    }
}
/// Flush sandbox events to disk. No-op if not initialized.
pub fn flush() {
    if let Some(state) = SANDBOX.get()
        && let Err(e) = state.logger.flush_to_disk()
    {
        tracing::warn!(error = %e, "Failed to flush sandbox events to disk");
    }
}
/// Violation metrics, or `None` if sandbox is not active.
pub fn metrics() -> Option<&'static SandboxMetrics> {
    SANDBOX.get().map(|s| s.logger.metrics())
}
/// Manages the OS-level sandbox. Call `apply()` then `install()`.
pub struct SandboxManager {
    profile: ProfileName,
    logger: SandboxLogger,
    net_restricted: bool,
    applied: bool,
}
impl SandboxManager {
    /// Nothing is applied until `apply()` is called.
    pub fn new(profile: ProfileName, _workspace: &Path) -> Self {
        let net_restricted = profile.restricts_network();
        Self {
            profile,
            logger: SandboxLogger::new(),
            net_restricted,
            applied: false,
        }
    }
    /// Apply the sandbox to the current process. **Irreversible.**
    /// Degrades gracefully if the platform doesn't support it.
    #[cfg(all(feature = "enforce", unix))]
    pub fn apply(&mut self, workspace: &Path) -> anyhow::Result<()> {
        if self.profile == ProfileName::Off {
            tracing::info!("Sandbox disabled (profile: off)");
            return Ok(());
        }
        if requires_hook_write_deny(&self.profile, workspace) {
            xai_grok_config::ensure_grok_hook_slots(paths::grok_home().as_path())
                .map_err(|e| anyhow::anyhow!("hook write-deny ensure failed: {e}"))?;
        }
        hook_write_deny::maybe_install_namespace_lockdown_inside_bwrap(&self.profile, workspace)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        let config = profiles::load_sandbox_config(workspace);
        let mut resolved = self.profile.resolve_profile(workspace, &config)?;
        self.net_restricted = resolved.restrict_network;
        let support = Sandbox::support_info();
        if !support.is_supported {
            tracing::warn!(
                details = %support.details,
                "Sandbox not supported on this platform, continuing without sandbox"
            );
            self.logger.log(SandboxEvent::apply_failed(
                &self.profile.to_string(),
                workspace,
                &support.details,
            ));
            return Ok(());
        }
        let caps = ProfileName::capability_set_from_profile(workspace, &resolved)?;
        resolved.deny = deny::effective_deny_paths(workspace, &resolved.deny);
        match Sandbox::apply(&caps) {
            Ok(_) => {
                self.applied = true;
                self.logger.log(SandboxEvent::profile_applied(
                    &self.profile.to_string(),
                    workspace,
                    &resolved,
                ));
                tracing::info!(
                    profile = %self.profile,
                    workspace = %workspace.display(),
                    restrict_network_configured = self.net_restricted,
                    "Sandbox applied (kernel-enforced, irreversible)"
                );
                Ok(())
            }
            Err(e) => {
                tracing::warn!(
                    profile = %self.profile,
                    error = %e,
                    "Sandbox could not be applied, continuing without sandbox"
                );
                self.logger.log(SandboxEvent::apply_failed(
                    &self.profile.to_string(),
                    workspace,
                    &e,
                ));
                Ok(())
            }
        }
    }
    /// Stub when `enforce` feature is disabled; sandbox is not applied.
    #[cfg(not(all(feature = "enforce", unix)))]
    pub fn apply(&mut self, _workspace: &Path) -> anyhow::Result<()> {
        tracing::info!(
            profile = %self.profile,
            "Sandbox enforcement unavailable (built without 'enforce' feature)"
        );
        Ok(())
    }
    /// Store globally for session-lifetime violation logging.
    pub fn install(self) {
        let _ = self.logger.flush_to_disk();
        let _ = SANDBOX.set(GlobalSandboxState {
            profile: self.profile.to_string(),
            logger: self.logger,
            applied: self.applied,
            restrict_network: self.net_restricted,
            restrict_network_at_known_linux_launches: restrict_network_at_known_linux_launches(
                self.net_restricted,
            ),
        });
    }
    #[cfg(all(feature = "enforce", unix))]
    pub fn support_info() -> nono::SupportInfo {
        Sandbox::support_info()
    }
    pub fn is_applied(&self) -> bool {
        self.applied
    }
    /// Whether known Linux child launch paths should install the seccomp network filter.
    pub fn restrict_child_network(&self) -> bool {
        restrict_network_at_known_linux_launches(self.net_restricted)
    }
    pub fn profile(&self) -> &ProfileName {
        &self.profile
    }
    /// Access the sandbox event logger (before `install()`).
    pub fn logger(&self) -> &SandboxLogger {
        &self.logger
    }
}
/// Build a bwrap command that re-execs the current process with `deny_write` paths mounted read-only. `deny_read` paths
/// are bound over with an unreadable placeholder (EPERM on read). Returns `None` if already inside bwrap. Caller should
/// `cmd.exec()` the result.
pub fn bwrap_reexec_command(
    deny_write: &[&str],
    deny_read: &[&str],
) -> Option<std::process::Command> {
    #[cfg(target_os = "linux")]
    {
        bwrap_reexec_command_ex(deny_write, None, deny_read, &[])
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (deny_write, deny_read);
        None
    }
}
/// Like [`bwrap_reexec_command`] plus the optional hook and runtime-socket plans.
#[cfg(target_os = "linux")]
pub(crate) fn bwrap_reexec_command_ex(
    deny_write_optional: &[&str],
    hook_plan: Option<&hook_write_deny::HookWriteDenyBwrapPlan>,
    deny_read: &[&str],
    runtime_socket_denies: &[PathBuf],
) -> Option<std::process::Command> {
    if is_inside_bwrap() {
        return None;
    }
    let Some(self_exe) = reexec_program() else {
        return None;
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cmd = std::process::Command::new("bwrap");
    cmd.arg("--cap-drop").arg("ALL");
    cmd.arg("--bind").arg("/").arg("/");
    for path in deny_write_optional {
        if Path::new(path).exists() {
            cmd.arg("--ro-bind").arg(path).arg(path);
        }
    }
    if let Some(plan) = hook_plan
        && let Err(e) = hook_write_deny::append_hook_plan_binds(&mut cmd, plan)
    {
        eprintln!("error: hook write-deny plan materialization failed: {e}");
        return None;
    }
    if !deny_read.is_empty() {
        // One file placeholder and one directory placeholder for the whole list.
        // Preparing them again on every path is a stat and a chmod per deny.
        let mut file_src: Option<PathBuf> = None;
        let mut dir_src: Option<PathBuf> = None;
        for path in deny_read {
            let slot = if read_deny_wants_dir(Path::new(path)) {
                &mut dir_src
            } else {
                &mut file_src
            };
            if slot.is_none() {
                *slot = bwrap_blocked_source_for_path(Path::new(path));
            }
            let Some(blocked) = slot.clone() else {
                eprintln!(
                    "error: could not create bwrap placeholder for read-deny path {path}; \
                     refusing to start with a partial sandbox"
                );
                return None;
            };
            cmd.arg("--ro-bind").arg(&blocked).arg(path);
        }
    }
    let sentinel = match read_deny_verify::ensure_bwrap_sentinel_dir() {
        Ok(path) => path,
        Err(e) => {
            eprintln!("error: could not prepare the bwrap containment sentinel: {e}");
            return None;
        }
    };
    cmd.arg("--ro-bind").arg(&sentinel).arg(&sentinel);
    cmd.arg("--dev-bind").arg("/dev").arg("/dev");
    cmd.arg("--proc").arg("/proc");
    let encoded_runtime_socket_denies =
        match runtime_sockets::encode_bwrap_runtime_socket_denies(runtime_socket_denies) {
            Ok(encoded) => encoded,
            Err(error) => {
                eprintln!("error: runtime-socket deny handoff encoding failed: {error}");
                return None;
            }
        };
    cmd.env(BWRAP_ENV_VAR, "1");
    cmd.env(
        runtime_sockets::BWRAP_RUNTIME_SOCKET_DENY_ENV_VAR,
        encoded_runtime_socket_denies,
    );
    cmd.arg("--").arg(self_exe).args(args);
    Some(cmd)
}

/// The binary bwrap should exec.
/// The on-disk path wins while it is still a file. An in-place upgrade unlinks
/// that path (`current_exe` ends in ` (deleted)`); this process's own image is
/// copied aside so the sandbox re-exec, and the commands it starts, still run.
#[cfg(target_os = "linux")]
fn reexec_program() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe()
        && exe.is_file()
    {
        return Some(exe);
    }
    let kept = paths::grok_home().join(format!(".grok-reexec-{}", std::process::id()));
    match std::fs::copy("/proc/self/exe", &kept) {
        Ok(_) => {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&kept, std::fs::Permissions::from_mode(0o700));
            Some(kept)
        }
        Err(error) => {
            eprintln!(
                "error: could not keep the running Grok executable for the sandbox re-exec: {error}"
            );
            None
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn reexec_program() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// `on_disk` is `current_exe` when that path is still a file. `running` is the
/// copy of this process's image, used after an upgrade replaced that path.
fn choose_reexec_program(on_disk: Option<&Path>, running: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = on_disk.filter(|path| path.is_file()) {
        return Some(path.to_path_buf());
    }
    running.filter(|path| path.is_file()).map(Path::to_path_buf)
}

/// Existing directories need the directory placeholder. A missing path is a file.
#[cfg(all(feature = "enforce", target_os = "linux"))]
fn read_deny_wants_dir(path: &Path) -> bool {
    deny::deny_path_is_dir(path)
}
#[cfg(all(not(feature = "enforce"), target_os = "linux"))]
fn read_deny_wants_dir(_path: &Path) -> bool {
    false
}
/// Choose file vs directory placeholder for a deny path (existing dirs need a dir bind).
#[cfg(all(feature = "enforce", target_os = "linux"))]
fn bwrap_blocked_source_for_path(path: &Path) -> Option<PathBuf> {
    if deny::deny_path_is_dir(path) {
        bwrap_blocked_placeholder("sandbox-blocked-dir", true)
    } else {
        bwrap_blocked_placeholder("sandbox-blocked", false)
    }
}
/// Without kernel enforcement there are no read-deny placeholders to bind over.
#[cfg(all(not(feature = "enforce"), target_os = "linux"))]
fn bwrap_blocked_source_for_path(_path: &Path) -> Option<PathBuf> {
    None
}
/// chmod a placeholder to mode 000 so a bwrap bind-over yields EPERM on read.
#[cfg(all(feature = "enforce", target_os = "linux"))]
fn chmod_000(path: &Path) -> Option<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = std::fs::metadata(path).ok()?.permissions();
    perms.set_mode(0o000);
    std::fs::set_permissions(path, perms).ok()?;
    Some(())
}
/// Zero-permission placeholder (file or dir) under `grok_home` used by bwrap bind-over. The placeholder name is suffixed
/// with the current PID so concurrent grok processes don't race each other's create/remove/chmod on a shared path. A lost
/// race could yield `None`, silently dropping the bind and failing open.
#[cfg(all(feature = "enforce", target_os = "linux"))]
fn bwrap_blocked_placeholder(name: &str, want_dir: bool) -> Option<PathBuf> {
    use std::fs::OpenOptions;
    let path = paths::grok_home().join(format!("{name}.{}", std::process::id()));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok()?;
    }
    if path.exists() {
        if path.is_dir() == want_dir {
            chmod_000(&path)?;
            return Some(path);
        }
        if path.is_dir() {
            std::fs::remove_dir_all(&path).ok()?;
        } else {
            std::fs::remove_file(&path).ok()?;
        }
    }
    if want_dir {
        std::fs::create_dir(&path).ok()?;
    } else {
        OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&path)
            .ok()?;
    }
    chmod_000(&path)?;
    Some(path)
}
/// Whether a profile write-denies `/data` via the devbox bwrap bind (built-in `devbox` or a custom profile that `extends = "devbox"`).
/// This is a pure mount, so it applies even WITHOUT the `enforce` feature.
#[cfg(target_os = "linux")]
fn is_devbox_based(profile: &ProfileName, config: &SandboxConfig) -> bool {
    match profile {
        ProfileName::Devbox => true,
        ProfileName::Custom(name) => {
            config.profiles.get(name).and_then(|p| p.extends.as_deref()) == Some("devbox")
        }
        _ => false,
    }
}
/// Whether kernel read-deny enforcement is required. This is the single source of truth, so callers (e.g. the shell's
/// fail-closed startup path) cannot drift and silently fail open. Keying "requires" on that empty-on-error result would
/// silently downgrade to fail-open (Linux) when resolution hiccups. This intrinsic check stays fail-closed.
#[cfg(all(feature = "enforce", unix))]
pub fn requires_read_deny(profile: &ProfileName, workspace: &Path) -> bool {
    match profile {
        ProfileName::Custom(name) => {
            let config = profiles::load_sandbox_config(workspace);
            config.profiles.get(name).is_some_and(|p| {
                if !p.deny.is_empty() {
                    return true;
                }
                match p.restrict_network {
                    Some(explicit) => explicit,
                    None => p
                        .extends
                        .as_deref()
                        .and_then(|base| base.parse::<ProfileName>().ok())
                        .is_some_and(|base| base.restricts_network()),
                }
            })
        }
        _ => false,
    }
}
/// Stub when `enforce` is unavailable; nothing is kernel-enforced.
#[cfg(not(all(feature = "enforce", unix)))]
pub fn requires_read_deny(_profile: &ProfileName, _workspace: &Path) -> bool {
    false
}
/// Whether an existing `/data` needs the devbox bwrap read-only bind.
///
/// Filesystem errors other than `NotFound` conservatively require bwrap.
#[cfg(target_os = "linux")]
pub fn requires_data_write_deny(profile: &ProfileName, workspace: &Path) -> bool {
    requires_data_write_deny_for(
        profile,
        &profiles::load_sandbox_config(workspace),
        data_path_requires_bind(Path::new("/data")),
    )
}
#[cfg(target_os = "linux")]
fn requires_data_write_deny_for(
    profile: &ProfileName,
    config: &SandboxConfig,
    is_data_present: bool,
) -> bool {
    is_devbox_based(profile, config) && is_data_present
}
#[cfg(target_os = "linux")]
fn data_path_requires_bind(path: &Path) -> bool {
    path.try_exists().unwrap_or(true)
}
/// Whether a `resolve_profile` failure must refuse startup. Any profile that enforces hook write-deny or its own deny
/// list cannot proceed with an empty plan. Devbox resolution is infallible today, so that arm is defense in depth against
/// a future fallible resolve step.
#[cfg(all(feature = "enforce", target_os = "linux"))]
fn resolve_failure_must_refuse(profile: &ProfileName, workspace: &Path) -> bool {
    requires_hook_write_deny(profile, workspace)
        || requires_read_deny(profile, workspace)
        || requires_data_write_deny(profile, workspace)
}
#[cfg(target_os = "linux")]
struct BwrapDenyPlan {
    deny_write_optional: Vec<String>,
    hook_plan: Option<hook_write_deny::HookWriteDenyBwrapPlan>,
    deny_read: Vec<String>,
    runtime_socket_denies: Vec<PathBuf>,
    requires_read_deny: bool,
}
#[cfg(all(feature = "enforce", target_os = "linux"))]
fn bwrap_deny_plan(profile: &ProfileName, workspace: &Path) -> Option<BwrapDenyPlan> {
    let config = profiles::load_sandbox_config(workspace);
    let requires_read_deny = requires_read_deny(profile, workspace);
    let deny_write_optional: Vec<String> = if requires_data_write_deny(profile, workspace) {
        vec!["/data".to_string()]
    } else {
        Vec::new()
    };
    let resolved = if *profile == ProfileName::Off {
        None
    } else {
        match profile.resolve_profile_with_runtime_sockets(workspace, &config) {
            Ok(resolved) => Some(resolved),
            Err(e) => {
                if resolve_failure_must_refuse(profile, workspace) {
                    eprintln!("error: sandbox profile resolve failed: {e}");
                    return None;
                }
                None
            }
        }
    };
    let entries = resolved
        .as_ref()
        .map(|(profile, _)| profile.deny.clone())
        .unwrap_or_default();
    let runtime_socket_denies = resolved
        .as_ref()
        .map(|(_, sockets)| sockets.clone())
        .unwrap_or_default();
    let needs_hooks = requires_hook_write_deny(profile, workspace);
    let hook_plan = if needs_hooks {
        match hook_write_deny::prepare_hook_write_deny(profile) {
            Ok(hook_write_deny::HookWriteDenyPrepare::NotRequired) => None,
            Ok(hook_write_deny::HookWriteDenyPrepare::Plan(plan)) => Some(plan),
            Err(e) => {
                eprintln!("error: hook write-deny plan failed: {e}");
                return None;
            }
        }
    } else {
        None
    };
    if needs_hooks && hook_plan.is_none() {
        eprintln!("error: hook write-deny is required but no plan was prepared");
        return None;
    }
    let (exact, globs) = deny::partition_deny_entries(&entries);
    let mut deny_read = deny::exact_deny_path_strings(workspace, &exact);
    let has_globs = !globs.is_empty();
    if has_globs {
        tracing::warn!(
            count = globs.len(),
            "sandbox deny globs are enforced best-effort on Linux (expanded at launch); \
             files matching them that are created later are NOT covered"
        );
        match deny::expand_deny_globs(workspace, &globs, deny::DENY_GLOB_CAPS) {
            Ok(paths) => deny_read.extend(paths),
            Err(reason) => {
                tracing::error!(%reason, "sandbox deny-glob expansion failed; refusing to start");
                eprintln!("error: sandbox deny glob could not be enforced on Linux: {reason}");
                return None;
            }
        }
    }
    Some(BwrapDenyPlan {
        deny_write_optional,
        hook_plan,
        deny_read,
        runtime_socket_denies,
        requires_read_deny,
    })
}
/// Without kernel enforcement there is no read-deny; the devbox `/data` write-deny and the hook write-deny plan still apply.
#[cfg(all(not(feature = "enforce"), target_os = "linux"))]
fn bwrap_deny_plan(profile: &ProfileName, workspace: &Path) -> Option<BwrapDenyPlan> {
    let deny_write_optional: Vec<String> = if requires_data_write_deny(profile, workspace) {
        vec!["/data".to_string()]
    } else {
        Vec::new()
    };
    let hook_plan = if requires_hook_write_deny(profile, workspace) {
        match hook_write_deny::prepare_hook_write_deny(profile) {
            Ok(hook_write_deny::HookWriteDenyPrepare::NotRequired) => None,
            Ok(hook_write_deny::HookWriteDenyPrepare::Plan(plan)) => Some(plan),
            Err(e) => {
                eprintln!("error: hook write-deny plan failed: {e}");
                return None;
            }
        }
    } else {
        None
    };
    Some(BwrapDenyPlan {
        deny_write_optional,
        hook_plan,
        deny_read: Vec::new(),
        runtime_socket_denies: Vec::new(),
        requires_read_deny: false,
    })
}
/// Build the bwrap re-exec command a profile needs on Linux.
/// Returns `None` when no re-exec is needed (already inside bwrap, nothing to deny) or the deny plan could not be built.
/// Plan failures print their cause.
#[cfg(target_os = "linux")]
pub fn bwrap_reexec_for_profile(
    profile: &ProfileName,
    workspace: &Path,
) -> Option<std::process::Command> {
    if is_inside_bwrap() {
        return None;
    }
    let BwrapDenyPlan {
        deny_write_optional,
        hook_plan,
        deny_read,
        runtime_socket_denies,
        requires_read_deny,
    } = bwrap_deny_plan(profile, workspace)?;
    if deny_write_optional.is_empty()
        && hook_plan.is_none()
        && deny_read.is_empty()
        && !requires_read_deny
    {
        return None;
    }
    let write_opt: Vec<&str> = deny_write_optional.iter().map(String::as_str).collect();
    let read_refs: Vec<&str> = deny_read.iter().map(String::as_str).collect();
    bwrap_reexec_command_ex(
        &write_opt,
        hook_plan.as_ref(),
        &read_refs,
        &runtime_socket_denies,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    /// Save, set/remove, and auto-restore an env var on drop.
    struct EnvGuard {
        key: &'static str,
        prev: Option<String>,
    }
    impl EnvGuard {
        fn set(key: &'static str, val: &str) -> Self {
            let prev = std::env::var(key).ok();
            unsafe { std::env::set_var(key, val) };
            Self { key, prev }
        }
        fn remove(key: &'static str) -> Self {
            let prev = std::env::var(key).ok();
            unsafe { std::env::remove_var(key) };
            Self { key, prev }
        }
    }
    impl Drop for EnvGuard {
        fn drop(&mut self) {
            match &self.prev {
                Some(v) => unsafe { std::env::set_var(self.key, v) },
                None => unsafe { std::env::remove_var(self.key) },
            }
        }
    }
    #[test]
    #[serial(bwrap_env)]
    fn bwrap_reexec_returns_none_inside_bwrap() {
        let _g = EnvGuard::set(BWRAP_ENV_VAR, "1");
        let result = bwrap_reexec_command(&["/data"], &[]);
        assert!(
            result.is_none(),
            "should return None when already inside bwrap"
        );
    }
    #[test]
    fn reexec_keeps_the_running_image_when_the_upgrade_replaced_it() {
        let dir = std::env::temp_dir().join(format!("grok-reexec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let gone = dir.join("grok (deleted)");
        let running = dir.join("running-grok");
        std::fs::write(&running, b"image").unwrap();
        assert_eq!(
            choose_reexec_program(Some(&gone), Some(&running)).as_deref(),
            Some(running.as_path())
        );
        let live = dir.join("grok");
        std::fs::write(&live, b"live").unwrap();
        assert_eq!(
            choose_reexec_program(Some(&live), Some(&running)).as_deref(),
            Some(live.as_path())
        );
        assert!(choose_reexec_program(Some(&gone), None).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[serial(bwrap_env)]
    #[cfg(target_os = "linux")]
    fn bwrap_reexec_returns_some_outside_bwrap() {
        let _g = EnvGuard::remove(BWRAP_ENV_VAR);
        let result = bwrap_reexec_command(&["/tmp"], &[]);
        assert!(result.is_some(), "should return Some when not inside bwrap");
        let cmd = result.unwrap();
        assert_eq!(cmd.get_program(), "bwrap", "program should be bwrap");
    }
    #[test]
    #[serial(bwrap_env)]
    #[cfg(target_os = "linux")]
    fn bwrap_reexec_hands_outer_runtime_socket_set_to_inner_process() {
        let _g = EnvGuard::remove(BWRAP_ENV_VAR);
        let sockets = vec![PathBuf::from("/run/docker.sock")];
        let cmd = bwrap_reexec_command_ex(&[], None, &[], &sockets).expect("bwrap command");
        let handed = cmd
            .get_envs()
            .find_map(|(key, value)| {
                (key == runtime_sockets::BWRAP_RUNTIME_SOCKET_DENY_ENV_VAR).then(|| {
                    value
                        .expect("handoff env has a value")
                        .to_string_lossy()
                        .into_owned()
                })
            })
            .expect("runtime-socket handoff env");
        assert_eq!(
            serde_json::from_str::<Vec<PathBuf>>(&handed).unwrap(),
            sockets
        );
    }
    #[test]
    #[serial(bwrap_env)]
    fn trust_bwrap_marker_for_devbox_requires_sentinel_mount() {
        let _g = EnvGuard::set(BWRAP_ENV_VAR, "1");
        assert!(
            !trust_bwrap_marker_for_devbox(),
            "env marker without the sentinel mount must not be trusted"
        );
    }
    #[test]
    #[serial(bwrap_env)]
    fn trust_bwrap_marker_for_devbox_false_outside_bwrap() {
        let _g = EnvGuard::remove(BWRAP_ENV_VAR);
        assert!(!trust_bwrap_marker_for_devbox());
        assert!(!is_inside_bwrap());
    }
    #[test]
    #[serial(bwrap_env)]
    #[cfg(target_os = "linux")]
    fn bwrap_reexec_skips_nonexistent_paths() {
        let _g = EnvGuard::remove(BWRAP_ENV_VAR);
        let result = bwrap_reexec_command(&["/nonexistent-test-path-xyz-12345"], &[]);
        let cmd = result.unwrap();
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        assert!(
            !args.iter().any(|a| a == "/nonexistent-test-path-xyz-12345"),
            "should skip non-existent deny_write paths, got args: {args:?}"
        );
    }
    #[test]
    #[serial(bwrap_env)]
    #[cfg(all(feature = "enforce", target_os = "linux"))]
    fn bwrap_reexec_binds_nonexistent_deny_read_paths() {
        let _g = EnvGuard::remove(BWRAP_ENV_VAR);
        let missing = "/nonexistent-deny-read-path-xyz-12345";
        let result = bwrap_reexec_command(&[], &[missing]);
        let cmd = result.unwrap();
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        let has_bind = args
            .windows(3)
            .any(|w| matches!(w, [flag, _, path] if flag == "--ro-bind" && path == missing));
        assert!(
            has_bind,
            "should bind-over non-existent deny_read paths, got args: {args:?}"
        );
    }
    #[test]
    #[serial(bwrap_env)]
    #[cfg(all(feature = "enforce", target_os = "linux"))]
    fn many_file_read_denies_share_one_placeholder() {
        let _g = EnvGuard::remove(BWRAP_ENV_VAR);
        let first = "/nonexistent-deny-read-a-xyz-12345";
        let second = "/nonexistent-deny-read-b-xyz-12345";
        let cmd = bwrap_reexec_command(&[], &[first, second, "/tmp"]).unwrap();
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        let source = |dest: &str| {
            args.windows(3).find_map(|w| {
                (w[0] == "--ro-bind" && w[2] == dest).then(|| w[1].clone())
            })
        };
        let file_a = source(first).expect("first file deny");
        let file_b = source(second).expect("second file deny");
        let dir = source("/tmp").expect("directory deny");
        assert_eq!(file_a, file_b, "file denies share one placeholder: {args:?}");
        assert_ne!(
            file_a, dir,
            "a directory deny uses the directory placeholder: {args:?}"
        );
    }
    #[test]
    #[serial(bwrap_env)]
    #[cfg(target_os = "linux")]
    fn bwrap_reexec_mounts_existing_paths_read_only() {
        let _g = EnvGuard::remove(BWRAP_ENV_VAR);
        let result = bwrap_reexec_command(&["/tmp"], &[]);
        let cmd = result.unwrap();
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        let has_ro_bind = args.windows(3).any(|w| w == ["--ro-bind", "/tmp", "/tmp"]);
        assert!(
            has_ro_bind,
            "should mount existing paths as --ro-bind, got args: {args:?}"
        );
    }
    /// Hook plan: rootward ancestor RW self-binds precede leaf RO; no bwrap version flags required.
    /// Identity revalidation is part of append.
    #[test]
    #[serial(bwrap_env)]
    #[cfg(target_os = "linux")]
    fn bwrap_hook_plan_binds_ancestors_then_leaves() {
        let _g = EnvGuard::remove(BWRAP_ENV_VAR);
        let root = std::env::temp_dir().join(format!(
            "grok-bwrap-hook-plan-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let parent = root.join("sessions");
        let leaf = parent.join("extra-hooks");
        std::fs::create_dir_all(&leaf).unwrap();
        let sources = [xai_grok_config::GlobalHookSource {
            path: leaf.clone(),
            kind: xai_grok_config::GlobalHookSourceKind::ConfiguredSource,
        }];
        let plan = hook_write_deny::build_bwrap_plan(&sources).expect("plan");
        assert!(
            !plan.ancestor_rw_binds.iter().any(|p| p == Path::new("/")),
            "must not RW-bind /: {:?}",
            plan.ancestor_rw_binds
        );
        assert!(
            plan.ancestor_rw_binds.iter().any(|p| p == &parent),
            "immediate parent must be pinned: {:?}",
            plan.ancestor_rw_binds
        );
        for w in plan.ancestor_rw_binds.windows(2) {
            let [a, b] = w else { continue };
            assert!(
                a.components().count() <= b.components().count(),
                "ancestors not rootward: {:?}",
                plan.ancestor_rw_binds
            );
        }
        let moved = root.join("extra-hooks-old");
        std::fs::rename(&leaf, &moved).unwrap();
        std::fs::create_dir_all(&leaf).unwrap();
        let mut refuse = std::process::Command::new("bwrap");
        let err = hook_write_deny::append_hook_plan_binds(&mut refuse, &plan);
        assert!(err.is_err(), "must refuse replaced leaf identity");
        let _ = std::fs::remove_dir_all(&leaf);
        std::fs::rename(&moved, &leaf).unwrap();
        let plan = hook_write_deny::build_bwrap_plan(&sources).expect("plan2");
        let cmd = bwrap_reexec_command_ex(&[], Some(&plan), &[], &[]).expect("bwrap command");
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        assert!(
            !args.iter().any(|a| a == "--disable-userns"),
            "must not require --disable-userns: {args:?}"
        );
        assert!(
            args.windows(2).any(|w| w == ["--cap-drop", "ALL"]),
            "expected --cap-drop ALL: {args:?}"
        );
        let parent_s = parent.to_string_lossy().to_string();
        let leaf_s = leaf.to_string_lossy().to_string();
        let anc_parent = args
            .windows(3)
            .position(|w| {
                matches!(w, [flag, src, dst] if flag == "--bind" && src == &parent_s && dst == &parent_s)
            });
        let leaf_pos = args
            .windows(3)
            .position(|w| {
                matches!(w, [flag, src, dst] if flag == "--ro-bind" && src == &leaf_s && dst == &leaf_s)
            });
        assert!(anc_parent.is_some(), "expected RW bind of parent: {args:?}");
        assert!(leaf_pos.is_some(), "expected RO bind of leaf: {args:?}");
        assert!(
            anc_parent.unwrap() < leaf_pos.unwrap(),
            "ancestor RW must precede leaf RO; args: {args:?}"
        );
        for anc in &plan.ancestor_rw_binds {
            let a = anc.to_string_lossy().to_string();
            let pos = args.windows(3).position(
                |w| matches!(w, [flag, src, dst] if flag == "--bind" && src == &a && dst == &a),
            );
            assert!(pos.is_some(), "missing RW bind for {a}: {args:?}");
            assert!(pos.unwrap() < leaf_pos.unwrap());
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    #[test]
    #[serial(bwrap_env)]
    #[cfg(target_os = "linux")]
    fn bwrap_reexec_uses_dev_bind() {
        let _g = EnvGuard::remove(BWRAP_ENV_VAR);
        let result = bwrap_reexec_command(&[], &[]);
        let cmd = result.unwrap();
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        let has_dev_bind = args.windows(3).any(|w| w == ["--dev-bind", "/dev", "/dev"]);
        assert!(
            has_dev_bind,
            "should use --dev-bind for /dev passthrough, got args: {args:?}"
        );
    }
    #[test]
    fn profile_confines_only_for_non_off_profiles() {
        assert!(!super::profile_confines("off"));
        assert!(!super::profile_confines("none"));
        assert!(super::profile_confines("strict"));
        assert!(super::profile_confines("read-only"));
        assert!(super::profile_confines("readonly"));
        assert!(super::profile_confines("my-custom-profile"));
    }
    #[test]
    fn browser_open_is_blocked_when_linux_denies_the_session_bus() {
        let linux = cfg!(target_os = "linux");
        assert_eq!(
            super::profile_blocks_browser_open("workspace", false),
            linux
        );
        assert_eq!(super::profile_blocks_browser_open("strict", false), linux);
        assert_eq!(
            super::profile_blocks_browser_open("read-only", false),
            linux
        );
        assert_eq!(
            super::profile_blocks_browser_open("minimal", false),
            linux
        );
        assert!(!super::profile_blocks_browser_open("off", false));
        assert!(!super::profile_blocks_browser_open("none", false));
        assert!(!super::profile_blocks_browser_open("devbox", false));
        assert!(!super::profile_blocks_browser_open("cargo", true));
        assert!(!super::sandbox_blocks_browser_open());
    }
    #[test]
    fn command_network_hold_names_a_block_and_an_open_profile() {
        assert_eq!(
            command_network_hold_line("strict", true),
            "commands cannot open network connections"
        );
        assert_eq!(
            command_network_hold_line("workspace", false),
            "commands can open network connections"
        );
        assert_eq!(
            command_network_hold_line("off", false),
            "the sandbox is off, so commands use this process's network"
        );
    }
    fn known_launch_guard_keys_on_config_not_apply_state() {
        assert_eq!(
            restrict_network_at_known_linux_launches(true),
            cfg!(target_os = "linux")
        );
        assert!(!restrict_network_at_known_linux_launches(false));
        let manager = SandboxManager::new(ProfileName::ReadOnly, Path::new("/tmp"));
        assert!(!manager.is_applied());
        assert_eq!(
            manager.restrict_child_network(),
            cfg!(target_os = "linux"),
            "arming must not require applied=true"
        );
    }
    /// Create a temp workspace whose `.grok/sandbox.toml` contains `toml_body`.
    /// Returns the workspace path (caller removes it).
    #[cfg(all(feature = "enforce", unix))]
    fn temp_workspace_with_sandbox_toml(tag: &str, toml_body: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let ws = std::env::temp_dir().join(format!("grok-{tag}-{}-{nanos}", std::process::id()));
        let grok = ws.join(".grok");
        std::fs::create_dir_all(&grok).unwrap();
        std::fs::write(
            grok.join(xai_grok_config::SANDBOX_CONFIG_FILENAME),
            toml_body,
        )
        .unwrap();
        ws
    }
    /// Create a temp workspace defining a `denytest` profile (extends `workspace`) with the given `deny` list.
    /// `deny_toml` is the raw TOML array body (e.g. `"\".env\""`).
    #[cfg(all(feature = "enforce", unix))]
    fn temp_workspace_with_deny(tag: &str, deny_toml: &str) -> PathBuf {
        temp_workspace_with_sandbox_toml(
            tag,
            &format!("[profiles.denytest]\nextends = \"workspace\"\ndeny = [{deny_toml}]\n"),
        )
    }
    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn requires_read_deny_only_for_custom_profile_with_deny() {
        let ws = temp_workspace_with_deny("requires-deny", "\".env\"");
        assert!(requires_read_deny(
            &ProfileName::Custom("denytest".to_string()),
            &ws
        ));
        assert!(!requires_read_deny(
            &ProfileName::Custom("undefined".to_string()),
            &ws
        ));
        assert!(!requires_read_deny(&ProfileName::Workspace, &ws));
        assert!(!requires_read_deny(&ProfileName::Strict, &ws));
        assert!(!requires_read_deny(&ProfileName::Devbox, &ws));
        assert!(!requires_read_deny(&ProfileName::Off, &ws));
        let _ = std::fs::remove_dir_all(&ws);
    }
    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn requires_read_deny_for_custom_profile_with_effective_restrict_network() {
        let ws = temp_workspace_with_sandbox_toml(
            "requires-net-true",
            "[profiles.netdeny]\nextends = \"devbox\"\nrestrict_network = true\n",
        );
        assert!(requires_read_deny(
            &ProfileName::Custom("netdeny".to_string()),
            &ws
        ));
        let _ = std::fs::remove_dir_all(&ws);
        let ws = temp_workspace_with_sandbox_toml(
            "requires-net-false",
            "[profiles.netoff]\nextends = \"workspace\"\nrestrict_network = false\n",
        );
        assert!(!requires_read_deny(
            &ProfileName::Custom("netoff".to_string()),
            &ws
        ));
        let _ = std::fs::remove_dir_all(&ws);
        let ws = temp_workspace_with_sandbox_toml(
            "requires-net-none",
            "[profiles.netnone]\nextends = \"workspace\"\n",
        );
        assert!(!requires_read_deny(
            &ProfileName::Custom("netnone".to_string()),
            &ws
        ));
        let _ = std::fs::remove_dir_all(&ws);
        let ws = temp_workspace_with_sandbox_toml(
            "requires-net-inherit",
            "[profiles.netinherit]\nextends = \"read-only\"\n",
        );
        assert!(requires_read_deny(
            &ProfileName::Custom("netinherit".to_string()),
            &ws
        ));
        let _ = std::fs::remove_dir_all(&ws);
    }
    #[test]
    #[cfg(all(feature = "enforce", target_os = "linux"))]
    fn requires_data_write_deny_for_devbox_based_profiles_when_data_exists() {
        let mut config = SandboxConfig::default();
        config.profiles.insert(
            "devext".to_string(),
            profiles::ProfileConfig {
                extends: Some("devbox".to_string()),
                restrict_network: None,
                read_only: Vec::new(),
                read_write: Vec::new(),
                deny: Vec::new(),
            },
        );
        config.profiles.insert(
            "wsext".to_string(),
            profiles::ProfileConfig {
                extends: Some("workspace".to_string()),
                restrict_network: None,
                read_only: Vec::new(),
                read_write: Vec::new(),
                deny: Vec::new(),
            },
        );
        let data_root = temp_workspace_with_sandbox_toml("requires-data-root", "");
        let existing_data = data_root.join("data");
        std::fs::create_dir(&existing_data).unwrap();
        let missing_data = data_root.join("missing-data");
        assert!(data_path_requires_bind(&existing_data));
        assert!(!data_path_requires_bind(&missing_data));
        assert!(requires_data_write_deny_for(
            &ProfileName::Devbox,
            &config,
            true
        ));
        assert!(requires_data_write_deny_for(
            &ProfileName::Custom("devext".to_string()),
            &config,
            true
        ));
        assert!(!requires_data_write_deny_for(
            &ProfileName::Custom("wsext".to_string()),
            &config,
            true
        ));
        assert!(!requires_data_write_deny_for(
            &ProfileName::Workspace,
            &config,
            true
        ));
        assert!(!requires_data_write_deny_for(
            &ProfileName::Off,
            &config,
            true
        ));
        assert!(!requires_data_write_deny_for(
            &ProfileName::Devbox,
            &config,
            false
        ));
        let _ = std::fs::remove_dir_all(&data_root);
    }
    #[test]
    #[serial(bwrap_env)]
    #[cfg(all(feature = "enforce", target_os = "linux"))]
    fn bwrap_reexec_uses_dir_placeholder_for_directories() {
        let _g = EnvGuard::remove(BWRAP_ENV_VAR);
        let dir = std::env::temp_dir().join(format!("grok-deny-dir-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dir_str = dir.to_string_lossy().to_string();
        let result = bwrap_reexec_command(&[], &[&dir_str]);
        let cmd = result.unwrap();
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        let blocked_dir = paths::grok_home()
            .join(format!("sandbox-blocked-dir.{}", std::process::id()))
            .to_string_lossy()
            .to_string();
        let has_dir_bind = args
            .windows(3)
            .any(|w| {
                matches!(w, [flag, src, dst] if flag == "--ro-bind" && src == &blocked_dir && dst == &dir_str)
            });
        assert!(
            has_dir_bind,
            "existing directories should bind over sandbox-blocked-dir, got args: {args:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    #[serial(bwrap_env)]
    #[cfg(all(feature = "enforce", target_os = "linux"))]
    fn bwrap_reexec_for_profile_devbox_extends_composes_data_and_read_deny() {
        let _g = EnvGuard::remove(BWRAP_ENV_VAR);
        let ws = temp_workspace_with_sandbox_toml(
            "devbox-compose",
            "[profiles.devcustom]\nextends = \"devbox\"\ndeny = [\"secret.pem\"]\n",
        );
        let cmd = bwrap_reexec_for_profile(&ProfileName::Custom("devcustom".to_string()), &ws)
            .expect("devbox-extending custom with deny should build a re-exec command");
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        let deny_path = ws.join("secret.pem").to_string_lossy().to_string();
        assert!(
            args.windows(3)
                .any(|w| matches!(w, [flag, _, path] if flag == "--ro-bind" && path == &deny_path)),
            "expected read-deny bind for {deny_path}, got args: {args:?}"
        );
        if Path::new("/data").exists() {
            assert!(
                args.windows(3)
                    .any(|w| w == ["--ro-bind", "/data", "/data"]),
                "expected /data write-deny ro-bind, got args: {args:?}"
            );
        }
        let _ = std::fs::remove_dir_all(&ws);
        let ws_ws = temp_workspace_with_sandbox_toml(
            "ws-empty",
            "[profiles.wsempty]\nextends = \"workspace\"\n",
        );
        assert!(
            bwrap_reexec_for_profile(&ProfileName::Custom("wsempty".to_string()), &ws_ws).is_some(),
            "non-devbox custom must re-exec for direct-hook write-deny"
        );
        let _ = std::fs::remove_dir_all(&ws_ws);
    }
    #[test]
    #[cfg(all(feature = "enforce", target_os = "linux"))]
    fn resolve_failure_refuses_for_deny_carrying_devbox_extends() {
        let workspace = temp_workspace_with_sandbox_toml(
            "resolve-refuse",
            "[profiles.devdeny]\nextends = \"devbox\"\ndeny = [\"secret.pem\"]\n",
        );
        let profile = ProfileName::Custom("devdeny".to_string());
        assert!(!requires_hook_write_deny(&profile, &workspace));
        assert!(resolve_failure_must_refuse(&profile, &workspace));
        let _ = std::fs::remove_dir_all(&workspace);
    }
    #[test]
    #[serial(bwrap_env)]
    #[cfg(all(feature = "enforce", target_os = "linux"))]
    fn bwrap_reexec_for_profile_skips_plan_inside_bwrap() {
        let _g = EnvGuard::set(BWRAP_ENV_VAR, "1");
        let workspace = temp_workspace_with_sandbox_toml(
            "inside-bwrap-skip",
            "[profiles.devskip]\nextends = \"devbox\"\ndeny = [\"secret.pem\"]\n",
        );
        assert!(
            bwrap_reexec_for_profile(&ProfileName::Custom("devskip".to_string()), &workspace)
                .is_none()
        );
        let _ = std::fs::remove_dir_all(&workspace);
    }
}

#[cfg(test)]
mod extra_write_root_tests {
    use super::absolutize_extra_write_roots;

    struct RmDir(std::path::PathBuf);
    impl Drop for RmDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir(&self.0);
        }
    }

    #[test]
    fn relative_extra_write_root_becomes_the_canonical_directory() {
        let cwd = std::env::current_dir().expect("cwd");
        let name = format!(".grok-extra-write-root-{}", std::process::id());
        let dir = cwd.join(&name);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let _cleanup = RmDir(dir.clone());
        let got = absolutize_extra_write_roots(vec![std::path::PathBuf::from(&name)]);
        let expect = dunce::canonicalize(&dir).expect("canonical");
        assert_eq!(got, vec![expect]);
    }
}
