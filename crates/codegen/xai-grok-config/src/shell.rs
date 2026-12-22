//! Windows shell detection for terminal command execution.
//!
//! Default cascade: pwsh, then powershell.exe, then Git Bash, then powershell.exe as the fallback.
//!
//! PowerShell is preferred over Git Bash: MSYS2 path translation mangles every flag starting with `/` (e.g. MSBuild `/t:Build`, cl.exe `/nologo`).
//! This breaks native Windows C++/C#/.NET builds.
//!
//! Set `GROK_SHELL` to override auto-detection: `pwsh`, `powershell`, `bash`, or `cmd`.
//! The result is cached for the process lifetime.

/// `powershell.exe` shipped with Windows.
pub const WINDOWS_POWERSHELL_EXE: &str =
    r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe";
/// `cmd.exe` shipped with Windows.
pub const WINDOWS_CMD_EXE: &str = r"C:\Windows\System32\cmd.exe";

/// First non-empty line from `where.exe`. That line is the executable to spawn.
pub fn first_where_path(stdout: &str) -> Option<String> {
    stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

/// Detected Windows shell and the executable to spawn.
/// `pwsh`, PowerShell, and `cmd` keep the full path. A bare name is not used.
#[derive(Clone, Debug)]
pub enum WindowsShell {
    GitBash(String),
    Pwsh(String),
    PowerShell(String),
    Cmd(String),
}

/// Detect the best available shell on Windows.
/// If `GROK_SHELL` is set, it takes precedence over auto-detection.
/// Result is cached for the process lifetime.
#[cfg(not(unix))]
pub fn detect_windows_shell() -> &'static WindowsShell {
    use std::sync::OnceLock;
    static CACHED: OnceLock<WindowsShell> = OnceLock::new();

    CACHED.get_or_init(|| {
        // Explicit override via GROK_SHELL.
        if let Ok(val) = std::env::var("GROK_SHELL") {
            match val.trim().to_ascii_lowercase().as_str() {
                "pwsh" => {
                    if let Some(path) = where_executable("pwsh.exe") {
                        tracing::info!(shell = path, "Windows shell (GROK_SHELL override): pwsh");
                        return WindowsShell::Pwsh(path);
                    }
                    tracing::warn!(
                        "GROK_SHELL=pwsh but pwsh.exe was not found; falling through to auto-detect"
                    );
                }
                "powershell" => {
                    if let Some(path) = powershell_executable() {
                        tracing::info!(
                            shell = path,
                            "Windows shell (GROK_SHELL override): powershell.exe"
                        );
                        return WindowsShell::PowerShell(path);
                    }
                    tracing::warn!(
                        "GROK_SHELL=powershell but powershell.exe was not found; falling through to auto-detect"
                    );
                }
                "bash" | "gitbash" | "git-bash" => {
                    if let Some(path) = find_git_bash() {
                        tracing::info!(
                            shell = path,
                            "Windows shell (GROK_SHELL override): Git Bash"
                        );
                        return WindowsShell::GitBash(path);
                    }
                    tracing::warn!(
                        "GROK_SHELL={val} but Git Bash not found; falling through to auto-detect"
                    );
                }
                "cmd" | "cmd.exe" => {
                    let path = where_executable("cmd.exe")
                        .unwrap_or_else(|| WINDOWS_CMD_EXE.to_string());
                    tracing::info!(shell = path, "Windows shell (GROK_SHELL override): cmd.exe");
                    return WindowsShell::Cmd(path);
                }
                other => {
                    tracing::warn!(
                        "GROK_SHELL={other} is not recognized \
                         (expected pwsh|powershell|bash|cmd); falling through to auto-detect"
                    );
                }
            }
        }

        // Auto-detect: prefer PowerShell over Git Bash
        // PowerShell passes `/flag` arguments through unchanged, which is required for native Windows toolchains (MSBuild, cl.exe, dotnet)

        // pwsh (PowerShell 7+).
        if let Some(path) = where_executable("pwsh.exe") {
            tracing::info!(shell = path, "Windows shell: pwsh");
            return WindowsShell::Pwsh(path);
        }

        // powershell.exe (Windows PowerShell 5.1).
        if let Some(path) = powershell_executable() {
            tracing::info!(shell = path, "Windows shell: powershell.exe");
            return WindowsShell::PowerShell(path);
        }

        // Git Bash: available but not preferred (MSYS2 path translation breaks `/flag` arguments for native toolchains)
        if let Some(path) = find_git_bash() {
            tracing::info!(shell = path, "Windows shell: Git Bash");
            return WindowsShell::GitBash(path);
        }

        let path = WINDOWS_POWERSHELL_EXE.to_string();
        tracing::info!(shell = path, "Windows shell: powershell.exe (fallback)");
        WindowsShell::PowerShell(path)
    })
}

