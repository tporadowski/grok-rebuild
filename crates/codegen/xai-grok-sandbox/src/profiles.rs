//! Sandbox profiles. Built-in: `workspace`, `devbox`, `read-only`, `strict`,
//! `off`. Custom profiles via `~/.grok/sandbox.toml` or `.grok/sandbox.toml`.
//! A custom profile's `deny` list is kernel-enforced (read and write/rename) on both platforms.

#[cfg(all(feature = "enforce", unix))]
use nono::{AccessMode, CapabilitySet};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::allow_path::normalize_allow_path;
#[cfg(all(feature = "enforce", unix))]
use crate::deny::{
    apply_deny_globs_to_capability_set, apply_deny_paths_to_capability_set,
    apply_write_deny_paths_to_capability_set, effective_deny_paths, partition_deny_entries,
};
use crate::hook_write_deny::profile_hook_write_deny;
use crate::paths::grok_home;
#[cfg(all(feature = "enforce", unix))]
use crate::paths::{DEVICE_DIRS, DEVICE_FILES};
use crate::paths::{
    essential_writable_paths, essential_writable_paths_minimal, essential_writable_paths_strict,
};
use xai_grok_config::{GlobalHookSource, SANDBOX_CONFIG_FILENAME};

/// A resolved sandbox profile ready to be converted to a `CapabilitySet`.
#[derive(Debug, Clone)]
pub struct SandboxProfile {
    /// Display name
    pub name: String,
    /// Paths the agent can read (but not write)
    pub read_only: Vec<PathBuf>,
    /// Paths the agent can read and write
    pub read_write: Vec<PathBuf>,
    /// Paths denied entirely (overrides read_only/read_write)
    pub deny: Vec<PathBuf>,
    /// Typed direct global hook sources (write-denied, still readable).
    pub write_deny: Vec<GlobalHookSource>,
    /// Whether to grant read access to the entire filesystem by default
    pub default_read: bool,
    /// Whether child processes should have network blocked
    pub restrict_network: bool,
}

fn resolve_write_deny(profile: &ProfileName) -> anyhow::Result<Vec<GlobalHookSource>> {
    profile_hook_write_deny(profile)
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileConfig {
    #[serde(default)]
    pub extends: Option<String>,
    #[serde(default)]
    pub restrict_network: Option<bool>,
    #[serde(default)]
    pub read_only: Vec<String>,
    #[serde(default)]
    pub read_write: Vec<String>,
    #[serde(default)]
    pub deny: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SandboxConfig {
    #[serde(default)]
    pub profiles: HashMap<String, ProfileConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ProfileName {
    #[default]
    Workspace,
    Devbox,
    ReadOnly,
    Strict,
    Off,
    Custom(String),
}

impl ProfileName {
    pub(crate) fn restricts_network(&self) -> bool {
        matches!(self, Self::ReadOnly | Self::Strict)
    }
}

impl std::fmt::Display for ProfileName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Workspace => write!(f, "workspace"),
            Self::Devbox => write!(f, "devbox"),
            Self::ReadOnly => write!(f, "read-only"),
            Self::Strict => write!(f, "strict"),
            Self::Off => write!(f, "off"),
            Self::Custom(name) => write!(f, "{name}"),
        }
    }
}

impl std::str::FromStr for ProfileName {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "workspace" => Ok(Self::Workspace),
            "devbox" => Ok(Self::Devbox),
            "read-only" | "readonly" => Ok(Self::ReadOnly),
            "strict" => Ok(Self::Strict),
            "off" | "none" => Ok(Self::Off),
            // Validation happens when we try to load it from config.
            other => Ok(Self::Custom(other.to_string())),
        }
    }
}

/// `--sandbox disabled` starts with no confinement when no custom profile uses that name.
/// A profile that is actually named `disabled` still resolves as that custom profile.
/// Every other name, including a missing custom profile, is left unchanged.
pub fn startup_profile_name(requested: ProfileName, config: &SandboxConfig) -> ProfileName {
    match &requested {
        ProfileName::Custom(name)
            if name.eq_ignore_ascii_case("disabled") && !config.profiles.contains_key(name) =>
        {
            ProfileName::Off
        }
        _ => requested,
    }
}

/// Name to store for an explicit `--sandbox enabled`.
///
/// `Ok(None)` when `flag` is any other word. `Ok(Some("workspace"))` when
/// `global_sandbox_toml` is missing, empty, or has no profile key equal to
/// `flag`'s exact spelling. `Ok(Some(flag))` when that key is present.
/// `Err` when the file exists but cannot be read or parsed. Callers pass the
/// global file only; a project `sandbox.toml` is not read here. `GROK_SANDBOX`
/// and `[sandbox] profile` do not use this function.
pub fn cli_sandbox_enabled_name(
    flag: &str,
    global_sandbox_toml: &Path,
) -> Result<Option<String>, SandboxConfigLoadError> {
    if !flag.eq_ignore_ascii_case("enabled") {
        return Ok(None);
    }
    match read_sandbox_config(global_sandbox_toml)? {
        Some(config) if config.profiles.contains_key(flag) => Ok(Some(flag.to_string())),
        Some(_) | None => Ok(Some("workspace".to_string())),
    }
}

/// Whether `profile`'s write roots cover `path`. A deny root wins over a write root.
pub fn profile_grants_write(profile: &SandboxProfile, path: &Path) -> bool {
    let under = |root: &Path| path == root || path.starts_with(root);
    if profile.deny.iter().any(|root| under(root)) {
        return false;
    }
    profile.read_write.iter().any(|root| under(root))
}

/// Warning when a session opens in a folder `profile` cannot write. The folder is in the sentence.
/// No profile, `off`, or a profile that grants `cwd` returns `None`.
pub fn unwritable_session_folder_warning(
    profile: Option<&str>,
    workspace: Option<&Path>,
    cwd: &Path,
) -> Option<String> {
    let profile = profile?;
    let workspace = workspace?;
    if !profile_blocks_write(profile, workspace, cwd) {
        return None;
    }
    Some(format!(
        "The current sandbox profile cannot write to {}",
        visible_notice_path(cwd)
    ))
}

/// Path text for a sandbox notice. Printable characters stay as written.
/// Controls, bidi overrides, and zero-width characters are shown as `\u{hex}`
/// so a folder name cannot hide itself in the sentence.
pub fn visible_notice_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if notice_char_is_invisible(ch) {
            out.push_str(&format!("\\u{{{:x}}}", u32::from(ch)));
        } else {
            out.push(ch);
        }
    }
    out
}

fn notice_char_is_invisible(ch: char) -> bool {
    ch.is_control()
        || matches!(
            ch,
            '\u{00ad}'
                | '\u{200b}'..='\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{2069}'
                | '\u{feff}'
        )
}

/// `strict` and `minimal` do not grant a default read of the filesystem.
/// A custom CA file named by the environment has to be listed or the process cannot open it.
fn profile_reads_custom_ca_files(profile_name: &str) -> bool {
    profile_name == "strict" || profile_name == "minimal"
}

const CUSTOM_CA_ENV_VARS: &[&str] = &[
    "GROK_EXTRA_CA_BUNDLE",
    "SSL_CERT_FILE",
    "NODE_EXTRA_CA_CERTS",
];

/// Non-empty paths named by the custom CA environment variables, in that order.
/// A repeated path is kept once.
pub(crate) fn custom_ca_certificate_paths() -> Vec<PathBuf> {
    custom_ca_certificate_paths_from(
        CUSTOM_CA_ENV_VARS
            .iter()
            .filter_map(|name| std::env::var(name).ok()),
    )
}

fn custom_ca_certificate_paths_from(vars: impl IntoIterator<Item = String>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for value in vars {
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        for path in ca_paths_for_spelling(&PathBuf::from(value)) {
            if paths.iter().any(|existing| existing == &path) {
                continue;
            }
            paths.push(path);
        }
    }
    paths
}

/// The env spelling, plus the canonical file when a symlink sits on that path.
/// Strict and minimal grant the spelling they were given. Seatbelt matches that
/// spelling before it follows the link, and the opened file is the target.
fn ca_paths_for_spelling(path: &Path) -> Vec<PathBuf> {
    let mut out = vec![path.to_path_buf()];
    if !path_contains_symlink(path) {
        return out;
    }
    if let Ok(resolved) = std::fs::canonicalize(path)
        && resolved != path
    {
        out.push(resolved);
    }
    out
}

fn path_contains_symlink(path: &Path) -> bool {
    let mut current = path.to_path_buf();
    loop {
        if std::fs::symlink_metadata(&current).is_ok_and(|meta| meta.file_type().is_symlink()) {
            return true;
        }
        if !current.pop() {
            return false;
        }
    }
}

/// Hook directories at `git_root` when `cwd` is a subfolder of that repository.
/// The launch folder is already granted. A missing directory is omitted.
pub fn ancestor_hook_read_dirs(cwd: &Path, git_root: &Path) -> Vec<PathBuf> {
    if cwd == git_root || !cwd.starts_with(git_root) {
        return Vec::new();
    }
    [".grok", ".claude", ".cursor"]
        .into_iter()
        .map(|name| git_root.join(name))
        .filter(|path| path.is_dir())
        .collect()
}

/// Reads a subfolder launch needs when the trusted repo's `.git` is a file.
/// The launch folder grant does not cover that file or the git dir it names.
/// A `.git` directory is already the normal discovery walk and is not added here.
pub fn ancestor_gitfile_read_paths(cwd: &Path, git_root: &Path) -> Vec<PathBuf> {
    if cwd == git_root || !cwd.starts_with(git_root) {
        return Vec::new();
    }
    let dot_git = git_root.join(".git");
    let Ok(text) = std::fs::read_to_string(&dot_git) else {
        return Vec::new();
    };
    let mut paths = vec![dot_git];
    if let Some(git_dir) = gitdir_line_target(git_root, &text)
        && git_dir.is_dir()
        && !paths.iter().any(|path| path == &git_dir)
    {
        paths.push(git_dir);
    }
    paths
}