#[cfg(not(unix))]
fn where_executable(name: &str) -> Option<String> {
    let mut cmd = std::process::Command::new("where");
    xai_tty_utils::detach_std_command(&mut cmd);
    cmd.arg(name).stdin(std::process::Stdio::null());
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    first_where_path(&String::from_utf8_lossy(&output.stdout))
}

#[cfg(not(unix))]
fn powershell_executable() -> Option<String> {
    let shipped = std::path::Path::new(WINDOWS_POWERSHELL_EXE);
    if shipped.is_file() {
        return Some(WINDOWS_POWERSHELL_EXE.to_string());
    }
    where_executable("powershell.exe")
}

/// Checks common install paths, then falls back to `where bash.exe` (filtering for Git paths to avoid WSL bash).
#[cfg(not(unix))]
fn find_git_bash() -> Option<String> {
    let candidates = [
        std::env::var("PROGRAMFILES")
            .map(|pf| format!("{pf}\\Git\\bin\\bash.exe"))
            .unwrap_or_default(),
        std::env::var("PROGRAMFILES(X86)")
            .map(|pf| format!("{pf}\\Git\\bin\\bash.exe"))
            .unwrap_or_default(),
        std::env::var("LOCALAPPDATA")
            .map(|la| format!("{la}\\Programs\\Git\\bin\\bash.exe"))
            .unwrap_or_default(),
    ];
    for candidate in &candidates {
        if !candidate.is_empty() && std::path::Path::new(candidate).exists() {
            return Some(candidate.clone());
        }
    }
    // Fall back to PATH; prefer Git Bash over WSL bash.
    if let Ok(output) = {
        let mut cmd = std::process::Command::new("where");
        xai_tty_utils::detach_std_command(&mut cmd);
        cmd.arg("bash.exe").stdin(std::process::Stdio::null());
        cmd.output()
    } {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                let line = line.trim();
                if line.to_ascii_lowercase().contains("git") {
                    return Some(line.to_string());
                }
            }
        }
    }
    None
}

impl WindowsShell {
    /// Short display name for user-facing contexts (e.g. "bash", "pwsh").
    pub fn name(&self) -> &'static str {
        match self {
            Self::GitBash(_) => "bash",
            Self::Pwsh(_) => "pwsh",
            Self::PowerShell(_) => "powershell",
            Self::Cmd(_) => "cmd.exe",
        }
    }

    /// Full path of the executable this shell starts.
    pub fn program(&self) -> &str {
        match self {
            Self::GitBash(path) | Self::Pwsh(path) | Self::PowerShell(path) | Self::Cmd(path) => {
                path
            }
        }
    }

    /// Whether this shell supports the `&&` pipeline chain operator for error-propagating command chaining.
    /// True for pwsh (`&&` arrived in PS 7.0) and Git Bash; powershell.exe 5.1 has no `&&`.
    /// `cmd.exe` has `&&` but we use `;` there for uniformity with the `-Command` invocation style used elsewhere.
    pub fn supports_chain_operator(&self) -> bool {
        matches!(self, Self::Pwsh(_) | Self::GitBash(_))
    }

    /// Whether `grep`, `head`, `tail`, `sed`, `awk`, `find` are usable from this shell.
    /// True only for Git Bash, where MSYS2 bundles them inside the bash subprocess.
    pub fn has_unix_utilities(&self) -> bool {
        matches!(self, Self::GitBash(_))
    }

    /// How this shell interprets a bare `&` token.
    /// Drives the `run_terminal_cmd` background-operator validation, which must differ per shell.
    pub fn ampersand_semantics(&self) -> AmpersandSemantics {
        match self {
            Self::GitBash(_) => AmpersandSemantics::PosixBackground,
            Self::Pwsh(_) => AmpersandSemantics::PowerShellCore,
            Self::PowerShell(_) => AmpersandSemantics::WindowsPowerShell,
            Self::Cmd(_) => AmpersandSemantics::CmdSeparator,
        }
    }
}

/// Unix: always `"&&"` (bash/zsh); Windows with pwsh or Git Bash: `"&&"` (both support pipeline chain operators); Windows with powershell.exe (5.1) or cmd.exe: `";"`.
pub fn chain_separator() -> &'static str {
    #[cfg(unix)]
    {
        "&&"
    }
    #[cfg(not(unix))]
    {
        if detect_windows_shell().supports_chain_operator() {
            "&&"
        } else {
            ";"
        }
    }
}

/// Whether `grep`, `head`, `tail`, `sed`, `awk`, `find` are usable from the active shell.
/// True on Unix and on Windows with Git Bash; false on Windows with PowerShell or `cmd.exe`.
/// Tool descriptions branch on this to swap Unix-centric guidance for shell-aware guidance and avoid `'grep' is not recognized` failures.
pub fn has_unix_utilities() -> bool {
    #[cfg(unix)]
    {
        true
    }
    #[cfg(not(unix))]
    {
        detect_windows_shell().has_unix_utilities()
    }
}

/// Whether `name` resolves to an executable on the current `$PATH`.
/// The truncated-MCP steer uses this to name only tools present on the tool server's `$PATH`, with no "if available" hedge.
pub fn is_command_available(name: &str) -> bool {
    which::which(name).is_ok()
}

/// `$PATH` with Windows drives and other slow mounts removed.
///
/// `which` stats every directory. Under WSL those entries are often `/mnt/c/...`, and stating them stalls the UI thread. Callers that run on each keystroke (the ffmpeg probe) search this list instead.
pub fn local_command_search_path() -> std::ffi::OsString {
    let Some(raw) = std::env::var_os("PATH") else {
        return std::ffi::OsString::new();
    };
    let dirs: Vec<_> = std::env::split_paths(&raw)
        .filter(|dir| !path_dir_is_slow(dir))
        .collect();
    std::env::join_paths(dirs).unwrap_or_default()
}

/// Whether `name` resolves on [`local_command_search_path`].
pub fn is_command_on_local_path(name: &str) -> bool {
    let path = local_command_search_path();
    if path.is_empty() {
        return false;
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    which::which_in(name, Some(path), cwd).is_ok()
}

/// Drive-letter mounts and UNC paths. Stating these from a TUI frame is what makes typing hitch.
fn path_dir_is_slow(dir: &std::path::Path) -> bool {
    let Some(text) = dir.to_str() else {
        return false;
    };
    if text.starts_with("//") || text.starts_with(r"\\") {
        return true;
    }
    let mut chars = text.chars();
    if let (Some(drive), Some(':')) = (chars.next(), chars.next())
        && drive.is_ascii_alphabetic()
    {
        return true;
    }
    let Some(rest) = text.strip_prefix("/mnt/") else {
        return false;
    };
    let mut rest_chars = rest.chars();
    let Some(letter) = rest_chars.next() else {
        return false;
    };
    letter.is_ascii_alphabetic() && matches!(rest_chars.next(), None | Some('/'))
}

/// How a shell interprets a bare `&` token.
/// Drives `run_terminal_cmd` background-operator detection and remediation, which must differ per shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmpersandSemantics {
    /// Bash/POSIX: a bare `&` backgrounds the command (Unix shells, Git Bash).
    PosixBackground,
    /// PowerShell 7+ (`pwsh`): a *leading* `&` is the call/invocation operator; a *trailing* `&` starts a background job.
    PowerShellCore,
    /// Windows PowerShell 5.1 (`powershell.exe`): a *leading* `&` is the call operator; a *trailing* `&` is a parse error.
    WindowsPowerShell,
    /// `cmd.exe`: `&` is an unconditional sequential command separator.
    CmdSeparator,
}

/// How the active shell interprets a bare `&`.
/// Unix shells are always [`AmpersandSemantics::PosixBackground`]; on Windows it depends on the detected shell.
pub fn ampersand_semantics() -> AmpersandSemantics {
    #[cfg(unix)]
    {
        AmpersandSemantics::PosixBackground
    }
    #[cfg(not(unix))]
    {
        detect_windows_shell().ampersand_semantics()
    }
}

/// How to invoke a command in the detected Windows shell.
pub struct ShellInvocation {
    pub program: String,
    pub args: Vec<String>,
    /// Env vars that must be set on the child process, e.g. `MSYS_NO_PATHCONV` so Git Bash does not translate `/flags` to Windows paths.
    pub env: Vec<(&'static str, &'static str)>,
}