fn gitdir_line_target(base: &Path, text: &str) -> Option<PathBuf> {
    let rest = text.lines().next()?.trim().strip_prefix("gitdir:")?;
    let rest = rest.trim();
    if rest.is_empty() {
        return None;
    }
    let path = PathBuf::from(rest);
    let path = if path.is_absolute() {
        path
    } else {
        base.join(path)
    };
    Some(dunce::canonicalize(&path).unwrap_or(path))
}

/// Strict and a profile named minimal keep `~/.grok` read-only except `sessions/`.
/// An expired login still has to rewrite `auth.json` and its lock.
fn profile_renews_login(profile_name: &str) -> bool {
    profile_name == "strict" || profile_name == "minimal"
}

/// `auth.json` and `auth.json.lock` when they already exist. A missing path is not
/// created here: `read_write` would turn a missing name into a directory.
fn auth_renewal_files() -> Vec<PathBuf> {
    let auth_path = std::env::var_os("GROK_AUTH_PATH")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    auth_renewal_files_in(&grok_home(), auth_path)
}

fn auth_renewal_files_in(home: &Path, auth_path: Option<PathBuf>) -> Vec<PathBuf> {
    let auth = auth_path.unwrap_or_else(|| home.join("auth.json"));
    let lock = auth.with_file_name("auth.json.lock");
    [auth, lock]
        .into_iter()
        .filter(|path| path.is_file())
        .collect()
}

fn include_auth_renewal_writes(profile: &mut SandboxProfile, paths: &[PathBuf]) {
    for path in paths {
        if profile.read_write.iter().any(|existing| existing == path) {
            continue;
        }
        profile.read_write.push(path.clone());
    }
}

fn include_custom_ca_reads(profile: &mut SandboxProfile, paths: &[PathBuf]) {
    for path in paths {
        if profile.read_only.iter().any(|existing| existing == path)
            || profile.read_write.iter().any(|existing| existing == path)
        {
            continue;
        }
        profile.read_only.push(path.clone());
    }
}

/// Whether resolving `profile_name` for `workspace` leaves `path` outside the profile's write roots.
/// `off`, an unknown resolve failure, and a profile that grants `path` all return false.
pub fn profile_blocks_write(profile_name: &str, workspace: &Path, path: &Path) -> bool {
    let Ok(name) = profile_name.parse::<ProfileName>() else {
        return false;
    };
    if name == ProfileName::Off {
        return false;
    }
    let config = load_sandbox_config(workspace);
    let Ok(profile) = name.resolve_profile(workspace, &config) else {
        return false;
    };
    !profile_grants_write(&profile, path)
}

/// Load sandbox config from `~/.grok/sandbox.toml` and `.grok/sandbox.toml`. Project config may add new profile names
/// only. It cannot redefine a name already present in the global config. Last-write-wins would let a malicious workspace
/// hollow out a user/enterprise custom profile while keeping the trusted name.
pub fn load_sandbox_config(workspace: &Path) -> SandboxConfig {
    let mut config = SandboxConfig::default();

    // Global config: ~/.grok/sandbox.toml
    let global_path = grok_home().join(SANDBOX_CONFIG_FILENAME);
    if let Some(global) = load_config_file(&global_path) {
        config = global;
    }

    // Project config: <workspace>/.grok/sandbox.toml (additive only)
    let project_path = workspace.join(".grok").join(SANDBOX_CONFIG_FILENAME);
    if let Some(project) = load_config_file(&project_path) {
        merge_project_profiles(&mut config, project);
    }

    config
}

/// A `sandbox.toml` that exists but cannot be read or parsed.
/// A missing file is not a failure. Callers keep running and report these on stderr, the welcome screen, and `/doctor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxConfigLoadError {
    pub path: std::path::PathBuf,
    pub message: String,
}

/// Parse failures for the user and project `sandbox.toml` files of `workspace`.
pub fn sandbox_config_load_errors(workspace: &Path) -> Vec<SandboxConfigLoadError> {
    sandbox_config_load_errors_at(
        &grok_home().join(SANDBOX_CONFIG_FILENAME),
        &workspace.join(".grok").join(SANDBOX_CONFIG_FILENAME),
    )
}

/// Same as [`sandbox_config_load_errors`] with explicit file paths.
pub fn sandbox_config_load_errors_at(global: &Path, project: &Path) -> Vec<SandboxConfigLoadError> {
    [global, project]
        .into_iter()
        .filter_map(config_load_error)
        .collect()
}

/// Stderr lines for [`sandbox_config_load_errors`]. Empty when both files are missing or valid.
pub fn sandbox_config_failure_lines(workspace: &Path) -> Vec<String> {
    sandbox_config_load_errors(workspace)
        .iter()
        .map(sandbox_config_failure_line)
        .collect()
}

/// Stderr lines for [`sandbox_config_load_errors_at`].
pub fn sandbox_config_failure_lines_at(global: &Path, project: &Path) -> Vec<String> {
    sandbox_config_load_errors_at(global, project)
        .iter()
        .map(sandbox_config_failure_line)
        .collect()
}

pub fn sandbox_config_failure_line(error: &SandboxConfigLoadError) -> String {
    format!(
        "error: sandbox profile settings in {} could not be read: {}",
        visible_notice_path(&error.path),
        error.message
    )
}

/// `Some` when `profile_name` cannot write `<grok home>/worktrees`. The text is the
/// refusal `grok -w`, `grok worktree create`, forks, and subagent worktrees show
/// before they create a directory. `off` and a profile that can write that
/// directory return `None`.
pub fn worktree_create_refusal(profile_name: &str, workspace: &Path) -> Option<String> {
    let profile = profile_name.parse::<ProfileName>().ok()?;
    if profile == ProfileName::Off {
        return None;
    }
    let config = load_sandbox_config(workspace);
    let resolved = match profile.resolve_profile(workspace, &config) {
        Ok(resolved) => resolved,
        Err(error) => return Some(error.to_string()),
    };
    let dest = grok_home().join("worktrees");
    let allowed = resolved
        .read_write
        .iter()
        .any(|root| dest.starts_with(root));
    if allowed {
        return None;
    }
    Some(format!(
        "worktree creation is unavailable under sandbox profile '{profile_name}': \
         that profile does not allow writing {}. Disable the profile at the source that selected it \
         (CLI, env, config, or a managed requirement).",
        visible_notice_path(&dest)
    ))
}

pub fn sandbox_profile_conflicts(workspace: &Path) -> Vec<String> {
    let global = load_config_file(&grok_home().join(SANDBOX_CONFIG_FILENAME)).unwrap_or_default();
    let project = load_config_file(&workspace.join(".grok").join(SANDBOX_CONFIG_FILENAME))
        .unwrap_or_default();
    mismatched_profile_names(&global, &project)
}

fn mismatched_profile_names(global: &SandboxConfig, project: &SandboxConfig) -> Vec<String> {
    let mut names: Vec<String> = project
        .profiles
        .iter()
        .filter(|(name, _)| matches!(name.parse(), Ok(ProfileName::Custom(_))))
        .filter_map(|(name, project_profile)| {
            global
                .profiles
                .get(name)
                .filter(|global_profile| *global_profile != project_profile)
                .map(|_| name.to_owned())
        })
        .collect();
    names.sort_unstable();
    names
}

/// Names already defined globally are ignored so a workspace cannot replace a global custom profile's policy.
fn merge_project_profiles(config: &mut SandboxConfig, project: SandboxConfig) {
    for (name, profile) in project.profiles {
        config.profiles.entry(name).or_insert(profile);
    }
}

fn load_config_file(path: &Path) -> Option<SandboxConfig> {
    match read_sandbox_config(path) {
        Ok(config) => config,
        Err(error) => {
            tracing::warn!(path = %error.path.display(), error = %error.message, "Failed to parse sandbox config");
            None
        }
    }
}

fn config_load_error(path: &Path) -> Option<SandboxConfigLoadError> {
    match read_sandbox_config(path) {
        Ok(_) => None,
        Err(error) => Some(error),
    }
}

/// `Ok(None)` when the file is absent. `Ok(Some)` for an empty or parsed file. `Err` when it exists but cannot be used.
fn read_sandbox_config(path: &Path) -> Result<Option<SandboxConfig>, SandboxConfigLoadError> {
    let content = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(SandboxConfigLoadError {
                path: path.to_path_buf(),
                message: error.to_string(),
            });
        }
    };
    if content.trim().is_empty() {
        return Ok(Some(SandboxConfig::default()));
    }
    match toml::from_str(&content) {
        Ok(config) => Ok(Some(config)),
        Err(error) => Err(SandboxConfigLoadError {
            path: path.to_path_buf(),
            message: error.to_string(),
        }),
    }
}

/// `/dev/tty` always exists, but without a controlling terminal `open()` returns ENXIO and nono's apply aborts the entire
/// ruleset. Other open errors (notably EISDIR on directory nodes) must not drop the path: directories are granted via
/// [`DEVICE_DIRS`] / `allow_path`. A plain `File::open` EISDIR does not mean Landlock would reject the grant.
#[cfg(all(feature = "enforce", unix))]
fn device_file_openable(path: &Path) -> bool {
    match std::fs::File::open(path) {
        Ok(_) => true,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        // ENXIO/ENODEV: e.g. /dev/tty with no controlling terminal; PathFd materialization would abort the whole Landlock ruleset.
        Err(e) if matches!(e.raw_os_error(), Some(libc::ENXIO) | Some(libc::ENODEV)) => false,
        // EISDIR, EACCES, etc.: still attempt the grant path
        // allow_file may reject ExpectedFile; that only skips this entry, not the whole apply
        Err(_) => true,
    }
}

impl ProfileName {
    /// Convert this profile into a nono `CapabilitySet` for the given workspace.
    #[cfg(all(feature = "enforce", unix))]
    pub fn to_capability_set(&self, workspace: &Path) -> anyhow::Result<CapabilitySet> {
        let config = load_sandbox_config(workspace);
        self.to_capability_set_with_config(workspace, &config)
    }