/// Build `(program, args, env)` for running `command` in the detected shell.
#[cfg(not(unix))]
pub fn shell_command_argv(command: &str) -> ShellInvocation {
    invocation_for(detect_windows_shell(), command)
}

/// Pure builder split out of `shell_command_argv` so tests can exercise every `WindowsShell` variant, not just the one installed on the test host.
#[cfg(any(test, not(unix)))]
fn invocation_for(shell: &WindowsShell, command: &str) -> ShellInvocation {
    // Windows' legacy ANSI codepage (cp1252) makes locale-sensitive children mis-decode UTF-8 subprocess output
    // Applied before the per-request env, so an explicit caller value still overrides these defaults
    let utf8_env = [
        ("PYTHONUTF8", "1"),
        ("PYTHONIOENCODING", "utf-8:surrogateescape"),
    ];
    match shell {
        WindowsShell::GitBash(path) => ShellInvocation {
            program: path.clone(),
            args: vec!["-c".to_string(), command.to_string()],
            // Disable MSYS2 POSIX-to-Windows path translation so `/flag` arguments (MSBuild /t:, cl.exe /nologo, etc.) pass through
            env: vec![
                ("MSYS_NO_PATHCONV", "1"),
                ("MSYS2_ARG_CONV_EXCL", "*"),
                utf8_env[0],
                utf8_env[1],
            ],
        },
        WindowsShell::Pwsh(path) => ShellInvocation {
            program: path.clone(),
            args: vec![
                "-NoProfile".to_string(),
                "-NonInteractive".to_string(),
                "-Command".to_string(),
                command.to_string(),
            ],
            env: utf8_env.to_vec(),
        },
        WindowsShell::PowerShell(path) => ShellInvocation {
            program: path.clone(),
            args: vec![
                "-NoProfile".to_string(),
                "-NonInteractive".to_string(),
                "-Command".to_string(),
                command.to_string(),
            ],
            env: utf8_env.to_vec(),
        },
        WindowsShell::Cmd(path) => ShellInvocation {
            program: path.clone(),
            args: vec!["/C".to_string(), command.to_string()],
            env: utf8_env.to_vec(),
        },
    }
}

// `$GROK_SHELL` override, if it names the requested kind and is runnable; `$SHELL`, if it names the requested kind and is runnable. Covers most NixOS / Homebrew / `nix-darwin` setups There the user's login shell already lives at the resolved path; `which::which(name)` walks `$PATH`. Catches NixOS profile shells in `/nix/store/...` or `/etc/profiles/per-user/<u>/bin/` when `/bin/bash` is absent; A fixed candidate list: `{/bin, /usr/bin, /usr/local/bin, /opt/homebrew/bin} × {bash,zsh}`; Hardcoded `/bin/<name>`: historical behavior, only reached when every earlier step has failed.
// The result is cached per kind in a process-wide `OnceLock`, so the cascade is run at most once per shell kind per process

/// Bash and zsh are the only kinds supported by the persistent shell-state backend (the dump scripts are bash/zsh-specific).
/// Fish / dash / ksh users fall through to bash.
#[cfg(unix)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnixShellKind {
    Bash,
    Zsh,
}

#[cfg(unix)]
impl UnixShellKind {
    /// Binary file name (`"bash"` / `"zsh"`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Bash => "bash",
            Self::Zsh => "zsh",
        }
    }

    /// Hardcoded historical default. Only used as the last-resort fallback.
    fn hardcoded_default(self) -> &'static str {
        match self {
            Self::Bash => "/bin/bash",
            Self::Zsh => "/bin/zsh",
        }
    }
}

/// Detect the user's preferred Unix shell kind from `$SHELL`.
/// Defaults to `Bash` when `$SHELL` is unset or unrecognized; cheap and not cached.
#[cfg(unix)]
pub fn detect_unix_shell_kind() -> UnixShellKind {
    match std::env::var("SHELL") {
        Ok(s) if s.contains("zsh") => UnixShellKind::Zsh,
        _ => UnixShellKind::Bash,
    }
}