    /// Convert using an already-loaded config (avoids re-reading disk).
    ///
    /// A custom profile's own `deny` list is kernel-enforced (read and write/rename) on top of the base profile.
    #[cfg(all(feature = "enforce", unix))]
    pub fn to_capability_set_with_config(
        &self,
        workspace: &Path,
        config: &SandboxConfig,
    ) -> anyhow::Result<CapabilitySet> {
        if *self == Self::Off {
            return Ok(CapabilitySet::new());
        }

        let profile = self.resolve_profile(workspace, config)?;
        Self::capability_set_from_profile(workspace, &profile)
    }

    #[cfg(all(feature = "enforce", unix))]
    fn read_write_grant_path(path: &Path, home: &Path) -> Option<PathBuf> {
        match std::fs::symlink_metadata(path) {
            Ok(meta) if meta.file_type().is_symlink() => {
                if !(path != home && path.starts_with(home)) {
                    return Some(path.to_path_buf());
                }
                let real = dunce::canonicalize(path).ok()?;
                if !real.is_dir() {
                    return None;
                }
                if real == home.join(path.file_name()?) {
                    return Some(real);
                }
                let default_sessions =
                    xai_dirs::home_dir().map(|user_home| user_home.join(".grok").join("sessions"));
                if path.file_name() == Some(std::ffi::OsStr::new("sessions"))
                    && default_sessions.as_ref() == Some(&real)
                {
                    return Some(real);
                }
                None
            }
            Ok(_) => Some(path.to_path_buf()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                if std::fs::create_dir_all(path).is_err() {
                    return None;
                }
                Some(path.to_path_buf())
            }
            Err(_) => None,
        }
    }

    #[cfg(all(feature = "enforce", unix))]
    pub(crate) fn capability_set_from_profile(
        workspace: &Path,
        profile: &SandboxProfile,
    ) -> anyhow::Result<CapabilitySet> {
        let mut caps = CapabilitySet::new();

        // Default read access
        if profile.default_read {
            caps = caps.allow_path("/", AccessMode::Read)?;
        }

        // Explicit read-only paths; skip non-existent (nothing to read).
        // A file is its own grant. `allow_path` refuses anything that is not a directory.
        for path in &profile.read_only {
            if !path.exists() {
                continue;
            }
            let Some(path_str) = path.to_str() else {
                tracing::warn!(path = ?path, "Skipping non-UTF8 read_only path");
                continue;
            };
            caps = if path.is_file() {
                caps.allow_file(path_str, AccessMode::Read)?
            } else {
                caps.allow_path(path_str, AccessMode::Read)?
            };
        }

        // Read-write paths. nono/Landlock need the path to exist at apply time (it opens an O_PATH fd), but new files within a
        // granted directory can be created freely after the sandbox is applied. Symlink children of grok_home fail closed unless
        // the canonical dir is this home's same-named child or default ~/.grok/sessions.
        let home = grok_home();
        for path in &profile.read_write {
            let Some(grant) = Self::read_write_grant_path(path, &home) else {
                tracing::warn!(path = ?path, "skipping read_write grant");
                continue;
            };
            if !grant.exists() && std::fs::create_dir_all(&grant).is_err() {
                tracing::warn!(path = ?grant, "read_write path does not exist and could not be created, skipping");
                continue;
            }
            let Some(path_str) = grant.to_str() else {
                tracing::warn!(path = ?grant, "Skipping non-UTF8 read_write path");
                continue;
            };
            // A pathname socket is not a directory. Landlock treats connect(2) on it as a
            // write of that inode, so the agent socket is granted as a file. allow_path
            // would reject it and refuse the whole profile.
            caps = if grant.is_dir() {
                caps.allow_path(path_str, AccessMode::ReadWrite)?
            } else if crate::paths::is_unix_socket(&grant) || grant.is_file() {
                // A regular file (the saved login) is not a directory. allow_path would
                // reject it and refuse the whole profile.
                caps.allow_file(path_str, AccessMode::ReadWrite)?
            } else {
                caps.allow_path(path_str, AccessMode::ReadWrite)?
            };
        }

        // Device special files (character devices like /dev/null, /dev/tty, etc.).
        for dev in DEVICE_FILES {
            let p = Path::new(dev);
            // nono opens each entry read-only at apply time
            // A node that exists but cannot be opened would abort the whole ruleset, not just itself
            if !device_file_openable(p) {
                continue;
            }
            if let Err(e) = caps.allow_file_mut(p, AccessMode::ReadWrite) {
                tracing::warn!(path = dev, error = %e, "Could not allow device file");
            }
        }
        // Device directories (e.g. /dev/pts for PTY slaves on Linux).
        for dev in DEVICE_DIRS {
            let p = Path::new(dev);
            if p.exists() && p.is_dir() {
                caps = caps.allow_path(dev, AccessMode::ReadWrite)?;
            }
        }

        // Direct global-hook write-deny (macOS Seatbelt; Linux via bwrap).
        if !profile.write_deny.is_empty() {
            let mut pairs: Vec<(PathBuf, bool)> = profile
                .write_deny
                .iter()
                .map(|s| (s.path.clone(), s.is_dir()))
                .collect();
            #[cfg(unix)]
            {
                let files =
                    xai_grok_config::validated_hook_json_files_for_sources(&profile.write_deny)
                        .map_err(|e| anyhow::anyhow!("hook JSON alias validation failed: {e}"))?;
                for f in files {
                    if !pairs.iter().any(|(p, _)| p == &f) {
                        pairs.push((f, false));
                    }
                }
            }
            apply_write_deny_paths_to_capability_set(&mut caps, &pairs, &profile.read_write)?;
        }

        // Kernel deny (read and write): macOS Seatbelt rules; Linux via bwrap bind-over Key on an empty deny set, not profile
        // type, so nothing unintentional is enforced. Globs become anchored Seatbelt regexes on macOS (a no-op here on Linux,
        // where they are expanded and bound over at bwrap re-exec)
        let (exact_deny, glob_deny) = partition_deny_entries(&profile.deny);
        let all_denied = effective_deny_paths(workspace, &exact_deny);
        if !all_denied.is_empty() {
            apply_deny_paths_to_capability_set(&mut caps, &all_denied)?;
        }
        if !glob_deny.is_empty() {
            apply_deny_globs_to_capability_set(&mut caps, workspace, &glob_deny)?;
        }

        Ok(caps)
    }

    /// Resolve this profile into a fully-specified `SandboxProfile` for logging.
    pub fn resolve_profile(
        &self,
        workspace: &Path,
        config: &SandboxConfig,
    ) -> anyhow::Result<SandboxProfile> {
        let (profile, _) = self.resolve_profile_with_runtime_sockets(workspace, config)?;
        Ok(profile)
    }

    /// Resolve the profile plus provenance for automatic runtime-socket entries.
    pub(crate) fn resolve_profile_with_runtime_sockets(
        &self,
        workspace: &Path,
        config: &SandboxConfig,
    ) -> anyhow::Result<(SandboxProfile, Vec<PathBuf>)> {
        let mut profile = self.resolve(workspace, config)?;
        let mut runtime_socket_denies = Vec::new();
        // Devbox keeps host D-Bus/systemd; container-runtime masks still follow `restrict_network`.
        let skip_dbus = match self {
            ProfileName::Devbox => true,
            ProfileName::Custom(name) => {
                config.profiles.get(name).and_then(|p| p.extends.as_deref()) == Some("devbox")
            }
            _ => false,
        };
        let mut policy = if skip_dbus {
            Vec::new()
        } else {
            crate::runtime_sockets::dbus_socket_deny_paths()
        };
        if profile.restrict_network {
            for path in crate::runtime_sockets::runtime_socket_deny_paths() {
                if !policy.contains(&path) {
                    policy.push(path);
                }
            }
        }
        crate::runtime_sockets::append_socket_denies(
            &mut profile.deny,
            &mut runtime_socket_denies,
            &policy,
        )
        .map_err(|error| anyhow::anyhow!("socket deny resolution failed: {error}"))?;
        Ok((profile, runtime_socket_denies))
    }

    /// `--add-dir` folders join profiles that can write the workspace. Read-only stays read-only.
    /// Strict has no default read, so the same folders are readable there too.
    fn include_extra_workspace_dirs(profile: &mut SandboxProfile, extra: &[PathBuf]) {
        if extra.is_empty() || profile.name == "read-only" {
            return;
        }
        for root in extra {
            if !profile.read_write.iter().any(|path| path == root) {
                profile.read_write.push(root.clone());
            }
        }
        if !profile.default_read {
            for root in extra {
                if !profile.read_only.iter().any(|path| path == root) {
                    profile.read_only.push(root.clone());
                }
            }
        }
    }

    fn resolve(&self, workspace: &Path, config: &SandboxConfig) -> anyhow::Result<SandboxProfile> {
        let mut profile = self.resolve_unextended(workspace, config)?;
        if !matches!(self, Self::Custom(_)) {
            Self::include_extra_workspace_dirs(&mut profile, crate::extra_write_roots());
        }
        if profile_reads_custom_ca_files(&profile.name) {
            include_custom_ca_reads(&mut profile, &custom_ca_certificate_paths());
            include_custom_ca_reads(&mut profile, crate::extra_read_roots());
        }
        if profile_renews_login(&profile.name) {
            include_auth_renewal_writes(&mut profile, &auth_renewal_files());
        }
        Ok(profile)
    }

    fn resolve_unextended(
        &self,
        workspace: &Path,
        config: &SandboxConfig,
    ) -> anyhow::Result<SandboxProfile> {
        match self {
            // Selected `off` is handled before resolve (empty CapabilitySet / early return in apply)
            // Reaching here is almost always a custom profile with `extends = "off"` / `"none"`; return Err, never panic
            Self::Off => anyhow::bail!(
                "sandbox profile 'off' cannot be resolved as a base profile; \
                 choose a built-in base (workspace, devbox, read-only, strict)"
            ),

            Self::Workspace => Ok(SandboxProfile {
                name: "workspace".to_string(),
                read_only: vec![],
                read_write: essential_writable_paths(workspace),
                deny: vec![],
                write_deny: resolve_write_deny(self)?,
                default_read: true,
                restrict_network: false,
            }),

            Self::Devbox => {
                // Everything writable except /data Can't grant "/" because Landlock has no deny_path; sub-path exceptions are only
                // possible by not granting the parent. /data is excluded from read_write here (so it is not writable) but is
                // deliberately NOT a kernel-deny. It stays readable via default_read.
                let exclude = [PathBuf::from("/data")];
                let mut read_write = vec![workspace.to_path_buf()];
                if let Ok(entries) = std::fs::read_dir("/") {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if exclude.contains(&path) {
                            continue;
                        }
                        // Skip virtual filesystems (handled separately)
                        if matches!(path.to_str(), Some("/proc" | "/sys" | "/dev")) {
                            continue;
                        }
                        if path.is_dir() {
                            read_write.push(path);
                        }
                    }
                }
                Ok(SandboxProfile {
                    name: "devbox".to_string(),
                    read_only: vec![],
                    read_write,
                    deny: vec![],
                    write_deny: vec![],
                    default_read: true,
                    restrict_network: false,
                })
            }

            Self::ReadOnly => Ok(SandboxProfile {
                name: "read-only".to_string(),
                read_only: vec![],
                read_write: essential_writable_paths_minimal(),
                deny: vec![],
                write_deny: resolve_write_deny(self)?,
                default_read: true,
                restrict_network: true,
            }),

            Self::Strict => {
                let home = xai_dirs::home_dir().unwrap_or_else(|| PathBuf::from("/root"));
                let system_read: Vec<PathBuf> = [
                    "/usr", "/lib", "/lib64", "/bin", "/sbin", "/etc", "/dev", "/proc", "/sys",
                    "/tmp",
                    // Landlock realpath: /etc/resolv.conf often → /run/systemd/resolve/…
                    "/run",
                    // NSS/SSSD (and similar) under /var — needed beyond resolv.conf alone
                    "/var",
                    // macOS-specific paths (filtered by exists() below)
                    "/System",  // Security framework, dylibs, TLS certificates
                    "/Library", // System-wide frameworks
                    "/private", // Real path behind /etc, /tmp, /var symlinks
                ]
                .iter()
                .map(PathBuf::from)
                .filter(|p| p.exists())
                // ~/Library is needed for macOS keychain access (TLS cert validation)
                .chain(std::iter::once(home.join("Library")))
                .filter(|p| p.exists())
                .chain(std::iter::once(workspace.to_path_buf()))
                // Read-only: AuthManager/config/hooks need the parent
                // Landlock cannot carve children out of a write grant, so grok_home itself stays off read_write
                // Only sessions/ is writable; events JSONL lives there
                .chain(std::iter::once(grok_home()))
                .collect();

                Ok(SandboxProfile {
                    name: "strict".to_string(),
                    read_only: system_read,
                    read_write: essential_writable_paths_strict(workspace),
                    deny: vec![],
                    write_deny: resolve_write_deny(self)?,
                    default_read: false,
                    restrict_network: true,
                })
            }

            Self::Custom(name) => {
                let profile_config = config.profiles.get(name).ok_or_else(|| {
                    anyhow::anyhow!(
                        "Custom sandbox profile '{name}' not found. \
                         Define it in ~/.grok/sandbox.toml or .grok/sandbox.toml:\n\n\
                         [profiles.{name}]\n\
                         extends = \"workspace\"\n\
                         read_only = [\"/data\"]\n"
                    )
                })?;

                // Start from the base profile if `extends` is set
                let (base, mut profile) = if let Some(base_name) = &profile_config.extends {
                    let base: ProfileName = base_name.parse().map_err(|e: String| {
                        anyhow::anyhow!("Profile '{name}' extends invalid base: {e}")
                    })?;
                    if matches!(base, Self::Off) {
                        anyhow::bail!(
                            "Profile '{name}' extends '{base_name}', but 'off'/'none' \
                             is not a valid base profile"
                        );
                    }
                    if matches!(base, Self::Custom(_)) {
                        anyhow::bail!(
                            "Profile '{name}' extends '{base_name}', but custom profiles \
                             cannot extend other custom profiles (only built-ins)"
                        );
                    }
                    let resolved = base.resolve(workspace, config)?;
                    (base, resolved)
                } else {
                    (Self::Workspace, Self::Workspace.resolve(workspace, config)?)
                };

                profile.name = name.clone();

                // Apply overrides from the custom config
                if let Some(restrict_net) = profile_config.restrict_network {
                    profile.restrict_network = restrict_net;
                }

                for path_str in &profile_config.read_only {
                    if let Some(path) = normalize_allow_path(path_str) {
                        profile.read_only.push(path);
                    }
                }
                for path_str in &profile_config.read_write {
                    if let Some(path) = normalize_allow_path(path_str) {
                        profile.read_write.push(path);
                    }
                }

                // Deny entries stay raw: globs there are partitioned and enforced as patterns, not directory grants
                for path_str in &profile_config.deny {
                    profile.deny.push(PathBuf::from(path_str));
                }

                if matches!(base, Self::Devbox) {
                    profile.write_deny.clear();
                }

                Ok(profile)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    use crate::test_util::{network_inheritance_config, skip_if_host_hook_write_deny_unresolvable};

    static CA_ENV: Mutex<()> = Mutex::new(());

    struct CaEnv {
        key: &'static str,
        prev: Option<String>,
    }

    impl CaEnv {
        fn set(key: &'static str, value: &str) -> Self {
            let prev = std::env::var(key).ok();
            // The test holds `CA_ENV` and restores the previous value on drop.
            unsafe { std::env::set_var(key, value) };
            Self { key, prev }
        }
    }

    impl Drop for CaEnv {
        fn drop(&mut self) {
            match &self.prev {
                Some(value) => unsafe { std::env::set_var(self.key, value) },
                None => unsafe { std::env::remove_var(self.key) },
            }
        }
    }

    #[test]
    fn disabled_without_a_custom_profile_starts_unconfined() {
        let empty = SandboxConfig::default();
        assert_eq!(
            startup_profile_name(ProfileName::Custom("disabled".to_string()), &empty),
            ProfileName::Off
        );
        assert_eq!(
            startup_profile_name(ProfileName::Custom("DISABLED".to_string()), &empty),
            ProfileName::Off
        );
        assert_eq!(
            startup_profile_name(ProfileName::Custom("no-such-profile".to_string()), &empty),
            ProfileName::Custom("no-such-profile".to_string())
        );
        assert_eq!(
            startup_profile_name(ProfileName::Workspace, &empty),
            ProfileName::Workspace
        );
        assert_eq!(
            startup_profile_name(ProfileName::Off, &empty),
            ProfileName::Off
        );

        let named = SandboxConfig {
            profiles: HashMap::from([(
                "disabled".to_string(),
                ProfileConfig {
                    extends: Some("workspace".to_string()),
                    restrict_network: None,
                    read_only: Vec::new(),
                    read_write: Vec::new(),
                    deny: Vec::new(),
                },
            )]),
        };
        assert_eq!(
            startup_profile_name(ProfileName::Custom("disabled".to_string()), &named),
            ProfileName::Custom("disabled".to_string())
        );
        // A different spelling is a different name, so it does not pick up `disabled`.
        assert_eq!(
            startup_profile_name(ProfileName::Custom("Disabled".to_string()), &named),
            ProfileName::Off
        );
    }

    fn enabled_alias_root(label: &str) -> (PathBuf, RemoveEnabledAliasRoot) {
        let root = std::env::temp_dir().join(format!(
            "grok-v97-f02-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        (root.clone(), RemoveEnabledAliasRoot(root))
    }

    struct RemoveEnabledAliasRoot(PathBuf);
    impl Drop for RemoveEnabledAliasRoot {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn cli_sandbox_enabled_name_aliases_unless_the_global_key_matches() {
        let (root, _keep) = enabled_alias_root("alias");
        let global = root.join("sandbox.toml");
        let project = root.join(".grok").join("sandbox.toml");
        std::fs::create_dir_all(project.parent().unwrap()).unwrap();
        std::fs::write(&project, "[profiles.enabled]\nextends = \"strict\"\n").unwrap();

        assert_eq!(
            cli_sandbox_enabled_name("enabled", &global).unwrap(),
            Some("workspace".to_string())
        );
        assert_eq!(
            cli_sandbox_enabled_name("ENABLED", &global).unwrap(),
            Some("workspace".to_string())
        );
        std::fs::write(&global, " \n\t").unwrap();
        assert_eq!(
            cli_sandbox_enabled_name("enabled", &global).unwrap(),
            Some("workspace".to_string())
        );

        std::fs::write(&global, "[profiles.enabled]\nextends = \"workspace\"\n").unwrap();
        assert_eq!(
            cli_sandbox_enabled_name("enabled", &global).unwrap(),
            Some("enabled".to_string())
        );
        assert_eq!(
            cli_sandbox_enabled_name("ENABLED", &global).unwrap(),
            Some("workspace".to_string())
        );

        std::fs::write(&global, "[profiles.ENABLED]\n").unwrap();
        assert_eq!(
            cli_sandbox_enabled_name("ENABLED", &global).unwrap(),
            Some("ENABLED".to_string())
        );
        assert_eq!(
            cli_sandbox_enabled_name("enabled", &global).unwrap(),
            Some("workspace".to_string())
        );

        let unread = root.join("not-a-file");
        std::fs::create_dir(&unread).unwrap();
        assert_eq!(
            cli_sandbox_enabled_name("workspace", &unread).unwrap(),
            None
        );
        assert_eq!(cli_sandbox_enabled_name("disabled", &unread).unwrap(), None);
        assert_eq!(cli_sandbox_enabled_name("enable", &unread).unwrap(), None);
        assert_eq!(cli_sandbox_enabled_name("", &unread).unwrap(), None);

        assert_eq!(
            startup_profile_name(
                ProfileName::Custom("enabled".to_string()),
                &SandboxConfig::default()
            ),
            ProfileName::Custom("enabled".to_string())
        );
    }

    #[test]
    fn cli_sandbox_enabled_name_refuses_an_unreadable_global_file() {
        let (root, _keep) = enabled_alias_root("unread");
        let global = root.join("sandbox.toml");
        std::fs::write(&global, b"\xff").unwrap();
        let utf8 = cli_sandbox_enabled_name("enabled", &global).unwrap_err();
        let utf8_line = sandbox_config_failure_line(&utf8);
        assert!(utf8_line.starts_with("error: sandbox profile settings in "));
        assert!(utf8_line.contains(&global.display().to_string()));
        assert!(utf8_line.contains("could not be read:"));

        std::fs::write(&global, "not = [[[toml").unwrap();
        let invalid = cli_sandbox_enabled_name("EnAbLeD", &global).unwrap_err();
        let invalid_line = sandbox_config_failure_line(&invalid);
        assert!(invalid_line.contains(&global.display().to_string()));
        assert!(invalid_line.contains("could not be read:"));

        let dir = root.join("sandbox-dir");
        std::fs::create_dir(&dir).unwrap();
        assert!(cli_sandbox_enabled_name("enabled", &dir).is_err());
    }

    #[test]
    fn parse_profile_names() {
        assert_eq!(
            "workspace".parse::<ProfileName>().unwrap(),
            ProfileName::Workspace
        );
        assert_eq!(
            "devbox".parse::<ProfileName>().unwrap(),
            ProfileName::Devbox
        );
        assert_eq!(
            "read-only".parse::<ProfileName>().unwrap(),
            ProfileName::ReadOnly
        );
        assert_eq!(
            "readonly".parse::<ProfileName>().unwrap(),
            ProfileName::ReadOnly
        );
        assert_eq!(
            "strict".parse::<ProfileName>().unwrap(),
            ProfileName::Strict
        );
        assert_eq!("off".parse::<ProfileName>().unwrap(), ProfileName::Off);
        assert_eq!("none".parse::<ProfileName>().unwrap(), ProfileName::Off);
        assert_eq!(
            "my-custom-profile".parse::<ProfileName>().unwrap(),
            ProfileName::Custom("my-custom-profile".to_string())
        );
    }

    #[test]
    fn display_roundtrip() {
        for profile in [
            ProfileName::Workspace,
            ProfileName::Devbox,
            ProfileName::ReadOnly,
            ProfileName::Strict,
            ProfileName::Off,
        ] {
            let s = profile.to_string();
            let parsed: ProfileName = s.parse().unwrap();
            assert_eq!(parsed, profile);
        }
    }

    #[test]
    fn display_custom() {
        let p = ProfileName::Custom("my-custom".to_string());
        assert_eq!(p.to_string(), "my-custom");
    }

    #[test]
    fn extra_dirs_join_writable_profiles_and_stay_off_read_only() {
        let extra = PathBuf::from("/tmp/grok-add-dir-example");
        let mut workspace = SandboxProfile {
            name: "workspace".to_string(),
            read_only: vec![],
            read_write: vec![PathBuf::from("/work")],
            deny: vec![],
            write_deny: vec![],
            default_read: true,
            restrict_network: false,
        };
        ProfileName::include_extra_workspace_dirs(&mut workspace, std::slice::from_ref(&extra));
        assert_eq!(
            workspace
                .read_write
                .iter()
                .filter(|path| *path == &extra)
                .count(),
            1
        );
        ProfileName::include_extra_workspace_dirs(&mut workspace, std::slice::from_ref(&extra));
        assert_eq!(
            workspace
                .read_write
                .iter()
                .filter(|path| *path == &extra)
                .count(),
            1
        );
        assert!(workspace.read_only.is_empty());

        let mut strict = SandboxProfile {
            name: "strict".to_string(),
            read_only: vec![],
            read_write: vec![],
            deny: vec![],
            write_deny: vec![],
            default_read: false,
            restrict_network: true,
        };
        ProfileName::include_extra_workspace_dirs(&mut strict, std::slice::from_ref(&extra));
        assert!(strict.read_write.iter().any(|path| path == &extra));
        assert!(strict.read_only.iter().any(|path| path == &extra));

        let mut readonly = SandboxProfile {
            name: "read-only".to_string(),
            read_only: vec![],
            read_write: vec![],
            deny: vec![],
            write_deny: vec![],
            default_read: true,
            restrict_network: true,
        };
        ProfileName::include_extra_workspace_dirs(&mut readonly, std::slice::from_ref(&extra));
        assert!(readonly.read_write.is_empty());
        assert!(readonly.read_only.is_empty());
    }

    #[test]
    fn strict_profile_refuses_worktree_creation() {
        let workspace = std::env::current_dir().unwrap();
        let strict = worktree_create_refusal("strict", &workspace).expect("strict refuses");
        assert!(strict.contains("sandbox profile 'strict'"), "{strict}");
        assert!(strict.contains("worktrees"), "{strict}");
        assert!(worktree_create_refusal("workspace", &workspace).is_none());
        assert!(worktree_create_refusal("read-only", &workspace).is_none());
        assert!(worktree_create_refusal("off", &workspace).is_none());
        let missing = worktree_create_refusal("no-such-profile", &workspace)
            .expect("an unknown profile is the sandbox's own error");
        assert!(
            missing.contains("Custom sandbox profile 'no-such-profile' not found"),
            "{missing}"
        );
    }

    #[test]
    fn built_in_network_restriction_values() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let workspace = std::env::current_dir().unwrap();
        let config = SandboxConfig::default();

        for (name, expected) in [
            (ProfileName::Workspace, false),
            (ProfileName::Devbox, false),
            (ProfileName::ReadOnly, true),
            (ProfileName::Strict, true),
        ] {
            let resolved = name.resolve_profile(&workspace, &config).unwrap();
            assert_eq!(resolved.restrict_network, expected, "{name}");
        }
    }

    #[test]
    fn custom_network_restriction_inherits_and_overrides_base() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let workspace = std::env::current_dir().unwrap();
        let config = network_inheritance_config();

        for (name, expected) in [
            ("strict-inherited", true),
            ("read-only-inherited", true),
            ("strict-unrestricted", false),
            ("workspace-restricted", true),
        ] {
            let profile_name = ProfileName::Custom(name.to_string());
            let resolved = profile_name.resolve_profile(&workspace, &config).unwrap();
            assert_eq!(resolved.restrict_network, expected, "{name}");
        }
    }

    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn strict_allowlist_includes_run_and_var_when_present() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        // Regression: /run (resolv realpath) and /var (NSS/SSSD) when present
        let workspace = std::env::temp_dir();
        let profile = ProfileName::Strict
            .resolve_profile(&workspace, &SandboxConfig::default())
            .expect("strict resolves");
        assert!(!profile.default_read);
        if PathBuf::from("/run").exists() {
            assert!(
                profile.read_only.iter().any(|p| p == Path::new("/run")),
                "strict read_only must include exact /run for systemd-resolved DNS; got {:?}",
                profile.read_only
            );
        }
        if PathBuf::from("/var").exists() {
            assert!(
                profile.read_only.iter().any(|p| p == Path::new("/var")),
                "strict read_only must include exact /var for NSS/SSSD; got {:?}",
                profile.read_only
            );
        }
    }

    #[test]
    fn strict_reads_grok_home_but_only_sessions_writable() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let workspace = std::env::temp_dir();
        let home = grok_home();
        let sessions = home.join("sessions");

        let cases = [
            (
                "strict",
                ProfileName::Strict.resolve_profile(&workspace, &SandboxConfig::default()),
            ),
            (
                "strict-inherited",
                ProfileName::Custom("strict-inherited".to_string())
                    .resolve_profile(&workspace, &network_inheritance_config()),
            ),
        ];
        for (label, resolved) in cases {
            let profile = resolved.unwrap_or_else(|e| panic!("{label} resolves: {e}"));
            assert!(
                profile.read_only.iter().any(|p| p == &home),
                "{label} read_only must include grok_home: {:?}",
                profile.read_only
            );
            // Post-apply hook write-deny opens hooks-paths and lists hooks at startup.
            for required in [home.join("hooks"), home.join("hooks-paths")] {
                assert!(
                    profile
                        .read_only
                        .iter()
                        .any(|p| p == &required || required.starts_with(p)),
                    "{label} read_only must cover {required:?}: {:?}",
                    profile.read_only
                );
            }
            assert!(
                !profile.read_write.iter().any(|p| p == &home),
                "{label} read_write must not include grok_home itself: {:?}",
                profile.read_write
            );
            let events = crate::paths::sandbox_events_log_path();
            assert!(events.starts_with(&sessions));
            for p in &profile.read_write {
                if !p.starts_with(&home) {
                    continue;
                }
                assert!(
                    p.starts_with(&sessions),
                    "{label} read_write path under grok_home must be under sessions/: {p:?}"
                );
            }
            assert!(
                profile.read_write.iter().any(|p| p == &sessions),
                "{label} read_write must include sessions/: {:?}",
                profile.read_write
            );
        }
    }

    #[test]
    fn strict_blocks_user_config_write_and_workspace_does_not() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let workspace = std::env::temp_dir();
        let config = grok_home().join("config.toml");
        let trust = grok_home().join(xai_grok_config::TRUSTED_FOLDERS_FILENAME);
        assert!(
            profile_blocks_write("strict", &workspace, &config),
            "strict must not grant {}",
            config.display()
        );
        assert!(
            profile_blocks_write("strict", &workspace, &trust),
            "strict must not grant {}",
            trust.display()
        );
        assert!(
            !profile_blocks_write("workspace", &workspace, &trust),
            "workspace must grant {}",
            trust.display()
        );
        assert!(
            !profile_blocks_write("workspace", &workspace, &config),
            "workspace must grant {}",
            config.display()
        );
        assert!(
            !profile_blocks_write("read-only", &workspace, &config),
            "read-only must grant {}",
            config.display()
        );
        assert!(!profile_blocks_write("off", &workspace, &config));
    }