/// Absolute path to the requested Unix shell binary, computed via the cascade above.
/// The result is cached for the process lifetime.
#[cfg(unix)]
pub fn unix_shell_path(kind: UnixShellKind) -> &'static str {
    use std::sync::OnceLock;
    static BASH: OnceLock<String> = OnceLock::new();
    static ZSH: OnceLock<String> = OnceLock::new();
    let cache = match kind {
        UnixShellKind::Bash => &BASH,
        UnixShellKind::Zsh => &ZSH,
    };
    cache.get_or_init(|| {
        let path = resolve_unix_shell_path(kind);
        tracing::debug!(kind = ?kind, resolved = %path, "resolved Unix shell path");
        path
    })
}

#[cfg(unix)]
fn resolve_unix_shell_path(kind: UnixShellKind) -> String {
    let name = kind.name();
    let matches_kind = |p: &std::path::Path| p.file_name().and_then(|n| n.to_str()) == Some(name);

    // 1) Explicit override via $GROK_SHELL.
    if let Ok(s) = std::env::var("GROK_SHELL") {
        let p = std::path::PathBuf::from(&s);
        if matches_kind(&p) && is_executable(&p) {
            return s;
        }
    }

    // 2) $SHELL, when it matches the requested kind.
    if let Ok(s) = std::env::var("SHELL") {
        let p = std::path::PathBuf::from(&s);
        if matches_kind(&p) && is_executable(&p) {
            return s;
        }
    }

    // 3) `which` walks $PATH (handles NixOS, Homebrew, custom profiles).
    if let Ok(p) = which::which(name)
        && is_executable(&p)
    {
        return p.to_string_lossy().into_owned();
    }

    // 4) Common install dirs.
    for dir in ["/bin", "/usr/bin", "/usr/local/bin", "/opt/homebrew/bin"] {
        let p = std::path::PathBuf::from(dir).join(name);
        if is_executable(&p) {
            return p.to_string_lossy().into_owned();
        }
    }

    // 5) Hardcoded fallback, same as historical behavior. Spawn will fail at runtime on a pure NixOS host with no bash.
    kind.hardcoded_default().to_string()
}