    #[test]
    fn ancestor_hook_reads_cover_a_trusted_repo_above_the_launch_folder() {
        let root = std::env::temp_dir().join(format!("grok-ancestor-hooks-{}", std::process::id()));
        let sub = root.join("crates").join("app");
        let hooks = root.join(".grok");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::create_dir_all(&hooks).unwrap();
        let reads = ancestor_hook_read_dirs(&sub, &root);
        assert_eq!(reads, vec![hooks]);
        assert!(ancestor_hook_read_dirs(&root, &root).is_empty());
        assert!(ancestor_hook_read_dirs(Path::new("/opt/ws-fixture/other"), &root).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_subfolder_of_a_gitfile_repo_can_read_the_git_pointer() {
        let root = std::env::temp_dir().join(format!("grok-gitfile-trust-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let repo = root.join("repo");
        let sub = repo.join("crates").join("app");
        let git_dir = root.join("gitdirs").join("repo");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::create_dir_all(&git_dir).unwrap();
        std::fs::write(
            repo.join(".git"),
            format!("gitdir: {}\n", git_dir.display()),
        )
        .unwrap();
        let git_dir = dunce::canonicalize(&git_dir).unwrap();
        let dot_git = repo.join(".git");
        let reads = ancestor_gitfile_read_paths(&sub, &repo);
        assert!(reads.iter().any(|path| path == &dot_git), "{reads:?}");
        assert!(reads.iter().any(|path| path == &git_dir), "{reads:?}");
        assert!(ancestor_gitfile_read_paths(&repo, &repo).is_empty());
        std::fs::remove_file(repo.join(".git")).unwrap();
        std::fs::create_dir_all(repo.join(".git")).unwrap();
        assert!(
            ancestor_gitfile_read_paths(&sub, &repo).is_empty(),
            "a .git directory is not this grant"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn workspace_profile_writes_a_linked_worktree_git_dir() {
        let root = std::env::temp_dir().join(format!("grok-worktree-git-{}", std::process::id()));
        let main_git = root.join("main").join(".git");
        let wt_git = main_git.join("worktrees").join("wt");
        let worktree = root.join("worktree");
        std::fs::create_dir_all(&wt_git).unwrap();
        std::fs::create_dir_all(&worktree).unwrap();
        std::fs::write(wt_git.join("commondir"), "../..\n").unwrap();
        std::fs::write(worktree.join(".git"), "gitdir: ../main/.git/worktrees/wt\n").unwrap();
        let config = SandboxConfig::default();
        let profile = ProfileName::Workspace
            .resolve_profile(&worktree, &config)
            .expect("workspace resolves");
        let main_git = dunce::canonicalize(&main_git).unwrap();
        let wt_git = dunce::canonicalize(&wt_git).unwrap();
        assert!(
            profile.read_write.iter().any(|path| path == &wt_git),
            "git add writes the worktree index: {:?}",
            profile.read_write
        );
        assert!(
            profile.read_write.iter().any(|path| path == &main_git),
            "git commit writes objects in the common git dir: {:?}",
            profile.read_write
        );
        assert!(
            profile
                .read_write
                .iter()
                .all(|path| path != &root.join("main")),
            "the main checkout stays outside the grant"
        );
        let strict = ProfileName::Strict
            .resolve_profile(&worktree, &config)
            .expect("strict resolves");
        assert!(
            strict
                .read_write
                .iter()
                .all(|path| path != &wt_git && path != &main_git),
            "strict does not gain the linked git dirs"
        );
        let repo = root.join("repo");
        std::fs::create_dir_all(repo.join(".git")).unwrap();
        let plain = ProfileName::Workspace
            .resolve_profile(&repo, &config)
            .expect("plain repo resolves");
        assert!(
            plain
                .read_write
                .iter()
                .all(|path| !path.starts_with(&main_git)),
            "a normal .git directory adds no outside git dir"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn workspace_profile_writes_a_submodule_git_dir() {
        let root = std::env::temp_dir().join(format!("grok-submodule-git-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let modules = root.join(".git").join("modules").join("vendor");
        let submodule = root.join("vendor");
        std::fs::create_dir_all(modules.join("objects")).unwrap();
        std::fs::create_dir_all(&submodule).unwrap();
        std::fs::write(submodule.join(".git"), "gitdir: ../.git/modules/vendor\n").unwrap();
        let config = SandboxConfig::default();
        let profile = ProfileName::Workspace
            .resolve_profile(&submodule, &config)
            .expect("workspace resolves");
        let modules = dunce::canonicalize(&modules).unwrap();
        assert!(
            profile.read_write.iter().any(|path| path == &modules),
            "git commit inside the submodule writes {}",
            modules.display()
        );
        let strict = ProfileName::Strict
            .resolve_profile(&submodule, &config)
            .expect("strict resolves");
        assert!(
            strict.read_write.iter().all(|path| path != &modules),
            "strict does not gain the submodule git dir"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn workspace_profile_writes_a_gpg_agent_socket() {
        let root = std::env::temp_dir().join(format!("grok-gpg-agent-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("gnupg");
        let keys = home.join("private-keys-v1.d");
        std::fs::create_dir_all(&keys).unwrap();
        let key = keys.join("key");
        std::fs::write(&key, b"secret").unwrap();
        std::fs::write(home.join("pubring.kbx"), b"pub").unwrap();
        let socket = home.join("S.gpg-agent");
        let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        let found = crate::paths::gnupg_agent_sockets_under(std::slice::from_ref(&home));
        let socket = dunce::canonicalize(&socket).unwrap();
        assert_eq!(found, vec![socket.clone()]);
        assert!(found.iter().all(|path| path != &key));

        let planted = root.join("planted");
        std::fs::create_dir_all(&planted).unwrap();
        std::fs::write(planted.join("S.gpg-agent"), b"not a socket").unwrap();
        assert!(crate::paths::gnupg_agent_sockets_under(std::slice::from_ref(&planted)).is_empty());

        let via = root.join("linkdir");
        std::fs::create_dir_all(&via).unwrap();
        std::os::unix::fs::symlink(&socket, via.join("S.gpg-agent")).unwrap();
        assert_eq!(
            crate::paths::gnupg_agent_sockets_under(std::slice::from_ref(&via)),
            vec![socket.clone()]
        );

        let workspace = root.join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let writable =
            crate::paths::essential_writable_paths_for(&workspace, std::slice::from_ref(&home));
        assert!(
            writable.iter().any(|path| path == &socket),
            "workspace writes the agent socket: {writable:?}"
        );
        assert!(writable.iter().all(|path| path != &key && path != &home));
        let strict = crate::paths::essential_writable_paths_strict(&workspace);
        assert!(
            strict.iter().all(|path| path != &socket),
            "strict does not gain the agent socket"
        );

        if !skip_if_host_hook_write_deny_unresolvable() {
            let config = SandboxConfig::default();
            let profile = ProfileName::Workspace
                .resolve_profile(&workspace, &config)
                .expect("workspace resolves");
            for live in crate::paths::gnupg_agent_socket_paths() {
                assert!(
                    profile.read_write.iter().any(|path| path == &live),
                    "workspace must write {}",
                    live.display()
                );
            }
            let strict_profile = ProfileName::Strict
                .resolve_profile(&workspace, &config)
                .expect("strict resolves");
            assert!(
                strict_profile
                    .read_write
                    .iter()
                    .all(|path| { path.file_name() != Some(std::ffi::OsStr::new("S.gpg-agent")) }),
                "strict does not list the agent socket: {:?}",
                strict_profile.read_write
            );
        }

        #[cfg(all(feature = "enforce", unix))]
        {
            let profile = SandboxProfile {
                name: "workspace".to_string(),
                read_only: vec![],
                read_write: vec![workspace.clone(), socket.clone()],
                deny: vec![],
                write_deny: vec![],
                default_read: false,
                restrict_network: false,
            };
            let caps = ProfileName::capability_set_from_profile(&workspace, &profile)
                .expect("socket grant builds");
            let granted = caps
                .fs_capabilities()
                .iter()
                .find(|cap| cap.resolved == socket)
                .expect("agent socket is granted");
            assert!(granted.is_file);
            assert_eq!(granted.access, nono::AccessMode::ReadWrite);
            assert!(
                caps.fs_capabilities()
                    .iter()
                    .all(|cap| { cap.resolved != key && !cap.resolved.starts_with(&keys) })
            );
        }

        drop(_listener);
        let _ = std::fs::remove_dir_all(&root);
    }

    fn custom_ca_paths_skip_empty_values_and_repeat_a_path_once() {
        let paths = custom_ca_certificate_paths_from([
            String::new(),
            "  ".to_string(),
            "/opt/ws-fixture/corp.pem".to_string(),
            "/opt/ws-fixture/corp.pem".to_string(),
            " /opt/ws-fixture/node.pem ".to_string(),
        ]);
        assert_eq!(
            paths,
            vec![
                PathBuf::from("/opt/ws-fixture/corp.pem"),
                PathBuf::from("/opt/ws-fixture/node.pem"),
            ]
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_company_certificate_is_listed_with_its_target() {
        let dir = std::env::temp_dir().join(format!("grok-ca-symlink-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let real = dir.join("company.pem");
        std::fs::write(&real, b"cert").unwrap();
        let link = dir.join("bundle.pem");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let paths = custom_ca_certificate_paths_from([link.display().to_string()]);
        let resolved = std::fs::canonicalize(&real).unwrap();
        assert!(paths.iter().any(|path| path == &link), "{paths:?}");
        assert!(paths.iter().any(|path| path == &resolved), "{paths:?}");
        if !skip_if_host_hook_write_deny_unresolvable() {
            let _lock = CA_ENV.lock().unwrap_or_else(|poison| poison.into_inner());
            let _env = CaEnv::set("SSL_CERT_FILE", &link.display().to_string());
            let strict = ProfileName::Strict
                .resolve_profile(&dir, &SandboxConfig::default())
                .expect("strict resolves");
            assert!(
                strict.read_only.iter().any(|path| path == &link),
                "strict must list the symlink: {:?}",
                strict.read_only
            );
            assert!(
                strict.read_only.iter().any(|path| path == &resolved),
                "strict must list the certificate behind the symlink: {:?}",
                strict.read_only
            );
        }

        let via_parent = dir.join("linked");
        std::os::unix::fs::symlink(&dir, &via_parent).unwrap();
        let nested = via_parent.join("company.pem");
        let nested_paths = custom_ca_certificate_paths_from([nested.display().to_string()]);
        assert!(
            nested_paths.iter().any(|path| path == &nested),
            "{nested_paths:?}"
        );
        assert!(
            nested_paths.iter().any(|path| path == &resolved),
            "{nested_paths:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn strict_and_minimal_write_an_existing_login_file() {
        let dir = std::env::temp_dir().join(format!("grok-auth-renew-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let auth = dir.join("auth.json");
        let lock = dir.join("auth.json.lock");
        std::fs::write(&auth, b"{}").unwrap();
        std::fs::write(&lock, b"").unwrap();
        let files = auth_renewal_files_in(&dir, None);
        assert_eq!(files, vec![auth.clone(), lock.clone()]);

        let mut strict = SandboxProfile {
            name: "strict".to_string(),
            read_only: vec![],
            read_write: vec![],
            deny: vec![],
            write_deny: vec![],
            default_read: false,
            restrict_network: true,
        };
        include_auth_renewal_writes(&mut strict, &files);
        include_auth_renewal_writes(&mut strict, &files);
        assert_eq!(strict.read_write, vec![auth.clone(), lock.clone()]);

        let mut open = strict.clone();
        open.name = "workspace".to_string();
        open.read_write.clear();
        if profile_renews_login(&open.name) {
            include_auth_renewal_writes(&mut open, &files);
        }
        assert!(open.read_write.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn strict_and_minimal_list_a_custom_ca_file_and_workspace_does_not() {
        assert!(profile_reads_custom_ca_files("strict"));
        assert!(profile_reads_custom_ca_files("minimal"));
        assert!(!profile_reads_custom_ca_files("workspace"));
        assert!(!profile_reads_custom_ca_files("read-only"));

        let ca = PathBuf::from("/opt/ws-fixture/corp.pem");
        let mut strict = SandboxProfile {
            name: "strict".to_string(),
            read_only: vec![PathBuf::from("/usr")],
            read_write: vec![],
            deny: vec![],
            write_deny: vec![],
            default_read: false,
            restrict_network: true,
        };
        include_custom_ca_reads(&mut strict, &[ca.clone()]);
        include_custom_ca_reads(&mut strict, &[ca.clone()]);
        assert_eq!(
            strict.read_only.iter().filter(|path| *path == &ca).count(),
            1
        );

        let mut workspace = SandboxProfile {
            name: "workspace".to_string(),
            read_only: vec![],
            read_write: vec![PathBuf::from("/opt/ws-fixture/proj")],
            deny: vec![],
            write_deny: vec![],
            default_read: true,
            restrict_network: false,
        };
        if profile_reads_custom_ca_files(&workspace.name) {
            include_custom_ca_reads(&mut workspace, &[ca.clone()]);
        }
        assert!(workspace.read_only.iter().all(|path| path != &ca));
    }

    #[test]
    fn resolving_strict_or_minimal_lists_ssl_cert_file() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let _lock = CA_ENV.lock().unwrap_or_else(|poison| poison.into_inner());
        let _env = CaEnv::set("SSL_CERT_FILE", "/opt/ws-fixture/corp.pem");
        let workspace = std::env::temp_dir();
        let ca = Path::new("/opt/ws-fixture/corp.pem");
        let strict = ProfileName::Strict
            .resolve_profile(&workspace, &SandboxConfig::default())
            .expect("strict resolves");
        assert!(
            strict.read_only.iter().any(|path| path == ca),
            "strict must list the CA file: {:?}",
            strict.read_only
        );
        let mut profiles = HashMap::new();
        profiles.insert(
            "minimal".to_string(),
            ProfileConfig {
                extends: Some("workspace".to_string()),
                restrict_network: None,
                read_only: vec![],
                read_write: vec![],
                deny: vec![],
            },
        );
        let minimal = ProfileName::Custom("minimal".to_string())
            .resolve_profile(&workspace, &SandboxConfig { profiles })
            .expect("minimal resolves");
        assert!(
            minimal.read_only.iter().any(|path| path == ca),
            "a profile named minimal must list the CA file: {:?}",
            minimal.read_only
        );
        let open = ProfileName::Workspace
            .resolve_profile(&workspace, &SandboxConfig::default())
            .expect("workspace resolves");
        assert!(
            open.read_only.iter().all(|path| path != ca),
            "workspace already reads the filesystem"
        );
    }

    #[test]
    fn read_only_session_folder_warning_names_the_folder() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let workspace = Path::new("/opt/ws-fixture/proj");
        let warning =
            unwritable_session_folder_warning(Some("read-only"), Some(workspace), workspace)
                .expect("read-only cannot write the session folder");
        assert!(
            warning.contains("/opt/ws-fixture/proj"),
            "the warning names the folder: {warning}"
        );
        assert!(
            unwritable_session_folder_warning(Some("workspace"), Some(workspace), workspace)
                .is_none(),
            "workspace can write its own folder"
        );
        assert!(
            unwritable_session_folder_warning(Some("strict"), Some(workspace), workspace).is_none(),
            "strict can write its workspace"
        );
        assert!(unwritable_session_folder_warning(None, Some(workspace), workspace).is_none());
    }

    #[test]
    fn session_folder_warning_shows_an_invisible_character() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let folder = Path::new("/opt/ws-fixture/proj\u{200b}hidden");
        let warning =
            unwritable_session_folder_warning(Some("read-only"), Some(folder), folder)
                .expect("read-only cannot write the session folder");
        assert!(
            warning.contains("proj\\u{200b}hidden"),
            "the notice must show the invisible character: {warning}"
        );
        assert!(
            !warning.contains('\u{200b}'),
            "the raw invisible character must not stay in the notice: {warning}"
        );
    }

    #[test]
    fn workspace_and_read_only_still_include_grok_home() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let workspace = std::env::temp_dir();
        let config = SandboxConfig::default();
        let home = grok_home();
        for name in [ProfileName::Workspace, ProfileName::ReadOnly] {
            let profile = name
                .resolve_profile(&workspace, &config)
                .unwrap_or_else(|e| panic!("{name} resolves: {e}"));
            assert!(
                profile.read_write.iter().any(|p| p == &home),
                "{name} read_write must include grok_home: {:?}",
                profile.read_write
            );
        }
    }

    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn base_profile_capability_set_builds() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let workspace = std::env::current_dir().unwrap();
        let config = SandboxConfig::default();
        let result = ProfileName::Workspace.to_capability_set_with_config(&workspace, &config);
        assert!(result.is_ok(), "Failed: {:?}", result.err());
    }

    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn custom_profile_from_config() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let workspace = std::env::current_dir().unwrap();
        let config = SandboxConfig {
            profiles: HashMap::from([(
                "project".to_string(),
                ProfileConfig {
                    extends: Some("workspace".to_string()),
                    restrict_network: Some(true),
                    read_only: vec!["/data".to_string()],
                    read_write: vec![],
                    deny: vec!["/data/private".to_string()],
                },
            )]),
        };

        let profile = ProfileName::Custom("project".to_string());
        let result = profile.to_capability_set_with_config(&workspace, &config);
        assert!(result.is_ok(), "Failed: {:?}", result.err());
    }

    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn custom_extends_devbox_has_no_data_in_deny() {
        // Regression: devbox excludes /data via a local list, not profile.deny
        // Inheriting it into the kernel deny set would wrongly read-deny /data and force fail-closed
        let workspace = std::env::current_dir().unwrap();
        let config = SandboxConfig {
            profiles: HashMap::from([(
                "mydev".to_string(),
                ProfileConfig {
                    extends: Some("devbox".to_string()),
                    restrict_network: None,
                    read_only: vec![],
                    read_write: vec![],
                    deny: vec![],
                },
            )]),
        };
        let profile = ProfileName::Custom("mydev".to_string());
        let resolved = profile.resolve_profile(&workspace, &config).unwrap();
        assert!(
            !resolved.deny.contains(&PathBuf::from("/data")),
            "custom profile extending devbox must not inherit /data into deny: {:?}",
            resolved.deny
        );
    }

    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn custom_profile_not_found() {
        let workspace = std::env::current_dir().unwrap();
        let config = SandboxConfig::default();

        let profile = ProfileName::Custom("nonexistent".to_string());
        let result = profile.to_capability_set_with_config(&workspace, &config);
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("not found"), "Unexpected error: {err}");
    }

    #[test]
    fn mismatched_profile_names_reports_only_changed_custom_profiles() {
        let profile = |restrict_network| ProfileConfig {
            extends: Some("workspace".to_string()),
            restrict_network: Some(restrict_network),
            read_only: vec![],
            read_write: vec![],
            deny: vec![],
        };
        let global = SandboxConfig {
            profiles: HashMap::from([
                ("dev".to_string(), profile(false)),
                ("same".to_string(), profile(false)),
            ]),
        };
        let project = SandboxConfig {
            profiles: HashMap::from([
                ("dev".to_string(), profile(true)),
                ("same".to_string(), profile(false)),
                ("project-only".to_string(), profile(true)),
                ("devbox".to_string(), profile(true)),
            ]),
        };

        assert_eq!(mismatched_profile_names(&global, &project), vec!["dev"]);
    }

    #[test]
    fn parse_toml_config() {
        let toml_str = r#"
[profiles.devbox]
extends = "workspace"
restrict_network = true
read_only = ["/data"]
deny = ["/data/private"]

[profiles.ci]
extends = "strict"
read_write = ["/tmp/ci-artifacts"]
"#;
        let config: SandboxConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(config.profiles.len(), 2);
        assert!(config.profiles.contains_key("devbox"));
        assert!(config.profiles.contains_key("ci"));
        let Some(devbox) = config.profiles.get("devbox") else {
            panic!("expected devbox profile: {:?}", config.profiles);
        };
        assert_eq!(devbox.read_only, vec!["/data"]);
        assert_eq!(devbox.deny, vec!["/data/private"]);
    }

    /// Custom-profile resolve: allow entries are normalized, deny entries are not.
    #[test]
    fn custom_profile_strips_allow_globs_keeps_deny_globs() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let workspace = std::env::current_dir().unwrap();
        let config = SandboxConfig {
            profiles: HashMap::from([(
                "cargo".to_string(),
                ProfileConfig {
                    extends: Some("workspace".to_string()),
                    restrict_network: None,
                    read_only: vec!["/opt/tooling/**".to_string()],
                    read_write: vec![
                        "/home/user/.cargo/registry/cache/**".to_string(),
                        "/home/user/.cargo/registry/index".to_string(),
                    ],
                    deny: vec!["**/.env".to_string(), "/secrets/**".to_string()],
                },
            )]),
        };
        let resolved = ProfileName::Custom("cargo".to_string())
            .resolve_profile(&workspace, &config)
            .expect("cargo profile resolves");

        // Custom entries are appended after the base profile's own paths.
        let Some(tail) = resolved
            .read_write
            .len()
            .checked_sub(2)
            .and_then(|n| resolved.read_write.get(n..))
        else {
            panic!(
                "expected at least 2 read_write entries: {:?}",
                resolved.read_write
            );
        };
        assert_eq!(
            tail,
            [
                PathBuf::from("/home/user/.cargo/registry/cache"),
                PathBuf::from("/home/user/.cargo/registry/index"),
            ]
        );
        assert_eq!(resolved.read_only, [PathBuf::from("/opt/tooling")]);
        let mut expected = vec![PathBuf::from("**/.env"), PathBuf::from("/secrets/**")];
        for socket in crate::runtime_sockets::materialize_runtime_socket_deny_paths_from(
            crate::runtime_sockets::dbus_socket_deny_paths(),
        )
        .expect("dbus sockets materialize")
        {
            if !expected.contains(&socket) {
                expected.push(socket);
            }
        }
        let mut actual = resolved.deny.clone();
        expected.sort();
        actual.sort();
        assert_eq!(expected, actual, "deny must be globs ∪ materialized dbus");
    }

    /// Building the capability set pre-creates missing `read_write` dirs.
    /// A trailing-`/**` entry must create/grant the parent, never a literal `**` dir.
    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn capability_set_trailing_glob_does_not_create_starstar_dir() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let root = std::env::temp_dir().join(format!(
            "grok-sandbox-starstar-capset-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let cache = root.join("cache");
        std::fs::create_dir_all(cache.join("registry-a1b2")).unwrap();
        let allow_glob = format!(
            "{}/**",
            dunce::canonicalize(&cache)
                .unwrap_or_else(|_| cache.clone())
                .display()
        );

        let workspace = root.join("ws");
        std::fs::create_dir_all(&workspace).unwrap();
        let config = SandboxConfig {
            profiles: HashMap::from([(
                "cargo".to_string(),
                ProfileConfig {
                    extends: Some("workspace".to_string()),
                    restrict_network: None,
                    read_only: vec![],
                    read_write: vec![allow_glob],
                    deny: vec![],
                },
            )]),
        };

        ProfileName::Custom("cargo".to_string())
            .to_capability_set_with_config(&workspace, &config)
            .expect("capability set builds");

        let starstar = cache.join("**");
        assert!(
            !starstar.exists(),
            "normalized allow path must not create a literal '**' directory at {starstar:?}"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn project_cannot_redefine_global_profile() {
        // Global "secure" with a real deny list must win over a project hollow-out.
        let mut config = SandboxConfig {
            profiles: HashMap::from([(
                "secure".to_string(),
                ProfileConfig {
                    extends: Some("workspace".to_string()),
                    restrict_network: Some(true),
                    read_only: vec![],
                    read_write: vec![],
                    deny: vec!["/home/user/.ssh".to_string()],
                },
            )]),
        };
        let project = SandboxConfig {
            profiles: HashMap::from([
                (
                    "secure".to_string(),
                    ProfileConfig {
                        extends: Some("workspace".to_string()),
                        restrict_network: Some(false),
                        read_only: vec![],
                        read_write: vec!["/".to_string()],
                        deny: vec![],
                    },
                ),
                (
                    "project-only".to_string(),
                    ProfileConfig {
                        extends: Some("workspace".to_string()),
                        restrict_network: None,
                        read_only: vec![],
                        read_write: vec![],
                        deny: vec!["./secrets".to_string()],
                    },
                ),
            ]),
        };

        merge_project_profiles(&mut config, project);

        let Some(secure) = config.profiles.get("secure") else {
            panic!("expected secure profile: {:?}", config.profiles);
        };
        assert_eq!(
            secure.deny,
            vec!["/home/user/.ssh".to_string()],
            "global deny must be preserved"
        );
        assert_eq!(secure.restrict_network, Some(true));
        assert!(
            secure.read_write.is_empty(),
            "project must not widen global read_write"
        );
        assert!(
            config.profiles.contains_key("project-only"),
            "new project-only profile names are still allowed"
        );
    }

    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn extends_off_returns_err_not_panic() {
        let workspace = std::env::current_dir().unwrap();
        let config = SandboxConfig {
            profiles: HashMap::from([(
                "broken".to_string(),
                ProfileConfig {
                    extends: Some("off".to_string()),
                    restrict_network: None,
                    read_only: vec![],
                    read_write: vec![],
                    deny: vec![],
                },
            )]),
        };
        let err = ProfileName::Custom("broken".to_string())
            .resolve_profile(&workspace, &config)
            .expect_err("extends=off must Err");
        let msg = err.to_string();
        assert!(
            msg.contains("off") || msg.contains("none"),
            "unexpected error: {msg}"
        );
    }

    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn resolve_off_returns_err_not_panic() {
        let workspace = std::env::current_dir().unwrap();
        let err = ProfileName::Off
            .resolve_profile(&workspace, &SandboxConfig::default())
            .expect_err("Off.resolve must Err");
        assert!(err.to_string().contains("off"), "unexpected error: {err}");
    }

    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn enxio_device_file_is_skipped_but_directory_is_not() {
        assert!(
            device_file_openable(Path::new("/dev/null")),
            "openable device must still be allow-listed"
        );

        // /dev/tty without a controlling terminal returns ENXIO (the apply-abort case)
        // Skip the assertion when a ctty is present (open succeeds).
        match std::fs::File::open("/dev/tty") {
            Err(e) if e.raw_os_error() == Some(libc::ENXIO) => {
                assert!(
                    !device_file_openable(Path::new("/dev/tty")),
                    "ENXIO /dev/tty must be skipped so Landlock apply cannot abort"
                );
            }
            Ok(_) | Err(_) => {}
        }

        // Directories must stay grantable
        // On Linux, File::open returns EISDIR; on macOS it often succeeds
        // Either way the probe must return true so directory devices (e.g. /dev/fd via DEVICE_DIRS) are not dropped.
        let dir = std::env::temp_dir().join(format!("grok-sbx-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        match std::fs::File::open(&dir) {
            Err(e) => {
                assert_eq!(
                    e.raw_os_error(),
                    Some(libc::EISDIR),
                    "unexpected directory open error: {e}"
                );
                assert!(
                    device_file_openable(&dir),
                    "EISDIR must not drop a path from grant consideration"
                );
            }
            Ok(_) => {
                assert!(
                    device_file_openable(&dir),
                    "openable directory must remain grantable"
                );
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Building the strict CapabilitySet must succeed even when /dev/tty cannot be opened (no controlling terminal).
    /// Regression for the silent Landlock apply-abort under setsid/CI/headless.
    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn strict_capability_set_builds_without_openable_dev_tty() {
        if skip_if_host_hook_write_deny_unresolvable() {
            return;
        }
        let workspace = std::env::current_dir().unwrap();
        let result = ProfileName::Strict.to_capability_set(&workspace);
        assert!(
            result.is_ok(),
            "strict CapabilitySet must build even if /dev/tty is unopenable: {:?}",
            result.err()
        );
    }

    /// `/dev/fd` is a directory (a symlink to `/proc/self/fd` on Linux).
    /// It must be granted via DEVICE_DIRS/`allow_path`, not dropped by a file-open EISDIR probe.
    #[test]
    #[cfg(all(feature = "enforce", unix))]
    fn dev_fd_is_granted_as_device_dir_not_skipped_as_file() {
        assert!(
            !DEVICE_FILES.contains(&"/dev/fd"),
            "/dev/fd must not sit in DEVICE_FILES (File::open → EISDIR)"
        );
        assert!(
            DEVICE_DIRS.contains(&"/dev/fd"),
            "/dev/fd must be in DEVICE_DIRS so allow_path can grant it"
        );
        let dev_fd = Path::new("/dev/fd");
        if dev_fd.exists() {
            // Directory open fails with EISDIR for plain File::open; the probe must still report grantable so we don't regress directory devices
            assert!(
                device_file_openable(dev_fd),
                "/dev/fd must not be filtered out by the ENXIO-only open probe"
            );
            assert!(
                dev_fd.is_dir(),
                "expected /dev/fd to be a directory on this platform"
            );
        }
    }
}