/// Whether `path` is an executable file.
/// First tries the file's mode bits (any-x); if that's inconclusive, falls back to invoking `<path> --version`.
/// The fallback exists for Nix: some overlay filesystems there expose binaries whose mode bits don't reflect their real executability.
#[cfg(unix)]
fn is_executable(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(meta) = std::fs::metadata(path)
        && meta.is_file()
        && meta.permissions().mode() & 0o111 != 0
    {
        return true;
    }

    // Nix fallback. Detach from the controlling TTY via xai_tty_utils so the probe cannot leak escapes onto the parent's terminal.
    // The resolver may run this during interactive TUI/pager startup; a misbehaving shell could otherwise spew garbage onto the pager screen
    // See `codegen-conventions` SKILL.md for the workspace-wide subprocess rule
    let mut cmd = std::process::Command::new(path);
    cmd.arg("--version")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    xai_tty_utils::detach_std_command(&mut cmd);
    cmd.status().map(|s| s.success()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_command_available_detects_present_and_absent() {
        // `cmd` resolves via PATHEXT on Windows, `sh` lives on $PATH on Unix
        #[cfg(windows)]
        let present = "cmd";
        #[cfg(not(windows))]
        let present = "sh";
        assert!(is_command_available(present));
        assert!(!is_command_available(
            "xai-definitely-not-a-real-command-xyz"
        ));
    }

    #[cfg(unix)]
    #[test]
    fn unix_shell_path_returns_a_bash() {
        // The resolver guarantees the result's file_name matches the requested kind, even for the hardcoded `/bin/bash` fallback
        let p = unix_shell_path(UnixShellKind::Bash);
        assert!(
            std::path::Path::new(p).file_name().and_then(|n| n.to_str()) == Some("bash"),
            "expected a path ending in 'bash', got {p}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn is_executable_recognizes_bin_sh() {
        // /bin/sh is the one path POSIX promises across every Unix variant we care about; on macOS and Linux distros it's always executable
        // (Pure NixOS images may lack it, in which case this test is skipped.)
        if !std::path::Path::new("/bin/sh").exists() {
            return;
        }
        assert!(is_executable(std::path::Path::new("/bin/sh")));
    }

    #[cfg(unix)]
    #[test]
    fn is_executable_rejects_non_executable() {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(tmp.path(), std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(!is_executable(tmp.path()));
    }

    #[test]
    fn detected_windows_shells_start_from_their_full_path() {
        let pwsh = r"C:\Program Files\PowerShell\7\pwsh.exe";
        let powershell = WINDOWS_POWERSHELL_EXE;
        let cmd = WINDOWS_CMD_EXE;
        assert_eq!(
            first_where_path("C:\\Tools\\pwsh.exe\r\nC:\\Other\\pwsh.exe\r\n"),
            Some(r"C:\Tools\pwsh.exe".to_string())
        );
        assert_eq!(invocation_for(&WindowsShell::Pwsh(pwsh.into()), "echo hi").program, pwsh);
        assert_eq!(
            invocation_for(&WindowsShell::PowerShell(powershell.into()), "Get-Location").program,
            powershell
        );
        assert_eq!(invocation_for(&WindowsShell::Cmd(cmd.into()), "dir").program, cmd);
    }

    /// Only Git Bash bundles the Unix utilities; the PowerShell and cmd variants do not.
    #[cfg(not(unix))]
    #[test]
    fn has_unix_utilities_only_true_for_gitbash() {
        assert!(
            WindowsShell::GitBash("C:\\Program Files\\Git\\bin\\bash.exe".into())
                .has_unix_utilities()
        );
        assert!(!WindowsShell::Pwsh(r"C:\Program Files\PowerShell\7\pwsh.exe".into()).has_unix_utilities());
        assert!(!WindowsShell::PowerShell(WINDOWS_POWERSHELL_EXE.into()).has_unix_utilities());
        assert!(!WindowsShell::Cmd(WINDOWS_CMD_EXE.into()).has_unix_utilities());
    }

    /// Git Bash backgrounds with a bare `&`; PowerShell uses `&` as the call operator; `cmd.exe` uses it as a sequential separator.
    #[cfg(not(unix))]
    #[test]
    fn ampersand_semantics_per_windows_shell() {
        assert_eq!(
            WindowsShell::GitBash("C:\\Program Files\\Git\\bin\\bash.exe".into())
                .ampersand_semantics(),
            AmpersandSemantics::PosixBackground
        );
        assert_eq!(
            WindowsShell::Pwsh(r"C:\Program Files\PowerShell\7\pwsh.exe".into()).ampersand_semantics(),
            AmpersandSemantics::PowerShellCore
        );
        assert_eq!(
            WindowsShell::PowerShell(WINDOWS_POWERSHELL_EXE.into()).ampersand_semantics(),
            AmpersandSemantics::WindowsPowerShell
        );
        assert_eq!(
            WindowsShell::Cmd(WINDOWS_CMD_EXE.into()).ampersand_semantics(),
            AmpersandSemantics::CmdSeparator
        );
    }

    /// Every Windows shell variant injects the UTF-8 env defaults.
    /// Builds all four variants directly so it doesn't depend on the test host's shell.
    #[cfg(not(unix))]
    #[test]
    fn invocation_for_sets_utf8_env_on_every_variant() {
        let variants = [
            WindowsShell::GitBash("C:\\Program Files\\Git\\bin\\bash.exe".into()),
            WindowsShell::Pwsh(r"C:\Program Files\PowerShell\7\pwsh.exe".into()),
            WindowsShell::PowerShell(WINDOWS_POWERSHELL_EXE.into()),
            WindowsShell::Cmd(WINDOWS_CMD_EXE.into()),
        ];
        for shell in &variants {
            let inv = invocation_for(shell, "echo hi");
            assert!(
                inv.env.contains(&("PYTHONUTF8", "1")),
                "expected PYTHONUTF8=1 in env for {shell:?}, got {:?}",
                inv.env
            );
            assert!(
                inv.env
                    .contains(&("PYTHONIOENCODING", "utf-8:surrogateescape")),
                "expected PYTHONIOENCODING=utf-8:surrogateescape in env for {shell:?}, got {:?}",
                inv.env
            );
        }
    }

    /// GitBash keeps its MSYS2 path-translation guards in addition to the UTF-8 defaults (the UTF-8 entries are appended, not replacing).
    #[cfg(not(unix))]
    #[test]
    fn invocation_for_gitbash_keeps_msys_vars() {
        let inv = invocation_for(
            &WindowsShell::GitBash("C:\\Program Files\\Git\\bin\\bash.exe".into()),
            "echo hi",
        );
        assert!(
            inv.env.contains(&("MSYS_NO_PATHCONV", "1")),
            "{:?}",
            inv.env
        );
        assert!(
            inv.env.contains(&("MSYS2_ARG_CONV_EXCL", "*")),
            "{:?}",
            inv.env
        );
    }
}
